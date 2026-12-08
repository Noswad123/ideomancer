//! Relationships against saved observations, not a comprehensive Python binding
//! or runtime guarantee. In particular, absent loop/match/global/type-parameter
//! facts do not prove absence of a binding. No source or import search occurs.
//!
//! Work bounds: 200,000 input facts/entities/files/diagnostics combined, 32 MiB
//! saved strings, 8,000,000 charged index/walk visits, 65,536 observations, 32
//! citations per observation. Expressions are <=4096 bytes and <=32 levels.
//! Only relationship-relevant facts enter symbol indexes; buckets have no local
//! admission cap. Every bucket read and prefix/owner walk is globally charged.
//! Import expansion and output each have a separate 32 MiB budget. The caller
//! validates the catalog and legacy bundle.
//! Overflow is fatal, never a successful truncated graph. Indexes are per call;
//! the expression parser accepts only the saved shape grammar, never Python code.
//! V3 runs the frozen V2 pass plus a separately bounded class-callee pass; their
//! combined rows/row bytes share these output limits (at most 16M total visits).

use crate::analysis::{Evidence, Fact};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

mod class_callees;

/// V3 adds resolved saved class-callee syntax, never instance-type evidence.
pub(super) fn derive_v3(evidence: &Evidence, bundle: &Value) -> Result<Vec<Value>, String> {
    class_callees::derive(evidence, bundle)
}

pub(super) const KINDS: &[&str] = &[
    "parameter_type",
    "return_type",
    "attribute_type",
    "base_type",
    "type_argument",
    "stores_parameter",
];
pub(super) const REASONS: &[&str] = &[
    "missing_extraction",
    "target_not_declared",
    "external_or_unscanned_module",
    "ambiguous_saved_binding",
    "unsupported_reference",
];
const MAX_ROWS: usize = 65_536;
const MAX_VISITS: usize = 8_000_000;
const MAX_INPUT: usize = 200_000;
const MAX_BYTES: usize = 32 * 1024 * 1024;

/// Canonical JSON uses recursively sorted object keys, preserves array order,
/// and omits only the top-level id. Callers validate the closed row schema.
pub(super) fn identity(row: &Value) -> Result<String, String> {
    fn canonical(value: &Value, depth: usize, visits: &mut usize) -> Result<Value, String> {
        *visits += 1;
        if depth > 40 || *visits > 4096 {
            return Err("Python reference identity budget exceeded".into());
        }
        Ok(match value {
            Value::Object(object) => {
                let sorted: BTreeMap<_, _> = object.iter().collect();
                let mut result = serde_json::Map::new();
                for (key, value) in sorted {
                    result.insert(key.clone(), canonical(value, depth + 1, visits)?);
                }
                Value::Object(result)
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|v| canonical(v, depth + 1, visits))
                    .collect::<Result<_, _>>()?,
            ),
            _ => value.clone(),
        })
    }
    let object = row
        .as_object()
        .ok_or("Python reference must be an object")?;
    let mut record = object.clone();
    record.remove("id");
    let record = canonical(&Value::Object(record), 0, &mut 0)?;
    let bytes = serde_json::to_vec(&record).map_err(|e| e.to_string())?;
    if bytes.len() > 256 * 1024 {
        return Err("Python reference identity byte budget exceeded".into());
    }
    Ok(format!("pyref_{:x}", Sha256::digest(bytes)))
}

#[derive(Debug, PartialEq)]
enum Expr {
    Name(String),
    Generic(Box<Expr>, Vec<Expr>),
    Group(Vec<Expr>),
    Union(Box<Expr>, Box<Expr>),
}

fn name(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(|c| c == '_' || c.is_alphabetic())
        && chars.all(|c| c == '_' || c.is_alphanumeric())
}

fn qualified(value: &str) -> bool {
    !value.is_empty() && value.split('.').all(name)
}

fn parse(value: &str) -> Option<Expr> {
    struct Parser<'a> {
        text: &'a str,
        pos: usize,
        nodes: usize,
    }
    impl Parser<'_> {
        fn space(&mut self) {
            while self.text.as_bytes().get(self.pos) == Some(&b' ') {
                self.pos += 1;
            }
        }
        fn take(&mut self, text: &str) -> bool {
            self.space();
            if self.text[self.pos..].starts_with(text) {
                self.pos += text.len();
                true
            } else {
                false
            }
        }
        fn items(&mut self, close: &str, depth: usize) -> Option<Vec<Expr>> {
            let mut items = Vec::new();
            if self.take(close) {
                return Some(items);
            }
            loop {
                items.push(self.expr(depth + 1)?);
                if self.take(close) {
                    return Some(items);
                }
                if !self.take(",") {
                    return None;
                }
                if self.take(close) {
                    return Some(items);
                }
            }
        }
        fn expr(&mut self, depth: usize) -> Option<Expr> {
            self.nodes += 1;
            if depth > 32 || self.nodes > 512 {
                return None;
            }
            self.space();
            let mut result = if self.take("[") {
                Expr::Group(self.items("]", depth)?)
            } else if self.take("(") {
                Expr::Group(self.items(")", depth)?)
            } else {
                let start = self.pos;
                while let Some(c) = self.text[self.pos..].chars().next() {
                    if c != '.' && c != '_' && !c.is_alphanumeric() {
                        break;
                    }
                    self.pos += c.len_utf8();
                }
                let word = &self.text[start..self.pos];
                if !qualified(word) {
                    return None;
                }
                Expr::Name(word.into())
            };
            if self.take("[") {
                // A subscript head must itself be a qualified saved name.
                if !matches!(result, Expr::Name(_)) {
                    return None;
                }
                let args = self.items("]", depth)?;
                if args.is_empty() {
                    return None;
                }
                result = Expr::Generic(Box::new(result), args);
            }
            if self.take("BitOr ") {
                result = Expr::Union(Box::new(result), Box::new(self.expr(depth + 1)?));
            }
            Some(result)
        }
    }
    if value.is_empty() || value.len() > 4096 {
        return None;
    }
    let mut parser = Parser {
        text: value,
        pos: 0,
        nodes: 0,
    };
    let result = parser.expr(0)?;
    parser.space();
    (parser.pos == value.len()).then_some(result)
}

#[derive(Clone)]
struct Binding<'a> {
    fact: &'a Fact,
    target: Option<String>,
    module: Option<String>,
    // Unaliased `import a.b` binds a, but only a.b is explicit support.
    required: Option<String>,
}

struct Index<'a> {
    ids: BTreeMap<&'a str, &'a Fact>,
    symbols: BTreeMap<(&'a str, &'a str), Vec<&'a Fact>>,
    classes: BTreeMap<&'a str, Vec<&'a Fact>>,
    modules: BTreeMap<&'a str, Vec<&'a Fact>>,
    paths: BTreeMap<&'a str, Vec<&'a Fact>>,
    scopes: BTreeMap<(String, String, String), Vec<Binding<'a>>>,
    wildcards: BTreeMap<(String, String), Vec<&'a Fact>>,
    entities: BTreeMap<&'a str, &'a str>,
    failed: BTreeSet<&'a str>,
    inventory: BTreeSet<&'a str>,
    visits: usize,
}

#[derive(Clone)]
struct Resolution<'a> {
    symbol: String,
    target: Option<&'a str>,
    reason: Option<&'static str>,
    sources: Vec<&'a Fact>,
}

impl<'a> Index<'a> {
    fn charge(&mut self, amount: usize) -> Result<(), String> {
        self.visits = self.visits.saturating_add(amount);
        if self.visits > MAX_VISITS {
            Err("Python reference work budget exceeded".into())
        } else {
            Ok(())
        }
    }

