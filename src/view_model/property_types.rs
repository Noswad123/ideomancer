//! Saved Python property annotations, separate from class-callee candidates.
//!
//! This pass never reads source or resolves annotation names. Saved shapes lack
//! columns, literal contents and sometimes complete expressions; they do not prove
//! runtime types. Portable validation establishes consistency, not authenticity.
//! One row per (class ID, field name) includes declaration-only properties. A
//! field name shared by any other member has a null index and no candidates.
//!
//! Bounds: 200K input records (including members), 32 MiB input strings, 8M
//! additional charged work units, 65,536 properties + declarations combined,
//! 32 citations/declaration, 32 MiB serialized output, depth 64. The enclosing
//! document's existing limits still apply. Overflow is an error, not truncation.
//! A byte scan/copy costs 1 + ceil(bytes/64) work units; ordered-key work costs
//! (floor(log2(max(entries,1))) + 2) * (1 + ceil(key_bytes/64)). Sorting costs
//! that comparison allowance times the item count. Record/container visits remain
//! unit charged. String admission counts exact bytes once per supplied input
//! occurrence, not again for subsequent scans/copies. These are deterministic
//! operation allowances, not a hard deadline, allocator accounting or RSS proof.

use super::{index, rows, text, validation};
use crate::analysis::{Evidence, Fact};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const MAX_INPUT: usize = 200_000;
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_WORK: usize = 8_000_000;
const MAX_RECORDS: usize = 65_536;
const WORK_BYTES: usize = 64;
const CANDIDATE_LABEL: &str = "Assignment class-callee candidates";

#[derive(Default)]
struct Budget {
    work: usize,
    strings: usize,
    records: usize,
}

impl Budget {
    fn charge(&mut self, amount: usize) -> Result<(), String> {
        self.work = self.work.saturating_add(amount);
        if self.work > MAX_WORK {
            return Err("Property type work budget exceeded".into());
        }
        Ok(())
    }

    fn string(&mut self, value: &str) -> Result<(), String> {
        self.strings = self.strings.saturating_add(value.len());
        if self.strings > MAX_BYTES {
            return Err("Property type saved string budget exceeded".into());
        }
        self.scan(value.len())
    }

    fn scan(&mut self, bytes: usize) -> Result<(), String> {
        self.charge(bytes.div_ceil(WORK_BYTES).saturating_add(1))
    }

    fn record(&mut self) -> Result<(), String> {
        self.records = self.records.saturating_add(1);
        if self.records > MAX_RECORDS {
            return Err("Property type property/declaration budget exceeded".into());
        }
        self.charge(1)
    }

