use super::*;
use std::cmp::Ordering;

pub(super) type Receivers = BTreeMap<String, (String, Vec<String>)>;

pub(super) fn receiver_valid(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 1024
        && value.split('.').all(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '$'))
                && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$'))
        })
}

pub(super) fn receivers(catalog: &Catalog, evidence: &Evidence) -> Result<Receivers, String> {
    let facts: BTreeMap<_, _> = evidence.facts.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut result = BTreeMap::new();
    let methods = [
        "GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD", "TRACE", "CONNECT",
    ];
    for item in catalog
        .items
        .iter()
        .filter(|i| i.kind == crate::catalog::Kind::Api)
    {
        if !item.path_is_fragment {
            continue;
        }
        let owner = facts
            .get(item.fact_id.as_str())
            .ok_or("Missing API declaration")?;
        let mut receiver: Option<String> = None;
        let mut proofs = BTreeSet::new();
        let mut invalid = false;
        for id in &item.evidence_ids {
            let Some(fact) = facts.get(id.as_str()).filter(|f| {
                f.kind == "api_route"
                    && f.path == owner.path
                    && (evidence.is_javascript() || f.symbol == owner.symbol)
            }) else {
                continue;
            };
            let value: Value = if fact.value.len() <= 16 * 1024 {
                serde_json::from_str(&fact.value).unwrap_or(Value::Null)
            } else {
                Value::Null
            };
            let valid = value["pathIsFragment"] == true
                && value["methods"]
                    .as_array()
                    .is_some_and(|m| m.len() <= 100_000 && m.iter().all(Value::is_string))
                && value.get("path").is_some()
                && (value["path"].is_null()
                    || value["path"].as_str().is_some_and(|s| s.len() <= 4096))
                && value["receiver"].as_str().is_some_and(receiver_valid);
            if !valid {
                invalid = true;
                break;
            }
            if value["path"] != json!(item.route_path) {
                continue;
            }
            let values = value["methods"].as_array().unwrap();
            let known = !values.is_empty()
                && values
                    .iter()
                    .all(|m| methods.contains(&m.as_str().unwrap()));
            if item.method.as_deref().map_or(known, |method| {
                !known || !values.iter().any(|m| m == method)
            }) {
                continue;
            }
            if value.get("handlerFactId").is_some_and(|id| id != &owner.id)
                || (evidence.is_javascript() && value["handlerFactId"] != owner.id)
                || (!evidence.is_javascript() && fact.end_line >= owner.line)
                || fact.line == 0
                || fact.end_line < fact.line
            {
                invalid = true;
                break;
            }
            let current = text(&value, "receiver");
            if receiver.as_deref().is_some_and(|old| old != current) {
                invalid = true;
                break;
            }
            receiver = Some(current.into());
            proofs.insert(id.clone());
            if proofs.len() > 16 {
                invalid = true;
                break;
            }
        }
        if !invalid && !proofs.is_empty() {
            result.insert(
                item.id.clone(),
                (receiver.unwrap(), proofs.into_iter().collect()),
            );
        }
    }
    Ok(result)
}

// Locale-independent approximation of numeric, case-insensitive natural order.
// Digit runs compare without integer conversion, then Unicode scalar order wins.
pub(super) fn natural(a: &str, b: &str) -> Ordering {
    let a: Vec<_> = a.to_lowercase().chars().collect();
    let b: Vec<_> = b.to_lowercase().chars().collect();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let (start_i, start_j) = (i, j);
            while i < a.len() && a[i].is_ascii_digit() {
                i += 1;
            }
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let aa = &a[start_i..i];
            let bb = &b[start_j..j];
            let aa = &aa[aa.iter().take_while(|c| **c == '0').count()..];
            let bb = &bb[bb.iter().take_while(|c| **c == '0').count()..];
            let order = aa.len().cmp(&bb.len()).then_with(|| aa.cmp(bb));
            if order != Ordering::Equal {
                return order;
            }
        } else {
            let order = a[i].cmp(&b[j]);
            if order != Ordering::Equal {
                return order;
            }
            i += 1;
            j += 1;
        }
    }
    (a.len() - i).cmp(&(b.len() - j))
}