    fn module(&self, path: &str) -> Option<&'a Fact> {
        let items = self.paths.get(path)?;
        (items.len() == 1
            && self
                .modules
                .get(items[0].value.as_str())
                .is_some_and(|m| m.len() == 1))
        .then_some(items[0])
    }

    fn at(&mut self, path: &str, symbol: &str) -> Result<Vec<&'a Fact>, String> {
        let count = self.symbols.get(&(path, symbol)).map_or(0, Vec::len);
        self.charge(count.saturating_add(1))?;
        Ok(self
            .symbols
            .get(&(path, symbol))
            .cloned()
            .unwrap_or_default())
    }

    fn unique(&mut self, path: &str, symbol: &str, kind: &str) -> Result<Option<&'a Fact>, String> {
        let items: Vec<_> = self
            .at(path, symbol)?
            .into_iter()
            .filter(|f| f.kind == kind)
            .collect();
        Ok((items.len() == 1).then(|| items[0]))
    }

    fn resolve(
        &mut self,
        site: &'a Fact,
        scope: &str,
        word: &str,
        header: Option<&str>,
    ) -> Result<Option<Resolution<'a>>, String> {
        self.resolve_in(site, scope, word, header, None)
    }

    fn resolve_in(
        &mut self,
        site: &'a Fact,
        scope: &str,
        word: &str,
        header: Option<&str>,
        body: Option<&str>,
    ) -> Result<Option<Resolution<'a>>, String> {
        let Some(module) = self.module(&site.path) else {
            return Ok(None);
        };
        let (root, suffix) = word.split_once('.').map_or((word, ""), |(a, b)| (a, b));
        // Validate saved ownership separately from lexical lookup. A nested
        // class body (or its method header) does not close over outer class
        // namespaces. A base is evaluated in its surrounding class body, which
        // the caller passes as `scope` instead of the new class itself.
        let mut owner = scope;
        while owner != module.value {
            self.charge(1)?;
            let Some((parent, _)) = owner.rsplit_once('.') else {
                return Ok(None);
            };
            if parent != module.value && self.unique(&site.path, parent, "class")?.is_none() {
                return Ok(None);
            }
            owner = parent;
        }
        let mut scopes = vec![body.unwrap_or(scope)];
        if body.is_some() || scope != module.value {
            scopes.push(module.value.as_str());
        }
        let mut found = Vec::new();
        let mut wildcard = Vec::new();
        for scope in scopes {
            let key = (site.path.clone(), scope.to_string(), root.to_string());
            let wildcard_key = (site.path.clone(), scope.to_string());
            let count = self
                .scopes
                .get(&key)
                .map_or(0, Vec::len)
                .saturating_add(self.wildcards.get(&wildcard_key).map_or(0, Vec::len));
            self.charge(count + 1)?;
            if let Some(items) = self.scopes.get(&key) {
                found.extend(items.iter().cloned());
            }
            if let Some(items) = self.wildcards.get(&wildcard_key) {
                wildcard.extend(items.iter().copied());
            }
            if found.iter().any(|b| b.target.is_some()) {
                break;
            }
        }
        self.charge(found.len() + wildcard.len() + 1)?;
        // Several unaliased dotted imports can bind the same package root.
        // An incompatible explicit suffix supplies no support for this word,
        // but must not hide a compatible alternative later in the saved facts.
        found.retain(|binding| {
            binding.required.as_ref().is_none_or(|required| {
                let base = binding.target.as_deref().unwrap_or("");
                let symbol = if suffix.is_empty() {
                    base.to_string()
                } else {
                    format!("{base}.{suffix}")
                };
                symbol == *required || symbol.starts_with(&format!("{required}."))
            })
        });
        let supported: Vec<_> = found.iter().filter(|b| b.target.is_some()).collect();
        let Some(first) = supported.first() else {
            return Ok(None);
        };
        let base = first.target.as_deref().unwrap();
        let symbol = if suffix.is_empty() {
            base.into()
        } else {
            format!("{base}.{suffix}")
        };
        let mut sources = vec![module];
        sources.extend(found.iter().map(|b| b.fact));
        sources.extend(wildcard.iter().copied());
        let mut ambiguous = found.len() != 1 || !wildcard.is_empty();
        // Method headers are not method-body lookup. Parameter name collisions
        // are declined conservatively, but ordinary body locals do not resolve
        // annotation names or become class members.
        if let Some(method) = header {
            let parameter = format!("{method}.{root}");
            let conflicts: Vec<_> = self
                .at(&site.path, &parameter)?
                .into_iter()
                .filter(|f| f.kind == "parameter")
                .collect();
            self.charge(conflicts.len())?;
            ambiguous |= !conflicts.is_empty();
            sources.extend(conflicts);
        }
        let mut result = Resolution {
            symbol,
            target: None,
            reason: None,
            sources,
        };
        if ambiguous {
            result.reason = Some("ambiguous_saved_binding");
            return Ok(Some(result));
        }
        // `from pkg import types` can explicitly bind the saved pkg.types
        // submodule even when pkg is a namespace package with no module fact.
        // Only that exact imported symbol qualifies, never an ancestor or an
        // arbitrary descendant. The prefix walk still checks class collisions.
        let mut import_module = first.module.as_deref();
        if first.fact.kind == "from_import" {
            self.charge(1)?;
            if self.modules.contains_key(base) {
                import_module = Some(base);
            }
        }
        // Otherwise the explicit import requires its exact saved module identity.
        // A scanned (even failed) ancestor does not establish a missing module.
        let expected_modules = if let Some(expected) = import_module {
            let count = self.modules.get(expected).map_or(0, Vec::len);
            self.charge(count.saturating_add(1))?;
            let modules = self.modules.get(expected).cloned().unwrap_or_default();
            result.sources.extend(modules.iter().copied());
            if modules.is_empty() {
                result.reason = Some("external_or_unscanned_module");
                return Ok(Some(result));
            }
            if modules.len() != 1 || self.module(&modules[0].path).is_none() {
                result.reason = Some("ambiguous_saved_binding");
                return Ok(Some(result));
            }
            modules
        } else {
            Vec::new()
        };
        // Inspect every namespace boundary, not just the final class name. An
        // imported class and a module at the same intermediate symbol do not
        // establish which namespace an attribute reference traverses.
        let mut module_matches = Vec::new();
        let mut prefix = result.symbol.as_str();
        loop {
            self.charge(1)?;
            let module_count = self.modules.get(prefix).map_or(0, Vec::len);
            let class_count = self.classes.get(prefix).map_or(0, Vec::len);
            if module_count > 1 || class_count > 1 || (module_count > 0 && class_count > 0) {
                self.charge(module_count.saturating_add(class_count))?;
                if let Some(modules) = self.modules.get(prefix) {
                    result.sources.extend(modules.iter().copied());
                }
                if let Some(classes) = self.classes.get(prefix) {
                    result.sources.extend(classes.iter().copied());
                }
                result.reason = Some("ambiguous_saved_binding");
                return Ok(Some(result));
            }
            let inside_import = import_module.is_none_or(|expected| {
                prefix == expected || prefix.starts_with(&format!("{expected}."))
            });
            if module_matches.is_empty() && prefix != result.symbol && inside_import {
                let count = self.modules.get(prefix).map_or(0, Vec::len);
                self.charge(count)?;
                if let Some(items) = self.modules.get(prefix) {
                    module_matches = items.clone();
                }
            }
            let Some((parent, _)) = prefix.rsplit_once('.') else {
                break;
            };
            prefix = parent;
        }
        if module_matches.is_empty() {
            module_matches = expected_modules;
        }
        self.charge(module_matches.len() + 1)?;
        result.sources.extend(module_matches.iter().copied());
        let exact_count = self.classes.get(result.symbol.as_str()).map_or(0, Vec::len);
        self.charge(exact_count.saturating_add(1))?;
        let exact = self
            .classes
            .get(result.symbol.as_str())
            .cloned()
            .unwrap_or_default();
        if exact.len() > 1
            || exact.first().is_some_and(|declaration| {
                module_matches.len() == 1 && declaration.path != module_matches[0].path
            })
        {
            result.sources.extend(exact);
            result.reason = Some("ambiguous_saved_binding");
            return Ok(Some(result));
        }
        if module_matches.len() > 1 {
            result.reason = Some("ambiguous_saved_binding");
        } else if let Some(target_module) = module_matches.first() {
            if self
                .paths
                .get(target_module.path.as_str())
                .is_none_or(|m| m.len() != 1)
            {
                result.reason = Some("ambiguous_saved_binding");
            } else {
                let declarations: Vec<_> = self
                    .at(&target_module.path, &result.symbol)?
                    .into_iter()
                    .filter(|f| f.kind == "class")
                    .collect();
                self.charge(declarations.len() + 1)?;
                result.sources.extend(declarations.iter().copied());
                if declarations.len() > 1 {
                    result.reason = Some("ambiguous_saved_binding");
                } else if let Some(declaration) = declarations.first() {
                    // A class declaration without an authoritative bundle entity
                    // is not permission to invent one.
                    result.target = self.entities.get(declaration.id.as_str()).copied();
                    if result.target.is_none() {
                        result.reason = Some("unsupported_reference");
                    }
                    // Recorded target-side rebinding also invalidates a match.
                    let mut symbol = declaration.symbol.as_str();
                    while let Some((owner, local)) = symbol.rsplit_once('.') {
                        self.charge(1)?;
                        let wildcard_key = (declaration.path.clone(), owner.to_string());
                        let binding_key = (
                            declaration.path.clone(),
                            owner.to_string(),
                            local.to_string(),
                        );
                        let count = self
                            .wildcards
                            .get(&wildcard_key)
                            .map_or(0, Vec::len)
                            .saturating_add(self.scopes.get(&binding_key).map_or(0, Vec::len));
                        self.charge(count)?;
                        if let Some(wildcards) = self.wildcards.get(&wildcard_key) {
                            result.sources.extend(wildcards.iter().copied());
                            result.target = None;
                            result.reason = Some("ambiguous_saved_binding");
                        }
                        let bindings = self.scopes.get(&binding_key);
                        if let Some(bindings) = bindings {
                            result.sources.extend(bindings.iter().map(|b| b.fact));
                            if bindings.len() != 1 {
                                result.target = None;
                                result.reason = Some("ambiguous_saved_binding");
                            }
                        }
                        if owner == target_module.value {
                            break;
                        }
                        if self.unique(&declaration.path, owner, "class")?.is_none() {
                            result.target = None;
                            result.reason = Some("ambiguous_saved_binding");
                        }
                        symbol = owner;
                    }
                } else {
                    result.reason = Some(
                        if self.failed.contains(target_module.path.as_str())
                            && self.inventory.contains(target_module.path.as_str())
                        {
                            "missing_extraction"
                        } else {
                            "target_not_declared"
                        },
                    );
                }
            }
        } else {
            result.reason = Some("external_or_unscanned_module");
        }
        Ok(Some(result))
    }
}

