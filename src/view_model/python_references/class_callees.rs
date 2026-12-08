//! V3-only resolved call syntax. Saved shapes have no columns or AST parent IDs;
//! even an exact binding match is not an occurrence/instance-type guarantee.
use super::*;

/// Each pass has an independent 8M visit limit (16M total including frozen V2).
/// Rows, citations and serialized row bytes share the existing output limits.
pub(super) fn derive(evidence: &Evidence, bundle: &Value) -> Result<Vec<Value>, String> {
    let old = super::derive(evidence, bundle)?;
    let mut output = Output::default();
    for row in old {
        output.bytes = output
            .bytes
            .saturating_add(serde_json::to_vec(&row).map_err(|e| e.to_string())?.len());
        output
            .rows
            .insert(row["id"].as_str().unwrap().to_string(), row);
    }
    let (mut index, owners) = build_index(evidence, bundle)?;
    for site in &evidence.facts {
        index.charge(1)?;
        if site.kind != "call" {
            continue;
        }
        index.charge(site.value.len().min(512))?;
        let Some(word) = callee(&site.value) else {
            continue;
        };
        let Some((class, method, proofs)) = ownership(&mut index, &owners, site)? else {
            continue;
        };
        let Some(&owner) = index.entities.get(class.id.as_str()) else {
            continue;
        };
        let module = index.module(&site.path).unwrap();
        let resolution = if let Some(method) = method {
            index.resolve_in(site, &module.value, word, None, Some(&method.symbol))?
        } else {
            index.resolve(site, &class.symbol, word, None)?
        };
        let Some(resolution) = resolution.filter(|r| r.target.is_some() && r.reason.is_none())
        else {
            continue;
        };
        if dotted_mutation(
            &mut index,
            &owners,
            site,
            method.map_or(class.symbol.as_str(), |f| f.symbol.as_str()),
            &module.value,
            word,
            &resolution.symbol,
        )? {
            continue;
        }
        let mut extra = proofs;
        let member = if let Some(method) = method {
            member_link(&mut index, &owners, site, method)?
        } else {
            None
        };
        if let Some((_, proof)) = &member {
            extra.extend_from_slice(proof);
        }
        emit(
            &mut output,
            owner,
            "class_callee",
            member.as_ref().map(|(field, _)| field.as_str()),
            site,
            resolution,
            &extra,
        )?;
    }
    Ok(output.rows.into_values().collect())
}

// A complete outer call with a qualified head, not a Python expression parser.
// Reject all clipping sentinels, including opaque arguments, before linking RHSs.
fn callee(value: &str) -> Option<&str> {
    if value.is_empty() || value.len() >= 512 || value.contains("...") {
        return None;
    }
    let (head, _) = value.split_once('(')?;
    if !qualified(head) {
        return None;
    }
    let mut stack = Vec::new();
    let mut opaque = false;
    for (offset, ch) in value
        .char_indices()
        .skip_while(|(offset, _)| *offset < head.len())
    {
        match ch {
            '<' => {
                // Only the ordinary redacted constant marker is supported.
                if !value[offset..].starts_with("<literal>") || opaque {
                    return None;
                }
                opaque = true;
            }
            '>' if opaque => opaque = false,
            '>' => return None,
            '(' | '[' => {
                stack.push(ch);
                if stack.len() > 32 {
                    return None;
                }
            }
            ')' | ']' => {
                if stack.pop()? != if ch == ')' { '(' } else { '[' } {
                    return None;
                }
                if stack.is_empty() && offset + ch.len_utf8() != value.len() {
                    return None;
                }
            }
            '\'' | '"' | '\n' | '\r' | '{' | '}' => return None,
            _ => {}
        }
    }
    (stack.is_empty() && !opaque && value.ends_with(')')).then_some(head)
}

type Owners<'a> = BTreeMap<(&'a str, &'a str), Vec<&'a Fact>>;
type OwnedSite<'a> = (&'a Fact, Option<&'a Fact>, Vec<&'a Fact>);
type MemberLink<'a> = (String, Vec<&'a Fact>);

// A saved attribute write invalidates that candidate namespace, not every name
// in the scope. In particular, self/cls can be import aliases, not receivers.
fn dotted_mutation(
    index: &mut Index<'_>,
    owners: &Owners<'_>,
    site: &Fact,
    scope: &str,
    module: &str,
    word: &str,
    canonical: &str,
) -> Result<bool, String> {
    for scope in [scope, module] {
        let mut prefix = word;
        while let Some((parent, _)) = prefix.rsplit_once('.') {
            index.charge(1)?;
            let key = (site.path.clone(), scope.to_string(), prefix.to_string());
            let count = index.scopes.get(&key).map_or(0, Vec::len);
            index.charge(count.saturating_add(1))?;
            if count != 0 {
                return Ok(true);
            }
            prefix = parent;
        }
        let items = owners.get(&(site.path.as_str(), scope));
        let count = items.map_or(0, Vec::len);
        index.charge(
            count
                .saturating_mul(count.max(1).ilog2() as usize + 2)
                .saturating_add(1),
        )?;
        let mut mutations = items.cloned().unwrap_or_default();
        mutations.sort_by(|a, b| a.id.cmp(&b.id));
        for fact in mutations
            .into_iter()
            .filter(|f| matches!(f.kind.as_str(), "binding" | "binding_invalidation"))
        {
            index.charge(fact.value.len())?;
            let value: Value = serde_json::from_str(&fact.value).unwrap_or(Value::Null);
            let Some(target) = value["target"].as_str().filter(|s| qualified(s)) else {
                continue;
            };
            if imported_mutation(index, fact, module, target, canonical)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn imported_mutation(
    index: &mut Index<'_>,
    mutation: &Fact,
    module: &str,
    target: &str,
    canonical: &str,
) -> Result<bool, String> {
    let Some((root, suffix)) = target.split_once('.') else {
        return Ok(false);
    };
    for scope in [mutation.symbol.as_str(), module] {
        let key = (mutation.path.clone(), scope.to_string(), root.to_string());
        let count = index.scopes.get(&key).map_or(0, Vec::len);
        index.charge(count.saturating_add(1))?;
        let cost = index.scopes.get(&key).map_or(0, |items| {
            items.iter().fold(0usize, |cost, b| {
                cost.saturating_add(b.target.as_ref().map_or(0, String::len))
                    .saturating_add(b.module.as_ref().map_or(0, String::len))
                    .saturating_add(b.required.as_ref().map_or(0, String::len))
            })
        });
        index.charge(cost)?;
        let items = index.scopes.get(&key).cloned().unwrap_or_default();
        for binding in &items {
            if !matches!(binding.fact.kind.as_str(), "import" | "from_import") {
                continue;
            }
            let Some(base) = &binding.target else {
                continue;
            };
            index.charge(
                base.len()
                    .saturating_add(suffix.len())
                    .saturating_add(canonical.len())
                    .saturating_add(1),
            )?;
            let symbol = format!("{base}.{suffix}");
            if binding.required.as_ref().is_some_and(|required| {
                symbol != *required
                    && !symbol
                        .strip_prefix(required.as_str())
                        .is_some_and(|s| s.starts_with('.'))
            }) {
                continue;
            }
            if canonical == symbol
                || canonical
                    .strip_prefix(symbol.as_str())
                    .is_some_and(|s| s.starts_with('.'))
            {
                return Ok(true);
            }
        }
        // An observed local receiver/other binding hides a module import with
        // the same spelling. Ambiguous explicit imports are all possible write
        // namespaces: any matching alternative must conservatively block.
        if !items.is_empty() || scope == module {
            break;
        }
    }
    Ok(false)
}

fn bucket<'a>(
    index: &mut Index<'a>,
    owners: &Owners<'a>,
    site: &Fact,
) -> Result<Vec<&'a Fact>, String> {
    let items = owners.get(&(site.path.as_str(), site.symbol.as_str()));
    index.charge(items.map_or(0, Vec::len).saturating_add(1))?;
    Ok(items.cloned().unwrap_or_default())
}

fn declaration<'a>(
    index: &mut Index<'a>,
    path: &str,
    symbol: &str,
) -> Result<Option<&'a Fact>, String> {
    let items: Vec<_> = index
        .at(path, symbol)?
        .into_iter()
        .filter(|f| matches!(f.kind.as_str(), "class" | "function" | "async_function"))
        .collect();
    Ok((items.len() == 1).then(|| items[0]))
}

