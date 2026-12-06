//! Pure projection of saved evidence and the existing grounded class UML model.
use crate::analysis::{Evidence, Fact, Language};
use crate::catalog::{Catalog, Kind};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const MAX_BYTES: usize = 16 * 1024 * 1024;
const MAX_ITEMS: usize = 100_000;
#[cfg(test)]
thread_local! {
    pub(crate) static STRUCTURAL_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
const LIMIT: &str =
    "explorer bundle exceeds the aggregate 16 MiB JSON limit; nothing was truncated";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Bundle {
    pub schema_version: &'static str,
    pub exporter_version: &'static str,
    pub project_name: String,
    pub snapshot_id: String,
    pub extractor_version: String,
    pub language: &'static str,
    pub complete: bool,
    pub warnings: Vec<String>,
    pub files: Vec<File>,
    pub entities: Vec<Entity>,
    pub calls: Vec<Call>,
    pub relationships: Vec<Relationship>,
    pub diagrams: Vec<Diagram>,
    pub diagnostics: Vec<Diagnostic>,
    pub coverage: Coverage,
}

#[derive(Debug, Serialize)]
pub(crate) struct File {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Source {
    pub fact_id: String,
    pub path: String,
    pub line: usize,
    pub end_line: usize,
}

impl From<&Fact> for Source {
    fn from(fact: &Fact) -> Self {
        Self {
            fact_id: fact.id.clone(),
            path: fact.path.clone(),
            line: fact.line,
            end_line: fact.end_line,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entity {
    pub id: String,
    pub kind: &'static str,
    pub name: String,
    pub symbol: String,
    pub source: Source,
    pub role: Option<String>,
    pub owner_id: Option<String>,
    pub catalog_id: Option<String>,
    pub diagram_ids: Vec<String>,
    pub members: Vec<Member>,
    pub http_method: Option<String>,
    pub route_path: Option<String>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(crate) struct Member {
    pub name: String,
    pub kind: &'static str,
    pub signature: String,
    pub source: Option<Source>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Call {
    pub id: String,
    pub owner_id: Option<String>,
    pub expression: String,
    pub source: Source,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Relationship {
    pub id: String,
    pub source_id: String,
    pub target_id: Option<String>,
    pub kind: String,
    pub label: String,
    pub sources: Vec<Source>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Diagram {
    pub id: String,
    pub title: String,
    pub kind: &'static str,
    pub entity_ids: Vec<String>,
    pub mermaid: String,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(crate) struct Diagnostic {
    pub code: String,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct Coverage {
    pub classes: usize,
    pub callables: usize,
    pub apis: usize,
    pub modules: usize,
    pub calls: usize,
    pub relationships: usize,
    pub diagrams: usize,
}

// Stream size accounting avoids a second, potentially oversized JSON allocation.
#[derive(Default)]
struct Budget(usize);

impl std::io::Write for Budget {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.saturating_add(bytes.len());
        if self.0 > MAX_BYTES {
            return Err(std::io::Error::other(LIMIT));
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Budget {
    fn add(&mut self, value: &impl Serialize) -> Result<(), String> {
        serde_json::to_writer(self, value).map_err(|e| e.to_string())
    }
}

fn path_valid(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|p| !matches!(p, "" | "." | ".."))
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("class UML model is missing string field {key}"))
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], String> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("class UML model is missing array field {key}"))
}

fn sources(value: &Value, facts: &BTreeMap<&str, &Fact>) -> Result<Vec<Source>, String> {
    let mut sources = array(value, "sourceFactIds")?
        .iter()
        .map(|id| {
            id.as_str()
                .and_then(|id| facts.get(id))
                .map(|fact| Source::from(*fact))
                .ok_or_else(|| "class UML model references a missing source fact".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    sources.sort();
    sources.dedup();
    Ok(sources)
}

fn member_source(
    member: &Value,
    kind: &str,
    class: &Fact,
    facts: &BTreeMap<&str, &Fact>,
) -> Result<Option<Source>, String> {
    let ids = array(member, "sourceFactIds")?;
    let symbol = text(member, "symbol")?;
    let name = text(member, "name")?;
    let within = |fact: &Fact| {
        fact.path == class.path && class.line <= fact.line && fact.end_line <= class.end_line
    };
    let declaration = member["signature"]["declarationFactId"].as_str();
    let mut explicit = None;
    let mut candidates = BTreeMap::new();
    for id in ids {
        let fact = id
            .as_str()
            .and_then(|id| facts.get(id))
            .copied()
            .ok_or("class UML member references a missing source fact")?;
        if !within(fact) {
            continue;
        }
        if kind == "method" {
            if matches!(fact.kind.as_str(), "function" | "async_function") && fact.symbol == symbol
            {
                if Some(fact.id.as_str()) == declaration {
                    explicit = Some(fact);
                }
                candidates.insert(fact.id.as_str(), fact);
            }
        } else {
            // These are member/assignment observations, not their enclosing
            // class, constructor, module or declaration-ownership proof records.
            let observed = match fact.kind.as_str() {
                "js_member"
                | "js_constructor_field"
                | "js_class_relation"
                | "binding"
                | "binding_invalidation" => {
                    let value: Value = serde_json::from_str(&fact.value)
                        .map_err(|_| "invalid grounded member observation")?;
                    match fact.kind.as_str() {
                        "js_member" => {
                            value["memberKind"] == "field"
                                && value["name"] == name
                                && value["ownerFactId"] == class.id
                                && value["static"] == member["static"]
                        }
                        "js_constructor_field" => {
                            value["classFactId"] == class.id && value["memberName"] == name
                        }
                        "js_class_relation" => {
                            value["relationship"] == "stores_parameter"
                                && value["classFactId"] == class.id
                                && value["memberName"] == name
                        }
                        _ => value["target"].as_str().is_some_and(|target| {
                            target
                                .strip_prefix("self.")
                                .or_else(|| target.strip_prefix("cls."))
                                == Some(name)
                        }),
                    }
                }
                _ => false,
            };
            if observed {
                candidates.insert(fact.id.as_str(), fact);
            }
        }
    }
    Ok(explicit
        .or_else(|| (candidates.len() == 1).then(|| *candidates.values().next().unwrap()))
        .map(Source::from))
}

// Mirror the import contract over typed DTOs, without serializing another JSON
// tree. Strings are Unicode scalars in Rust; the reader additionally rejects lone
// UTF-16 surrogates. This fixed DTO shape is shallower than its 64-level cap.
fn validate_contract(bundle: &Bundle) -> Result<(), String> {
    fn count(length: usize, max: usize, field: &str) -> Result<(), String> {
        if length > max {
            return Err(format!("explorer reader contract: {field} exceeds {max}"));
        }
        Ok(())
    }
    fn string(value: &str, max: usize, empty: bool, field: &str) -> Result<(), String> {
        if (!empty && value.is_empty()) || value.encode_utf16().count() > max
            || value.chars().any(|c| matches!(c, '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}'))
        {
            return Err(format!("explorer reader contract: unsupported {field} text or length (maximum {max} UTF-16 units)"));
        }
        Ok(())
    }
    fn id(value: &str) -> Result<(), String> {
        string(value, 4096, false, "ID")
    }
    fn path(value: &str, empty: bool) -> Result<(), String> {
        string(value, 4096, empty, "path")?;
        if !(path_valid(value) || empty && value.is_empty()) {
            return Err("explorer reader contract: unsafe source path".into());
        }
        Ok(())
    }
    fn source(value: &Source, paths: &BTreeSet<&str>) -> Result<(), String> {
        id(&value.fact_id)?;
        path(&value.path, false)?;
        if value.line == 0
            || value.end_line < value.line
            || value.end_line > 2_147_483_647
            || !paths.contains(value.path.as_str())
        {
            return Err(
                "explorer reader contract: source range or file reference is unsupported".into(),
            );
        }
        Ok(())
    }
    fn reference(value: &str, entities: &BTreeMap<&str, &Entity>) -> Result<(), String> {
        id(value)?;
        if !entities.contains_key(value) {
            return Err("explorer reader contract: unknown entity reference".into());
        }
        Ok(())
    }
    for (value, field) in [
        (&bundle.project_name, "projectName"),
        (&bundle.snapshot_id, "snapshotId"),
        (&bundle.extractor_version, "extractorVersion"),
    ] {
        string(value, 4096, false, field)?;
    }
    if bundle.schema_version != "ideomancer.explorer.v1"
        || bundle.exporter_version != "explorer-1"
        || !matches!(bundle.language, "python" | "javascript-typescript")
    {
        return Err("explorer reader contract: unsupported root metadata".into());
    }
    for (length, max, field) in [
        (bundle.files.len(), MAX_ITEMS, "files"),
        (bundle.entities.len(), MAX_ITEMS, "entities"),
        (bundle.calls.len(), MAX_ITEMS, "calls"),
        (bundle.relationships.len(), MAX_ITEMS, "relationships"),
        (bundle.diagrams.len(), 128, "diagrams"),
        (bundle.diagnostics.len(), MAX_ITEMS, "diagnostics"),
        (bundle.warnings.len(), MAX_ITEMS, "warnings"),
    ] {
        count(length, max, field)?;
    }
    let mut paths = BTreeSet::new();
    for file in &bundle.files {
        path(&file.path, false)?;
        if !paths.insert(file.path.as_str())
            || file.sha256.len() != 64
            || !file.sha256.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("explorer reader contract: duplicate file or invalid SHA-256".into());
        }
    }
    let entities: BTreeMap<_, _> = bundle.entities.iter().map(|e| (e.id.as_str(), e)).collect();
    let diagrams: BTreeSet<_> = bundle.diagrams.iter().map(|d| d.id.as_str()).collect();
    if entities.len() != bundle.entities.len() || diagrams.len() != bundle.diagrams.len() {
        return Err("explorer reader contract: duplicate entity or diagram ID".into());
    }
    let mut members = 0usize;
    let mut counts = [0usize; 4];
    for entity in &bundle.entities {
        id(&entity.id)?;
        counts[match entity.kind {
            "class" => 0,
            "callable" => 1,
            "api" => 2,
            "module" => 3,
            _ => return Err("explorer reader contract: unsupported entity kind".into()),
        }] += 1;
        string(&entity.name, MAX_BYTES, true, "entity name")?;
        string(&entity.symbol, MAX_BYTES, true, "entity symbol")?;
        source(&entity.source, &paths)?;
        for value in [&entity.role, &entity.http_method, &entity.route_path]
            .into_iter()
            .flatten()
        {
            string(value, MAX_BYTES, true, "entity metadata")?;
        }
        if let Some(owner) = &entity.owner_id {
            reference(owner, &entities)?;
        }
        if let Some(catalog) = &entity.catalog_id {
            id(catalog)?;
        }
        count(entity.diagram_ids.len(), 128, "entity diagrams")?;
        let mut seen = BTreeSet::new();
        for diagram in &entity.diagram_ids {
            id(diagram)?;
            if !diagrams.contains(diagram.as_str()) || !seen.insert(diagram) {
                return Err(
                    "explorer reader contract: unknown or duplicate diagram reference".into(),
                );
            }
        }
        members = members.saturating_add(entity.members.len());
        count(members, MAX_ITEMS, "total members")?;
        for member in &entity.members {
            string(&member.name, MAX_BYTES, true, "member name")?;
            string(&member.signature, MAX_BYTES, true, "member signature")?;
            if !matches!(member.kind, "method" | "field") {
                return Err("explorer reader contract: unsupported member kind".into());
            }
            if let Some(citation) = &member.source {
                source(citation, &paths)?;
            }
        }
    }
    let mut seen = BTreeSet::new();
    for call in &bundle.calls {
        id(&call.id)?;
        if !seen.insert(call.id.as_str()) {
            return Err("explorer reader contract: duplicate call ID".into());
        }
        if let Some(owner) = &call.owner_id {
            reference(owner, &entities)?;
        }
        string(&call.expression, MAX_BYTES, true, "call expression")?;
        source(&call.source, &paths)?;
    }
    seen.clear();
    for relation in &bundle.relationships {
        id(&relation.id)?;
        if !seen.insert(relation.id.as_str()) {
            return Err("explorer reader contract: duplicate relationship ID".into());
        }
        reference(&relation.source_id, &entities)?;
        if let Some(target) = &relation.target_id {
            reference(target, &entities)?;
        }
        string(&relation.kind, 256, false, "relationship kind")?;
        string(&relation.label, MAX_BYTES, true, "relationship label")?;
        count(relation.sources.len(), MAX_ITEMS, "relationship sources")?;
        for citation in &relation.sources {
            source(citation, &paths)?;
        }
    }
    for diagram in &bundle.diagrams {
        id(&diagram.id)?;
        if diagram.kind != "class" {
            return Err("explorer reader contract: unsupported diagram kind".into());
        }
        string(&diagram.title, MAX_BYTES, true, "diagram title")?;
        string(&diagram.mermaid, MAX_BYTES, true, "diagram source")?;
        count(diagram.entity_ids.len(), 44, "diagram entities")?;
        let mut seen = BTreeSet::new();
        for entity in &diagram.entity_ids {
            reference(entity, &entities)?;
            if entities[entity.as_str()].kind != "class" || !seen.insert(entity) {
                return Err(
                    "explorer reader contract: duplicate or non-class diagram entity".into(),
                );
            }
        }
    }
    for warning in &bundle.warnings {
        string(warning, MAX_BYTES, true, "warning")?;
    }
    for diagnostic in &bundle.diagnostics {
        string(&diagnostic.code, 256, false, "diagnostic code")?;
        path(&diagnostic.path, true)?;
        string(&diagnostic.message, MAX_BYTES, true, "diagnostic message")?;
    }
    for (actual, expected) in [
        (bundle.coverage.classes, counts[0]),
        (bundle.coverage.callables, counts[1]),
        (bundle.coverage.apis, counts[2]),
        (bundle.coverage.modules, counts[3]),
        (bundle.coverage.calls, bundle.calls.len()),
        (bundle.coverage.relationships, bundle.relationships.len()),
        (bundle.coverage.diagrams, bundle.diagrams.len()),
    ] {
        if actual != expected || actual > 2_147_483_647 {
            return Err("explorer reader contract: invalid coverage count".into());
        }
    }
    Ok(())
}

// Two interval indexes identify a unique innermost declaration without walking
// all facts for every call. Crossing spans or identical duplicate spans abstain.
struct Intervals<'a> {
    forward: RangeIndex<'a>,
    backward: RangeIndex<'a>,
}

struct RangeIndex<'a> {
    entries: Vec<(usize, usize, &'a Fact)>,
    maxima: Vec<usize>,
    width: usize,
}

impl<'a> RangeIndex<'a> {
    fn new(mut entries: Vec<(usize, usize, &'a Fact)>) -> Self {
        entries.sort_by(|a, b| {
            (a.0, std::cmp::Reverse(a.1), &a.2.id).cmp(&(b.0, std::cmp::Reverse(b.1), &b.2.id))
        });
        let width = entries.len().max(1).next_power_of_two();
        let mut maxima = vec![0; width * 2];
        for (i, (_, end, _)) in entries.iter().enumerate() {
            maxima[width + i] = *end;
        }
        for i in (1..width).rev() {
            maxima[i] = maxima[i * 2].max(maxima[i * 2 + 1]);
        }
        Self {
            entries,
            maxima,
            width,
        }
    }

    fn find(&self, start: usize, end: usize) -> Option<&'a Fact> {
        fn rightmost(
            tree: &RangeIndex<'_>,
            node: usize,
            left: usize,
            right: usize,
            stop: usize,
            end: usize,
        ) -> Option<usize> {
            if left >= stop || tree.maxima[node] < end {
                return None;
            }
            if right - left == 1 {
                return Some(left);
            }
            let middle = (left + right) / 2;
            rightmost(tree, node * 2 + 1, middle, right, stop, end)
                .or_else(|| rightmost(tree, node * 2, left, middle, stop, end))
        }
        let stop = self.entries.partition_point(|entry| entry.0 <= start);
        let index = rightmost(self, 1, 0, self.width, stop, end)?;
        let entry = self.entries[index];
        if index > 0 && self.entries[index - 1].0 == entry.0 && self.entries[index - 1].1 == entry.1
        {
            return None;
        }
        Some(entry.2)
    }
}

impl<'a> Intervals<'a> {
    fn new(facts: Vec<&'a Fact>) -> Self {
        Self {
            forward: RangeIndex::new(facts.iter().map(|f| (f.line, f.end_line, *f)).collect()),
            backward: RangeIndex::new(
                facts
                    .iter()
                    .map(|f| (usize::MAX - f.end_line, usize::MAX - f.line, *f))
                    .collect(),
            ),
        }
    }

    fn owner(&self, fact: &Fact) -> Option<&'a Fact> {
        let first = self.forward.find(fact.line, fact.end_line)?;
        let last = self
            .backward
            .find(usize::MAX - fact.end_line, usize::MAX - fact.line)?;
        (first.id == last.id && first.id != fact.id).then_some(first)
    }
}

pub(crate) fn build(catalog: &Catalog, evidence: &Evidence) -> Result<Bundle, String> {
    #[cfg(test)]
    STRUCTURAL_BUILDS.with(|count| count.set(count.get() + 1));
    let language = evidence.validate_language()?;
    if catalog.schema_version != crate::catalog::VERSION
        || catalog.snapshot_id != evidence.snapshot_id
        || catalog.extractor_version != evidence.extractor_version
        || catalog.complete != evidence.complete
    {
        return Err("explorer catalog and evidence metadata do not match".into());
    }
    let mut budget = Budget::default();
    let mut file_hashes = BTreeMap::new();
    for file in &evidence.files {
        if !path_valid(&file.path)
            || file.sha256.len() != 64
            || !file
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(
                "explorer requires canonical relative file paths and SHA-256 hashes".into(),
            );
        }
        if let Some(old) = file_hashes.insert(file.path.as_str(), file.sha256.as_str()) {
            if old != file.sha256 {
                return Err("explorer source path has conflicting hashes".into());
            }
        }
    }
    let mut facts = BTreeMap::new();
    for fact in &evidence.facts {
        if fact.id.is_empty()
            || !path_valid(&fact.path)
            || fact.line == 0
            || fact.end_line < fact.line
            || !file_hashes.contains_key(fact.path.as_str())
        {
            return Err("explorer fact has invalid source provenance or line bounds".into());
        }
        if let Some(old) = facts.insert(fact.id.as_str(), fact) {
            if serde_json::to_vec(old).map_err(|e| e.to_string())?
                != serde_json::to_vec(fact).map_err(|e| e.to_string())?
            {
                return Err("explorer has conflicting source facts with the same ID".into());
            }
        }
    }
    // Validate every catalog kind, including API metadata, not just UML classes.
    let fresh = crate::catalog::build(evidence, &catalog.source_root)?;
    let expected: BTreeMap<_, _> = fresh.items.iter().map(|i| (i.id.as_str(), i)).collect();
    let mut catalog_ids = BTreeSet::new();
    let mut workflows: BTreeMap<&str, Vec<&crate::catalog::Item>> = BTreeMap::new();
    let mut declaration_ids = BTreeMap::new();
    for item in &catalog.items {
        if !catalog_ids.insert(item.id.as_str())
            || expected.get(item.id.as_str()).is_none_or(|fresh| {
                serde_json::to_value(fresh).ok() != serde_json::to_value(item).ok()
            })
        {
            return Err("explorer catalog contains duplicate or nonmatching source items".into());
        }
        match item.kind {
            Kind::Class => {
                declaration_ids.insert(item.fact_id.as_str(), item.id.as_str());
            }
            Kind::Workflow => {
                workflows.entry(&item.fact_id).or_default().push(item);
            }
            Kind::Api => {}
        }
    }
    if catalog_ids.len() != expected.len() {
        return Err("explorer requires the complete freshly grounded catalog inventory".into());
    }
    let mut scopes: BTreeMap<(&str, &str), Vec<&Fact>> = BTreeMap::new();
    for fact in facts.values().copied().filter(|f| {
        matches!(
            f.kind.as_str(),
            "module" | "class" | "function" | "async_function"
        )
    }) {
        if fact.kind != "class" {
            declaration_ids.insert(&fact.id, &fact.id);
        }
        scopes
            .entry((&fact.path, &fact.symbol))
            .or_default()
            .push(fact);
    }
    let scopes: BTreeMap<_, _> = scopes
        .into_iter()
        .map(|(key, facts)| (key, Intervals::new(facts)))
        .collect();
    let owner = |fact: &Fact, parent: bool| -> Option<String> {
        let symbol = if parent {
            fact.symbol.rsplit_once('.')?.0
        } else {
            &fact.symbol
        };
        let scope = scopes.get(&(fact.path.as_str(), symbol))?;
        let declaration = scope.owner(fact).or_else(|| {
            // Legacy Python module facts mark line 1 rather than the file span.
            // Exact, unique module identity still grounds module-level calls.
            (!parent && scope.forward.entries.len() == 1)
                .then(|| scope.forward.entries[0].2)
                .filter(|declaration| declaration.kind == "module")
        })?;
        declaration_ids
            .get(declaration.id.as_str())
            .map(|id| (*id).to_string())
    };
    let uml = crate::render::class_uml::build_augmented(catalog, evidence, None, None)?;
    let mut entities = BTreeMap::new();
    for fact in facts.values().copied().filter(|f| {
        matches!(
            f.kind.as_str(),
            "module" | "class" | "function" | "async_function"
        )
    }) {
        let kind = match fact.kind.as_str() {
            "module" => "module",
            "class" => "class",
            _ => "callable",
        };
        let workflow = workflows
            .get(fact.id.as_str())
            .filter(|items| items.len() == 1)
            .map(|items| items[0]);
        let id = declaration_ids
            .get(fact.id.as_str())
            .ok_or("explorer declaration has no grounded entity ID")?
            .to_string();
        let entity = Entity {
            catalog_id: if kind == "class" {
                Some(id.clone())
            } else {
                workflow.map(|i| i.id.clone())
            },
            id: id.clone(),
            kind,
            name: fact
                .symbol
                .rsplit('.')
                .next()
                .unwrap_or(&fact.symbol)
                .to_string(),
            symbol: fact.symbol.clone(),
            source: Source::from(fact),
            role: if kind == "class" {
                Some("class_declaration".into())
            } else {
                workflow.map(|i| i.role.clone())
            },
            owner_id: if kind == "module" {
                None
            } else {
                owner(fact, true)
            },
            diagram_ids: vec![],
            members: vec![],
            http_method: None,
            route_path: None,
        };
        budget.add(&entity)?;
        if entities.insert(id, entity).is_some() {
            return Err("explorer entity ID collision".into());
        }
    }
    for item in catalog.items.iter().filter(|i| i.kind == Kind::Api) {
        let fact = facts
            .get(item.fact_id.as_str())
            .ok_or("explorer API fact is missing")?;
        let entity = Entity {
            id: item.id.clone(),
            kind: "api",
            name: item.label.clone(),
            symbol: item.symbol.clone(),
            source: Source::from(*fact),
            role: Some(item.role.clone()),
            owner_id: declaration_ids
                .get(item.fact_id.as_str())
                .map(|id| (*id).to_string()),
            catalog_id: Some(item.id.clone()),
            diagram_ids: vec![],
            members: vec![],
            http_method: item.method.clone(),
            route_path: item.route_path.clone(),
        };
        budget.add(&entity)?;
        if entities.insert(item.id.clone(), entity).is_some() {
            return Err("explorer entity ID collision".into());
        }
    }
    for entry in array(&uml.legend, "entries")? {
        let class = facts
            .get(text(entry, "factId")?)
            .copied()
            .ok_or("UML class declaration fact is missing")?;
        let entity = entities
            .get_mut(text(entry, "id")?)
            .filter(|e| e.kind == "class")
            .ok_or("UML class entity is missing")?;
        for (key, kind) in [("methods", "method"), ("attributes", "field")] {
            for member in array(entry, key)? {
                let name = text(member, "name")?.to_string();
                let signature = if member["signature"].is_object() {
                    crate::render::source_view::signature_text(member)
                } else if kind == "field" {
                    member["type"]
                        .as_str()
                        .map(|ty| format!("{name}: {ty}"))
                        .unwrap_or_else(|| name.clone())
                } else {
                    name.clone()
                };
                let member = Member {
                    name,
                    kind,
                    signature,
                    source: member_source(member, kind, class, &facts)?,
                };
                budget.add(&member)?;
                entity.members.push(member);
            }
        }
        entity.members.sort();
        entity.members.dedup();
    }
    let mut diagrams = BTreeMap::new();
    let mut home_groups = BTreeMap::new();
    let groups: BTreeMap<_, _> = array(&uml.legend, "groups")?
        .iter()
        .map(|group| Ok((text(group, "id")?, group)))
        .collect::<Result<_, String>>()?;
    for diagram in uml.diagrams {
        let group = groups
            .get(diagram.id.as_str())
            .ok_or("UML diagram group is missing")?;
        let mut entity_ids = BTreeSet::new();
        for key in ["homeClassIds", "contextClassIds"] {
            for id in array(group, key)? {
                let id = id.as_str().ok_or("invalid UML group class ID")?;
                let entity = entities
                    .get_mut(id)
                    .filter(|e| e.kind == "class")
                    .ok_or("UML group references a missing class")?;
                entity.diagram_ids.push(diagram.id.clone());
                if key == "homeClassIds"
                    && home_groups
                        .insert(id.to_string(), diagram.id.clone())
                        .is_some()
                {
                    return Err("explorer class has more than one UML home group".into());
                }
                budget.add(&diagram.id)?;
                entity_ids.insert(id.to_string());
            }
        }
        let diagram = Diagram {
            id: diagram.id,
            title: diagram.title,
            kind: "class",
            entity_ids: entity_ids.into_iter().collect(),
            mermaid: diagram.mermaid,
        };
        budget.add(&diagram)?;
        if diagrams.insert(diagram.id.clone(), diagram).is_some() {
            return Err("duplicate UML diagram ID".into());
        }
    }
    let mut relationships = BTreeMap::new();
    for relation in array(&uml.legend, "relationships")? {
        let source_id = text(relation, "classId")?.to_string();
        let target_id = relation["targetClassId"].as_str().map(str::to_string);
        for id in std::iter::once(&source_id).chain(target_id.iter()) {
            if entities.get(id).is_none_or(|e| e.kind != "class") {
                return Err("UML relationship references a missing class".into());
            }
        }
        let relation = Relationship {
            id: text(relation, "id")?.to_string(),
            source_id,
            target_id,
            kind: text(relation, "relationship")?.to_string(),
            label: text(relation, "expression")?.to_string(),
            sources: sources(relation, &facts)?,
        };
        budget.add(&relation)?;
        if relationships
            .insert(relation.id.clone(), relation)
            .is_some()
        {
            return Err("duplicate UML relationship ID".into());
        }
    }
    let mut calls = Vec::new();
    for fact in facts.values().copied().filter(|f| f.kind == "call") {
        let call = Call {
            id: fact.id.clone(),
            owner_id: owner(fact, false),
            expression: fact.value.clone(),
            source: Source::from(fact),
        };
        budget.add(&call)?;
        calls.push(call);
    }
    let entity_ids: BTreeSet<_> = entities.keys().cloned().collect();
    for entity in entities.values_mut() {
        let home = home_groups.get(&entity.id);
        entity
            .diagram_ids
            .sort_by(|a, b| (Some(a) != home, a).cmp(&(Some(b) != home, b)));
        entity.diagram_ids.dedup();
        if entity.kind == "class" && (entity.diagram_ids.is_empty() || home.is_none()) {
            return Err("explorer class has no UML home group".into());
        }
        if entity
            .owner_id
            .as_ref()
            .is_some_and(|id| !entity_ids.contains(id))
        {
            return Err("explorer entity owner is missing".into());
        }
    }
    let mut warnings: BTreeSet<String> = catalog
        .warnings
        .iter()
        .chain(&fresh.warnings)
        .cloned()
        .collect();
    for key in ["warnings", "scanWarnings"] {
        warnings.extend(
            array(&uml.legend, key)?
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string),
        );
    }
    warnings.insert("Calls are observed normalized source call sites, not a runtime call graph. Callable and module entities include saved declarations beyond catalog workflow candidates; no service role is inferred from names. API paths are source fragments, not activated endpoints.".into());
    if !evidence.complete {
        warnings.insert("INCOMPLETE SNAPSHOT: saved extraction is incomplete; entities and call sites may be missing.".into());
    }
    let mut diagnostics = BTreeSet::new();
    for diagnostic in &evidence.diagnostics {
        if !diagnostic.path.is_empty() && !path_valid(&diagnostic.path) {
            return Err("explorer diagnostic has an unsafe source path".into());
        }
        let diagnostic = Diagnostic { code: diagnostic.code.clone(), path: diagnostic.path.clone(),
            message: "Source diagnostic present; consult saved evidence locally for details (message omitted to avoid exporting source literals).".into() };
        budget.add(&diagnostic)?;
        diagnostics.insert(diagnostic);
    }
    let mut coverage = Coverage {
        calls: calls.len(),
        relationships: relationships.len(),
        diagrams: diagrams.len(),
        ..Coverage::default()
    };
    for entity in entities.values() {
        match entity.kind {
            "class" => coverage.classes += 1,
            "callable" => coverage.callables += 1,
            "api" => coverage.apis += 1,
            "module" => coverage.modules += 1,
            _ => unreachable!(),
        }
    }
    let project_name = catalog
        .source_root
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .to_string();
    let bundle = Bundle {
        schema_version: "ideomancer.explorer.v1",
        exporter_version: "explorer-1",
        project_name,
        snapshot_id: catalog.snapshot_id.clone(),
        extractor_version: catalog.extractor_version.clone(),
        language: match language {
            Language::Python => "python",
            Language::JavaScriptTypeScript => "javascript-typescript",
        },
        complete: evidence.complete,
        warnings: warnings.into_iter().collect(),
        files: file_hashes
            .into_iter()
            .map(|(path, sha256)| File {
                path: path.into(),
                sha256: sha256.into(),
            })
            .collect(),
        entities: entities.into_values().collect(),
        calls,
        relationships: relationships.into_values().collect(),
        diagrams: diagrams.into_values().collect(),
        diagnostics: diagnostics.into_iter().collect(),
        coverage,
    };
    validate_contract(&bundle)?;
    Budget::default().add(&bundle)?;
    Ok(bundle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{Diagnostic as EvidenceDiagnostic, SourceFile};
    use serde_json::json;

    fn fact(id: &str, kind: &str, symbol: &str, line: usize, end: usize, value: &str) -> Fact {
        Fact {
            id: id.into(),
            kind: kind.into(),
            path: "sample/core.py".into(),
            symbol: symbol.into(),
            line,
            end_line: end,
            value: value.into(),
        }
    }

    fn evidence() -> Evidence {
        Evidence {
            schema_version: "ideomancer.evidence.v1".into(),
            snapshot_id: "synthetic-snapshot".into(),
            extractor_version: "synthetic-helper".into(),
            python_version: "3.12.synthetic".into(),
            language: None,
            files: vec![SourceFile {
                path: "sample/core.py".into(),
                sha256: "a".repeat(64),
            }],
            facts: vec![
                fact("module", "module", "sample.core", 1, 10000, ""),
                fact("box", "class", "sample.core.Box", 10, 40, ""),
                fact(
                    "method",
                    "function",
                    "sample.core.Box.run",
                    12,
                    35,
                    "DO_NOT_EXPORT_FUNCTION_VALUE",
                ),
                fact(
                    "nested",
                    "async_function",
                    "sample.core.Box.run._nested",
                    15,
                    20,
                    "",
                ),
                fact(
                    "nested-call",
                    "call",
                    "sample.core.Box.run._nested",
                    17,
                    17,
                    "observe(<literal>)",
                ),
                fact(
                    "method-call",
                    "call",
                    "sample.core.Box.run",
                    25,
                    25,
                    "self.work()",
                ),
                fact("class-call", "call", "sample.core.Box", 38, 38, "declare()"),
                fact("module-call", "call", "sample.core", 50, 50, "setup()"),
                fact(
                    "binding",
                    "binding",
                    "sample.core",
                    52,
                    52,
                    "DO_NOT_EXPORT_BINDING_VALUE",
                ),
                fact(
                    "route",
                    "api_route",
                    "sample.core._handler",
                    60,
                    60,
                    r#"{"methods":["POST"],"path":"/synthetic","pathIsFragment":true}"#,
                ),
                fact("handler", "function", "sample.core._handler", 61, 70, ""),
            ],
            diagnostics: vec![],
            complete: true,
        }
    }

    fn bundle(evidence: &Evidence) -> Bundle {
        let catalog = crate::catalog::build(evidence, "/synthetic/local/demo").unwrap();
        build(&catalog, evidence).unwrap()
    }

    #[test]
    fn frozen_wire_shape_and_saved_declarations_beyond_catalog_candidates() {
        let e = evidence();
        let b = bundle(&e);
        assert_eq!(b.project_name, "demo");
        assert_eq!(b.language, "python");
        assert_eq!(b.coverage.classes, 1);
        assert_eq!(b.coverage.callables, 3);
        assert_eq!(b.coverage.apis, 1);
        assert_eq!(b.coverage.modules, 1);
        let nested = b.entities.iter().find(|e| e.id == "nested").unwrap();
        assert_eq!(nested.owner_id.as_deref(), Some("method"));
        assert_eq!(nested.catalog_id, None);
        let api = b.entities.iter().find(|e| e.kind == "api").unwrap();
        assert_eq!(api.owner_id.as_deref(), Some("handler"));
        assert_eq!(api.http_method.as_deref(), Some("POST"));
        assert_eq!(api.route_path.as_deref(), Some("/synthetic"));
        assert_eq!(api.catalog_id.as_deref(), Some(api.id.as_str()));
        let class = b.entities.iter().find(|e| e.kind == "class").unwrap();
        assert!(class.members.iter().any(|m| m.name == "run"
            && m.kind == "method"
            && m.source.as_ref().is_some_and(|s| s.fact_id == "method")));
        let value = serde_json::to_value(&b).unwrap();
        let keys: BTreeSet<_> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            BTreeSet::from([
                "schemaVersion",
                "exporterVersion",
                "projectName",
                "snapshotId",
                "extractorVersion",
                "language",
                "complete",
                "warnings",
                "files",
                "entities",
                "calls",
                "relationships",
                "diagrams",
                "diagnostics",
                "coverage",
            ])
        );
        assert_eq!(value["schemaVersion"], "ideomancer.explorer.v1");
        assert_eq!(value["exporterVersion"], "explorer-1");
        let encoded = serde_json::to_string(&b).unwrap();
        assert!(!encoded.contains("DO_NOT_EXPORT"));
        assert!(!encoded.contains("/synthetic/local"));
        assert!(!encoded.contains("publicFactsView"));
    }

    #[test]
    fn exact_call_owners_and_ambiguous_ranges_abstain() {
        let mut e = evidence();
        let b = bundle(&e);
        let class = b.entities.iter().find(|e| e.kind == "class").unwrap();
        for (id, owner) in [
            ("nested-call", "nested"),
            ("method-call", "method"),
            ("class-call", class.id.as_str()),
            ("module-call", "module"),
        ] {
            assert_eq!(
                b.calls
                    .iter()
                    .find(|c| c.id == id)
                    .unwrap()
                    .owner_id
                    .as_deref(),
                Some(owner)
            );
        }
        e.facts.push(fact(
            "duplicate-method",
            "function",
            "sample.core.Box.run",
            12,
            35,
            "",
        ));
        e.facts.push(fact(
            "wrong-symbol",
            "call",
            "sample.core.not_declared",
            25,
            25,
            "work()",
        ));
        let b = bundle(&e);
        assert_eq!(
            b.calls
                .iter()
                .find(|c| c.id == "method-call")
                .unwrap()
                .owner_id,
            None
        );
        assert_eq!(
            b.calls
                .iter()
                .find(|c| c.id == "wrong-symbol")
                .unwrap()
                .owner_id,
            None
        );
    }

    #[test]
    fn legacy_module_marker_grounds_only_unique_exact_module_calls() {
        let mut e = evidence();
        e.facts
            .iter_mut()
            .find(|f| f.id == "module")
            .unwrap()
            .end_line = 1;
        let b = bundle(&e);
        assert_eq!(
            b.calls
                .iter()
                .find(|c| c.id == "module-call")
                .unwrap()
                .owner_id
                .as_deref(),
            Some("module")
        );
        e.facts
            .push(fact("other-module", "module", "sample.core", 1, 1, ""));
        let b = bundle(&e);
        assert_eq!(
            b.calls
                .iter()
                .find(|c| c.id == "module-call")
                .unwrap()
                .owner_id,
            None
        );
    }

    #[test]
    fn interval_index_rejects_crossing_duplicate_and_outside_spans() {
        let a = fact("a", "function", "same", 10, 30, "");
        let b = fact("b", "function", "same", 20, 40, "");
        let c = fact("c", "function", "same", 22, 28, "");
        let call = fact("call", "call", "same", 24, 24, "go()");
        assert!(Intervals::new(vec![&a, &b]).owner(&call).is_none());
        assert_eq!(
            Intervals::new(vec![&a, &b, &c]).owner(&call).unwrap().id,
            "c"
        );
        let duplicate = fact("duplicate", "function", "same", 22, 28, "");
        assert!(Intervals::new(vec![&c, &duplicate]).owner(&call).is_none());
        let outside = fact("outside", "call", "same", 50, 51, "go()");
        assert!(Intervals::new(vec![&a]).owner(&outside).is_none());
    }

    #[test]
    fn all_classes_beyond_page_limit_and_same_short_names_keep_distinct_ids() {
        let mut e = evidence();
        for n in 0..105 {
            e.facts.push(fact(
                &format!("class-{n}"),
                "class",
                &format!("sample.core.scope{n}.Twin"),
                100 + n * 3,
                101 + n * 3,
                "",
            ));
        }
        e.facts.push(fact(
            "repeat-a",
            "class",
            "sample.core.Repeated",
            500,
            510,
            "",
        ));
        e.facts.push(fact(
            "repeat-b",
            "class",
            "sample.core.Repeated",
            520,
            530,
            "",
        ));
        let b = bundle(&e);
        assert_eq!(b.coverage.classes, 108);
        let catalog = crate::catalog::build(&e, "/synthetic/local/demo").unwrap();
        let uml = crate::render::class_uml::build_augmented(&catalog, &e, None, None).unwrap();
        let twins: Vec<_> = b.entities.iter().filter(|e| e.name == "Twin").collect();
        assert_eq!(twins.len(), 105);
        assert_eq!(
            twins.iter().map(|e| &e.id).collect::<BTreeSet<_>>().len(),
            105
        );
        let repeated: Vec<_> = b
            .entities
            .iter()
            .filter(|e| e.symbol == "sample.core.Repeated")
            .collect();
        assert_eq!(repeated.len(), 2);
        assert_ne!(repeated[0].id, repeated[1].id);
        for class in b.entities.iter().filter(|e| e.kind == "class") {
            assert!(!class.diagram_ids.is_empty());
            let entry = uml.legend["entries"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["id"] == class.id)
                .unwrap();
            assert_eq!(class.diagram_ids[0], entry["homeGroupId"].as_str().unwrap());
            for id in &class.diagram_ids {
                assert!(b
                    .diagrams
                    .iter()
                    .find(|d| &d.id == id)
                    .unwrap()
                    .entity_ids
                    .contains(&class.id));
            }
        }
    }

    #[test]
    fn projects_existing_relationships_and_proof_references() {
        let mut e = evidence();
        e.facts
            .push(fact("child", "class", "sample.core.Child", 80, 90, ""));
        e.facts
            .push(fact("base", "base", "sample.core.Child", 80, 80, "Box"));
        e.facts.push(fact(
            "external",
            "base",
            "sample.core.Box",
            10,
            10,
            "External",
        ));
        let b = bundle(&e);
        assert_eq!(b.relationships.len(), 2);
        for relationship in &b.relationships {
            assert!(b
                .entities
                .iter()
                .any(|e| e.id == relationship.source_id && e.kind == "class"));
            if let Some(target) = &relationship.target_id {
                assert!(b
                    .entities
                    .iter()
                    .any(|e| &e.id == target && e.kind == "class"));
            }
            assert_eq!(relationship.kind, "extends");
            assert!(!relationship.sources.is_empty());
            assert!(relationship
                .sources
                .iter()
                .all(|s| e.facts.iter().any(|f| f.id == s.fact_id)));
        }
        assert!(b
            .relationships
            .iter()
            .any(|r| r.label == "External" && r.target_id.is_none()));
        let catalog = crate::catalog::build(&e, "/synthetic/local/demo").unwrap();
        let uml = crate::render::class_uml::build_augmented(&catalog, &e, None, None).unwrap();
        assert_eq!(
            b.relationships.len(),
            uml.legend["relationships"].as_array().unwrap().len()
        );
        for relation in uml.legend["relationships"].as_array().unwrap() {
            let projected = b
                .relationships
                .iter()
                .find(|r| Some(r.id.as_str()) == relation["id"].as_str())
                .unwrap();
            assert_eq!(
                projected.target_id.as_deref(),
                relation["targetClassId"].as_str()
            );
        }
    }

    #[test]
    fn permutation_determinism_and_fresh_projection() {
        let mut e = evidence();
        let mut catalog = crate::catalog::build(&e, "/synthetic/local/demo").unwrap();
        let first = serde_json::to_value(build(&catalog, &e).unwrap()).unwrap();
        e.facts.reverse();
        catalog.items.reverse();
        assert_eq!(
            first,
            serde_json::to_value(build(&catalog, &e).unwrap()).unwrap()
        );
        e.facts
            .push(fact("fresh-call", "call", "sample.core", 75, 75, "fresh()"));
        let fresh = build(&catalog, &e).unwrap();
        assert!(fresh.calls.iter().any(|c| c.id == "fresh-call"));
        assert_eq!(
            fresh.coverage.calls,
            first["calls"].as_array().unwrap().len() + 1
        );
    }

    #[test]
    fn incomplete_diagnostics_and_hostile_labels_are_inert_data() {
        let mut e = evidence();
        e.complete = false;
        e.diagnostics.push(EvidenceDiagnostic {
            code: "synthetic_warning".into(),
            path: "sample/core.py".into(),
            message: "DO_NOT_EXPORT_DIAGNOSTIC_LITERAL".into(),
        });
        let hostile = "<script>alert(1)</script> [x](javascript:bad)";
        e.facts.push(fact(
            "hostile",
            "function",
            &format!("sample.core.{hostile}"),
            200,
            210,
            "",
        ));
        let b = bundle(&e);
        assert!(!b.complete);
        assert!(b.warnings.iter().any(|w| w.contains("INCOMPLETE")));
        assert_eq!(
            b.entities.iter().find(|e| e.id == "hostile").unwrap().name,
            hostile
        );
        let encoded = serde_json::to_string(&b).unwrap();
        assert!(!encoded.contains("DO_NOT_EXPORT"));
        assert_eq!(
            serde_json::from_str::<Value>(&encoded).unwrap()["diagnostics"][0]["code"],
            "synthetic_warning"
        );
    }

    #[test]
    fn rejects_stale_catalog_missing_paths_hash_conflicts_and_fact_collisions() {
        let mut e = evidence();
        let mut catalog = crate::catalog::build(&e, "demo").unwrap();
        catalog.snapshot_id = "stale".into();
        assert!(build(&catalog, &e).is_err());
        catalog.snapshot_id = e.snapshot_id.clone();
        catalog.items[0].label = "tampered".into();
        assert!(build(&catalog, &e).is_err());
        let catalog = crate::catalog::build(&e, "demo").unwrap();
        e.files.push(SourceFile {
            path: "sample/core.py".into(),
            sha256: "b".repeat(64),
        });
        assert!(build(&catalog, &e)
            .unwrap_err()
            .contains("conflicting hashes"));
        e.files.pop();
        e.facts.push(fact("module", "module", "other", 1, 2, ""));
        assert!(build(&catalog, &e)
            .unwrap_err()
            .contains("conflicting source facts"));
        e.facts.pop();
        e.files.clear();
        assert!(build(&catalog, &e).is_err());
    }

    #[test]
    fn aggregate_budget_refuses_oversize_without_allocating_serialized_output() {
        let mut budget = Budget(MAX_BYTES - 4);
        assert!(budget.add(&"too long").unwrap_err().contains("16 MiB"));
        let mut e = evidence();
        e.facts.push(fact(
            "huge-call",
            "call",
            "sample.core",
            300,
            300,
            &"x".repeat(MAX_BYTES),
        ));
        let catalog = crate::catalog::build(&e, "demo").unwrap();
        assert!(build(&catalog, &e).unwrap_err().contains("16 MiB"));
    }

    #[test]
    fn javascript_saved_generic_declarations_and_signatures() {
        let e = crate::js_focus::tests::source();
        let catalog = crate::catalog::build(&e, "/synthetic/typed-demo").unwrap();
        let b = build(&catalog, &e).unwrap();
        assert_eq!(b.language, "javascript-typescript");
        assert_eq!(b.project_name, "typed-demo");
        assert_eq!(
            b.coverage.callables,
            e.facts
                .iter()
                .filter(|f| matches!(f.kind.as_str(), "function" | "async_function"))
                .count()
        );
        assert!(b.entities.iter().any(|e| e.id == "run"));
        assert!(b
            .entities
            .iter()
            .filter(|e| e.kind == "class")
            .all(|e| !e.diagram_ids.is_empty()));
        let value = serde_json::to_value(&b).unwrap();
        assert_eq!(value["coverage"]["calls"], json!(b.calls.len()));
    }

    fn native_typescript(source: String) -> Evidence {
        let bytes = source.into_bytes();
        let sha256 = crate::analysis::hash(&bytes);
        let result =
            crate::javascript_native::extract_sources(&[crate::javascript_native::NativeSource {
                path: "synthetic.ts".into(),
                module: "synthetic".into(),
                bytes,
            }])
            .unwrap();
        assert!(result.complete, "{:?}", result.diagnostics);
        Evidence {
            schema_version: "ideomancer.evidence.v2".into(),
            snapshot_id: "synthetic-native-explorer".into(),
            extractor_version: crate::javascript::EXTRACTOR_VERSION.into(),
            language: Some(crate::analysis::LanguageMetadata {
                name: "javascript-typescript".into(),
                parser: "tree-sitter".into(),
                parser_version: crate::javascript::PARSER_VERSION.into(),
                parser_sha256: crate::javascript_native::fingerprint(),
                runtime: "native".into(),
                runtime_version: env!("CARGO_PKG_VERSION").into(),
                scan_policy: crate::javascript::SCAN_POLICY.into(),
            }),
            files: vec![SourceFile {
                path: "synthetic.ts".into(),
                sha256,
            }],
            facts: result.facts,
            diagnostics: result.diagnostics,
            complete: result.complete,
            ..Evidence::default()
        }
    }

    #[test]
    fn native_long_legal_signature_is_not_truncated_or_rejected_by_reader_contract() {
        let parameters = (0..64)
            .map(|i| format!("p{i:02}{}: string", "x".repeat(297)))
            .collect::<Vec<_>>()
            .join(", ");
        let e = native_typescript(format!(
            "export class Box {{ run({parameters}) {{ return 1; }} }}"
        ));
        let b = bundle(&e);
        let member = b
            .entities
            .iter()
            .find(|e| e.kind == "class")
            .unwrap()
            .members
            .iter()
            .find(|m| m.name == "run")
            .unwrap();
        assert!(member.signature.len() > 16_384);
        for i in 0..64 {
            assert!(member
                .signature
                .contains(&format!("p{i:02}{}", "x".repeat(297))));
        }
        assert_eq!(
            member.source.as_ref().unwrap().fact_id,
            e.facts
                .iter()
                .find(|f| f.kind == "function" && f.symbol.ends_with(".run"))
                .unwrap()
                .id
        );
        validate_contract(&b).unwrap();
        Budget::default().add(&b).unwrap();
    }

    #[test]
    fn long_names_symbols_call_shapes_and_plain_control_policy_match_reader() {
        let mut e = evidence();
        let name = "n".repeat(5000);
        e.facts.push(fact(
            "long-name",
            "function",
            &format!("sample.core.{name}"),
            300,
            320,
            "",
        ));
        let expression = format!("observe({})", "argument,".repeat(3000));
        e.facts.push(fact(
            "long-shape",
            "call",
            "sample.core",
            350,
            350,
            &expression,
        ));
        let b = bundle(&e);
        let entity = b.entities.iter().find(|e| e.id == "long-name").unwrap();
        assert_eq!(entity.name, name);
        assert!(entity.symbol.len() > 4096);
        assert_eq!(
            b.calls
                .iter()
                .find(|c| c.id == "long-shape")
                .unwrap()
                .expression,
            expression
        );
        e.facts
            .iter_mut()
            .find(|f| f.id == "long-shape")
            .unwrap()
            .value
            .push('\u{1b}');
        let catalog = crate::catalog::build(&e, "demo").unwrap();
        assert!(build(&catalog, &e).unwrap_err().contains("reader contract"));
    }

    #[test]
    fn producer_rejects_unsupported_narrow_metadata_and_ids_before_success() {
        let mut e = evidence();
        e.snapshot_id = "s".repeat(4097);
        let catalog = crate::catalog::build(&e, "demo").unwrap();
        assert!(build(&catalog, &e).unwrap_err().contains("snapshotId"));
        e.snapshot_id = "synthetic".into();
        e.facts
            .iter_mut()
            .find(|f| f.id == "method-call")
            .unwrap()
            .id = "i".repeat(4097);
        let catalog = crate::catalog::build(&e, "demo").unwrap();
        assert!(build(&catalog, &e).unwrap_err().contains("reader contract"));
    }

    #[test]
    fn typed_contract_checks_utf16_ranges_paths_references_counts_and_coverage() {
        let mut b = bundle(&evidence());
        b.snapshot_id = "\u{1f642}".repeat(2048);
        validate_contract(&b).unwrap();
        b.snapshot_id.push('x');
        assert!(validate_contract(&b).unwrap_err().contains("snapshotId"));
        b.snapshot_id = "synthetic".into();
        b.calls[0].source.end_line = 2_147_483_648;
        assert!(validate_contract(&b).unwrap_err().contains("source range"));
        b.calls[0].source.end_line = b.calls[0].source.line;
        b.calls[0].owner_id = Some("missing-owner".into());
        assert!(validate_contract(&b)
            .unwrap_err()
            .contains("entity reference"));
        b.calls[0].owner_id = None;
        b.files[0].path = "../unsafe.py".into();
        assert!(validate_contract(&b)
            .unwrap_err()
            .contains("unsafe source path"));
        b.files[0].path = "sample/core.py".into();
        b.diagnostics.push(Diagnostic {
            code: "c".repeat(257),
            path: "".into(),
            message: "".into(),
        });
        assert!(validate_contract(&b)
            .unwrap_err()
            .contains("diagnostic code"));
        b.diagnostics.clear();
        b.coverage.calls += 1;
        assert!(validate_contract(&b).unwrap_err().contains("coverage"));
        b.coverage.calls -= 1;
        b.warnings = vec![String::new(); MAX_ITEMS + 1];
        assert!(validate_contract(&b)
            .unwrap_err()
            .contains("warnings exceeds 100000"));
    }

    #[test]
    fn typed_contract_accepts_more_than_ten_thousand_members_and_diagnostics() {
        let mut b = bundle(&evidence());
        b.entities
            .iter_mut()
            .find(|e| e.kind == "class")
            .unwrap()
            .members = (0..10_001)
            .map(|i| Member {
                name: format!("field{i}"),
                kind: "field",
                signature: "".into(),
                source: None,
            })
            .collect();
        b.diagnostics = (0..10_001)
            .map(|i| Diagnostic {
                code: "synthetic".into(),
                path: "".into(),
                message: format!("observation {i}"),
            })
            .collect();
        validate_contract(&b).unwrap();
        Budget::default().add(&b).unwrap();
    }

    #[test]
    fn javascript_member_sources_ignore_lexically_earlier_enclosing_proofs() {
        use crate::js_focus::tests::add;
        let mut e = crate::js_focus::tests::source();
        e.facts.clear();
        add(&mut e, "a-module", "module", "app", 1, 100, json!("app"));
        add(&mut e, "a-class", "class", "app.Box", 10, 90, json!("Box"));
        add(
            &mut e,
            "a-class-meta",
            "js_declaration",
            "app.Box",
            10,
            90,
            json!({"declarationFactId":"a-class","ownerFactId":"a-module","kind":"class","name":"Box","publicCandidate":true,"visibility":"public"}),
        );
        for (id, name, kind, line, end) in [
            ("z-constructor", "constructor", "constructor", 20, 40),
            ("z-method", "run", "method", 50, 70),
        ] {
            let symbol = format!("app.Box.{name}");
            add(&mut e, id, "function", &symbol, line, end, json!(name));
            add(
                &mut e,
                &format!("{id}-meta"),
                "js_declaration",
                &symbol,
                line,
                end,
                json!({"declarationFactId":id,"ownerFactId":"a-class","kind":kind,"name":name,"publicCandidate":true,"visibility":"public"}),
            );
            add(
                &mut e,
                &format!("{id}-member"),
                "js_member",
                &symbol,
                line,
                end,
                json!({"declarationFactId":id,"ownerFactId":"a-class","memberKind":kind,"name":name,"visibility":"public","static":false}),
            );
            add(
                &mut e,
                &format!("{id}-signature"),
                "js_callable_signature",
                &symbol,
                line,
                end,
                json!({"policy":"javascript-class-members-1","declarationFactId":id,"ownerFactId":"a-class","parameters":[],"returnType":null,"typeParameters":[]}),
            );
        }
        add(
            &mut e,
            "zz-field-observation",
            "js_constructor_field",
            "app.Box.constructor",
            25,
            25,
            json!({"policy":"javascript-class-members-1","classFactId":"a-class","ownerFactId":"z-constructor","memberName":"state","visibility":"public","static":false,"assignmentKind":"direct-constructor-assignment","sourceType":null,"supportingFactIds":["a-class","a-class-meta","z-constructor","z-constructor-meta"]}),
        );
        let b = bundle(&e);
        let class = b.entities.iter().find(|e| e.kind == "class").unwrap();
        for (name, expected) in [
            ("run", "z-method"),
            ("constructor", "z-constructor"),
            ("state", "zz-field-observation"),
        ] {
            assert_eq!(
                class
                    .members
                    .iter()
                    .find(|m| m.name == name)
                    .unwrap()
                    .source
                    .as_ref()
                    .unwrap()
                    .fact_id,
                expected
            );
        }
        let catalog = crate::catalog::build(&e, "demo").unwrap();
        let uml = crate::render::class_uml::build_augmented(&catalog, &e, None, None).unwrap();
        let entry = &uml.legend["entries"][0];
        for key in ["methods", "attributes"] {
            for member in entry[key].as_array().unwrap() {
                assert!(sources(
                    member,
                    &e.facts.iter().map(|f| (f.id.as_str(), f)).collect()
                )
                .unwrap()[0]
                    .fact_id
                    .starts_with("a-"));
            }
        }
    }

    #[test]
    fn member_observation_ambiguity_has_no_arbitrary_primary_source() {
        let class = fact("class", "class", "sample.core.Box", 10, 100, "");
        let first = fact(
            "first",
            "binding",
            "sample.core.Box.run",
            20,
            20,
            r#"{"target":"self.state"}"#,
        );
        let second = fact(
            "second",
            "binding",
            "sample.core.Box.run",
            30,
            30,
            r#"{"target":"self.state"}"#,
        );
        let facts = [&class, &first, &second]
            .into_iter()
            .map(|f| (f.id.as_str(), f))
            .collect();
        let member = json!({"name":"state","symbol":"sample.core.Box.state","sourceFactIds":["class","first","second"]});
        assert_eq!(
            member_source(&member, "field", &class, &facts).unwrap(),
            None
        );
        let member = json!({"name":"state","symbol":"sample.core.Box.state","sourceFactIds":["class","first"]});
        assert_eq!(
            member_source(&member, "field", &class, &facts)
                .unwrap()
                .unwrap()
                .fact_id,
            "first"
        );
        let member =
            json!({"name":"state","symbol":"sample.core.Box.state","sourceFactIds":["class"]});
        assert_eq!(
            member_source(&member, "field", &class, &facts).unwrap(),
            None
        );
    }

    #[test]
    fn documented_schema_retains_aggregate_text_and_structural_limits() {
        let schema: Value =
            serde_json::from_str(include_str!("../../docs/explorer.schema.json")).unwrap();
        assert_eq!(schema["$defs"]["longText"]["maxLength"], MAX_BYTES);
        assert_eq!(schema["$defs"]["shortText"]["maxLength"], 4096);
        for key in [
            "warnings",
            "files",
            "entities",
            "calls",
            "relationships",
            "diagnostics",
        ] {
            assert_eq!(schema["properties"][key]["maxItems"], MAX_ITEMS);
        }
        assert_eq!(schema["properties"]["diagrams"]["maxItems"], 128);
        assert_eq!(
            schema["$defs"]["entity"]["properties"]["members"]["maxItems"],
            MAX_ITEMS
        );
        assert_eq!(
            schema["$defs"]["relationship"]["properties"]["sources"]["maxItems"],
            MAX_ITEMS
        );
        assert_eq!(
            schema["$defs"]["diagram"]["properties"]["entityIds"]["maxItems"],
            44
        );
    }
}