fn import_base(module: &Fact, value: &Value) -> Option<String> {
    let level = value["level"].as_u64()? as usize;
    let base = value["module"].as_str()?;
    if !base.is_empty() && !qualified(base) {
        return None;
    }
    if level == 0 {
        return Some(base.into());
    }
    let mut package: Vec<_> = module.value.split('.').collect();
    if module.path != "__init__.py" && !module.path.ends_with("/__init__.py") {
        package.pop();
    }
    if level > package.len() {
        return None;
    }
    package.truncate(package.len() - (level - 1));
    if !base.is_empty() {
        package.push(base);
    }
    Some(package.join("."))
}

fn source(fact: &Fact) -> Value {
    json!({"factId":fact.id,"path":fact.path,"line":fact.line,"endLine":fact.end_line})
}

#[derive(Default)]
struct Output {
    rows: BTreeMap<String, Value>,
    bytes: usize,
}

fn emit<'a>(
    output: &mut Output,
    owner: &str,
    kind: &str,
    member: Option<&str>,
    site: &'a Fact,
    mut resolution: Resolution<'a>,
    extra: &[&'a Fact],
) -> Result<(), String> {
    resolution.sources.push(site);
    resolution.sources.extend_from_slice(extra);
    resolution.sources.sort_by(|a, b| {
        (&a.path, a.line, a.end_line, &a.id).cmp(&(&b.path, b.line, b.end_line, &b.id))
    });
    resolution.sources.dedup_by_key(|f| f.id.as_str());
    if resolution.sources.len() > 32 {
        return Err("Python reference citation budget exceeded".into());
    }
    let label = format!(
        "{} {}: {}",
        kind.replace('_', " "),
        member.unwrap_or("reference"),
        resolution.symbol
    );
    if label.len() > 4096 || resolution.symbol.len() > 4096 {
        return Err("Python reference text budget exceeded".into());
    }
    let mut row = json!({"sourceId":owner,"targetId":resolution.target,"kind":kind,"label":label,
        "sources":resolution.sources.into_iter().map(source).collect::<Vec<_>>(),
        "expression":site.value,"targetSymbol":resolution.symbol,"memberName":member,
        "unresolvedReason":resolution.reason});
    let id = identity(&row)?;
    row["id"] = json!(id);
    if !output.rows.contains_key(&id) {
        output.bytes = output
            .bytes
            .saturating_add(serde_json::to_vec(&row).map_err(|e| e.to_string())?.len());
        if output.bytes > MAX_BYTES {
            return Err("Python reference output byte budget exceeded".into());
        }
        output.rows.insert(id, row);
    }
    if output.rows.len() > MAX_ROWS {
        return Err("Python reference observation budget exceeded".into());
    }
    Ok(())
}

fn references<'a>(
    expr: &'a Expr,
    kind: &'static str,
    result: &mut BTreeSet<(&'a str, &'static str)>,
) {
    match expr {
        Expr::Name(word) => {
            result.insert((word, kind));
        }
        Expr::Generic(head, args) => {
            references(head, kind, result);
            for arg in args {
                references(arg, "type_argument", result);
            }
        }
        Expr::Group(items) => {
            for item in items {
                references(item, kind, result);
            }
        }
        Expr::Union(left, right) => {
            references(left, kind, result);
            references(right, kind, result);
        }
    }
}

fn indexed_kind(kind: &str) -> bool {
    matches!(
        kind,
        "class"
            | "function"
            | "async_function"
            | "parameter"
            | "attribute_annotation"
            | "parameter_annotation"
            | "signature"
            | "decorator"
            | "binding"
            | "binding_invalidation"
    )
}