fn contains(owner: &Fact, site: &Fact) -> bool {
    owner.line <= site.line && site.end_line <= owner.end_line
}

fn overlaps(left: &Fact, right: &Fact) -> bool {
    left.line <= right.end_line && right.line <= left.end_line
}

fn ownership<'a>(
    index: &mut Index<'a>,
    owners: &Owners<'a>,
    site: &Fact,
) -> Result<Option<OwnedSite<'a>>, String> {
    let Some(module) = index.module(&site.path) else {
        return Ok(None);
    };
    let Some(owner) = declaration(index, &site.path, &site.symbol)? else {
        return Ok(None);
    };
    if !contains(owner, site) || site.line <= owner.line {
        return Ok(None);
    }
    let (class, method) = if owner.kind == "class" {
        (owner, None)
    } else {
        let Some((parent, _)) = owner.symbol.rsplit_once('.') else {
            return Ok(None);
        };
        let Some(class) = declaration(index, &site.path, parent)?.filter(|f| f.kind == "class")
        else {
            return Ok(None);
        };
        if !contains(class, owner) {
            return Ok(None);
        }
        (class, Some(owner))
    };
    let mut proofs = vec![class];
    if let Some(method) = method {
        proofs.push(method);
    }
    let mut current = class;
    loop {
        index.charge(1)?;
        let Some((parent, _)) = current.symbol.rsplit_once('.') else {
            return Ok(None);
        };
        if parent == module.value {
            break;
        }
        let Some(outer) = declaration(index, &site.path, parent)?.filter(|f| f.kind == "class")
        else {
            return Ok(None);
        };
        if !contains(outer, current) {
            return Ok(None);
        }
        proofs.push(outer);
        current = outer;
    }
    // Definition ownership includes headers. Parameter facts use child symbols,
    // so the index also places their header ranges in their callable's bucket.
    let facts = bucket(index, owners, site)?;
    index.charge(facts.len().saturating_mul(3))?;
    let header = facts
        .iter()
        .copied()
        .filter(|f| {
            matches!(
                f.kind.as_str(),
                "parameter"
                    | "parameter_annotation"
                    | "parameter_default"
                    | "return_annotation"
                    | "base"
            )
        })
        .max_by(|a, b| (a.end_line, &a.id).cmp(&(b.end_line, &b.id)));
    // Type-parameter bounds and class keyword expressions have calls but no
    // dedicated header facts. Only an earlier, completed body statement is an
    // anchor: a keyword/bound call and a body assignment can share the closing
    // header line and deduplicate. A candidate cannot establish its own body.
    // Method parameters also place type bounds before the body candidate.
    let body_anchor = facts
        .iter()
        .copied()
        .filter(|f| {
            matches!(
                f.kind.as_str(),
                "binding"
                    | "binding_invalidation"
                    | "import"
                    | "from_import"
                    | "attribute_annotation"
                    | "class"
                    | "function"
                    | "async_function"
            ) && f.end_line < site.line
        })
        .min_by(|a, b| (a.line, a.end_line, &a.id).cmp(&(b.line, b.end_line, &b.id)));
    if site.line <= header.map_or(owner.line, |f| f.end_line)
        || (body_anchor.is_none() && (method.is_none() || header.is_none()))
    {
        return Ok(None);
    }
    if let Some(header) = header {
        proofs.push(header);
    }
    if method.is_none() || header.is_none() {
        if let Some(anchor) = body_anchor {
            proofs.push(anchor);
        }
    }
    for fact in facts {
        if matches!(
            fact.kind.as_str(),
            "decorator"
                | "base"
                | "parameter"
                | "parameter_annotation"
                | "parameter_default"
                | "return_annotation"
                | "type_parameter"
        ) && overlaps(fact, site)
        {
            return Ok(None);
        }
    }
    Ok(Some((class, method, proofs)))
}

fn member_link<'a>(
    index: &mut Index<'a>,
    owners: &Owners<'a>,
    site: &Fact,
    method: &'a Fact,
) -> Result<Option<MemberLink<'a>>, String> {
    let facts = bucket(index, owners, site)?;
    index.charge(facts.len().saturating_mul(6))?;
    if method.kind != "function" || facts.iter().any(|f| f.kind == "decorator") {
        return Ok(None);
    }
    let signatures: Vec<_> = facts
        .iter()
        .copied()
        .filter(|f| f.kind == "signature")
        .collect();
    if signatures.len() != 1 || signatures[0].value.len() > 16_384 {
        return Ok(None);
    }
    index.charge(signatures[0].value.len())?;
    let signature: Value = serde_json::from_str(&signatures[0].value).unwrap_or(Value::Null);
    if signature["truncated"] == true
        || signature["positional"].as_array().and_then(|p| p.first()) != Some(&json!("self"))
    {
        return Ok(None);
    }
    let Some(positional) = signature["positional"].as_array() else {
        return Ok(None);
    };
    let Some(keyword) = signature["keywordOnly"].as_array() else {
        return Ok(None);
    };
    if positional.len().saturating_add(keyword.len()) > 128
        || signature["positionalOnly"]
            .as_u64()
            .is_none_or(|n| n > positional.len() as u64)
        || signature.as_object().is_none_or(|o| {
            o.keys().any(|k| {
                !matches!(
                    k.as_str(),
                    "positional" | "positionalOnly" | "keywordOnly" | "vararg" | "kwarg"
                )
            })
        })
    {
        return Ok(None);
    }
    let mut names = BTreeSet::new();
    index.charge(
        positional
            .len()
            .saturating_add(keyword.len())
            .saturating_add(2),
    )?;
    for value in positional.iter().chain(keyword).chain(
        [signature.get("vararg"), signature.get("kwarg")]
            .into_iter()
            .flatten(),
    ) {
        let Some(name) = value.as_str().filter(|s| super::name(s)) else {
            return Ok(None);
        };
        if !names.insert(name) {
            return Ok(None);
        }
    }
    let key = (site.path.clone(), method.symbol.clone(), "self".to_string());
    let receivers = index.scopes.get(&key);
    index.charge(receivers.map_or(0, Vec::len).saturating_add(1))?;
    let Some(receivers) = index
        .scopes
        .get(&key)
        .filter(|r| r.len() == 1 && r[0].fact.kind == "parameter")
    else {
        return Ok(None);
    };
    let receiver = receivers[0].fact;
    if receiver.value != "self" || !contains(method, receiver) {
        return Ok(None);
    }
    if index
        .wildcards
        .contains_key(&(site.path.clone(), method.symbol.clone()))
    {
        return Ok(None);
    }
    if facts
        .iter()
        .filter(|f| f.kind == "call" && f.line == site.line && f.end_line == site.end_line)
        .count()
        != 1
    {
        return Ok(None);
    }
    let mut candidates = Vec::new();
    for fact in facts
        .iter()
        .copied()
        .filter(|f| matches!(f.kind.as_str(), "binding" | "binding_invalidation"))
    {
        if !overlaps(fact, site) {
            continue;
        }
        if fact.line != site.line || fact.end_line != site.end_line {
            return Ok(None);
        }
        index.charge(fact.value.len())?;
        let Ok(value) = serde_json::from_str::<Value>(&fact.value) else {
            return Ok(None);
        };
        // Count locals and chained/other fields too; saved calls deduplicate at
        // equal line spans and cannot identify which occurrence a store used.
        candidates.push((fact, value));
    }
    if candidates.len() != 1
        || candidates[0].0.kind != "binding"
        || candidates[0].1["source"].as_str() != Some(site.value.as_str())
    {
        return Ok(None);
    }
    let (binding, value) = &candidates[0];
    let Some(field) = value["target"]
        .as_str()
        .and_then(|s| s.strip_prefix("self."))
        .filter(|s| name(s))
    else {
        return Ok(None);
    };
    Ok(Some((
        field.to_string(),
        vec![method, signatures[0], receiver, *binding],
    )))
}