    fn value(&mut self, value: &Value, depth: usize) -> Result<(), String> {
        self.charge(1)?;
        if depth > 64 {
            return Err("Property type input depth exceeded".into());
        }
        match value {
            Value::String(s) => self.string(s)?,
            Value::Array(a) => {
                self.charge(a.len())?;
                for v in a {
                    self.value(v, depth + 1)?;
                }
            }
            Value::Object(o) => {
                self.charge(o.len())?;
                for (k, v) in o {
                    self.string(k)?;
                    self.value(v, depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    // Precharge one ordered-index lookup/insertion, including key comparisons.
    fn ordered(&mut self, count: usize, width: usize) -> Result<(), String> {
        self.charge(
            (count.max(1).ilog2() as usize + 2)
                .saturating_mul(width.div_ceil(WORK_BYTES).saturating_add(1)),
        )
    }

    fn sort(&mut self, count: usize, width: usize) -> Result<(), String> {
        self.charge(
            count
                .saturating_mul(count.max(1).ilog2() as usize + 2)
                .saturating_mul(width.div_ceil(WORK_BYTES).saturating_add(1)),
        )
    }
}

fn output_size(value: &(impl serde::Serialize + ?Sized)) -> Result<(), String> {
    struct Counter(usize);
    impl std::io::Write for Counter {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self.0.saturating_add(bytes.len());
            if self.0 > MAX_BYTES {
                return Err(std::io::Error::other("Property type output exceeds 32 MiB"));
            }
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    serde_json::to_writer(&mut Counter(0), value).map_err(|e| e.to_string())
}

fn status(expression: &str) -> &'static str {
    // A 512-byte UTF-8 clip can discard up to three trailing partial bytes.
    if expression.len() >= 509 || expression.contains(['<', '>']) || expression.contains("...") {
        "opaque_or_clipped"
    } else {
        "saved_shape"
    }
}

fn source(fact: &Fact) -> Value {
    json!({"factId":fact.id,"path":fact.path,"line":fact.line,"endLine":fact.end_line})
}

fn contains(owner: &Fact, site: &Fact) -> bool {
    owner.path == site.path && owner.line <= site.line && site.end_line <= owner.end_line
}

fn citation_key(value: &Value) -> (&str, u64, u64, &str) {
    (
        text(value, "path"),
        value["line"].as_u64().unwrap_or(0),
        value["endLine"].as_u64().unwrap_or(0),
        text(value, "factId"),
    )
}

type Properties = BTreeMap<(String, String), Value>;
type OwnerProofs<'a> = BTreeMap<(&'a str, &'a str), (&'a str, Vec<&'a Fact>)>;

fn checked_index<'a>(
    entries: &'a [Value],
    key: &str,
    budget: &mut Budget,
) -> Result<BTreeMap<&'a str, &'a Value>, String> {
    for entry in entries {
        budget.ordered(entries.len(), validation::string(&entry[key], false)?.len())?;
    }
    index(entries, key)
}

fn fields(bundle: &Value, budget: &mut Budget) -> Result<Properties, String> {
    let mut result = BTreeMap::new();
    let mut entities = BTreeSet::new();
    let mut count = rows(bundle, "entities")?.len();
    for entity in rows(bundle, "entities")? {
        let id = validation::string(&entity["id"], false)?;
        budget.ordered(entities.len() + 1, id.len())?;
        if !entities.insert(id) {
            return Err("Duplicate property owner entity ID".into());
        }
        let members = rows(entity, "members")?;
        count = count.saturating_add(members.len());
        if count > MAX_INPUT {
            return Err("Property type input record budget exceeded".into());
        }
        if entity["kind"] != "class" {
            continue;
        }
        let mut names: BTreeMap<&str, usize> = BTreeMap::new();
        for member in members {
            let member_name = validation::string(&member["name"], false)?;
            budget.ordered(members.len(), member_name.len())?;
            *names.entry(member_name).or_default() += 1;
        }
        for (member_index, member) in members.iter().enumerate() {
            budget.charge(1)?;
            if member["kind"] != "field" {
                continue;
            }
            let member_name = validation::string(&member["name"], false)?;
            budget.ordered(names.len(), member_name.len())?;
            let member_index = (names.get(member_name) == Some(&1)).then_some(member_index);
            budget.ordered(result.len() + 1, id.len() + member_name.len())?;
            let key = (id.to_string(), member_name.to_string());
            if let Some(previous) = result.get_mut(&key) {
                // Once ambiguous, a third same-name member must not restore a link.
                let previous: &mut Value = previous;
                previous["memberIndex"] = Value::Null;
            } else {
                budget.record()?;
                result.insert(
                    key,
                    json!({"entityId":id,"memberIndex":member_index,"memberName":member_name,
                        "declarations":[],"candidateRelationshipIds":[]}),
                );
            }
        }
    }
    Ok(result)
}

fn input_count(bundle: &Value, additional: usize) -> Result<(), String> {
    let mut count = additional;
    for key in ["entities", "files", "calls", "relationships", "diagnostics"] {
        count = count.saturating_add(rows(bundle, key)?.len());
    }
    if count > MAX_INPUT {
        return Err("Property type input record budget exceeded".into());
    }
    for entity in rows(bundle, "entities")? {
        count = count.saturating_add(rows(entity, "members")?.len());
        if count > MAX_INPUT {
            return Err("Property type input record budget exceeded".into());
        }
    }
    Ok(())
}

fn eligible<'a>(
    relation: &'a Value,
    entities: &BTreeMap<&str, &Value>,
) -> Option<(&'a str, &'a str, &'a str)> {
    if relation["kind"] != "class_callee" || !relation["unresolvedReason"].is_null() {
        return None;
    }
    let owner = relation["sourceId"].as_str()?;
    let target = entities.get(relation["targetId"].as_str()?)?;
    if entities.get(owner)?["kind"] != "class"
        || target["kind"] != "class"
        || relation["targetSymbol"] != target["symbol"]
    {
        return None;
    }
    Some((
        owner,
        relation["memberName"].as_str()?,
        relation["id"].as_str()?,
    ))
}

fn candidates(
    properties: &mut Properties,
    bundle: &Value,
    relationships: &[Value],
    additional: &[Value],
    budget: &mut Budget,
) -> Result<(), String> {
    let count = relationships.len().saturating_add(additional.len());
    let entities = checked_index(rows(bundle, "entities")?, "id", budget)?;
    let mut ids = BTreeSet::new();
    let mut matches: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
    for relation in relationships.iter().chain(additional) {
        budget.charge(1)?;
        let id = validation::string(&relation["id"], false)?;
        budget.ordered(ids.len() + 1, id.len())?;
        if !ids.insert(id) {
            return Err("Duplicate property candidate relationship ID".into());
        }
        budget.ordered(
            entities.len(),
            text(relation, "sourceId").len()
                + text(relation, "targetId").len()
                + text(relation, "targetSymbol").len(),
        )?;
        let Some((owner, member, id)) = eligible(relation, &entities) else {
            continue;
        };
        budget.ordered(properties.len() + 1, owner.len() + member.len())?;
        let Some(property) = properties.get(&(owner.to_string(), member.to_string())) else {
            continue;
        };
        if property["memberIndex"].is_null() {
            continue;
        }
        budget.ordered(count, owner.len() + member.len() + id.len())?;
        matches.entry((owner, member)).or_default().insert(id);
    }
    for ((owner, member), ids) in matches {
        let property = properties
            .get_mut(&(owner.to_string(), member.to_string()))
            .ok_or("Missing candidate property")?;
        property["candidateRelationshipIds"] = json!(ids);
    }
    Ok(())
}

/// Derive from verified saved evidence and the unchanged effective V3 relationships.
pub(super) fn derive(
    evidence: &Evidence,
    bundle: &Value,
    relationships: &[Value],
) -> Result<Vec<Value>, String> {
    if evidence.is_javascript() || bundle["language"] != "python" {
        return Ok(Vec::new());
    }
    input_count(
        bundle,
        evidence
            .facts
            .len()
            .saturating_add(evidence.files.len())
            .saturating_add(evidence.diagnostics.len())
            .saturating_add(relationships.len()),
    )?;
    let mut budget = Budget::default();
    budget.value(bundle, 0)?;
    for relation in relationships {
        budget.value(relation, 0)?;
    }
    for fact in &evidence.facts {
        for s in [&fact.id, &fact.kind, &fact.path, &fact.symbol, &fact.value] {
            budget.string(s)?;
        }
    }
    for file in &evidence.files {
        budget.string(&file.path)?;
        budget.string(&file.sha256)?;
    }
    for diagnostic in &evidence.diagnostics {
        for s in [&diagnostic.path, &diagnostic.code, &diagnostic.message] {
            budget.string(s)?;
        }
    }
    let mut properties = fields(bundle, &mut budget)?;
    let mut ids = BTreeMap::new();
    let mut declarations: BTreeMap<(&str, &str), Vec<&Fact>> = BTreeMap::new();
    let mut modules: BTreeMap<&str, Vec<&Fact>> = BTreeMap::new();
    let mut module_names: BTreeMap<&str, usize> = BTreeMap::new();
    for fact in &evidence.facts {
        budget.ordered(evidence.facts.len(), fact.id.len())?;
        if ids.insert(fact.id.as_str(), fact).is_some() {
            return Err("Duplicate property saved fact ID".into());
        }
        if matches!(fact.kind.as_str(), "class" | "function" | "async_function") {
            budget.ordered(evidence.facts.len(), fact.path.len() + fact.symbol.len())?;
            declarations
                .entry((&fact.path, &fact.symbol))
                .or_default()
                .push(fact);
        }
        if fact.kind == "module" {
            budget.ordered(evidence.facts.len(), fact.path.len() + fact.value.len())?;
            modules.entry(&fact.path).or_default().push(fact);
            *module_names.entry(&fact.value).or_default() += 1;
        }
    }
    let mut owners = OwnerProofs::new();
    let mut class_ids = BTreeSet::new();
    for entity in rows(bundle, "entities")?
        .iter()
        .filter(|e| e["kind"] == "class")
    {
        budget.charge(1)?;
        budget.ordered(ids.len(), text(&entity["source"], "factId").len())?;
        let class = ids
            .get(text(&entity["source"], "factId"))
            .copied()
            .filter(|f| f.kind == "class")
            .ok_or("Property class source is not a saved class fact")?;
        budget.scan(class.id.len().saturating_add(class.path.len()))?;
        if entity["source"] != source(class) || entity["symbol"] != class.symbol {
            return Err("Property class source disagrees with saved class".into());
        }
        budget.ordered(class_ids.len() + 1, class.id.len())?;
        if !class_ids.insert(class.id.as_str()) {
            return Err("Duplicate property class source entity".into());
        }
        budget.ordered(modules.len(), class.path.len())?;
        let Some(module) = modules
            .get(class.path.as_str())
            .filter(|m| m.len() == 1)
            .map(|m| m[0])
        else {
            continue;
        };
        budget.ordered(module_names.len(), module.value.len())?;
        budget.scan(module.value.len())?;
        if module.symbol != module.value
            || module.value.is_empty()
            || module_names.get(module.value.as_str()) != Some(&1)
        {
            continue;
        }
        let mut proof = vec![module];
        let mut current = class;
        let supported = loop {
            budget.ordered(
                declarations.len(),
                current.path.len() + current.symbol.len(),
            )?;
            let items = declarations.get(&(current.path.as_str(), current.symbol.as_str()));
            budget.charge(items.map_or(0, Vec::len))?;
            if items.is_none_or(|d| d.len() != 1 || d[0].kind != "class") {
                break false;
            }
            proof.push(current);
            if proof.len() >= 32 {
                return Err("Property ownership/citation budget exceeded".into());
            }
            let Some((parent, _)) = current.symbol.rsplit_once('.') else {
                break false;
            };
            if parent == module.value {
                break true;
            }
            budget.ordered(declarations.len(), class.path.len() + parent.len())?;
            let outer = declarations.get(&(class.path.as_str(), parent));
            budget.charge(outer.map_or(0, Vec::len))?;
            budget.scan(parent.len())?;
            let Some(outer) = outer
                .filter(|d| d.len() == 1 && d[0].kind == "class")
                .map(|d| d[0])
            else {
                break false;
            };
            if !contains(outer, current) {
                break false;
            }
            current = outer;
        };
        if supported {
            budget.ordered(owners.len() + 1, class.path.len() + class.symbol.len())?;
            owners.insert((&class.path, &class.symbol), (text(entity, "id"), proof));
        }
    }
    for fact in evidence
        .facts
        .iter()
        .filter(|f| f.kind == "attribute_annotation")
    {
        budget.scan(fact.symbol.len())?;
        let Some((owner, member)) = fact.symbol.rsplit_once('.') else {
            continue;
        };
        if member.is_empty() {
            continue;
        }
        budget.ordered(owners.len(), fact.path.len() + owner.len())?;
        let Some((entity_id, proof)) = owners.get(&(fact.path.as_str(), owner)) else {
            continue;
        };
        budget.charge(proof.len())?;
        let Some(class) = proof
            .iter()
            .find(|f| f.symbol == owner && f.kind == "class")
        else {
            continue;
        };
        if !contains(class, fact) {
            continue;
        }
        budget.scan(fact.value.len().saturating_add(fact.id.len()))?;
        validation::string(&json!(fact.value), false)?;
        budget.ordered(properties.len() + 1, entity_id.len() + member.len())?;
        let key = (entity_id.to_string(), member.to_string());
        if let std::collections::btree_map::Entry::Vacant(entry) = properties.entry(key.clone()) {
            budget.record()?;
            entry.insert(json!({"entityId":entity_id,"memberIndex":null,
                "memberName":member,"declarations":[],"candidateRelationshipIds":[]}));
        }
        budget.record()?;
        for citation in proof.iter().copied().chain(std::iter::once(fact)) {
            budget.scan(citation.path.len().saturating_add(citation.id.len()))?;
        }
        let mut sources: Vec<_> = proof
            .iter()
            .copied()
            .chain(std::iter::once(fact))
            .map(source)
            .collect();
        if sources.len() > 32 {
            return Err("Property declaration citation budget exceeded".into());
        }
        let width = sources
            .iter()
            .map(|s| text(s, "path").len() + text(s, "factId").len())
            .max()
            .unwrap_or(0);
        budget.sort(sources.len(), width)?;
        sources.sort_by(|a, b| citation_key(a).cmp(&citation_key(b)));
        sources.dedup_by(|a, b| a["factId"] == b["factId"]);
        properties.get_mut(&key).ok_or("Missing property")?["declarations"]
            .as_array_mut()
            .ok_or("Missing property declarations")?
            .push(json!({"annotationFactId":fact.id,"expression":fact.value,
                "status":status(&fact.value),"sources":sources}));
    }
    for property in properties.values_mut() {
        let declarations = property["declarations"]
            .as_array_mut()
            .ok_or("Missing declarations")?;
        let width = declarations
            .iter()
            .map(|d| text(d, "annotationFactId").len())
            .max()
            .unwrap_or(0);
        budget.sort(declarations.len(), width)?;
        declarations.sort_by(|a, b| text(a, "annotationFactId").cmp(text(b, "annotationFactId")));
    }
    candidates(&mut properties, bundle, relationships, &[], &mut budget)?;
    let result: Vec<_> = properties.into_values().collect();
    output_size(&result)?;
    Ok(result)
}

fn cite<'a>(
    citation: &'a Value,
    files: &BTreeMap<&str, &Value>,
    citations: &mut BTreeMap<&'a str, &'a Value>,
    budget: &mut Budget,
) -> Result<(), String> {
    budget.charge(1)?;
    budget.ordered(files.len(), text(citation, "path").len())?;
    validation::source(citation, files)?;
    let id = text(citation, "factId");
    budget.ordered(citations.len() + 1, id.len())?;
    if citations
        .insert(id, citation)
        .is_some_and(|old| old != citation)
    {
        return Err("Conflicting property/global fact citation".into());
    }
    Ok(())
}

/// Validate portable consistency. Actual fact kind/value/ownership is rechecked
/// only by derivation against saved evidence; the portable bundle omits those facts.
pub(super) fn validate(document: &Value) -> Result<(), String> {
    let bundle = &document["bundle"];
    let properties = rows(document, "propertyTypeEvidence")?;
    if bundle["language"] != "python" {
        if !properties.is_empty() {
            return Err("Property type evidence requires Python".into());
        }
        return Ok(());
    }
    let observations = rows(document, "relationshipObservations")?;
    input_count(bundle, observations.len().saturating_add(properties.len()))?;
    let mut budget = Budget::default();
    budget.value(bundle, 0)?;
    budget.value(&document["relationshipObservations"], 0)?;
    budget.value(&document["propertyTypeEvidence"], 0)?;
    let entities = checked_index(rows(bundle, "entities")?, "id", &mut budget)?;
    let files = checked_index(rows(bundle, "files")?, "path", &mut budget)?;
    let mut citations = BTreeMap::new();
    for entity in entities.values() {
        cite(&entity["source"], &files, &mut citations, &mut budget)?;
        for member in rows(entity, "members")? {
            if !member["source"].is_null() {
                cite(&member["source"], &files, &mut citations, &mut budget)?;
            }
        }
    }
    for call in rows(bundle, "calls")? {
        cite(&call["source"], &files, &mut citations, &mut budget)?;
    }
    for relation in rows(bundle, "relationships")?.iter().chain(observations) {
        for citation in rows(relation, "sources")? {
            cite(citation, &files, &mut citations, &mut budget)?;
        }
    }
    let mut expected = fields(bundle, &mut budget)?;
    let mut seen = BTreeSet::new();
    let mut annotation_ids = BTreeSet::new();
    let mut previous = None;
    for property in properties {
        validation::keys(
            property,
            "entityId memberIndex memberName declarations candidateRelationshipIds",
        )?;
        let owner = validation::string(&property["entityId"], false)?;
        let member = validation::string(&property["memberName"], false)?;
        let key = (owner.to_string(), member.to_string());
        budget.ordered(properties.len(), owner.len() + member.len())?;
        if previous.as_ref().is_some_and(|p| p >= &key) || !seen.insert(key.clone()) {
            return Err("Property rows must be unique and sorted by entityId/memberName".into());
        }
        previous = Some(key.clone());
        let class = entities
            .get(owner)
            .filter(|e| e["kind"] == "class")
            .ok_or("Property owner must be an existing class")?;
        let declarations = rows(property, "declarations")?;
        if let std::collections::btree_map::Entry::Vacant(entry) = expected.entry(key.clone()) {
            if declarations.is_empty() || !property["memberIndex"].is_null() || member.contains('.')
            {
                return Err(
                    "Declaration-only property requires an annotation and null index".into(),
                );
            }
            budget.record()?;
            entry.insert(json!({"entityId":owner,"memberIndex":null,
                "memberName":member,"declarations":[],"candidateRelationshipIds":[]}));
        }
        if expected[&key]["memberIndex"] != property["memberIndex"] {
            return Err("Property member index is not the unique exact field match".into());
        }
        let mut prior_annotation = None;
        for declaration in declarations {
            budget.record()?;
            validation::keys(declaration, "annotationFactId expression status sources")?;
            let id = validation::string(&declaration["annotationFactId"], false)?;
            if id.len() > 4096 || prior_annotation.is_some_and(|p| p >= id) {
                return Err("Property declarations must be sorted by annotation fact ID".into());
            }
            prior_annotation = Some(id);
            budget.ordered(annotation_ids.len() + 1, id.len())?;
            if !annotation_ids.insert(id) {
                return Err("Property annotation fact reused".into());
            }
            let expression = validation::string(&declaration["expression"], false)?;
            if declaration["status"] != status(expression) {
                return Err("Property annotation shape status mismatch".into());
            }
            let sources = rows(declaration, "sources")?;
            if sources.is_empty() || sources.len() > 32 {
                return Err("Property declaration requires 1..32 citations".into());
            }
            let mut fact_ids = BTreeSet::new();
            let mut prior_source = None;
            let mut annotation = None;
            let mut has_class = false;
            for citation in sources {
                cite(citation, &files, &mut citations, &mut budget)?;
                if citation["path"] != class["source"]["path"] {
                    return Err("Property declaration proof crosses source files".into());
                }
                let key = citation_key(citation);
                budget.ordered(sources.len(), key.0.len() + key.3.len())?;
                if prior_source.is_some_and(|p| p >= key) || !fact_ids.insert(key.3) {
                    return Err("Property citations must be unique and canonically sorted".into());
                }
                prior_source = Some(key);
                if key.3 == id {
                    annotation = Some(citation);
                }
                has_class |= *citation == class["source"];
            }
            let annotation = annotation.ok_or("Property annotation citation missing")?;
            let class_source = &class["source"];
            if !has_class
                || annotation == class_source
                || annotation["path"] != class_source["path"]
                || annotation["line"].as_u64() < class_source["line"].as_u64()
                || annotation["endLine"].as_u64() > class_source["endLine"].as_u64()
            {
                return Err("Property annotation citation is outside its cited class".into());
            }
        }
        let ids = rows(property, "candidateRelationshipIds")?;
        let mut prior = None;
        for id in ids {
            let id = validation::string(id, false)?;
            if prior.is_some_and(|p| p >= id) {
                return Err("Property candidate IDs must be unique and sorted".into());
            }
            prior = Some(id);
        }
    }
    if seen.len() != expected.len() {
        return Err("Property evidence omits an existing class field".into());
    }
    candidates(
        &mut expected,
        bundle,
        rows(bundle, "relationships")?,
        observations,
        &mut budget,
    )?;
    for property in properties {
        let key = (
            text(property, "entityId").to_string(),
            text(property, "memberName").to_string(),
        );
        if property["candidateRelationshipIds"] != expected[&key]["candidateRelationshipIds"] {
            return Err(
                "Property candidate IDs differ from eligible member-linked class callees".into(),
            );
        }
    }
    output_size(properties)
}

/// Add producer-owned property labels without changing the embedded bundle or any
/// member-presentation field other than the label of a uniquely matched field.
/// Evidence must come from `derive` or have passed `validate`; this function does
/// not authenticate declaration facts or independently revalidate relationships.
pub(super) fn present(
    bundle: &Value,
    evidence: &[Value],
    presentation: &mut Value,
) -> Result<(), String> {
    if !presentation.is_object() {
        return Err("Property presentation requires an object".into());
    }
    if bundle["language"] != "python" {
        if !evidence.is_empty() {
            return Err("Property presentation evidence requires Python".into());
        }
        presentation["properties"] = json!([]);
        return Ok(());
    }
    let mut budget = Budget::default();
    input_count(bundle, evidence.len())?;
    budget.value(bundle, 0)?;
    budget.value(presentation, 0)?;
    for property in evidence {
        budget.value(property, 0)?;
    }
    let field_inventory = fields(bundle, &mut budget)?;
    let mut members = BTreeMap::new();
    for (i, member) in rows(presentation, "members")?.iter().enumerate() {
        let owner = validation::string(&member["entityId"], false)?;
        let index = member["memberIndex"]
            .as_u64()
            .ok_or("Invalid member presentation index")?;
        budget.ordered(members.len() + 1, owner.len())?;
        if members.insert((owner.to_string(), index), i).is_some() {
            return Err("Duplicate member presentation identity".into());
        }
    }
    let mut result = Vec::new();
    let mut updates = Vec::new();
    let mut seen = BTreeSet::new();
    let mut previous = None;
    for (evidence_index, property) in evidence.iter().enumerate() {
        validation::keys(
            property,
            "entityId memberIndex memberName declarations candidateRelationshipIds",
        )?;
        let owner = validation::string(&property["entityId"], false)?;
        let member = validation::string(&property["memberName"], false)?;
        budget.scan(owner.len() + member.len())?;
        let key = (owner.to_string(), member.to_string());
        budget.ordered(evidence.len(), owner.len() + member.len())?;
        if previous.as_ref().is_some_and(|p| p >= &key) || !seen.insert(key.clone()) {
            return Err("Property presentation requires unique sorted evidence".into());
        }
        previous = Some(key.clone());
        if let Some(field) = field_inventory.get(&key) {
            if property["memberIndex"] != field["memberIndex"] {
                return Err("Property presentation index differs from unique field match".into());
            }
        } else {
            budget.record()?;
            if !property["memberIndex"].is_null() || rows(property, "declarations")?.is_empty() {
                return Err(
                    "Declaration-only presentation requires annotations and a null index".into(),
                );
            }
        }
        let member_row = if property["memberIndex"].is_null() {
            None
        } else {
            let index = property["memberIndex"]
                .as_u64()
                .ok_or("Invalid property member index")?;
            Some(
                *members
                    .get(&(owner.to_string(), index))
                    .ok_or("Missing property member presentation")?,
            )
        };
        let mut usable = BTreeSet::new();
        let mut opaque = false;
        for declaration in rows(property, "declarations")? {
            budget.record()?;
            let expression = validation::string(&declaration["expression"], false)?;
            budget.ordered(usable.len() + 1, expression.len())?;
            if declaration["status"] != status(expression) {
                return Err("Property presentation annotation status mismatch".into());
            }
            if declaration["status"] == "saved_shape" {
                usable.insert(expression);
            } else if declaration["status"] == "opaque_or_clipped" {
                opaque = true;
            } else {
                return Err("Unsupported property declaration status".into());
            }
        }
        let has_candidate = !rows(property, "candidateRelationshipIds")?.is_empty();
        let expression_bytes = usable.first().map_or(0, |s| s.len());
        budget.scan(
            member
                .len()
                .saturating_add(expression_bytes)
                .saturating_add(2048),
        )?;
        let (basis, type_label, label, explanation) = if usable.len() > 1
            || (!usable.is_empty() && opaque)
        {
            ("multiple", "Multiple saved annotations".to_string(), format!("{member}: MULTIPLE [declared annotations]"),
                "Multiple saved annotation expressions are retained without selecting one. Runtime type remains unknown.")
        } else if let Some(expression) = usable.first() {
            ("declared", (*expression).to_string(), format!("{member}: {expression} [declared]"),
                "Explicit saved class-body annotation shape, not a resolved or verified runtime type. Assignment class-callee candidates are separate evidence.")
        } else if opaque {
            ("opaque", "UNKNOWN".to_string(), format!("{member}: UNKNOWN [annotation unavailable]"),
                "An explicit saved annotation exists, but its shape is opaque, redacted or potentially clipped. Literal kind, contents and runtime type are unknown.")
        } else if has_candidate {
            ("candidate", "UNKNOWN".to_string(), format!("{member}: UNKNOWN [class-callee candidate]"),
                "A saved assignment references a known class callee. This is not a declared field type, proof of a unique occurrence, or proof of a constructed instance; runtime type remains unknown.")
        } else {
            let label = member_row
                .map(|i| validation::string(&presentation["members"][i]["label"], true))
                .transpose()?
                .unwrap_or(member);
            budget.scan(label.len())?;
            let label = label.to_string();
            ("unknown", "UNKNOWN".to_string(), label,
                "No supported saved class-body annotation or member-linked class-callee candidate is available. Missing evidence does not prove the source has no annotation; runtime type remains unknown.")
        };
        if let Some(i) = member_row {
            updates.push((i, label.clone()));
        }
        result.push(json!({"evidenceIndex":evidence_index,"entityId":owner,
            "memberIndex":property["memberIndex"],"memberName":member,"label":label,
            "typeLabel":type_label,"basis":basis,"explanation":explanation,"candidateLabel":CANDIDATE_LABEL}));
    }
    for key in field_inventory.keys() {
        budget.ordered(seen.len(), key.0.len() + key.1.len())?;
        if !seen.contains(key) {
            return Err("Property presentation omits an existing class field".into());
        }
    }
    output_size(&result)?;
    for (i, label) in updates {
        presentation["members"][i]["label"] = json!(label);
    }
    presentation["properties"] = json!(result);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(id: &str, kind: &str, symbol: &str, value: &str, line: usize, end_line: usize) -> Fact {
        Fact {
            id: id.into(),
            kind: kind.into(),
            path: "unit.py".into(),
            symbol: symbol.into(),
            value: value.into(),
            line,
            end_line,
        }
    }

    fn fixture() -> (Evidence, Value) {
        let evidence = Evidence {
            facts: vec![
                fact("module", "module", "unit", "unit", 1, 1),
                fact("owner", "class", "unit.Owner", "Owner", 2, 40),
                fact("target", "class", "unit.Item", "Item", 42, 45),
            ],
            ..Evidence::default()
        };
        let bundle = json!({"language":"python","files":[{"path":"unit.py"}],
            "entities":[
                {"id":"owner-id","kind":"class","symbol":"unit.Owner","source":source(&evidence.facts[1]),
                    "members":[{"kind":"field","name":"value","signature":"value: UNKNOWN","source":null}]},
                {"id":"target-id","kind":"class","symbol":"unit.Item","source":source(&evidence.facts[2]),"members":[]}],
            "calls":[],"relationships":[],"diagnostics":[]});
        (evidence, bundle)
    }

    fn annotate(evidence: &mut Evidence, id: &str, member: &str, expression: &str) {
        evidence.facts.push(fact(
            id,
            "attribute_annotation",
            &format!("unit.Owner.{member}"),
            expression,
            3,
            3,
        ));
    }

    fn relationship(id: &str, member: Value) -> Value {
        json!({"id":id,"kind":"class_callee","sourceId":"owner-id","targetId":"target-id",
            "targetSymbol":"unit.Item","memberName":member,"unresolvedReason":null,"sources":[]})
    }

    fn document(bundle: Value, evidence: Vec<Value>, relations: Vec<Value>) -> Value {
        json!({"bundle":bundle,"propertyTypeEvidence":evidence,"relationshipObservations":relations})
    }

    fn presentation(bundle: &Value) -> Value {
        json!({"members":bundle["entities"].as_array().unwrap().iter().flat_map(|e| {
            e["members"].as_array().unwrap().iter().enumerate().map(move |(i,m)| {
                json!({"entityId":e["id"],"memberIndex":i,"label":m["signature"],
                    "callableId":null,"relationshipIds":["preserved"]})
            })
        }).collect::<Vec<_>>()})
    }

    #[test]
    fn primitives_generics_union_and_opaque_declaration_only_shapes_are_preserved() {
        let (mut e, b) = fixture();
        for (name, expression) in [
            ("a", "str"),
            ("b", "int"),
            ("c", "bool"),
            ("d", "list[Item]"),
            ("e", "Left BitOr Right"),
            ("f", "Item BitOr <literal>"),
            ("g", "<literal>"),
            ("h", "<Lambda>"),
            ("i", "..."),
        ] {
            annotate(&mut e, name, name, expression);
        }
        let result = derive(&e, &b, &[]).unwrap();
        assert_eq!(result.len(), 10);
        for row in &result[..9] {
            assert!(row["memberIndex"].is_null());
            assert_eq!(row.as_object().unwrap().len(), 5);
            let declaration = &row["declarations"][0];
            assert_eq!(declaration.as_object().unwrap().len(), 4);
            let f = e
                .facts
                .iter()
                .find(|f| Some(f.id.as_str()) == declaration["annotationFactId"].as_str())
                .unwrap();
            assert_eq!(declaration["expression"], f.value);
            assert_eq!(declaration["status"], status(&f.value));
            assert_eq!(declaration["sources"].as_array().unwrap().len(), 3);
        }
        validate(&document(b, result, vec![])).unwrap();
        assert_eq!(status(&"T".repeat(508)), "saved_shape");
        assert_eq!(status(&"T".repeat(509)), "opaque_or_clipped");
        assert_eq!(status(&"T".repeat(510)), "opaque_or_clipped");
        assert_eq!(status(&"T".repeat(511)), "opaque_or_clipped");
        assert_eq!(status(&"T".repeat(512)), "opaque_or_clipped");
    }

    #[test]
    fn saved_unicode_member_names_and_nonidentifier_module_names_roundtrip() {
        for (module, path) in [
            ("unit", "unit.py"),
            ("0001_initial", "0001_initial.py"),
            ("my-script", "my-script.py"),
            ("migrations.0001_initial", "migrations/0001_initial.py"),
        ] {
            let (mut e, mut b) = fixture();
            let matched = "a\u{b7}b";
            let annotation_only = "c\u{b7}d";
            b["entities"][0]["members"][0]["name"] = json!(matched);
            annotate(&mut e, "matched-ann", matched, "str");
            annotate(&mut e, "only-ann", annotation_only, "list[str]");
            for fact in &mut e.facts {
                fact.path = path.to_string();
                let suffix = fact.symbol.strip_prefix("unit").unwrap();
                fact.symbol = format!("{module}{suffix}");
                if fact.kind == "module" {
                    fact.value = module.to_string();
                }
            }
            b["files"][0]["path"] = json!(path);
            for entity in b["entities"].as_array_mut().unwrap() {
                let fact = e
                    .facts
                    .iter()
                    .find(|f| Some(f.id.as_str()) == entity["source"]["factId"].as_str())
                    .unwrap();
                entity["source"] = source(fact);
                entity["symbol"] = json!(fact.symbol);
            }
            let result = derive(&e, &b, &[]).unwrap();
            assert_eq!(result.len(), 2, "{module}");
            assert_eq!(result[0]["memberName"], matched);
            assert_eq!(result[0]["memberIndex"], 0);
            assert_eq!(result[1]["memberName"], annotation_only);
            assert!(result[1]["memberIndex"].is_null());
            let portable = document(b.clone(), result.clone(), vec![]);
            let bytes = serde_json::to_vec(&portable).unwrap();
            let decoded: Value = serde_json::from_slice(&bytes).unwrap();
            validate(&decoded).unwrap();
            assert_eq!(decoded, portable);
            let mut p = presentation(&b);
            present(&b, &result, &mut p).unwrap();
            assert_eq!(
                p["members"][0]["label"],
                format!("{matched}: str [declared]")
            );
            assert_eq!(
                p["properties"][1]["label"],
                format!("{annotation_only}: list[str] [declared]")
            );
        }
    }

    #[test]
    fn utf8_clipping_boundaries_are_opaque_for_fields_and_annotation_only_properties() {
        let mut expressions: Vec<String> = (508..=512).map(|n| "T".repeat(n)).collect();
        for (prefix_bytes, suffix) in [(509, "\u{10000}"), (510, "\u{4e00}"), (511, "\u{e9}")] {
            let full = format!("{}{suffix}", "T".repeat(prefix_bytes));
            let bytes = &full.as_bytes()[..512];
            let valid_bytes = std::str::from_utf8(bytes).unwrap_err().valid_up_to();
            let saved = std::str::from_utf8(&bytes[..valid_bytes])
                .unwrap()
                .to_string();
            assert_eq!(saved.len(), prefix_bytes);
            expressions.push(saved);
        }
        for expression in expressions {
            let (mut e, b) = fixture();
            annotate(&mut e, "field-ann", "value", &expression);
            annotate(&mut e, "only-ann", "only", &expression);
            let result = derive(&e, &b, &[]).unwrap();
            assert_eq!(result.len(), 2);
            assert!(result[0]["memberIndex"].is_null());
            assert_eq!(result[1]["memberIndex"], 0);
            let opaque = expression.len() >= 509;
            let expected_status = if opaque {
                "opaque_or_clipped"
            } else {
                "saved_shape"
            };
            for property in &result {
                assert_eq!(property["declarations"][0]["expression"], expression);
                assert_eq!(property["declarations"][0]["status"], expected_status);
            }
            let portable = document(b.clone(), result.clone(), vec![]);
            let decoded: Value =
                serde_json::from_slice(&serde_json::to_vec(&portable).unwrap()).unwrap();
            validate(&decoded).unwrap();
            let mut p = presentation(&b);
            present(&b, &result, &mut p).unwrap();
            for property in p["properties"].as_array().unwrap() {
                assert_eq!(
                    property["basis"],
                    if opaque { "opaque" } else { "declared" }
                );
                assert_eq!(
                    property["typeLabel"],
                    if opaque {
                        "UNKNOWN"
                    } else {
                        expression.as_str()
                    }
                );
            }
            if opaque {
                assert_eq!(
                    p["members"][0]["label"],
                    "value: UNKNOWN [annotation unavailable]"
                );
                let mut forged = portable;
                forged["propertyTypeEvidence"][0]["declarations"][0]["status"] =
                    json!("saved_shape");
                assert!(validate(&forged).is_err());
                assert!(present(
                    &b,
                    forged["propertyTypeEvidence"].as_array().unwrap(),
                    &mut p
                )
                .is_err());
            }
        }
    }

    #[test]
    fn exact_field_association_duplicate_names_and_no_bundle_mutation() {
        let (mut e, mut b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        let before = b.clone();
        let relation = relationship("candidate", json!("value"));
        let result = derive(&e, &b, std::slice::from_ref(&relation)).unwrap();
        assert_eq!(b, before);
        assert_eq!(result[0]["memberIndex"], 0);
        assert_eq!(result[0]["candidateRelationshipIds"], json!(["candidate"]));
        b["entities"][0]["members"]
            .as_array_mut()
            .unwrap()
            .push(before["entities"][0]["members"][0].clone());
        let result = derive(&e, &b, std::slice::from_ref(&relation)).unwrap();
        assert_eq!(result.len(), 1);
        assert!(result[0]["memberIndex"].is_null());
        assert_eq!(result[0]["declarations"].as_array().unwrap().len(), 1);
        assert_eq!(result[0]["candidateRelationshipIds"], json!([]));
        let mut p = presentation(&b);
        let original_members = p["members"].clone();
        present(&b, &result, &mut p).unwrap();
        assert_eq!(p["members"], original_members);
        assert_eq!(p["properties"][0]["basis"], "declared");
        validate(&document(b, result, vec![relation])).unwrap();
    }

    #[test]
    fn presentation_bases_preserve_all_declarations_and_other_member_fields() {
        for (expressions, expected_basis, expected_label) in [
            (vec!["str"], "declared", "value: str [declared]"),
            (vec!["str", "str"], "declared", "value: str [declared]"),
            (
                vec!["str", "int"],
                "multiple",
                "value: MULTIPLE [declared annotations]",
            ),
            (
                vec!["str", "<literal>"],
                "multiple",
                "value: MULTIPLE [declared annotations]",
            ),
            (
                vec!["<literal>", "..."],
                "opaque",
                "value: UNKNOWN [annotation unavailable]",
            ),
            (vec![], "unknown", "value: UNKNOWN"),
        ] {
            let (mut e, b) = fixture();
            for (i, expression) in expressions.iter().enumerate() {
                annotate(&mut e, &format!("ann-{i}"), "value", expression);
            }
            let result = derive(&e, &b, &[]).unwrap();
            assert_eq!(
                result[0]["declarations"].as_array().unwrap().len(),
                expressions.len()
            );
            validate(&document(b.clone(), result.clone(), vec![])).unwrap();
            let mut p = presentation(&b);
            let original = p["members"][0].clone();
            present(&b, &result, &mut p).unwrap();
            assert_eq!(p["properties"][0]["basis"], expected_basis);
            assert_eq!(p["properties"][0]["label"], expected_label);
            assert_eq!(p["properties"][0]["candidateLabel"], CANDIDATE_LABEL);
            assert_eq!(p["properties"][0].as_object().unwrap().len(), 9);
            let mut expected = original;
            expected["label"] = json!(expected_label);
            assert_eq!(p["members"][0], expected);
        }
    }

    #[test]
    fn candidates_are_not_declared_types_and_require_exact_existing_unique_field() {
        let (mut e, b) = fixture();
        annotate(&mut e, "ann", "only_annotation", "Item");
        let mut relations = vec![
            relationship("z", json!("value")),
            relationship("a", json!("value")),
            relationship("generic", Value::Null),
            relationship("annotation-only", json!("only_annotation")),
            relationship("other", json!("other")),
        ];
        let mut unresolved = relationship("unresolved", json!("value"));
        unresolved["targetId"] = Value::Null;
        relations.push(unresolved);
        let mut wrong_kind = relationship("parameter", json!("value"));
        wrong_kind["kind"] = json!("parameter_type");
        relations.push(wrong_kind);
        let result = derive(&e, &b, &relations).unwrap();
        assert_eq!(result[0]["candidateRelationshipIds"], json!([]));
        assert_eq!(result[1]["candidateRelationshipIds"], json!(["a", "z"]));
        assert_eq!(result[1]["declarations"], json!([]));
        validate(&document(b.clone(), result.clone(), relations)).unwrap();
        let mut p = presentation(&b);
        present(&b, &result, &mut p).unwrap();
        assert_eq!(p["properties"][1]["basis"], "candidate");
        assert_eq!(p["properties"][1]["typeLabel"], "UNKNOWN");
        assert_eq!(
            p["members"][0]["label"],
            "value: UNKNOWN [class-callee candidate]"
        );
    }

    #[test]
    fn only_direct_unique_class_owned_annotation_facts_are_supported() {
        let (mut e, b) = fixture();
        annotate(&mut e, "valid", "value", "list[str]");
        e.facts.extend([
            fact(
                "parameter",
                "parameter_annotation",
                "unit.Owner.run.arg",
                "str",
                5,
                5,
            ),
            fact(
                "binding",
                "binding",
                "unit.Owner.run",
                r#"{"target":"self.field","source":"Item()"}"#,
                6,
                6,
            ),
            fact(
                "local",
                "attribute_annotation",
                "unit.Owner.run.local",
                "str",
                7,
                7,
            ),
            fact(
                "outside",
                "attribute_annotation",
                "unit.Owner.outside",
                "str",
                41,
                41,
            ),
        ]);
        let mut wrong_path = fact(
            "path",
            "attribute_annotation",
            "unit.Owner.path",
            "str",
            3,
            3,
        );
        wrong_path.path = "other.py".into();
        e.facts.push(wrong_path);
        let result = derive(&e, &b, &[]).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0]["declarations"].as_array().unwrap().len(), 1);
        e.facts
            .push(fact("collision", "function", "unit.Owner", "Owner", 2, 40));
        assert_eq!(derive(&e, &b, &[]).unwrap()[0]["declarations"], json!([]));
    }

    #[test]
    fn nested_classes_require_class_only_contained_unique_owner_chain() {
        let (mut e, mut b) = fixture();
        let inner = fact("inner", "class", "unit.Owner.Inner", "Inner", 10, 20);
        b["entities"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"inner-id","kind":"class",
            "symbol":inner.symbol,"source":source(&inner),"members":[]}));
        e.facts.push(inner);
        e.facts.push(fact(
            "ann",
            "attribute_annotation",
            "unit.Owner.Inner.value",
            "str",
            12,
            12,
        ));
        let result = derive(&e, &b, &[]).unwrap();
        assert_eq!(result[0]["entityId"], "inner-id");
        assert_eq!(
            result[0]["declarations"][0]["sources"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
        validate(&document(b.clone(), result, vec![])).unwrap();
        e.facts.iter_mut().find(|f| f.id == "owner").unwrap().kind = "function".into();
        b["entities"].as_array_mut().unwrap().remove(0);
        assert!(derive(&e, &b, &[]).unwrap().is_empty());
    }

    #[test]
    fn ordering_is_independent_of_facts_entities_and_relationships() {
        let (mut e, mut b) = fixture();
        annotate(&mut e, "z", "value", "str");
        annotate(&mut e, "a", "value", "int");
        annotate(&mut e, "new", "new", "list[str]");
        let mut relations = vec![
            relationship("z", json!("value")),
            relationship("a", json!("value")),
        ];
        let expected = derive(&e, &b, &relations).unwrap();
        e.facts.reverse();
        b["entities"].as_array_mut().unwrap().reverse();
        relations.reverse();
        assert_eq!(derive(&e, &b, &relations).unwrap(), expected);
    }

    #[test]
    fn ambiguous_modules_and_classes_abstain_but_bad_authoritative_sources_error() {
        for kind in ["module", "class", "function"] {
            let (mut e, b) = fixture();
            annotate(&mut e, "ann", "value", "str");
            let collision = if kind == "module" {
                fact("collision", "module", "unit", "unit", 1, 1)
            } else {
                fact("collision", kind, "unit.Owner", "Owner", 2, 40)
            };
            e.facts.push(collision);
            assert_eq!(derive(&e, &b, &[]).unwrap()[0]["declarations"], json!([]));
        }
        let (mut e, mut b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        b["entities"][0]["source"]["endLine"] = json!(39);
        assert!(derive(&e, &b, &[]).is_err());
        let (mut e, b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        let mut other_module = fact("other-module", "module", "unit", "unit", 1, 1);
        other_module.path = "other.py".into();
        e.facts.push(other_module);
        assert_eq!(derive(&e, &b, &[]).unwrap()[0]["declarations"], json!([]));
    }

    #[test]
    fn method_name_collisions_keep_indices_null_candidates_empty_and_members_unchanged() {
        let (mut e, mut b) = fixture();
        b["entities"][0]["members"].as_array_mut().unwrap().insert(
            0,
            json!({"kind":"method","name":"value","signature":"value()","source":null}),
        );
        annotate(&mut e, "ann", "value", "str");
        let relations = vec![relationship("candidate", json!("value"))];
        for _ in 0..2 {
            let result = derive(&e, &b, &relations).unwrap();
            assert_eq!(result.len(), 1);
            assert!(result[0]["memberIndex"].is_null());
            assert_eq!(result[0]["candidateRelationshipIds"], json!([]));
            assert_eq!(result[0]["declarations"].as_array().unwrap().len(), 1);
            validate(&document(b.clone(), result.clone(), relations.clone())).unwrap();
            let mut p = presentation(&b);
            let original_members = p["members"].clone();
            present(&b, &result, &mut p).unwrap();
            assert_eq!(p["members"], original_members);
            assert_eq!(p["properties"][0]["basis"], "declared");
            assert_eq!(p["properties"][0]["typeLabel"], "str");
            let before = p.clone();
            let mut invalid = result;
            invalid[0]["memberIndex"] = json!(0);
            assert!(validate(&document(b.clone(), invalid.clone(), relations.clone())).is_err());
            assert!(present(&b, &invalid, &mut p).is_err());
            assert_eq!(p, before);
            b["entities"][0]["members"]
                .as_array_mut()
                .unwrap()
                .reverse();
        }
    }

    #[test]
    fn portable_expression_consistency_is_not_saved_fact_authentication() {
        let (mut e, b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        let result = derive(&e, &b, &[]).unwrap();
        let mut portable = document(b.clone(), result.clone(), vec![]);
        portable["propertyTypeEvidence"][0]["declarations"][0]["expression"] = json!("int");
        // A portable reader has citations, not the annotation fact's saved value.
        validate(&portable).unwrap();
        assert_ne!(
            portable["propertyTypeEvidence"],
            json!(derive(&e, &b, &[]).unwrap())
        );
    }

    #[test]
    fn portable_rejects_bad_fields_order_links_candidates_and_annotation_proofs() {
        let (mut e, b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        annotate(&mut e, "other-ann", "new", "int");
        let relations = vec![relationship("candidate", json!("value"))];
        let result = derive(&e, &b, &relations).unwrap();
        let valid = document(b, result, relations);
        validate(&valid).unwrap();
        for mutation in [
            "extra",
            "missing-field",
            "index",
            "name",
            "status",
            "annotation-id",
            "no-class",
            "outside",
            "conflict",
            "candidate",
            "missing-candidate",
            "order",
            "duplicate-annotation",
            "declaration-extra",
        ] {
            let mut invalid = valid.clone();
            match mutation {
                "extra" => invalid["propertyTypeEvidence"][0]["extra"] = Value::Null,
                "missing-field" => {
                    invalid["propertyTypeEvidence"]
                        .as_array_mut()
                        .unwrap()
                        .pop();
                }
                "index" => invalid["propertyTypeEvidence"][1]["memberIndex"] = Value::Null,
                "name" => invalid["propertyTypeEvidence"][1]["memberName"] = json!("other"),
                "status" => {
                    invalid["propertyTypeEvidence"][0]["declarations"][0]["status"] =
                        json!("opaque_or_clipped")
                }
                "annotation-id" => {
                    invalid["propertyTypeEvidence"][0]["declarations"][0]["annotationFactId"] =
                        json!("missing")
                }
                "no-class" => {
                    invalid["propertyTypeEvidence"][0]["declarations"][0]["sources"]
                        .as_array_mut()
                        .unwrap()
                        .pop();
                }
                "outside" => {
                    invalid["propertyTypeEvidence"][0]["declarations"][0]["sources"][2]["endLine"] =
                        json!(100)
                }
                "conflict" => {
                    invalid["propertyTypeEvidence"][0]["declarations"][0]["sources"][1]["endLine"] =
                        json!(39)
                }
                "candidate" => {
                    invalid["propertyTypeEvidence"][0]["candidateRelationshipIds"] =
                        json!(["candidate"])
                }
                "missing-candidate" => {
                    invalid["propertyTypeEvidence"][1]["candidateRelationshipIds"] = json!([])
                }
                "order" => invalid["propertyTypeEvidence"]
                    .as_array_mut()
                    .unwrap()
                    .reverse(),
                "duplicate-annotation" => {
                    let d = invalid["propertyTypeEvidence"][0]["declarations"][0].clone();
                    invalid["propertyTypeEvidence"][1]["declarations"] = json!([d]);
                }
                _ => invalid["propertyTypeEvidence"][0]["declarations"][0]["extra"] = Value::Null,
            }
            assert!(validate(&invalid).is_err(), "{mutation}");
        }
    }

    #[test]
    fn global_citation_consistency_includes_calls_and_relationships() {
        let (mut e, mut b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        let result = derive(&e, &b, &[]).unwrap();
        b["calls"] = json!([{"source":{"factId":"ann","path":"unit.py","line":4,"endLine":4}}]);
        assert!(validate(&document(b.clone(), result.clone(), vec![])).is_err());
        b["calls"] = json!([]);
        b["relationships"] = json!([{"id":"legacy","sources":[{"factId":"ann","path":"unit.py","line":4,"endLine":4}]}]);
        assert!(validate(&document(b, result, vec![])).is_err());
    }

    #[test]
    fn javascript_is_empty_and_member_labels_are_unchanged() {
        let (e, mut b) = fixture();
        b["language"] = json!("javascript-typescript");
        assert!(derive(&e, &b, &[]).unwrap().is_empty());
        let mut p = presentation(&b);
        let before = p["members"].clone();
        present(&b, &[], &mut p).unwrap();
        assert_eq!(p["properties"], json!([]));
        assert_eq!(p["members"], before);
        validate(&document(b.clone(), vec![], vec![])).unwrap();
        assert!(validate(&document(b, vec![json!({})], vec![])).is_err());
    }

    #[test]
    fn work_widths_use_rounded_64_byte_units_without_readmitting_copies() {
        let mut budget = Budget::default();
        budget.string(&"x".repeat(64)).unwrap();
        assert_eq!(budget.strings, 64);
        assert_eq!(budget.work, 2);
        budget.scan(65).unwrap();
        assert_eq!(budget.strings, 64);
        assert_eq!(budget.work, 5);
        budget.ordered(16, 65).unwrap();
        assert_eq!(budget.work, 23); // (log2(16) + 2) * (1 + ceil(65/64)).
        budget.sort(16, 65).unwrap();
        assert_eq!(budget.work, 311);
        let mut exhausted = Budget {
            work: MAX_WORK - 1,
            ..Budget::default()
        };
        assert!(exhausted.scan(64).is_err());
        let mut exhausted = Budget {
            work: MAX_WORK - 1,
            ..Budget::default()
        };
        assert!(exhausted.ordered(1, 64).is_err());
    }

    #[test]
    fn fifty_thousand_unrelated_saved_calls_fit_work_and_string_admission() {
        let (mut e, mut b) = fixture();
        annotate(&mut e, "ann", "value", "list[str]");
        let relations = vec![relationship("candidate", json!("value"))];
        let expected = derive(&e, &b, &relations).unwrap();
        let path =
            "synthetic/sources/application/workflows/handlers/process_records_with_context.py";
        let symbol = "synthetic.worker.process_records_with_application_context_and_metadata";
        let expression = "synthetic.adapters.client.submit_payload(<literal>, context=<literal>)";
        e.files.push(crate::analysis::SourceFile {
            path: path.into(),
            sha256: "0".repeat(64),
        });
        b["files"]
            .as_array_mut()
            .unwrap()
            .push(json!({"path":path,"sha256":"0".repeat(64)}));
        let mut module = fact(
            "synthetic-module",
            "module",
            "synthetic.worker",
            "synthetic.worker",
            1,
            1,
        );
        module.path = path.into();
        e.facts.push(module);
        let mut function = fact(
            "synthetic-function",
            "function",
            symbol,
            "process_records_with_application_context_and_metadata",
            2,
            50_002,
        );
        function.path = path.into();
        e.facts.push(function);
        let mut calls = Vec::new();
        let mut fact_bytes = 0usize;
        for i in 0..50_000 {
            let mut call = fact(
                &format!("fact_{i:064x}"),
                "call",
                symbol,
                expression,
                i + 3,
                i + 3,
            );
            call.path = path.into();
            fact_bytes += call.id.len()
                + call.kind.len()
                + call.path.len()
                + call.symbol.len()
                + call.value.len();
            if i < 20_000 {
                calls.push(json!({"id":format!("call_{i:064x}"),"ownerId":null,
                    "expression":expression,"source":source(&call)}));
            }
            e.facts.push(call);
        }
        assert!(fact_bytes > 10 * 1024 * 1024 && fact_bytes < 20 * 1024 * 1024);
        b["calls"] = json!(calls);
        let mut admission = Budget::default();
        admission.value(&b, 0).unwrap();
        assert!(admission.strings > 5 * 1024 * 1024);
        for fact in &e.facts {
            for s in [&fact.id, &fact.kind, &fact.path, &fact.symbol, &fact.value] {
                admission.string(s).unwrap();
            }
        }
        assert!(admission.strings < MAX_BYTES);
        assert!(admission.work < MAX_WORK);
        let actual = derive(&e, &b, &relations).unwrap();
        assert_eq!(actual, expected);
        let portable = document(b.clone(), actual.clone(), relations);
        validate(&portable).unwrap();
        let mut p = presentation(&b);
        present(&b, &actual, &mut p).unwrap();
        assert_eq!(p["properties"].as_array().unwrap().len(), 1);
        assert_eq!(p["properties"][0]["basis"], "declared");
    }

    #[test]
    fn resource_boundaries_fail_without_truncation() {
        let mut budget = Budget {
            work: MAX_WORK,
            ..Budget::default()
        };
        assert!(budget.charge(1).is_err());
        let mut budget = Budget {
            records: MAX_RECORDS,
            ..Budget::default()
        };
        assert!(budget.record().is_err());
        let mut budget = Budget {
            strings: MAX_BYTES,
            ..Budget::default()
        };
        assert!(budget.string("x").is_err());
        assert!(Budget::default().value(&Value::Null, 65).is_err());
        let (mut e, b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        annotate(&mut e, "ann", "value", "str");
        assert!(derive(&e, &b, &[]).is_err());
        let mut oversized = b;
        oversized["diagnostics"] = json!(vec![Value::Null; MAX_INPUT]);
        assert!(derive(&Evidence::default(), &oversized, &[]).is_err());
    }

    #[test]
    fn declaration_citation_and_ownership_depth_overflow_are_errors() {
        let (mut e, b) = fixture();
        annotate(&mut e, "ann", "value", "str");
        let result = derive(&e, &b, &[]).unwrap();
        let mut portable = document(b, result, vec![]);
        let citation = portable["propertyTypeEvidence"][0]["declarations"][0]["sources"][0].clone();
        portable["propertyTypeEvidence"][0]["declarations"][0]["sources"] =
            json!(vec![citation; 33]);
        assert!(validate(&portable).is_err());

        let (mut e, mut b) = fixture();
        let mut symbol = "unit.Owner".to_string();
        for n in 0..31 {
            symbol.push_str(".Inner");
            let inner = fact(&format!("inner-{n}"), "class", &symbol, "Inner", 3, 39);
            e.facts.push(inner);
        }
        let inner = e.facts.last().unwrap();
        b["entities"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"inner-id","kind":"class",
            "symbol":inner.symbol,"source":source(inner),"members":[]}));
        assert!(derive(&e, &b, &[]).is_err());
    }

    #[test]
    fn serialized_output_limit_is_streamed_without_a_large_fixture_allocation() {
        struct Oversized;
        impl serde::Serialize for Oversized {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeSeq;
                let count = MAX_BYTES / 1024 + 1;
                let mut seq = serializer.serialize_seq(Some(count))?;
                let chunk = "x".repeat(1024);
                for _ in 0..count {
                    seq.serialize_element(&chunk)?;
                }
                seq.end()
            }
        }
        assert!(output_size(&Oversized).is_err());
    }
}