pub(super) fn derive(evidence: &Evidence, bundle: &Value) -> Result<Vec<Value>, String> {
    let entities = bundle["entities"]
        .as_array()
        .ok_or("Python references require bundle entities")?;
    if evidence
        .facts
        .len()
        .saturating_add(entities.len())
        .saturating_add(evidence.files.len())
        .saturating_add(evidence.diagnostics.len())
        > MAX_INPUT
    {
        return Err("Python reference input count budget exceeded".into());
    }
    let mut bytes = 0usize;
    for fact in &evidence.facts {
        bytes = bytes
            .saturating_add(fact.id.len())
            .saturating_add(fact.kind.len())
            .saturating_add(fact.path.len())
            .saturating_add(fact.symbol.len())
            .saturating_add(fact.value.len());
    }
    for diagnostic in &evidence.diagnostics {
        bytes = bytes
            .saturating_add(diagnostic.code.len())
            .saturating_add(diagnostic.path.len())
            .saturating_add(diagnostic.message.len());
    }
    for entity in entities {
        bytes = bytes.saturating_add(entity["id"].as_str().map_or(0, str::len));
    }
    for file in &evidence.files {
        bytes = bytes
            .saturating_add(file.path.len())
            .saturating_add(file.sha256.len());
    }
    if bytes > MAX_BYTES {
        return Err("Python reference saved string budget exceeded".into());
    }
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
        visits: 0,
        inventory: evidence.files.iter().map(|f| f.path.as_str()).collect(),
    };
    let mut import_bytes = 0usize;
    let mut import_names = 0usize;
    for fact in &evidence.facts {
        index.charge(1)?;
        if index.ids.insert(&fact.id, fact).is_some() {
            return Err("Duplicate Python saved fact ID".into());
        }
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
        // Opaque module identities cannot support resolution. They are not a
        // new admission condition for unrelated, already-verified saved views.
        if fact.kind == "module" {
            index.paths.entry(&fact.path).or_default().push(fact);
            if qualified(&fact.value) {
                index.modules.entry(&fact.value).or_default().push(fact);
            }
        }
    }
    for diagnostic in &evidence.diagnostics {
        if matches!(
            diagnostic.code.as_str(),
            "parse_failure" | "python_native_file_status"
        ) {
            index.failed.insert(&diagnostic.path);
        }
    }
    for entity in entities.iter().filter(|e| e["kind"] == "class") {
        let id = entity["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("Missing class entity ID")?;
        let fact_id = entity["source"]["factId"]
            .as_str()
            .ok_or("Missing class source fact")?;
        let fact = index
            .ids
            .get(fact_id)
            .filter(|f| f.kind == "class")
            .ok_or("Invalid class source fact")?;
        if entity["source"] != source(fact) {
            return Err("Class source disagrees with saved fact".into());
        }
        if index.entities.insert(fact_id, id).is_some() {
            return Err("Duplicate class source entity".into());
        }
    }
    // Build observed bindings once. Malformed binding/import JSON is an opaque
    // scope barrier, not permission to fall through to a module or wildcard.
    for fact in &evidence.facts {
        index.charge(1)?;
        let mut bind = |scope: &str,
                        local: &str,
                        target: Option<String>,
                        module: Option<String>,
                        required: Option<String>| {
            index
                .scopes
                .entry((fact.path.clone(), scope.into(), local.into()))
                .or_default()
                .push(Binding {
                    fact,
                    target,
                    module,
                    required,
                });
        };
        match fact.kind.as_str() {
            "class" | "function" | "async_function" | "parameter" | "attribute_annotation" => {
                if let Some((scope, local)) = fact.symbol.rsplit_once('.') {
                    bind(
                        scope,
                        local,
                        (fact.kind == "class").then(|| fact.symbol.clone()),
                        None,
                        None,
                    );
                }
            }
            "binding" | "binding_invalidation" => {
                let value: Value = serde_json::from_str(&fact.value).unwrap_or(Value::Null);
                if let Some(target) = value["target"].as_str().filter(|s| name(s)) {
                    bind(&fact.symbol, target, None, None, None);
                } else if value["target"].as_str().is_none() {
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
                let names = value["names"].as_array();
                if base.is_none() || names.is_none() {
                    index
                        .wildcards
                        .entry((fact.path.clone(), fact.symbol.clone()))
                        .or_default()
                        .push(fact);
                    continue;
                }
                let base = base.unwrap();
                for item in names.unwrap() {
                    import_names = import_names.saturating_add(1);
                    if import_names > MAX_INPUT {
                        return Err("Python reference import count budget exceeded".into());
                    }
                    index.charge(1)?;
                    let Some(imported) = item["name"].as_str().filter(|s| qualified(s)) else {
                        index
                            .wildcards
                            .entry((fact.path.clone(), fact.symbol.clone()))
                            .or_default()
                            .push(fact);
                        continue;
                    };
                    let alias = item["asname"].as_str();
                    if alias.is_some_and(|s| !name(s))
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
    // Canonicalize binding alternatives before choosing a boundary symbol.
    for bindings in index.scopes.values_mut() {
        bindings.sort_by(|a, b| a.fact.id.cmp(&b.fact.id));
    }
    let mut rows = Output::default();
    for site in &evidence.facts {
        index.charge(1)?;
        let (kind, class_symbol, member, header) = match site.kind.as_str() {
            "base" => ("base_type", site.symbol.as_str(), None, None),
            "attribute_annotation" => {
                let Some((owner, member)) = site.symbol.rsplit_once('.') else {
                    continue;
                };
                ("attribute_type", owner, Some(member), None)
            }
            "return_annotation" | "parameter_annotation" => {
                let (method, member) = if site.kind == "parameter_annotation" {
                    let Some((method, member)) = site.symbol.rsplit_once('.') else {
                        continue;
                    };
                    (method, Some(member))
                } else {
                    (site.symbol.as_str(), None)
                };
                let Some((class, _)) = method.rsplit_once('.') else {
                    continue;
                };
                let functions: Vec<_> = index
                    .at(&site.path, method)?
                    .into_iter()
                    .filter(|f| matches!(f.kind.as_str(), "function" | "async_function"))
                    .collect();
                if functions.len() != 1 {
                    continue;
                }
                (
                    if site.kind == "parameter_annotation" {
                        "parameter_type"
                    } else {
                        "return_type"
                    },
                    class,
                    member,
                    Some(method),
                )
            }
            _ => continue,
        };
        let Some(class) = index.unique(&site.path, class_symbol, "class")? else {
            continue;
        };
        let Some(&owner) = index.entities.get(class.id.as_str()) else {
            continue;
        };
        let Some(expr) = parse(&site.value) else {
            continue;
        };
        // Frozen explorer v1 already owns plain inheritance observations.
        if kind == "base_type" && matches!(expr, Expr::Name(_)) {
            continue;
        }
        let scope = if kind == "base_type" {
            class_symbol.rsplit_once('.').map_or("", |(owner, _)| owner)
        } else {
            class_symbol
        };
        let mut words = BTreeSet::new();
        references(&expr, kind, &mut words);
        index.charge(words.len())?;
        for (word, edge_kind) in words {
            if let Some(resolution) = index.resolve(site, scope, word, header)? {
                // A parameter's generic arguments do not identify a class
                // property merely because that property shares its name.
                let edge_member = if edge_kind == "type_argument" && header.is_some() {
                    None
                } else {
                    member
                };
                emit(
                    &mut rows,
                    owner,
                    edge_kind,
                    edge_member,
                    site,
                    resolution,
                    &[class],
                )?;
            }
        }
        // Only a direct, unique __init__, actual first receiver `self`, an
        // explicit annotation, and an exact simple saved store establish this
        // syntax observation. A signature alone never establishes a field.
        if kind != "parameter_type" {
            continue;
        }
        let method = header.unwrap();
        if method != format!("{class_symbol}.__init__") {
            continue;
        }
        let Some(member) = member else {
            continue;
        };
        if member == "self" {
            continue;
        }
        let method_facts = index.at(&site.path, method)?;
        index.charge(method_facts.len())?;
        let constructors: Vec<_> = method_facts
            .iter()
            .copied()
            .filter(|f| f.kind == "function")
            .collect();
        let signatures: Vec<_> = method_facts
            .iter()
            .copied()
            .filter(|f| f.kind == "signature")
            .collect();
        if constructors.len() != 1 || signatures.len() != 1 {
            continue;
        }
        // Decorators may change receiver semantics, including aliased staticmethod.
        if method_facts.iter().any(|f| f.kind == "decorator") {
            continue;
        }
        let signature: Value = serde_json::from_str(&signatures[0].value).unwrap_or(Value::Null);
        let Some(positional) = signature["positional"].as_array() else {
            continue;
        };
        if signature["truncated"] == true || positional.first() != Some(&json!("self")) {
            continue;
        }
        let Some(parameter) = index.unique(&site.path, &site.symbol, "parameter")? else {
            continue;
        };
        let Some(receiver) = index.unique(&site.path, &format!("{method}.self"), "parameter")?
        else {
            continue;
        };
        let parameter_annotations: Vec<_> = index
            .at(&site.path, &site.symbol)?
            .into_iter()
            .filter(|f| f.kind == "parameter_annotation")
            .collect();
        if parameter_annotations.len() != 1 {
            continue;
        }
        let in_signature = positional
            .iter()
            .chain(signature["keywordOnly"].as_array().into_iter().flatten())
            .filter(|v| v.as_str() == Some(member))
            .count()
            == 1;
        if !in_signature {
            continue;
        }
        let unstable = [member, "self"].iter().any(|local| {
            index
                .scopes
                .get(&(site.path.clone(), method.into(), (*local).into()))
                .is_none_or(|items| items.len() != 1 || items[0].fact.kind != "parameter")
        });
        if unstable
            || index
                .wildcards
                .contains_key(&(site.path.clone(), method.into()))
        {
            continue;
        }
        // Do not turn a generic argument or union constituent into the stored
        // parameter's class. Only a plain reference or generic head is eligible.
        let word = match &expr {
            Expr::Name(word) => word,
            Expr::Generic(head, _) => match head.as_ref() {
                Expr::Name(word) => word,
                _ => continue,
            },
            _ => continue,
        };
        let mut stores = Vec::new();
        for binding in method_facts.iter().copied().filter(|f| f.kind == "binding") {
            let value: Value = serde_json::from_str(&binding.value).unwrap_or(Value::Null);
            if value["source"].as_str() != Some(member) {
                continue;
            }
            let Some(field) = value["target"]
                .as_str()
                .and_then(|t| t.strip_prefix("self."))
                .filter(|s| name(s))
            else {
                continue;
            };
            stores.push((binding, field.to_string()));
        }
        if !stores.is_empty() {
            if let Some(resolution) = index.resolve(site, class_symbol, word, Some(method))? {
                for (binding, field) in stores {
                    emit(
                        &mut rows,
                        owner,
                        "stores_parameter",
                        Some(&field),
                        site,
                        resolution.clone(),
                        &[
                            class,
                            constructors[0],
                            signatures[0],
                            parameter,
                            receiver,
                            binding,
                        ],
                    )?;
                }
            }
        }
    }
    Ok(rows.rows.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{Diagnostic, SourceFile};

    fn fact(id: &str, kind: &str, path: &str, symbol: &str, value: &str) -> Fact {
        Fact {
            id: id.into(),
            kind: kind.into(),
            path: path.into(),
            line: 2,
            end_line: 9,
            symbol: symbol.into(),
            value: value.into(),
        }
    }

    fn module(e: &mut Evidence, path: &str, symbol: &str) {
        e.files.push(SourceFile {
            path: path.into(),
            sha256: "0".repeat(64),
        });
        e.facts.push(fact(
            &format!("module:{path}"),
            "module",
            path,
            symbol,
            symbol,
        ));
    }

    fn class(e: &mut Evidence, id: &str, path: &str, symbol: &str) {
        e.facts.push(fact(
            id,
            "class",
            path,
            symbol,
            symbol.rsplit('.').next().unwrap(),
        ));
    }

    fn bundle(e: &Evidence) -> Value {
        json!({"entities":e.facts.iter().filter(|f| f.kind == "class").map(|f| {
            json!({"id":format!("existing:{}",f.id),"kind":"class","symbol":f.symbol,"source":source(f)})
        }).collect::<Vec<_>>(), "relationships":[{"id":"legacy","kind":"inherits"}]})
    }

    fn fixture() -> Evidence {
        let mut e = Evidence::default();
        module(&mut e, "app.py", "app");
        module(&mut e, "pkg/types.py", "pkg.types");
        module(&mut e, "other.py", "other");
        class(&mut e, "app-class", "app.py", "app.Service");
        class(&mut e, "target", "pkg/types.py", "pkg.types.Repository");
        class(&mut e, "same-short-name", "other.py", "other.Repository");
        e.facts.push(fact(
            "import",
            "from_import",
            "app.py",
            "app",
            r#"{"module":"pkg.types","level":0,"names":[{"name":"Repository","asname":"Repo"}]}"#,
        ));
        e
    }

    fn annotation(e: &mut Evidence, expression: &str) {
        e.facts.push(fact(
            "annotation",
            "attribute_annotation",
            "app.py",
            "app.Service.repository",
            expression,
        ));
    }

    fn citations(row: &Value) -> BTreeSet<&str> {
        row["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["factId"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn exact_import_alias_ids_exhaustive_citations_and_unchanged_legacy_bundle() {
        let mut e = fixture();
        annotation(&mut e, "Repo");
        let b = bundle(&e);
        let before = b.clone();
        let rows = derive(&e, &b).unwrap();
        assert_eq!(b, before);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["targetId"], "existing:target");
        assert_eq!(row["sourceId"], "existing:app-class");
        assert_eq!(row["targetSymbol"], "pkg.types.Repository");
        assert_eq!(row["kind"], "attribute_type");
        assert!(row["unresolvedReason"].is_null());
        assert_eq!(row["id"], identity(row).unwrap());
        assert_eq!(row.as_object().unwrap().len(), 10);
        assert_eq!(
            citations(row),
            BTreeSet::from([
                "annotation",
                "app-class",
                "import",
                "module:app.py",
                "module:pkg/types.py",
                "target"
            ])
        );
        for citation in row["sources"].as_array().unwrap() {
            let f = e
                .facts
                .iter()
                .find(|f| f.id == citation["factId"].as_str().unwrap())
                .unwrap();
            assert_eq!(*citation, source(f));
        }
        assert!(rows.iter().all(|r| b["entities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entity| entity["id"] == r["sourceId"])));
    }

    #[test]
    fn absolute_module_alias_and_unaliased_dotted_import_rules() {
        for (import, expression) in [
            (
                r#"{"module":"","level":0,"names":[{"name":"pkg.types","asname":"types"}]}"#,
                "types.Repository",
            ),
            (
                r#"{"module":"","level":0,"names":[{"name":"pkg.types","asname":null}]}"#,
                "pkg.types.Repository",
            ),
        ] {
            let mut e = fixture();
            let f = e.facts.iter_mut().find(|f| f.id == "import").unwrap();
            f.kind = "import".into();
            f.value = import.into();
            annotation(&mut e, expression);
            assert_eq!(
                derive(&e, &bundle(&e)).unwrap()[0]["targetId"],
                "existing:target"
            );
        }
        let mut e = fixture();
        let f = e.facts.iter_mut().find(|f| f.id == "import").unwrap();
        f.kind = "import".into();
        f.value = r#"{"module":"","level":0,"names":[{"name":"pkg.types","asname":null}]}"#.into();
        annotation(&mut e, "types.Repository");
        assert!(derive(&e, &bundle(&e)).unwrap().is_empty());
    }

    #[test]
    fn relative_imports_use_saved_module_and_init_package_not_path_guessing() {
        for (path, current, level) in [
            ("unrelated/service.py", "pkg.service", 1),
            ("unrelated/__init__.py", "pkg", 1),
            ("unrelated/nested/service.py", "pkg.nested.service", 2),
        ] {
            let mut e = Evidence::default();
            module(&mut e, path, current);
            module(&mut e, "types.py", "pkg.types");
            class(&mut e, "owner", path, &format!("{current}.Service"));
            class(&mut e, "target", "types.py", "pkg.types.Repository");
            e.facts.push(fact("import", "from_import", path, current,
                &json!({"module":"types","level":level,"names":[{"name":"Repository","asname":"R"}]}).to_string()));
            e.facts.push(fact(
                "annotation",
                "attribute_annotation",
                path,
                &format!("{current}.Service.repo"),
                "R",
            ));
            assert_eq!(
                derive(&e, &bundle(&e)).unwrap()[0]["targetId"],
                "existing:target"
            );
        }
    }

    #[test]
    fn namespace_submodule_from_imports_match_direct_import_and_cite_actual_module() {
        for failed_parent in [false, true] {
            for (id, kind, value) in [
                (
                    "direct-import",
                    "import",
                    r#"{"module":"","level":0,"names":[{"name":"pkg.types","asname":"types"}]}"#,
                ),
                (
                    "absolute-from",
                    "from_import",
                    r#"{"module":"pkg","level":0,"names":[{"name":"types","asname":"types"}]}"#,
                ),
                (
                    "relative-from",
                    "from_import",
                    r#"{"module":"","level":1,"names":[{"name":"types","asname":null}]}"#,
                ),
            ] {
                let mut e = Evidence::default();
                module(&mut e, "client.py", "pkg.client");
                module(&mut e, "pkg/types.py", "pkg.types");
                class(&mut e, "owner", "client.py", "pkg.client.Service");
                class(&mut e, "target", "pkg/types.py", "pkg.types.Repository");
                if failed_parent {
                    module(&mut e, "pkg/__init__.py", "pkg");
                    e.diagnostics.push(Diagnostic {
                        code: "parse_failure".into(),
                        path: "pkg/__init__.py".into(),
                        message: "not analyzed".into(),
                    });
                }
                e.facts
                    .push(fact(id, kind, "client.py", "pkg.client", value));
                e.facts.push(fact(
                    "annotation",
                    "attribute_annotation",
                    "client.py",
                    "pkg.client.Service.repository",
                    "types.Repository",
                ));
                let b = bundle(&e);
                let rows = derive(&e, &b).unwrap();
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0]["targetId"], "existing:target");
                assert_eq!(rows[0]["targetSymbol"], "pkg.types.Repository");
                assert!(rows[0]["unresolvedReason"].is_null());
                assert_eq!(
                    citations(&rows[0]),
                    BTreeSet::from([
                        "annotation",
                        "owner",
                        "target",
                        id,
                        "module:client.py",
                        "module:pkg/types.py",
                    ])
                );
                e.facts.reverse();
                assert_eq!(derive(&e, &b).unwrap(), rows);
            }
        }
    }

    #[test]
    fn namespace_submodule_from_import_keeps_intermediate_class_module_collision() {
        let mut e = fixture();
        e.facts.iter_mut().find(|f| f.id == "import").unwrap().value =
            r#"{"module":"pkg","level":0,"names":[{"name":"types","asname":"types"}]}"#.into();
        module(&mut e, "pkg/types/Repository.py", "pkg.types.Repository");
        class(
            &mut e,
            "nested",
            "pkg/types/Repository.py",
            "pkg.types.Repository.Nested",
        );
        annotation(&mut e, "types.Repository.Nested");
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0]["targetId"].is_null());
        assert_eq!(rows[0]["unresolvedReason"], "ambiguous_saved_binding");
        assert!(citations(&rows[0]).contains("import"));
        assert!(citations(&rows[0]).contains("module:pkg/types.py"));
        assert!(citations(&rows[0]).contains("target"));
        assert!(citations(&rows[0]).contains("module:pkg/types/Repository.py"));
    }

    #[test]
    fn local_declarations_qualified_owner_chains_and_no_capitalization_heuristic() {
        let mut e = fixture();
        class(&mut e, "local", "app.py", "app.Local");
        class(&mut e, "inner", "app.py", "app.Local.Inner");
        annotation(&mut e, "Local.Inner BitOr str BitOr UnboundCapitalized");
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["targetId"], "existing:inner");
        e.facts.push(fact(
            "rebind",
            "binding_invalidation",
            "app.py",
            "app",
            r#"{"target":"Local"}"#,
        ));
        assert!(derive(&e, &bundle(&e))
            .unwrap()
            .iter()
            .all(|r| r["targetId"].is_null()));
    }

    #[test]
    fn generic_base_heads_and_arguments_are_not_confused_with_inheritance() {
        let mut e = fixture();
        class(&mut e, "base", "app.py", "app.Base");
        e.facts.push(fact(
            "generic-base",
            "base",
            "app.py",
            "app.Service",
            "Base[Repo]",
        ));
        e.facts
            .push(fact("plain-base", "base", "app.py", "app.Service", "Base"));
        annotation(&mut e, "Base[[Repo, str]]");
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 4);
        assert!(rows
            .iter()
            .any(|r| r["kind"] == "base_type" && r["targetId"] == "existing:base"));
        assert!(!rows
            .iter()
            .any(|r| r["kind"] == "base_type" && r["targetId"] == "existing:target"));
        assert_eq!(
            rows.iter().filter(|r| r["kind"] == "type_argument").count(),
            2
        );
        assert!(rows.iter().all(|r| !citations(r).contains("plain-base")));
    }

    fn constructor(e: &mut Evidence) {
        for (id, kind, symbol, value) in [
            ("ctor", "function", "app.Service.__init__", "__init__"),
            (
                "sig",
                "signature",
                "app.Service.__init__",
                r#"{"positional":["self","repository"],"positionalOnly":0,"keywordOnly":[]}"#,
            ),
            ("self", "parameter", "app.Service.__init__.self", "self"),
            (
                "param",
                "parameter",
                "app.Service.__init__.repository",
                "repository",
            ),
            (
                "param-type",
                "parameter_annotation",
                "app.Service.__init__.repository",
                "Repo",
            ),
        ] {
            e.facts.push(fact(id, kind, "app.py", symbol, value));
        }
    }

    #[test]
    fn constructor_parameter_only_is_not_a_field_store_and_store_has_all_proofs() {
        let mut e = fixture();
        constructor(&mut e);
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["kind"], "parameter_type");
        e.facts.push(fact(
            "store",
            "binding",
            "app.py",
            "app.Service.__init__",
            r#"{"source":"repository","target":"self.repository"}"#,
        ));
        let rows = derive(&e, &bundle(&e)).unwrap();
        let store = rows
            .iter()
            .find(|r| r["kind"] == "stores_parameter")
            .unwrap();
        assert_eq!(store["targetId"], "existing:target");
        assert_eq!(store["memberName"], "repository");
        assert_eq!(
            citations(store),
            BTreeSet::from([
                "app-class",
                "ctor",
                "sig",
                "self",
                "param",
                "param-type",
                "store",
                "import",
                "module:app.py",
                "module:pkg/types.py",
                "target"
            ])
        );
    }

    #[test]
    fn return_annotations_are_direct_methods_not_nested_functions_or_fields() {
        let mut e = fixture();
        e.facts.push(fact(
            "method",
            "function",
            "app.py",
            "app.Service.run",
            "run",
        ));
        e.facts.push(fact(
            "return",
            "return_annotation",
            "app.py",
            "app.Service.run",
            "Repo",
        ));
        e.facts.push(fact(
            "nested",
            "function",
            "app.py",
            "app.Service.run.nested",
            "nested",
        ));
        e.facts.push(fact(
            "nested-return",
            "return_annotation",
            "app.py",
            "app.Service.run.nested",
            "Repo",
        ));
        e.facts.push(fact(
            "not-field",
            "attribute_annotation",
            "app.py",
            "app.Service.run.field",
            "Repo",
        ));
        // A body-local binding is not the annotation's lexical lookup environment.
        e.facts.push(fact(
            "local",
            "binding",
            "app.py",
            "app.Service.run",
            r#"{"source":"other","target":"Repo"}"#,
        ));
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["kind"], "return_type");
        assert_eq!(rows[0]["targetId"], "existing:target");
    }

    #[test]
    fn missing_extraction_existing_file_missing_declaration_and_external_boundaries() {
        for (remove_module, failure, expected) in [
            (false, Some("parse_failure"), "missing_extraction"),
            (
                false,
                Some("python_native_file_status"),
                "missing_extraction",
            ),
            (false, None, "target_not_declared"),
            (true, None, "external_or_unscanned_module"),
        ] {
            let mut e = fixture();
            e.facts
                .retain(|f| f.id != "target" && (!remove_module || f.id != "module:pkg/types.py"));
            if remove_module {
                e.files.retain(|f| f.path != "pkg/types.py");
            }
            if let Some(code) = failure {
                e.diagnostics.push(Diagnostic {
                    code: code.into(),
                    path: "pkg/types.py".into(),
                    message: "not analyzed".into(),
                });
            }
            annotation(&mut e, "Repo");
            let rows = derive(&e, &bundle(&e)).unwrap();
            assert_eq!(rows.len(), 1);
            assert!(rows[0]["targetId"].is_null());
            assert_eq!(rows[0]["targetSymbol"], "pkg.types.Repository");
            assert_eq!(rows[0]["unresolvedReason"], expected);
            assert!(citations(&rows[0]).contains("import"));
            assert_eq!(
                citations(&rows[0]).contains("module:pkg/types.py"),
                !remove_module
            );
        }
    }

    #[test]
    fn recorded_import_variable_parameter_and_wildcard_conflicts_never_resolve() {
        for (id, kind, symbol, value) in [
            (
                "second-import",
                "from_import",
                "app",
                r#"{"module":"other","level":0,"names":[{"name":"Repository","asname":"Repo"}]}"#,
            ),
            (
                "write",
                "binding",
                "app",
                r#"{"source":"other","target":"Repo"}"#,
            ),
            (
                "invalidate",
                "binding_invalidation",
                "app",
                r#"{"target":"Repo"}"#,
            ),
            (
                "wildcard",
                "from_import",
                "app",
                r#"{"module":"other","level":0,"names":[{"name":"*","asname":null}]}"#,
            ),
            ("shadow", "parameter", "app.Service.__init__.Repo", "Repo"),
        ] {
            let mut e = fixture();
            constructor(&mut e);
            e.facts.push(fact(id, kind, "app.py", symbol, value));
            let rows = derive(&e, &bundle(&e)).unwrap();
            assert_eq!(rows.len(), 1);
            assert!(rows[0]["targetId"].is_null());
            assert_eq!(rows[0]["unresolvedReason"], "ambiguous_saved_binding");
            assert!(citations(&rows[0]).contains(id));
        }
    }

    #[test]
    fn receiver_reassignment_decorators_and_parameter_reassignment_prevent_stores() {
        for (kind, value) in [
            ("binding", r#"{"target":"repository","source":"other"}"#),
            ("binding_invalidation", r#"{"target":"self"}"#),
            ("decorator", "staticmethod"),
            (
                "signature",
                r#"{"positional":["other","repository"],"keywordOnly":[]}"#,
            ),
        ] {
            let mut e = fixture();
            constructor(&mut e);
            e.facts.push(fact(
                "store",
                "binding",
                "app.py",
                "app.Service.__init__",
                r#"{"source":"repository","target":"self.repository"}"#,
            ));
            if kind == "signature" {
                e.facts.retain(|f| f.id != "sig");
            }
            e.facts.push(fact(
                "conflict",
                kind,
                "app.py",
                "app.Service.__init__",
                value,
            ));
            assert!(!derive(&e, &bundle(&e))
                .unwrap()
                .iter()
                .any(|r| r["kind"] == "stores_parameter"));
        }
    }

    #[test]
    fn malformed_json_opaque_annotations_and_arbitrary_calls_are_not_mined_for_names() {
        for expression in [
            "<literal>",
            "'Repo'",
            "...",
            "Repo...",
            "make(Repo)",
            "Repo[<literal>]",
            "Repo[",
            "Repo + Repo",
            "Repo[Other(...)]",
        ] {
            let mut e = fixture();
            annotation(&mut e, expression);
            assert!(derive(&e, &bundle(&e)).unwrap().is_empty(), "{expression}");
        }
        let mut e = fixture();
        annotation(&mut e, "Repo");
        e.facts.iter_mut().find(|f| f.id == "import").unwrap().value = "{".into();
        assert!(derive(&e, &bundle(&e)).unwrap().is_empty());
        assert!(identity(&Value::Null).is_err());
    }

    #[test]
    fn duplicate_module_or_class_identities_never_resolve_and_no_new_entities() {
        for duplicate_module in [true, false] {
            let mut e = fixture();
            annotation(&mut e, "Repo");
            if duplicate_module {
                module(&mut e, "elsewhere.py", "pkg.types");
            } else {
                class(&mut e, "duplicate", "pkg/types.py", "pkg.types.Repository");
            }
            let rows = derive(&e, &bundle(&e)).unwrap();
            assert_eq!(rows[0]["unresolvedReason"], "ambiguous_saved_binding");
            assert!(rows[0]["targetId"].is_null());
        }
        let mut e = fixture();
        annotation(&mut e, "Repo");
        let mut b = bundle(&e);
        b["entities"]
            .as_array_mut()
            .unwrap()
            .retain(|v| v["id"] != "existing:target");
        let before = b.clone();
        let rows = derive(&e, &b).unwrap();
        assert_eq!(rows[0]["unresolvedReason"], "unsupported_reference");
        assert_eq!(b, before);
    }

    #[test]
    fn target_wildcards_and_class_module_namespace_collisions_are_ambiguous() {
        let mut e = fixture();
        annotation(&mut e, "Repo");
        e.facts.push(fact(
            "target-wildcard",
            "from_import",
            "pkg/types.py",
            "pkg.types",
            r#"{"module":"elsewhere","level":0,"names":[{"name":"*"}]}"#,
        ));
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows[0]["unresolvedReason"], "ambiguous_saved_binding");
        assert!(citations(&rows[0]).contains("target-wildcard"));

        let mut e = fixture();
        annotation(&mut e, "Repo");
        module(&mut e, "pkg/types/Repository.py", "pkg.types.Repository");
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows[0]["unresolvedReason"], "ambiguous_saved_binding");
        assert!(citations(&rows[0]).contains("module:pkg/types/Repository.py"));
    }

    #[test]
    fn nested_function_stores_are_not_constructor_stores() {
        let mut e = fixture();
        constructor(&mut e);
        e.facts.push(fact(
            "nested",
            "function",
            "app.py",
            "app.Service.__init__.nested",
            "nested",
        ));
        e.facts.push(fact(
            "nested-store",
            "binding",
            "app.py",
            "app.Service.__init__.nested",
            r#"{"source":"repository","target":"self.repository"}"#,
        ));
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["kind"], "parameter_type");
    }

    #[test]
    fn fact_and_entity_reordering_are_deterministic_and_identity_ignores_only_id() {
        let mut e = fixture();
        constructor(&mut e);
        annotation(&mut e, "Repo");
        let mut b = bundle(&e);
        let expected = derive(&e, &b).unwrap();
        e.facts.reverse();
        e.files.reverse();
        b["entities"].as_array_mut().unwrap().reverse();
        assert_eq!(derive(&e, &b).unwrap(), expected);
        let mut row = expected[0].clone();
        let id = identity(&row).unwrap();
        row["id"] = json!("not authoritative");
        assert_eq!(identity(&row).unwrap(), id);
        row["label"] = json!("different explanation");
        assert_ne!(identity(&row).unwrap(), id);
        e.facts.push(fact(
            "conflicting-import",
            "from_import",
            "app.py",
            "app",
            r#"{"module":"other","level":0,"names":[{"name":"Repository","asname":"Repo"}]}"#,
        ));
        let ambiguous = derive(&e, &b).unwrap();
        e.facts.reverse();
        assert_eq!(derive(&e, &b).unwrap(), ambiguous);
        assert_eq!(KINDS.len(), 6);
        assert_eq!(REASONS.len(), 5);
    }

    #[test]
    fn irrelevant_calls_and_large_legitimate_buckets_do_not_block_observations() {
        let mut e = fixture();
        e.facts
            .push(fact("run", "function", "app.py", "app.Service.run", "run"));
        e.facts.push(fact(
            "return",
            "return_annotation",
            "app.py",
            "app.Service.run",
            "Repo",
        ));
        for i in 0..300 {
            e.facts.push(fact(
                &format!("call-{i}"),
                "call",
                "app.py",
                "app.Service.run",
                "work()",
            ));
            e.facts.push(fact(
                &format!("binding-{i}"),
                "binding",
                "app.py",
                "app.Service.run",
                &json!({"target":format!("local_{i}"),"source":"other"}).to_string(),
            ));
            e.facts.push(fact(
                &format!("field-{i}"),
                "attribute_annotation",
                "app.py",
                &format!("app.Service.field_{i}"),
                "Repo",
            ));
        }
        // Opaque unrelated saved identities still count toward global bytes,
        // but are not new per-symbol admission requirements for this producer.
        e.facts.push(fact(
            "opaque-call",
            "call",
            "app.py",
            &"x".repeat(5000),
            "work()",
        ));
        e.facts
            .push(fact("opaque-module", "module", "opaque.py", "", ""));
        let b = bundle(&e);
        let rows = derive(&e, &b).unwrap();
        assert_eq!(rows.len(), 301);
        assert!(rows.iter().all(|r| r["targetId"] == "existing:target"));
        e.facts.reverse();
        assert_eq!(derive(&e, &b).unwrap(), rows);
    }

    #[test]
    fn nested_class_annotations_skip_outer_class_but_bases_use_surrounding_body() {
        let mut e = fixture();
        class(&mut e, "outer", "app.py", "app.Outer");
        class(&mut e, "outer-repo", "app.py", "app.Outer.Repo");
        class(&mut e, "inner", "app.py", "app.Outer.Inner");
        e.facts.push(fact(
            "inner-field",
            "attribute_annotation",
            "app.py",
            "app.Outer.Inner.field",
            "Repo",
        ));
        e.facts.push(fact(
            "inner-base",
            "base",
            "app.py",
            "app.Outer.Inner",
            "Repo[Repo]",
        ));
        e.facts.push(fact(
            "inner-method",
            "function",
            "app.py",
            "app.Outer.Inner.run",
            "run",
        ));
        e.facts.push(fact(
            "inner-return",
            "return_annotation",
            "app.py",
            "app.Outer.Inner.run",
            "Repo",
        ));
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 4);
        for row in &rows {
            assert_eq!(row["sourceId"], "existing:inner");
            if citations(row).contains("inner-base") {
                assert_eq!(row["targetId"], "existing:outer-repo");
                assert!(!citations(row).contains("import"));
            } else {
                assert_eq!(row["targetId"], "existing:target");
                assert!(citations(row).contains("import"));
                assert!(!citations(row).contains("outer-repo"));
            }
        }
    }

    #[test]
    fn imported_class_module_collision_at_intermediate_boundary_stays_unresolved() {
        let mut e = fixture();
        module(&mut e, "pkg/types/Repository.py", "pkg.types.Repository");
        class(
            &mut e,
            "module-nested",
            "pkg/types/Repository.py",
            "pkg.types.Repository.Nested",
        );
        annotation(&mut e, "Repo.Nested");
        let b = bundle(&e);
        let rows = derive(&e, &b).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0]["targetId"].is_null());
        assert_eq!(rows[0]["targetSymbol"], "pkg.types.Repository.Nested");
        assert_eq!(rows[0]["unresolvedReason"], "ambiguous_saved_binding");
        assert!(citations(&rows[0]).contains("target"));
        assert!(citations(&rows[0]).contains("module:pkg/types/Repository.py"));
        e.facts.reverse();
        assert_eq!(derive(&e, &b).unwrap(), rows);
    }

    #[test]
    fn dotted_import_alternatives_choose_compatible_support_in_either_order() {
        let mut expected = None;
        for separate in [false, true] {
            for reversed in [false, true] {
                let mut e = fixture();
                e.facts.retain(|f| f.id != "import");
                let mut names = vec!["pkg.other", "pkg.types"];
                if reversed {
                    names.reverse();
                }
                if separate {
                    for imported in names {
                        e.facts.push(fact(imported, "import", "app.py", "app",
                            &json!({"module":"","level":0,"names":[{"name":imported,"asname":null}]}).to_string()));
                    }
                } else {
                    e.facts.push(fact(
                        "combined",
                        "import",
                        "app.py",
                        "app",
                        &json!({"module":"","level":0,"names":names.into_iter().map(|n| {
                            json!({"name":n,"asname":null})
                        }).collect::<Vec<_>>()} )
                        .to_string(),
                    ));
                }
                annotation(&mut e, "pkg.types.Repository");
                let b = bundle(&e);
                let rows = derive(&e, &b).unwrap();
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0]["targetId"], "existing:target");
                assert!(citations(&rows[0]).contains(if separate {
                    "pkg.types"
                } else {
                    "combined"
                }));
                assert!(!citations(&rows[0]).contains("pkg.other"));
                e.facts.reverse();
                assert_eq!(derive(&e, &b).unwrap(), rows);
                if separate {
                    if let Some(expected) = &expected {
                        assert_eq!(&rows, expected);
                    }
                    expected = Some(rows);
                }
            }
        }
    }

    #[test]
    fn unscanned_exact_import_module_does_not_borrow_scanned_or_failed_ancestor() {
        for failure in [
            None,
            Some("parse_failure"),
            Some("python_native_file_status"),
        ] {
            let mut e = fixture();
            e.facts.retain(|f| f.path != "pkg/types.py");
            e.files.retain(|f| f.path != "pkg/types.py");
            module(&mut e, "pkg/__init__.py", "pkg");
            if let Some(code) = failure {
                e.diagnostics.push(Diagnostic {
                    code: code.into(),
                    path: "pkg/__init__.py".into(),
                    message: "not analyzed".into(),
                });
            }
            annotation(&mut e, "Repo");
            let rows = derive(&e, &bundle(&e)).unwrap();
            assert_eq!(rows.len(), 1);
            assert!(rows[0]["targetId"].is_null());
            assert_eq!(rows[0]["targetSymbol"], "pkg.types.Repository");
            assert_eq!(rows[0]["unresolvedReason"], "external_or_unscanned_module");
            assert!(citations(&rows[0]).contains("import"));
            assert!(!citations(&rows[0]).contains("module:pkg/__init__.py"));
        }
    }

    #[test]
    fn method_parameter_type_arguments_do_not_identify_same_named_properties() {
        let mut e = fixture();
        for (id, kind, symbol, value) in [
            (
                "configure",
                "function",
                "app.Service.configure",
                "configure",
            ),
            (
                "parameter",
                "parameter",
                "app.Service.configure.repository",
                "repository",
            ),
            (
                "parameter-type",
                "parameter_annotation",
                "app.Service.configure.repository",
                "list[Repo]",
            ),
            (
                "other-store",
                "binding",
                "app.Service.configure",
                r#"{"target":"self.repository","source":"other"}"#,
            ),
            (
                "class-field",
                "attribute_annotation",
                "app.Service.repository",
                "list[Repo]",
            ),
            (
                "return-type",
                "return_annotation",
                "app.Service.configure",
                "list[Repo]",
            ),
        ] {
            e.facts.push(fact(id, kind, "app.py", symbol, value));
        }
        let rows = derive(&e, &bundle(&e)).unwrap();
        assert_eq!(rows.len(), 3);
        for row in rows {
            assert_eq!(row["kind"], "type_argument");
            assert_eq!(row["targetId"], "existing:target");
            if citations(&row).contains("class-field") {
                assert_eq!(row["memberName"], "repository");
            } else {
                assert!(row["memberName"].is_null());
            }
            assert!(!citations(&row).contains("other-store"));
        }
    }

    // A deliberately local-class-only index keeps charge-unit tests independent
    // of derive's setup cost while using the same synthetic saved authorities.
    fn local_index<'a>(e: &'a Evidence, b: &'a Value) -> Index<'a> {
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
            inventory: e.files.iter().map(|f| f.path.as_str()).collect(),
            visits: 0,
        };
        for f in &e.facts {
            index.ids.insert(f.id.as_str(), f);
            if indexed_kind(&f.kind) {
                index
                    .symbols
                    .entry((&f.path, &f.symbol))
                    .or_default()
                    .push(f);
            }
            if f.kind == "module" {
                index.modules.entry(&f.value).or_default().push(f);
                index.paths.entry(&f.path).or_default().push(f);
            }
            if f.kind == "class" {
                index.classes.entry(&f.symbol).or_default().push(f);
                let (owner, local) = f.symbol.rsplit_once('.').unwrap();
                index
                    .scopes
                    .entry((f.path.clone(), owner.into(), local.into()))
                    .or_default()
                    .push(Binding {
                        fact: f,
                        target: Some(f.symbol.clone()),
                        module: None,
                        required: None,
                    });
            }
        }
        for entity in b["entities"].as_array().unwrap() {
            index.entities.insert(
                entity["source"]["factId"].as_str().unwrap(),
                entity["id"].as_str().unwrap(),
            );
        }
        index
    }

    #[test]
    fn prefix_and_target_owner_walks_are_charged_and_repeated_words_resolve_once() {
        fn evidence(module_name: &str, nested_target: bool) -> Evidence {
            let mut e = Evidence::default();
            module(&mut e, "source.py", module_name);
            class(
                &mut e,
                "owner",
                "source.py",
                &format!("{module_name}.Service"),
            );
            class(&mut e, "repo", "source.py", &format!("{module_name}.Repo"));
            if nested_target {
                class(
                    &mut e,
                    "nested",
                    "source.py",
                    &format!("{module_name}.Repo.Nested"),
                );
            }
            e.facts.push(fact(
                "site",
                "attribute_annotation",
                "source.py",
                &format!("{module_name}.Service.field"),
                "Repo",
            ));
            e
        }
        let mut costs = Vec::new();
        for module_name in ["a", "a.b.c.d"] {
            let e = evidence(module_name, false);
            let b = bundle(&e);
            let site = e.facts.iter().find(|f| f.id == "site").unwrap();
            let mut index = local_index(&e, &b);
            let scope = format!("{module_name}.Service");
            assert!(index
                .resolve(site, &scope, "Repo", None)
                .unwrap()
                .unwrap()
                .target
                .is_some());
            let cost = index.visits;
            costs.push(cost);
            let expression = parse(&vec!["Repo"; 32].join(" BitOr ")).unwrap();
            let mut words = BTreeSet::new();
            references(&expression, "attribute_type", &mut words);
            assert_eq!(words, BTreeSet::from([("Repo", "attribute_type")]));
            let mut index = local_index(&e, &b);
            index.visits = MAX_VISITS - cost;
            for (word, _) in words {
                assert!(index
                    .resolve(site, &scope, word, None)
                    .unwrap()
                    .unwrap()
                    .target
                    .is_some());
            }
            assert_eq!(index.visits, MAX_VISITS);
            assert!(index.resolve(site, &scope, "Repo", None).is_err());
        }
        // Only three extra namespace-prefix iterations differ here. Module
        // names with dots must not make the walk invisible to the quota.
        assert_eq!(costs[1], costs[0] + 3);

        let e = evidence("a", true);
        let b = bundle(&e);
        let site = e.facts.iter().find(|f| f.id == "site").unwrap();
        let mut index = local_index(&e, &b);
        assert!(index
            .resolve(site, "a.Service", "Repo.Nested", None)
            .unwrap()
            .unwrap()
            .target
            .is_some());
        // One more prefix, one more owner iteration, its binding visit, and
        // the exact enclosing-class bucket read (lookup plus one declaration).
        assert_eq!(index.visits, costs[0] + 5);
        let mut index = local_index(&e, &b);
        index.visits = MAX_VISITS - costs[0] - 4;
        assert!(index
            .resolve(site, "a.Service", "Repo.Nested", None)
            .is_err());
    }

    #[test]
    fn closed_expression_grammar_and_budgets_fail_without_panics() {
        for expression in [
            "Repo",
            "a.Repo[T]",
            "Mapping[[K, V]]",
            "A BitOr B",
            "(A, B)",
        ] {
            assert!(parse(expression).is_some(), "{expression}");
        }
        for expression in [
            "A BitOr",
            "f(A)",
            "A[... ]",
            "A | B",
            "[A][B]",
            "A BitOr B()",
        ] {
            assert!(parse(expression).is_none(), "{expression}");
        }
        assert!(parse(&format!("{}A{}", "[".repeat(40), "]".repeat(40))).is_none());
        assert!(parse(&"A".repeat(4097)).is_none());
        let mut e = fixture();
        annotation(&mut e, "Repo");
        for i in 0..33 {
            e.facts.push(fact(
                &format!("wildcard-{i}"),
                "from_import",
                "app.py",
                "app",
                r#"{"module":"other","level":0,"names":[{"name":"*"}]}"#,
            ));
        }
        assert!(derive(&e, &bundle(&e))
            .unwrap_err()
            .contains("citation budget"));
    }
}