fn build_index<'a>(
    evidence: &'a Evidence,
    bundle: &'a Value,
) -> Result<(Index<'a>, Owners<'a>), String> {
    let mut index = Index {
        ids: BTreeMap::new(),
        symbols: BTreeMap::new(),
        classes: BTreeMap::new(),
        modules: BTreeMap::new(),
        paths: BTreeMap::new(),
        scopes: BTreeMap::new(),
        wildcards: BTreeMap::new(),
        entities: BTreeMap::new(),
        failed: BTreeSet::new(),
        inventory: evidence.files.iter().map(|f| f.path.as_str()).collect(),
        visits: 0,
    };
    let mut owners: Owners<'a> = BTreeMap::new();
    for fact in &evidence.facts {
        index.charge(1)?;
        index.ids.insert(&fact.id, fact);
        if indexed_kind(&fact.kind) {
            index
                .symbols
                .entry((&fact.path, &fact.symbol))
                .or_default()
                .push(fact);
        }
        if fact.kind == "class" {
            index.classes.entry(&fact.symbol).or_default().push(fact);
        }
        if fact.kind == "module" {
            index.paths.entry(&fact.path).or_default().push(fact);
            if qualified(&fact.value) {
                index.modules.entry(&fact.value).or_default().push(fact);
            }
        }
        if matches!(
            fact.kind.as_str(),
            "call"
                | "binding"
                | "binding_invalidation"
                | "signature"
                | "decorator"
                | "base"
                | "return_annotation"
                | "type_parameter"
                | "import"
                | "from_import"
        ) {
            owners
                .entry((&fact.path, &fact.symbol))
                .or_default()
                .push(fact);
        }
        if matches!(
            fact.kind.as_str(),
            "parameter"
                | "parameter_annotation"
                | "parameter_default"
                | "attribute_annotation"
                | "class"
                | "function"
                | "async_function"
        ) {
            if let Some((parent, _)) = fact.symbol.rsplit_once('.') {
                owners.entry((&fact.path, parent)).or_default().push(fact);
            }
        }
    }
    for entity in bundle["entities"]
        .as_array()
        .ok_or("Python references require bundle entities")?
        .iter()
        .filter(|e| e["kind"] == "class")
    {
        index.charge(1)?;
        let fact_id = entity["source"]["factId"]
            .as_str()
            .ok_or("Missing class source fact")?;
        let id = entity["id"].as_str().ok_or("Missing class entity ID")?;
        index.entities.insert(fact_id, id);
    }
    let mut import_bytes = 0usize;
    let mut import_names = 0usize;
    for fact in &evidence.facts {
        index.charge(1)?;
        match fact.kind.as_str() {
            "class" | "function" | "async_function" | "parameter" | "attribute_annotation" => {
                if let Some((scope, local)) = fact.symbol.rsplit_once('.') {
                    index
                        .scopes
                        .entry((fact.path.clone(), scope.into(), local.into()))
                        .or_default()
                        .push(Binding {
                            fact,
                            target: (fact.kind == "class").then(|| fact.symbol.clone()),
                            module: None,
                            required: None,
                        });
                }
            }
            "binding" | "binding_invalidation" => {
                let value: Value = serde_json::from_str(&fact.value).unwrap_or(Value::Null);
                if let Some(target) = value["target"].as_str().filter(|s| name(s)) {
                    index
                        .scopes
                        .entry((fact.path.clone(), fact.symbol.clone(), target.into()))
                        .or_default()
                        .push(Binding {
                            fact,
                            target: None,
                            module: None,
                            required: None,
                        });
                } else if let Some(target) = value["target"].as_str().filter(|s| qualified(s)) {
                    index
                        .scopes
                        .entry((fact.path.clone(), fact.symbol.clone(), target.into()))
                        .or_default()
                        .push(Binding {
                            fact,
                            target: None,
                            module: None,
                            required: None,
                        });
                } else {
                    index
                        .wildcards
                        .entry((fact.path.clone(), fact.symbol.clone()))
                        .or_default()
                        .push(fact);
                }
            }
            "import" | "from_import" => {
                let value: Value = serde_json::from_str(&fact.value).unwrap_or(Value::Null);
                let base = index
                    .module(&fact.path)
                    .and_then(|m| import_base(m, &value));
                let Some((base, names)) = base.zip(value["names"].as_array()) else {
                    index
                        .wildcards
                        .entry((fact.path.clone(), fact.symbol.clone()))
                        .or_default()
                        .push(fact);
                    continue;
                };
                for item in names {
                    index.charge(1)?;
                    import_names = import_names.saturating_add(1);
                    if import_names > MAX_INPUT {
                        return Err("Python reference import count budget exceeded".into());
                    }
                    let imported = item["name"].as_str().filter(|s| qualified(s));
                    let alias = item["asname"].as_str();
                    if imported.is_none()
                        || alias.is_some_and(|s| !name(s))
                        || item
                            .get("asname")
                            .is_some_and(|v| !v.is_null() && !v.is_string())
                    {
                        index
                            .wildcards
                            .entry((fact.path.clone(), fact.symbol.clone()))
                            .or_default()
                            .push(fact);
                        continue;
                    }
                    let imported = imported.unwrap();
                    let (local, target, expected, required) = if fact.kind == "import" {
                        let local = alias.unwrap_or_else(|| imported.split('.').next().unwrap());
                        (
                            local,
                            alias.map_or(local, |_| imported).to_string(),
                            imported.to_string(),
                            alias.is_none().then(|| imported.to_string()),
                        )
                    } else {
                        let target = if base.is_empty() {
                            imported.into()
                        } else {
                            format!("{base}.{imported}")
                        };
                        (alias.unwrap_or(imported), target, base.clone(), None)
                    };
                    import_bytes = import_bytes
                        .saturating_add(fact.path.len())
                        .saturating_add(fact.symbol.len())
                        .saturating_add(local.len())
                        .saturating_add(target.len())
                        .saturating_add(expected.len())
                        .saturating_add(required.as_ref().map_or(0, String::len));
                    if import_bytes > MAX_BYTES {
                        return Err("Python reference import cache budget exceeded".into());
                    }
                    index
                        .scopes
                        .entry((fact.path.clone(), fact.symbol.clone(), local.into()))
                        .or_default()
                        .push(Binding {
                            fact,
                            target: Some(target),
                            module: Some(expected),
                            required,
                        });
                }
            }
            _ => {}
        }
    }
    let sort_work = index.scopes.values().fold(0usize, |total, items| {
        total.saturating_add(
            items
                .len()
                .saturating_mul(items.len().max(1).ilog2() as usize + 1),
        )
    });
    index.charge(sort_work)?;
    for bindings in index.scopes.values_mut() {
        bindings.sort_by(|a, b| a.fact.id.cmp(&b.fact.id));
    }
    Ok((index, owners))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(id: &str, kind: &str, symbol: &str, line: usize, end: usize, value: &str) -> Fact {
        Fact {
            id: id.into(),
            kind: kind.into(),
            path: "unit.py".into(),
            symbol: symbol.into(),
            line,
            end_line: end,
            value: value.into(),
        }
    }

    fn fixture() -> Evidence {
        Evidence {
            facts: vec![
                fact("module", "module", "unit", 1, 1, "unit"),
                fact("target", "class", "unit.repo", 2, 4, "repo"),
                fact("owner", "class", "unit.Owner", 10, 90, "Owner"),
                fact("method", "function", "unit.Owner.run", 12, 80, "run"),
                fact(
                    "signature",
                    "signature",
                    "unit.Owner.run",
                    12,
                    80,
                    r#"{"positional":["self"],"keywordOnly":[],"positionalOnly":0}"#,
                ),
                fact("self", "parameter", "unit.Owner.run.self", 12, 12, "self"),
                fact("call", "call", "unit.Owner.run", 20, 20, "repo()"),
            ],
            ..Evidence::default()
        }
    }

    fn bundle(evidence: &Evidence) -> Value {
        json!({"entities":evidence.facts.iter().filter(|f| f.kind == "class").map(|f| {
            json!({"id":format!("entity:{}", f.id), "kind":"class", "symbol":f.symbol,"source":source(f)})
        }).collect::<Vec<_>>()})
    }

    fn calls(evidence: &Evidence) -> Vec<Value> {
        derive_v3(evidence, &bundle(evidence))
            .unwrap()
            .into_iter()
            .filter(|row| row["kind"] == "class_callee")
            .collect()
    }

    fn change(evidence: &mut Evidence, id: &str, value: &str) {
        evidence
            .facts
            .iter_mut()
            .find(|f| f.id == id)
            .unwrap()
            .value = value.into();
    }

    fn store(evidence: &mut Evidence) {
        evidence.facts.push(fact(
            "store",
            "binding",
            "unit.Owner.run",
            20,
            20,
            r#"{"source":"repo()","target":"self.field"}"#,
        ));
    }

    #[test]
    fn lowercase_local_callee_has_exact_schema_identity_and_proofs() {
        let evidence = fixture();
        let rows = calls(&evidence);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.as_object().unwrap().len(), 10);
        assert_eq!(row["sourceId"], "entity:owner");
        assert_eq!(row["targetId"], "entity:target");
        assert_eq!(row["targetSymbol"], "unit.repo");
        assert_eq!(row["expression"], "repo()");
        assert!(row["memberName"].is_null());
        assert!(row["unresolvedReason"].is_null());
        assert_eq!(row["id"], identity(row).unwrap());
        let proof: BTreeSet<_> = row["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["factId"].as_str().unwrap())
            .collect();
        assert_eq!(
            proof,
            BTreeSet::from(["module", "target", "owner", "method", "self", "call"])
        );
        for citation in row["sources"].as_array().unwrap() {
            assert_eq!(
                *citation,
                source(
                    evidence
                        .facts
                        .iter()
                        .find(|f| Some(f.id.as_str()) == citation["factId"].as_str())
                        .unwrap()
                )
            );
        }
    }

    #[test]
    fn dotted_alias_writes_block_only_affected_callees_and_preserve_receiver_stores() {
        for alias in ["self", "cls"] {
            for import_scope in ["unit", "unit.Owner.run"] {
                for mutation_scope in ["unit", "unit.Owner.run"] {
                    for kind in ["binding", "binding_invalidation"] {
                        let context = format!("{alias}: {import_scope}, {mutation_scope}, {kind}");
                        let mut evidence = fixture();
                        for (id, kind, symbol, line, end, value) in [
                            ("types-module", "module", "types", 1, 1, "types"),
                            ("types-class", "class", "types.repo", 2, 4, "repo"),
                        ] {
                            let mut target = fact(id, kind, symbol, line, end, value);
                            target.path = "types.py".into();
                            evidence.facts.push(target);
                        }
                        // `self` must really be an import here, not the receiver.
                        let receiver = evidence.facts.iter_mut().find(|f| f.id == "self").unwrap();
                        receiver.symbol = "unit.Owner.run.receiver".into();
                        receiver.value = "receiver".into();
                        change(
                            &mut evidence,
                            "signature",
                            r#"{"positional":["receiver"],"keywordOnly":[],"positionalOnly":0}"#,
                        );
                        for fact in evidence
                            .facts
                            .iter_mut()
                            .filter(|f| matches!(f.id.as_str(), "method" | "signature"))
                        {
                            fact.end_line = 45;
                        }
                        let import =
                            json!({"module":"","level":0,"names":[{"name":"types","asname":alias}]})
                                .to_string();
                        evidence.facts.push(fact(
                            "alias",
                            "import",
                            import_scope,
                            if import_scope == "unit" { 6 } else { 15 },
                            if import_scope == "unit" { 6 } else { 15 },
                            &import,
                        ));
                        let expression = format!("{alias}.repo()");
                        change(&mut evidence, "call", &expression);
                        evidence.facts.extend([
                            fact("plain", "call", "unit.Owner.run", 30, 30, "repo()"),
                            fact("keep-method", "function", "unit.Owner.keep", 55, 80, "keep"),
                            fact(
                                "keep-signature",
                                "signature",
                                "unit.Owner.keep",
                                55,
                                80,
                                r#"{"positional":["self"],"keywordOnly":[],"positionalOnly":0}"#,
                            ),
                            fact(
                                "keep-self",
                                "parameter",
                                "unit.Owner.keep.self",
                                55,
                                55,
                                "self",
                            ),
                            fact("keep-call", "call", "unit.Owner.keep", 60, 60, "repo()"),
                            fact(
                                "keep-store",
                                "binding",
                                "unit.Owner.keep",
                                60,
                                60,
                                r#"{"target":"self.field","source":"repo()"}"#,
                            ),
                        ]);
                        assert_eq!(calls(&evidence).len(), 3, "before mutation: {context}");
                        let mut value = json!({"target":format!("{alias}.repo")});
                        if kind == "binding" {
                            value["source"] = json!("replacement");
                        }
                        let line = if mutation_scope == "unit" { 8 } else { 16 };
                        evidence.facts.push(fact(
                            "mutation",
                            kind,
                            mutation_scope,
                            line,
                            line,
                            &value.to_string(),
                        ));
                        let rows = calls(&evidence);
                        assert_eq!(rows.len(), 2, "after mutation: {context}");
                        assert!(
                            rows.iter().all(|r| r["expression"] != expression),
                            "{context}"
                        );
                        assert_eq!(
                            rows.iter().filter(|r| r["memberName"] == "field").count(),
                            1,
                            "{context}"
                        );
                        assert_eq!(
                            rows.iter().filter(|r| r["memberName"].is_null()).count(),
                            1,
                            "{context}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn dotted_mutation_checks_namespace_prefixes_not_siblings_and_charges_walks() {
        for target in ["cls.repo", "cls.repo.inner", "cls.other"] {
            let mut evidence = fixture();
            evidence
                .facts
                .push(fact("inner", "class", "unit.repo.inner", 3, 4, "inner"));
            evidence.facts.push(fact(
                "alias",
                "import",
                "unit",
                6,
                6,
                r#"{"module":"","level":0,"names":[{"name":"unit","asname":"cls"}]}"#,
            ));
            evidence.facts.push(fact(
                "mutation",
                "binding_invalidation",
                "unit",
                8,
                8,
                &json!({"target":target}).to_string(),
            ));
            change(&mut evidence, "call", "cls.repo.inner()");
            let rows = calls(&evidence);
            assert_eq!(rows.len(), usize::from(target == "cls.other"), "{target}");
            let model = bundle(&evidence);
            let (mut index, owners) = build_index(&evidence, &model).unwrap();
            let site = evidence.facts.iter().find(|f| f.id == "call").unwrap();
            index.visits = MAX_VISITS;
            assert!(dotted_mutation(
                &mut index,
                &owners,
                site,
                "unit.Owner.run",
                "unit",
                "cls.repo.inner",
                "unit.repo.inner"
            )
            .unwrap_err()
            .contains("work budget"));
        }
    }

    #[test]
    fn explicit_import_aliases_share_recorded_mutation_namespaces() {
        for kind in ["binding", "binding_invalidation"] {
            for scope in ["unit", "unit.Owner.run"] {
                for (import_kind, import, expression, target) in [
                    (
                        "import",
                        r#"{"module":"","level":0,"names":[{"name":"unit","asname":"m"}]}"#,
                        "m.repo()",
                        "cls.repo",
                    ),
                    (
                        "from_import",
                        r#"{"module":"unit","level":0,"names":[{"name":"repo","asname":"X"}]}"#,
                        "X()",
                        "cls.repo",
                    ),
                    (
                        "from_import",
                        r#"{"module":"unit","level":0,"names":[{"name":"repo","asname":"X"}]}"#,
                        "X.inner()",
                        "cls.repo.inner",
                    ),
                ] {
                    let context = format!("{kind}, {scope}, {expression}");
                    let mut evidence = fixture();
                    evidence
                        .facts
                        .push(fact("inner", "class", "unit.repo.inner", 3, 4, "inner"));
                    evidence.facts.push(fact(
                        "writer-import",
                        "import",
                        "unit",
                        6,
                        6,
                        r#"{"module":"","level":0,"names":[{"name":"unit","asname":"cls"}]}"#,
                    ));
                    evidence.facts.push(fact(
                        "reader-import",
                        import_kind,
                        scope,
                        if scope == "unit" { 7 } else { 15 },
                        if scope == "unit" { 7 } else { 15 },
                        import,
                    ));
                    change(&mut evidence, "call", expression);
                    assert_eq!(calls(&evidence).len(), 1, "before: {context}");
                    let old = super::super::derive(&evidence, &bundle(&evidence)).unwrap();
                    let mut value = json!({"target":target});
                    if kind == "binding" {
                        value["source"] = json!("replacement");
                    }
                    let line = if scope == "unit" { 8 } else { 16 };
                    evidence.facts.push(fact(
                        "mutation",
                        kind,
                        scope,
                        line,
                        line,
                        &value.to_string(),
                    ));
                    assert!(calls(&evidence).is_empty(), "after: {context}");
                    assert_eq!(
                        super::super::derive(&evidence, &bundle(&evidence)).unwrap(),
                        old
                    );
                    evidence.facts.reverse();
                    assert!(calls(&evidence).is_empty(), "reordered: {context}");
                }
            }
        }
    }

    #[test]
    fn from_import_class_alias_attribute_writes_are_shared_but_name_rebinding_is_not() {
        let mut evidence = fixture();
        evidence
            .facts
            .push(fact("inner", "class", "unit.repo.inner", 3, 4, "inner"));
        evidence.facts.push(fact("aliases", "from_import", "unit", 6, 6,
            r#"{"module":"unit","level":0,"names":[{"name":"repo","asname":"X"},{"name":"repo","asname":"Y"}]}"#));
        change(&mut evidence, "call", "Y.inner()");
        assert_eq!(calls(&evidence).len(), 1);
        evidence.facts.push(fact(
            "mutation",
            "binding_invalidation",
            "unit",
            8,
            8,
            r#"{"target":"X.inner"}"#,
        ));
        assert!(calls(&evidence).is_empty());
        change(&mut evidence, "mutation", r#"{"target":"X"}"#);
        assert_eq!(calls(&evidence).len(), 1);
    }

    #[test]
    fn from_import_namespace_alias_mutations_block_other_explicit_namespace_aliases() {
        let mut evidence = fixture();
        for (id, kind, symbol, value, path) in [
            ("package", "module", "pkg", "pkg", "pkg/__init__.py"),
            ("types", "module", "pkg.types", "pkg.types", "pkg/types.py"),
            (
                "imported-class",
                "class",
                "pkg.types.repo",
                "repo",
                "pkg/types.py",
            ),
        ] {
            let mut target = fact(id, kind, symbol, 1, 4, value);
            target.path = path.into();
            evidence.facts.push(target);
        }
        evidence.facts.push(fact(
            "writer-import",
            "from_import",
            "unit",
            6,
            6,
            r#"{"module":"pkg","level":0,"names":[{"name":"types","asname":"ns"}]}"#,
        ));
        evidence.facts.push(fact(
            "reader-import",
            "import",
            "unit",
            7,
            7,
            r#"{"module":"","level":0,"names":[{"name":"pkg.types","asname":"m"}]}"#,
        ));
        change(&mut evidence, "call", "m.repo()");
        assert_eq!(calls(&evidence).len(), 1);
        evidence.facts.push(fact(
            "mutation",
            "binding_invalidation",
            "unit",
            8,
            8,
            r#"{"target":"ns.repo"}"#,
        ));
        assert!(calls(&evidence).is_empty());
        change(&mut evidence, "mutation", r#"{"target":"ns.sibling"}"#);
        assert_eq!(calls(&evidence).len(), 1);
    }

    #[test]
    fn canonical_mutation_does_not_treat_receiver_as_module_import_or_follow_assignment_aliases() {
        let mut evidence = fixture();
        evidence.facts.push(fact(
            "module-self",
            "import",
            "unit",
            6,
            6,
            r#"{"module":"","level":0,"names":[{"name":"unit","asname":"self"}]}"#,
        ));
        evidence.facts.push(fact(
            "reader-import",
            "from_import",
            "unit",
            7,
            7,
            r#"{"module":"unit","level":0,"names":[{"name":"repo","asname":"X"}]}"#,
        ));
        change(&mut evidence, "call", "X()");
        evidence.facts.extend([
            fact(
                "receiver-write",
                "binding_invalidation",
                "unit.Owner.run",
                16,
                16,
                r#"{"target":"self.repo"}"#,
            ),
            fact("plain-call", "call", "unit.Owner.run", 25, 25, "repo()"),
            fact(
                "plain-store",
                "binding",
                "unit.Owner.run",
                25,
                25,
                r#"{"target":"self.field","source":"repo()"}"#,
            ),
            fact(
                "assignment-alias",
                "binding",
                "unit.Owner.run",
                17,
                17,
                r#"{"target":"alias","source":"self"}"#,
            ),
            fact(
                "alias-write",
                "binding_invalidation",
                "unit.Owner.run",
                18,
                18,
                r#"{"target":"alias.repo"}"#,
            ),
        ]);
        let rows = calls(&evidence);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows.iter().filter(|r| r["memberName"] == "field").count(),
            1
        );
    }

    #[test]
    fn ambiguous_mutation_imports_block_any_explicit_matching_namespace_and_charge_normalization() {
        let mut evidence = fixture();
        change(&mut evidence, "call", "X()");
        for (id, value) in [
            (
                "writer-a",
                r#"{"module":"","level":0,"names":[{"name":"unit","asname":"cls"}]}"#,
            ),
            (
                "writer-b",
                r#"{"module":"","level":0,"names":[{"name":"outside","asname":"cls"}]}"#,
            ),
        ] {
            evidence.facts.push(fact(id, "import", "unit", 6, 6, value));
        }
        evidence.facts.push(fact(
            "reader",
            "from_import",
            "unit",
            7,
            7,
            r#"{"module":"unit","level":0,"names":[{"name":"repo","asname":"X"}]}"#,
        ));
        evidence.facts.push(fact(
            "mutation",
            "binding_invalidation",
            "unit",
            8,
            8,
            r#"{"target":"cls.repo"}"#,
        ));
        assert!(calls(&evidence).is_empty());
        let model = bundle(&evidence);
        let mutation = evidence.facts.iter().find(|f| f.id == "mutation").unwrap();
        let (mut index, _) = build_index(&evidence, &model).unwrap();
        index.visits = 0;
        assert!(imported_mutation(&mut index, mutation, "unit", "cls.repo", "unit.repo").unwrap());
        let cost = index.visits;
        index.visits = MAX_VISITS - cost;
        assert!(imported_mutation(&mut index, mutation, "unit", "cls.repo", "unit.repo").unwrap());
        assert_eq!(index.visits, MAX_VISITS);
        assert!(
            imported_mutation(&mut index, mutation, "unit", "cls.repo", "unit.repo")
                .unwrap_err()
                .contains("work budget")
        );
    }

    #[test]
    fn explicit_alias_import_forms_resolve_and_external_or_unknown_calls_abstain() {
        for (kind, value, expression) in [
            (
                "from_import",
                r#"{"module":"unit","level":0,"names":[{"name":"repo","asname":"R"}]}"#,
                "R()",
            ),
            (
                "import",
                r#"{"module":"","level":0,"names":[{"name":"unit","asname":"u"}]}"#,
                "u.repo()",
            ),
            (
                "import",
                r#"{"module":"","level":0,"names":[{"name":"unit","asname":null}]}"#,
                "unit.repo()",
            ),
        ] {
            let mut evidence = fixture();
            evidence
                .facts
                .push(fact("import", kind, "unit.Owner.run", 15, 15, value));
            change(&mut evidence, "call", expression);
            assert_eq!(calls(&evidence)[0]["targetId"], "entity:target");
        }
        for expression in ["unknown()", "self.field.run()", "repo.missing()"] {
            let mut evidence = fixture();
            change(&mut evidence, "call", expression);
            assert!(calls(&evidence).is_empty());
        }
        let mut evidence = fixture();
        evidence.facts.push(fact(
            "import",
            "from_import",
            "unit",
            6,
            6,
            r#"{"module":"outside","level":0,"names":[{"name":"repo","asname":"R"}]}"#,
        ));
        change(&mut evidence, "call", "R()");
        assert!(calls(&evidence).is_empty());
    }

    #[test]
    fn dotted_import_and_relative_package_support_use_exact_saved_modules() {
        for (kind, value, expression) in [
            (
                "import",
                r#"{"module":"","level":0,"names":[{"name":"pkg.types","asname":null}]}"#,
                "pkg.types.repo()",
            ),
            (
                "import",
                r#"{"module":"","level":0,"names":[{"name":"pkg.types","asname":"t"}]}"#,
                "t.repo()",
            ),
            (
                "from_import",
                r#"{"module":"types","level":1,"names":[{"name":"repo","asname":"R"}]}"#,
                "R()",
            ),
        ] {
            let mut evidence = fixture();
            for fact in &mut evidence.facts {
                fact.symbol = fact.symbol.replacen("unit", "pkg.unit", 1);
                if fact.id == "module" {
                    fact.value = "pkg.unit".into();
                }
                if fact.id == "target" {
                    fact.symbol = "pkg.types.repo".into();
                    fact.path = "types.py".into();
                }
            }
            let mut module = fact("types-module", "module", "pkg.types", 1, 1, "pkg.types");
            module.path = "types.py".into();
            evidence.facts.push(module);
            evidence
                .facts
                .push(fact("import", kind, "pkg.unit", 6, 6, value));
            change(&mut evidence, "call", expression);
            assert_eq!(calls(&evidence)[0]["targetSymbol"], "pkg.types.repo");
            change(&mut evidence, "call", "types.repo()");
            assert!(calls(&evidence).is_empty());
        }
    }

    #[test]
    fn body_lookup_skips_class_namespace_but_class_body_uses_it() {
        let mut evidence = fixture();
        evidence
            .facts
            .push(fact("nested", "class", "unit.Owner.repo", 30, 35, "repo"));
        assert_eq!(calls(&evidence)[0]["targetId"], "entity:target");
        let call = evidence.facts.iter_mut().find(|f| f.id == "call").unwrap();
        call.symbol = "unit.Owner".into();
        call.line = 40;
        call.end_line = 40;
        assert_eq!(calls(&evidence)[0]["targetId"], "entity:nested");
        change(&mut evidence, "call", "Owner.repo()");
        assert_eq!(calls(&evidence)[0]["targetId"], "entity:nested");
    }

    #[test]
    fn whole_method_shadowing_including_later_and_same_line_writes_abstains() {
        for line in [16, 20, 60] {
            for (kind, symbol, value) in [
                (
                    "binding",
                    "unit.Owner.run",
                    r#"{"target":"repo","source":"other"}"#,
                ),
                (
                    "binding_invalidation",
                    "unit.Owner.run",
                    r#"{"target":"repo"}"#,
                ),
                ("parameter", "unit.Owner.run.repo", "repo"),
                ("function", "unit.Owner.run.repo", "repo"),
                (
                    "from_import",
                    "unit.Owner.run",
                    r#"{"module":"outside","level":0,"names":[{"name":"repo","asname":null}]}"#,
                ),
                (
                    "from_import",
                    "unit.Owner.run",
                    r#"{"module":"unit","level":0,"names":[{"name":"*"}]}"#,
                ),
                ("binding", "unit.Owner.run", "{"),
            ] {
                let mut evidence = fixture();
                evidence
                    .facts
                    .push(fact("shadow", kind, symbol, line, line, value));
                assert!(calls(&evidence).is_empty(), "{kind} at {line}");
            }
        }
    }

    #[test]
    fn headers_and_unanchored_class_header_calls_abstain() {
        for (kind, symbol) in [
            ("decorator", "unit.Owner.run"),
            ("parameter_default", "unit.Owner.run.arg"),
            ("parameter_annotation", "unit.Owner.run.arg"),
            ("return_annotation", "unit.Owner.run"),
        ] {
            let mut evidence = fixture();
            evidence
                .facts
                .push(fact("header", kind, symbol, 19, 21, "repo()"));
            assert!(calls(&evidence).is_empty(), "{kind}");
        }
        let mut evidence = fixture();
        let call = evidence.facts.iter_mut().find(|f| f.id == "call").unwrap();
        call.symbol = "unit.Owner".into();
        call.line = 11;
        call.end_line = 11;
        // No body anchor precedes this possible generic bound/keyword call.
        assert!(calls(&evidence).is_empty());
        let mut evidence = fixture();
        let call = evidence.facts.iter_mut().find(|f| f.id == "call").unwrap();
        call.line = 12;
        call.end_line = 12;
        assert!(calls(&evidence).is_empty());
    }

    #[test]
    fn unsupported_and_ambiguous_ownership_abstains() {
        for (kind, symbol) in [
            ("function", "unit.Owner.run"),
            ("class", "unit.Owner.run"),
            ("function", "unit.Owner.run.inner"),
        ] {
            let mut evidence = fixture();
            evidence
                .facts
                .push(fact("duplicate-or-inner", kind, symbol, 16, 75, "inner"));
            if symbol.ends_with("inner") {
                evidence
                    .facts
                    .iter_mut()
                    .find(|f| f.id == "call")
                    .unwrap()
                    .symbol = symbol.into();
            }
            assert!(calls(&evidence).is_empty());
        }
        let mut evidence = fixture();
        evidence
            .facts
            .iter_mut()
            .find(|f| f.id == "method")
            .unwrap()
            .end_line = 19;
        assert!(calls(&evidence).is_empty());
        let mut evidence = fixture();
        for fact in &mut evidence.facts {
            fact.symbol = fact.symbol.replace("unit.Owner", "unit.outer.Owner");
        }
        evidence
            .facts
            .push(fact("outer", "function", "unit.outer", 6, 95, "outer"));
        assert!(calls(&evidence).is_empty());
    }

    #[test]
    fn only_authoritative_unique_class_targets_are_emitted() {
        let mut evidence = fixture();
        evidence
            .facts
            .push(fact("duplicate-target", "class", "unit.repo", 5, 7, "repo"));
        assert!(calls(&evidence).is_empty());
        let mut evidence = fixture();
        let mut module = fact("collision", "module", "unit.repo", 1, 1, "unit.repo");
        module.path = "repo.py".into();
        evidence.facts.push(module);
        assert!(calls(&evidence).is_empty());
        let evidence = fixture();
        let mut model = bundle(&evidence);
        model["entities"]
            .as_array_mut()
            .unwrap()
            .retain(|e| e["id"] != "entity:target");
        assert!(derive_v3(&evidence, &model).unwrap().is_empty());
        let mut evidence = fixture();
        evidence.facts.push(fact(
            "wildcard",
            "from_import",
            "unit",
            8,
            8,
            r#"{"module":"outside","level":0,"names":[{"name":"*"}]}"#,
        ));
        assert!(calls(&evidence).is_empty());
    }

    #[test]
    fn uniquely_owned_nested_class_methods_and_dotted_nested_targets_are_supported() {
        let mut evidence = fixture();
        evidence.facts.push(fact(
            "nested-target",
            "class",
            "unit.repo.inner",
            3,
            4,
            "inner",
        ));
        evidence.facts.push(fact(
            "nested-owner",
            "class",
            "unit.Owner.Inner",
            11,
            85,
            "Inner",
        ));
        for fact in &mut evidence.facts {
            if fact.symbol.starts_with("unit.Owner.run") {
                fact.symbol = fact
                    .symbol
                    .replacen("unit.Owner.run", "unit.Owner.Inner.run", 1);
            }
        }
        change(&mut evidence, "call", "repo.inner()");
        let rows = calls(&evidence);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["sourceId"], "entity:nested-owner");
        assert_eq!(rows[0]["targetId"], "entity:nested-target");
        assert!(rows[0]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["factId"] == "owner"));
    }

    #[test]
    fn closed_callee_shape_rejects_dynamic_opaque_and_clipped_forms() {
        for expression in [
            "repo()",
            "pkg.repo(<literal>)",
            "repo(other(), items=[a, b])",
        ] {
            assert!(callee(expression).is_some(), "{expression}");
        }
        for expression in [
            "factory().repo()",
            "repo()()",
            "repo().method()",
            "repo[T]()",
            "repo(...)",
            "<Lambda>()",
            "repo(<Await>)",
            "repo(<Dict>)",
            "repo(",
            "repo([x))",
            "repo() trailing",
        ] {
            let mut evidence = fixture();
            change(&mut evidence, "call", expression);
            assert!(calls(&evidence).is_empty(), "{expression}");
        }
        assert!(callee(&format!("repo({})", "x".repeat(506))).is_none());
        assert!(callee(&format!("repo({}x{})", "[".repeat(33), "]".repeat(33))).is_none());
    }

    #[test]
    fn exact_direct_self_store_adds_syntax_proof_without_field_type() {
        let mut evidence = fixture();
        store(&mut evidence);
        let rows = calls(&evidence);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["memberName"], "field");
        let proof: BTreeSet<_> = rows[0]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["factId"].as_str().unwrap())
            .collect();
        assert!(proof.is_superset(&BTreeSet::from(["store", "signature", "self", "method"])));
        evidence.facts.push(fact(
            "use",
            "call",
            "unit.Owner.run",
            25,
            25,
            "self.field.method()",
        ));
        assert_eq!(calls(&evidence).len(), 1);
        assert!(derive_v3(&evidence, &bundle(&evidence))
            .unwrap()
            .iter()
            .all(|row| row["kind"] != "attribute_type"));
    }

    #[test]
    fn receiver_proof_failures_keep_generic_reference_without_member() {
        for (kind, symbol, value) in [
            ("decorator", "unit.Owner.run", "staticmethod"),
            (
                "binding",
                "unit.Owner.run",
                r#"{"target":"self","source":"other"}"#,
            ),
            (
                "binding_invalidation",
                "unit.Owner.run",
                r#"{"target":"self"}"#,
            ),
            (
                "signature",
                "unit.Owner.run",
                r#"{"positional":["self"],"keywordOnly":[]}"#,
            ),
        ] {
            let mut evidence = fixture();
            store(&mut evidence);
            evidence
                .facts
                .push(fact("conflict", kind, symbol, 50, 50, value));
            let rows = calls(&evidence);
            assert_eq!(rows.len(), 1);
            assert!(rows[0]["memberName"].is_null());
        }
        for value in [
            r#"{"truncated":true}"#,
            r#"{"positional":["other"],"keywordOnly":[]}"#,
            r#"{"positional":["self","self"],"keywordOnly":[]}"#,
            r#"{"positional":["self"],"keywordOnly":["self"]}"#,
        ] {
            let mut evidence = fixture();
            store(&mut evidence);
            change(&mut evidence, "signature", value);
            assert!(calls(&evidence)[0]["memberName"].is_null());
        }
        for target in ["self.deep.field", "cls.field", "local"] {
            let mut evidence = fixture();
            store(&mut evidence);
            change(
                &mut evidence,
                "store",
                &json!({"target":target,"source":"repo()"}).to_string(),
            );
            assert!(calls(&evidence)[0]["memberName"].is_null());
        }
    }

    #[test]
    fn closing_class_header_line_cannot_use_its_body_assignment_as_an_anchor() {
        for (start, end) in [(20, 20), (19, 21)] {
            let mut evidence = fixture();
            evidence
                .facts
                .retain(|f| !f.symbol.starts_with("unit.Owner.run"));
            evidence
                .facts
                .push(fact("header-call", "call", "unit.Owner", 20, 20, "repo()"));
            evidence.facts.push(fact(
                "body-assignment",
                "binding",
                "unit.Owner",
                start,
                end,
                r#"{"source":"repo()","target":"field"}"#,
            ));
            // These facts also describe a header keyword call followed by an
            // assignment on its closing line; equal call shapes can deduplicate.
            assert!(calls(&evidence).is_empty(), "anchor range {start}..{end}");
            evidence
                .facts
                .push(fact("body-call", "call", "unit.Owner", 22, 22, "repo()"));
            let rows = calls(&evidence);
            assert_eq!(rows.len(), 1, "anchor range {start}..{end}");
            let sources = rows[0]["sources"].as_array().unwrap();
            assert!(sources.iter().any(|s| s["factId"] == "body-assignment"));
            assert!(sources.iter().any(|s| s["factId"] == "body-call"));
            assert!(!sources.iter().any(|s| s["factId"] == "header-call"));
        }
    }

    #[test]
    fn parameterless_method_bound_call_cannot_supply_its_own_body_anchor() {
        let mut evidence = fixture();
        evidence.facts.retain(|f| f.id != "self");
        change(
            &mut evidence,
            "signature",
            r#"{"positional":[],"keywordOnly":[],"positionalOnly":0}"#,
        );
        evidence.facts.push(fact(
            "body-assignment",
            "binding",
            "unit.Owner.run",
            20,
            20,
            r#"{"source":"repo()","target":"field"}"#,
        ));
        assert!(calls(&evidence).is_empty());
        evidence.facts.push(fact(
            "body-call",
            "call",
            "unit.Owner.run",
            22,
            22,
            "repo()",
        ));
        let rows = calls(&evidence);
        assert_eq!(rows.len(), 1);
        assert!(rows[0]["memberName"].is_null());
        assert!(rows[0]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["factId"] == "body-call"));
    }

    #[test]
    fn member_link_repeated_json_decoding_is_charged_before_work() {
        let mut evidence = fixture();
        store(&mut evidence);
        let model = bundle(&evidence);
        let site = evidence.facts.iter().find(|f| f.id == "call").unwrap();
        let method = evidence.facts.iter().find(|f| f.id == "method").unwrap();
        let signature = evidence.facts.iter().find(|f| f.id == "signature").unwrap();
        let binding = evidence.facts.iter().find(|f| f.id == "store").unwrap();
        let (mut index, owners) = build_index(&evidence, &model).unwrap();
        index.visits = 0;
        assert!(member_link(&mut index, &owners, site, method)
            .unwrap()
            .is_some());
        let cost = index.visits;
        assert!(cost >= signature.value.len() + binding.value.len());
        index.visits = MAX_VISITS - cost;
        assert!(member_link(&mut index, &owners, site, method)
            .unwrap()
            .is_some());
        assert_eq!(index.visits, MAX_VISITS);
        assert!(member_link(&mut index, &owners, site, method)
            .unwrap_err()
            .contains("work budget"));
        let count = owners
            .get(&(site.path.as_str(), site.symbol.as_str()))
            .unwrap()
            .len();
        // Bucket cloning plus six bounded scans exhaust the quota immediately
        // before signature decoding, which must reject rather than parse it.
        index.visits = MAX_VISITS - count * 7 - 1;
        assert!(member_link(&mut index, &owners, site, method)
            .unwrap_err()
            .contains("work budget"));
    }

    #[test]
    fn same_line_competitors_and_nonexact_multiline_ranges_prevent_member_link() {
        for (kind, value) in [
            ("binding", r#"{"source":"repo()","target":"self.other"}"#),
            ("binding", r#"{"source":"repo()","target":"local"}"#),
            ("binding", r#"{"source":"different()","target":"local"}"#),
            ("binding_invalidation", r#"{"target":"local"}"#),
            ("binding", "{"),
            ("call", "other()"),
        ] {
            let mut evidence = fixture();
            store(&mut evidence);
            evidence
                .facts
                .push(fact("competitor", kind, "unit.Owner.run", 20, 20, value));
            let rows = calls(&evidence);
            if value == "{" {
                assert!(rows.is_empty(), "{kind}: {value} must be a scope barrier");
            } else {
                assert_eq!(rows.len(), 1, "{kind}: {value}");
                assert!(rows[0]["memberName"].is_null(), "{kind}: {value}");
            }
        }
        let mut evidence = fixture();
        store(&mut evidence);
        let binding = evidence.facts.iter_mut().find(|f| f.id == "store").unwrap();
        binding.line = 19;
        binding.end_line = 21;
        let rows = calls(&evidence);
        assert_eq!(rows.len(), 1, "nonexact multiline binding range");
        assert!(rows[0]["memberName"].is_null());
        change(
            &mut evidence,
            "store",
            r#"{"source":"repo(<literal>)","target":"self.field"}"#,
        );
        let rows = calls(&evidence);
        assert_eq!(rows.len(), 1, "nonexact multiline binding source and range");
        assert!(rows[0]["memberName"].is_null());
    }

    #[test]
    fn v2_rows_are_preserved_and_v3_is_canonical_under_fact_and_entity_reordering() {
        let mut evidence = fixture();
        store(&mut evidence);
        evidence.facts.push(fact(
            "annotation",
            "attribute_annotation",
            "unit.Owner.typed",
            40,
            40,
            "repo",
        ));
        let mut model = bundle(&evidence);
        let frozen = super::super::derive(&evidence, &model).unwrap();
        assert_eq!(frozen.len(), 1);
        assert_eq!(KINDS.len(), 6);
        let v3 = derive_v3(&evidence, &model).unwrap();
        let old: Vec<_> = v3
            .iter()
            .filter(|row| row["kind"] != "class_callee")
            .cloned()
            .collect();
        assert_eq!(
            serde_json::to_vec(&old).unwrap(),
            serde_json::to_vec(&frozen).unwrap()
        );
        evidence.facts.reverse();
        model["entities"].as_array_mut().unwrap().reverse();
        assert_eq!(derive_v3(&evidence, &model).unwrap(), v3);
        assert_eq!(super::super::derive(&evidence, &model).unwrap(), frozen);
    }

    #[test]
    fn work_and_combined_output_budgets_fail_instead_of_truncating() {
        let evidence = fixture();
        let model = bundle(&evidence);
        let site = evidence.facts.iter().find(|f| f.id == "call").unwrap();
        let (mut index, owners) = build_index(&evidence, &model).unwrap();
        index.visits = MAX_VISITS;
        assert!(ownership(&mut index, &owners, site)
            .unwrap_err()
            .contains("work budget"));
        let resolution = Resolution {
            symbol: "unit.repo".into(),
            target: Some("entity:target"),
            reason: None,
            sources: vec![],
        };
        let mut output = Output {
            bytes: MAX_BYTES,
            ..Output::default()
        };
        assert!(emit(
            &mut output,
            "entity:owner",
            "class_callee",
            None,
            site,
            resolution.clone(),
            &[]
        )
        .unwrap_err()
        .contains("output byte budget"));
        let mut output = Output::default();
        for i in 0..MAX_ROWS {
            output.rows.insert(i.to_string(), Value::Null);
        }
        assert!(emit(
            &mut output,
            "entity:owner",
            "class_callee",
            None,
            site,
            resolution.clone(),
            &[]
        )
        .unwrap_err()
        .contains("observation budget"));
        let facts: Vec<_> = (0..33)
            .map(|i| fact(&format!("proof-{i}"), "binding", "unit", 5, 5, "{}"))
            .collect();
        let mut output = Output::default();
        assert!(emit(
            &mut output,
            "entity:owner",
            "class_callee",
            None,
            site,
            resolution,
            &facts.iter().collect::<Vec<_>>()
        )
        .unwrap_err()
        .contains("citation budget"));
    }
}