fn humanize(value: &str) -> String {
    let chars: Vec<_> = value.chars().collect();
    let mut words = String::new();
    for (i, c) in chars.iter().copied().enumerate() {
        if matches!(c, '_' | '-') {
            words.push(' ');
            continue;
        }
        if i > 0
            && c.is_uppercase()
            && (chars[i - 1].is_lowercase()
                || chars[i - 1].is_ascii_digit()
                || chars[i - 1].is_uppercase()
                    && chars.get(i + 1).is_some_and(|c| c.is_lowercase()))
        {
            words.push(' ');
        }
        words.push(c);
    }
    let humanized = words
        .split_whitespace()
        .enumerate()
        .map(|(i, word)| {
            if word.len() >= 2
                && word
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            {
                word.to_string()
            } else if i == 0 {
                let mut c = word.chars();
                format!(
                    "{}{}",
                    c.next().unwrap().to_uppercase(),
                    c.as_str().to_lowercase()
                )
            } else {
                word.to_lowercase()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    if humanized.is_empty() {
        value.to_string()
    } else {
        humanized
    }
}

fn short(entity: &Value) -> &str {
    text(entity, "symbol")
        .rsplit('.')
        .next()
        .filter(|s| !s.is_empty())
        .or_else(|| entity["name"].as_str().filter(|s| !s.is_empty()))
        .unwrap_or("(unnamed)")
}

pub(super) fn label(entity: &Value) -> String {
    match text(entity, "kind") {
        "api" => format!(
            "{} {}",
            entity["httpMethod"].as_str().unwrap_or("Unknown method"),
            match entity["routePath"].as_str() {
                Some("") => "\"\" (empty fragment)",
                Some(s) => s,
                None => "Unknown path",
            }
        ),
        "module" => text(&entity["source"], "path")
            .rsplit('/')
            .next()
            .unwrap_or("")
            .into(),
        "class" => entity["name"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| short(entity))
            .into(),
        _ => humanize(short(entity)),
    }
}

// Return a complete, same-file, acyclic chain or abstain. No suffix/name guessing.
fn owners<'a>(entity: &Value, entities: &BTreeMap<&str, &'a Value>) -> Option<Vec<&'a Value>> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::from([text(entity, "id").to_string()]);
    let mut cursor = entity["ownerId"].as_str();
    while let Some(id) = cursor {
        if result.len() >= MAX_WALK || !seen.insert(id.into()) {
            return None;
        }
        let owner = *entities.get(id)?;
        if owner["source"]["path"] != entity["source"]["path"] {
            return None;
        }
        result.push(owner);
        cursor = owner["ownerId"].as_str();
    }
    Some(result)
}

pub(super) fn build(bundle: &Value, receivers: &Receivers) -> Result<Value, String> {
    build_core(
        bundle,
        receivers,
        rows(bundle, "relationships")?,
        BaselineVersion::V1,
    )
}

pub(super) fn build_with_relationships(
    bundle: &Value,
    receivers: &Receivers,
    effective_relationships: &[Value],
) -> Result<Value, String> {
    build_core(
        bundle,
        receivers,
        effective_relationships,
        BaselineVersion::V2,
    )
}

pub(super) fn build_v3(
    bundle: &Value,
    receivers: &Receivers,
    effective_relationships: &[Value],
) -> Result<Value, String> {
    build_core(
        bundle,
        receivers,
        effective_relationships,
        BaselineVersion::V3,
    )
}

fn build_core(
    bundle: &Value,
    receivers: &Receivers,
    relationships: &[Value],
    version: BaselineVersion,
) -> Result<Value, String> {
    let v2 = version != BaselineVersion::V1;
    let entities = index(rows(bundle, "entities")?, "id")?;
    let mut outgoing: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    let mut adjacent: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for relation in relationships {
        let from = text(relation, "sourceId");
        outgoing.entry(from).or_default().push(relation);
        adjacent.entry(from).or_default().push(relation);
        if let Some(to) = relation["targetId"].as_str().filter(|to| *to != from) {
            adjacent.entry(to).or_default().push(relation);
        }
    }
    let mut ordered: Vec<_> = entities.values().copied().collect();
    ordered.sort_by(|a, b| {
        natural(&label(a), &label(b))
            .then_with(|| natural(text(&a["source"], "path"), text(&b["source"], "path")))
            .then_with(|| {
                a["source"]["line"]
                    .as_u64()
                    .cmp(&b["source"]["line"].as_u64())
            })
            .then_with(|| text(a, "id").cmp(text(b, "id")))
    });
    let mut callable_facts: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for entity in &ordered {
        if entity["kind"] == "callable" {
            callable_facts
                .entry(text(&entity["source"], "factId"))
                .or_default()
                .push(entity);
        }
    }
    let handler = |entity: &Value| -> Option<&Value> {
        let candidates = callable_facts.get(text(&entity["source"], "factId"))?;
        (candidates.len() == 1 && candidates[0]["source"] == entity["source"])
            .then_some(candidates[0])
    };
    let mut entity_rows = Vec::new();
    let mut member_rows = Vec::new();
    let mut class_rows = Vec::new();
    let mut groups: BTreeMap<String, Value> = BTreeMap::new();
    for entity in &ordered {
        let id = text(entity, "id");
        let kind = text(entity, "kind");
        let path = text(&entity["source"], "path");
        let file = path.rsplit('/').next().unwrap_or(path);
        let callable = if kind == "api" { handler(entity) } else { None };
        let chain = callable.and_then(|c| owners(c, &entities));
        let enclosing_class = chain
            .as_ref()
            .and_then(|c| c.iter().find(|o| o["kind"] == "class"));
        let secondary = if kind == "api" {
            format!(
                "{} / {}",
                humanize(short(entity)),
                enclosing_class
                    .map(|c| label(c))
                    .unwrap_or_else(|| file.into())
            )
        } else {
            file.into()
        };
        let explanation = if kind != "api" {
            Value::Null
        } else {
            json!(match entity["routePath"].as_str() {
            Some("") => "This is an empty declared path fragment (\"\"). It can refer to the router prefix itself, not necessarily application /. It is distinct from \"/\"; router/include prefixes and outer mounts are not composed here.",
            None => "No static path fragment was resolved. The declaration may be dynamic or unsupported; an unknown path is not an empty path. Router/include prefixes and runtime activation remain unverified.",
            _ => "This is the declared path fragment, not a proven fully mounted URL. Router/include prefixes, outer mounts and runtime activation remain unverified."
        })
        };
        let mut call_owners = vec![json!(id)];
        if let Some(callable) = callable {
            call_owners.push(callable["id"].clone());
        }
        let kind_label = match kind {
            "api" => "Endpoint",
            "callable"
                if entity["ownerId"]
                    .as_str()
                    .and_then(|id| entities.get(id))
                    .is_some_and(|e| e["kind"] == "class") =>
            {
                "Method"
            }
            "callable" => "Function",
            "class" => "Class",
            _ => "Module",
        };
        entity_rows.push(json!({"entityId":id,"label":label(entity),"secondaryLabel":secondary,
            "kindLabel":kind_label,
            "searchText":format!("{} {} {} {}",label(entity),humanize(short(entity)),text(entity,"symbol"),entity["routePath"].as_str().unwrap_or("")).to_lowercase(),
            "pathExplanation":explanation,"handlerId":callable.map(|c| &c["id"]),"callOwnerIds":call_owners,"description":""}));
        for (member_index, member) in rows(entity, "members")?.iter().enumerate() {
            let candidates = if member["kind"] == "method" {
                member["source"]["factId"]
                    .as_str()
                    .and_then(|id| callable_facts.get(id))
            } else {
                None
            };
            let callable = candidates
                .filter(|c| c.len() == 1)
                .and_then(|c| (c[0]["source"] == member["source"]).then_some(c[0]));
            let related: Vec<_> = outgoing
                .get(id)
                .into_iter()
                .flatten()
                .filter(|r| {
                    if v2 && r.get("memberName").is_some() {
                        return if member["kind"] == "field" {
                            (matches!(
                                text(r, "kind"),
                                "attribute_type" | "stores_parameter" | "type_argument"
                            ) || (version == BaselineVersion::V3 && r["kind"] == "class_callee"))
                                && r["memberName"].is_string()
                                && r["memberName"] == member["name"]
                        } else {
                            // Parameter names are not method names. Saved method
                            // ranges locate annotation citations without guessing a name.
                            matches!(
                                text(r, "kind"),
                                "parameter_type" | "return_type" | "type_argument"
                            ) && !member["source"].is_null()
                                && r["sources"].as_array().is_some_and(|sources| {
                                    sources.iter().any(|s| {
                                        s["path"] == member["source"]["path"]
                                            && s["line"]
                                                .as_u64()
                                                .zip(member["source"]["line"].as_u64())
                                                .is_some_and(|(a, b)| a >= b)
                                            && s["endLine"]
                                                .as_u64()
                                                .zip(member["source"]["endLine"].as_u64())
                                                .is_some_and(|(a, b)| a <= b)
                                    })
                                })
                        };
                    }
                    member["kind"] == "field"
                        && matches!(
                            text(r, "kind"),
                            "stores_parameter" | "uses_factory_binding" | "creates"
                        )
                        && !member["source"].is_null()
                        && r["sources"]
                            .as_array()
                            .is_some_and(|s| s.contains(&member["source"]))
                })
                .map(|r| r["id"].clone())
                .collect();
            member_rows.push(json!({"entityId":id,"memberIndex":member_index,
                "label":member["signature"].as_str().filter(|s| !s.is_empty()).unwrap_or(text(member,"name")),
                "callableId":callable.map(|c| &c["id"]),"relationshipIds":related}));
        }
        if kind == "class" {
            let inheritance: Vec<_> = adjacent
                .get(id)
                .into_iter()
                .flatten()
                .filter(|r| r["kind"] == "extends")
                .map(|r| r["id"].clone())
                .collect();
            let related: Vec<_> = adjacent
                .get(id)
                .into_iter()
                .flatten()
                .filter(|r| r["kind"] != "extends")
                .map(|r| r["id"].clone())
                .collect();
            let bases: BTreeSet<_> = outgoing
                .get(id)
                .into_iter()
                .flatten()
                .filter(|r| r["kind"] == "extends")
                .filter_map(|r| r["targetId"].as_str())
                .filter(|id| entities.get(id).is_some_and(|e| e["kind"] == "class"))
                .collect();
            class_rows.push(json!({"entityId":id,"inheritanceIds":inheritance,"relationshipIds":related,"baseIds":bases}));
        }
        if kind == "api" {
            let receiver = receivers.get(id);
            let enclosing = chain
                .as_ref()
                .and_then(|c| {
                    c.iter()
                        .find(|o| matches!(text(o, "kind"), "class" | "callable"))
                })
                .copied();
            let scope = enclosing.map(|e| json!(text(e, "id"))).unwrap_or_else(|| {
                if chain.is_some() {
                    json!(["module", path])
                } else {
                    json!(["handler-fact", entity["source"]["factId"]])
                }
            });
            let group_id = if let Some((receiver, _)) = receiver {
                json!(["receiver", path, scope, receiver]).to_string()
            } else {
                json!(["file", path]).to_string()
            };
            let group = groups.entry(group_id.clone()).or_insert_with(|| json!({"id":group_id,
                "kind":if receiver.is_some() {"receiver"} else {"file"},
                "label":if let Some((receiver,_)) = receiver { enclosing.map(label).unwrap_or_else(|| receiver.clone()) } else {format!("Source file: {path}")},
                "path":path,"scopeLabel":receiver.map(|(r,_)| enclosing.map(|e| format!("{} / {r}",label(e))).unwrap_or_else(|| r.clone())),
                "entityIds":[],"basis":"source","evidenceIds":[],"description":""}));
            group["entityIds"].as_array_mut().unwrap().push(json!(id));
            if let Some((_, proof)) = receiver {
                for fact in proof {
                    group["evidenceIds"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!(fact));
                }
            }
        }
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    for group in &mut groups {
        let ids = group["evidenceIds"].as_array_mut().unwrap();
        ids.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        ids.dedup();
    }
    groups.sort_by(|a, b| {
        natural(text(a, "path"), text(b, "path"))
            .then_with(|| natural(text(a, "label"), text(b, "label")))
            .then_with(|| text(a, "id").cmp(text(b, "id")))
    });
    let relation_rows: Vec<_> = relationships.iter().map(|r| {
        let (category, arrow, caption) = match text(r,"kind") {
            "extends" => ("inheritance","inheritance","extends"),
            "stores_parameter" if v2 => ("relationship","association","observed parameter store"),
            "stores_parameter" => ("relationship","association","holds reference"),
            "parameter_type" if v2 => ("relationship","dependency","declared parameter type"),
            "return_type" if v2 => ("relationship","dependency","declared return type"),
            "attribute_type" if v2 => ("relationship","dependency","declared attribute type"),
            "base_type" if v2 => ("relationship","dependency","generic base reference"),
             "type_argument" if v2 => ("relationship","dependency","generic type argument"),
             "class_callee" if version == BaselineVersion::V3 => ("relationship","dependency","static class-callee reference"),
            "uses_factory_binding" => ("relationship","dependency","uses factory binding"),
            "creates" => ("relationship","dependency","creates"),
            _ => ("unsupported","none","Unsupported relationship"),
        };
        json!({"relationshipId":r["id"],"category":category,"arrow":arrow,"label":caption,
            "boundaryLabel":if r["targetId"].is_null() {
                if v2 && r.get("targetSymbol").is_some() {
                    let reason = match text(r, "unresolvedReason") {
                        "missing_extraction" => "Declaration unavailable: source extraction failed",
                        "target_not_declared" => "Target not declared in saved facts",
                        "external_or_unscanned_module" => "External or unscanned module",
                        "ambiguous_saved_binding" => "Ambiguous saved binding",
                        _ => "Unsupported reference",
                    };
                    json!(format!("{}: {reason}", text(r, "targetSymbol")))
                } else {
                let full = format!("Unresolved {}: {}",text(r,"kind"),r["label"].as_str().filter(|s| !s.is_empty()).unwrap_or("unknown target"));
                json!(if full.chars().count() > 120 {format!("{}...",full.chars().take(117).collect::<String>())} else {full})
                }
            } else {Value::Null}})
    }).collect();
    Ok(
        json!({"entities":entity_rows,"members":member_rows,"groups":groups,
        "navigation":navigation(bundle,&entities,&ordered)?,"relationships":relation_rows,"classes":class_rows}),
    )
}

fn navigation(
    bundle: &Value,
    entities: &BTreeMap<&str, &Value>,
    ordered: &[&Value],
) -> Result<Value, String> {
    let mut nodes = BTreeMap::new();
    let mut warnings = BTreeSet::new();
    nodes.insert("project:".to_string(),json!({"id":"project:","label":"Project","kind":"project","path":"","entityId":null,"ownerCaveat":null,"parentId":null}));
    let mut folders = 0;
    for file in rows(bundle, "files")? {
        let path = text(file, "path");
        let original: Vec<_> = path.split('/').collect();
        let mut parts: Vec<String> = original.iter().map(|s| s.to_string()).collect();
        if parts.len() > 32 {
            parts = original[..30]
                .iter()
                .map(|s| s.to_string())
                .chain(std::iter::once(original[30..original.len() - 1].join("/")))
                .chain(std::iter::once(original.last().unwrap().to_string()))
                .collect();
            warnings.insert("Deep paths use a collapsed folder segment; exact file paths and scopes are retained.".to_string());
        }
        let mut prefix = String::new();
        let mut parent = "project:".to_string();
        for (i, part) in parts.iter().enumerate() {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(part);
            let kind = if i + 1 == parts.len() {
                "file"
            } else {
                "folder"
            };
            let id = format!("{kind}:{prefix}");
            if !nodes.contains_key(&id) {
                if kind == "folder" && folders >= 65_536 {
                    nodes.insert(format!("file:{path}"),json!({"id":format!("file:{path}"),"label":path,"kind":"file","path":path,"entityId":null,"ownerCaveat":null,"parentId":"project:"}));
                    warnings.insert("Folder-node limit reached; remaining files are shown at project level. No inventory was dropped.".to_string());
                    break;
                }
                if kind == "folder" {
                    folders += 1;
                }
                nodes.insert(id.clone(),json!({"id":id,"label":if part.contains('/') {format!("... / {}",part.rsplit('/').next().unwrap())} else {part.clone()},"kind":kind,"path":prefix,"entityId":null,"ownerCaveat":null,"parentId":parent}));
            }
            parent = id;
        }
    }
    for entity in ordered.iter().filter(|e| e["kind"] != "module") {
        let id = text(entity, "id");
        let path = text(&entity["source"], "path");
        let chain = owners(entity, entities);
        let immediate = chain
            .as_ref()
            .and_then(|c| c.first())
            .filter(|e| e["kind"] != "module");
        let caveat = if entity["ownerId"].is_null() || chain.is_some() {
            Value::Null
        } else {
            json!("Invalid, cyclic, cross-file or over-depth owner context; shown at file level")
        };
        nodes.insert(format!("entity:{id}"),json!({"id":format!("entity:{id}"),"label":label(entity),"kind":entity["kind"],"path":path,
            "entityId":id,"ownerCaveat":caveat,"parentId":immediate.map(|o| format!("entity:{}",text(o,"id"))).unwrap_or_else(|| format!("file:{path}"))}));
    }
    let mut nodes: Vec<_> = nodes.into_values().collect();
    nodes.sort_by(|a, b| {
        text(a, "parentId")
            .cmp(text(b, "parentId"))
            .then_with(|| a["entityId"].is_string().cmp(&b["entityId"].is_string()))
            .then_with(|| (a["kind"] != "folder").cmp(&(b["kind"] != "folder")))
            .then_with(|| natural(text(a, "label"), text(b, "label")))
            .then_with(|| text(a, "id").cmp(text(b, "id")))
    });
    Ok(json!({"rootId":"project:","nodes":nodes,"warnings":warnings}))
}
