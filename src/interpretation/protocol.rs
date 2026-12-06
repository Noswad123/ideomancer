use super::{encoded, hash, rows};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const VERSION: &str = "ideomancer.interpretation.v1";
const MAX_PACKET: usize = 1024 * 1024;
const MAX_REFS: usize = 8192;
const MAX_CITATIONS: usize = 4096;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Manifest {
    schema_version: String,
    baseline_sha256: String,
    entity_overrides: Vec<EntityOverride>,
    group_overrides: Vec<GroupOverride>,
    uncertainties: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EntityOverride {
    entity_id: String,
    label: String,
    secondary_label: String,
    description: String,
    evidence_ids: Vec<String>,
    rationale: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GroupOverride {
    group_id: String,
    label: String,
    description: String,
    evidence_ids: Vec<String>,
    rationale: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Response {
    protocol_version: String,
    request_id: String,
    model: String,
    status: String,
    output: Manifest,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Failure {
    protocol_version: String,
    request_id: String,
    status: String,
    error: String,
    error_kind: Option<String>,
}

fn text(value: &str, empty: bool) -> Result<(), String> {
    if value.len() > 4096
        || (!empty && value.trim().is_empty())
        || value
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(
            "Interpretation text must be bounded to 4096 bytes and contain no unsafe controls"
                .into(),
        );
    }
    Ok(())
}

// Count every container entry, not only unique IDs. This covers repeated group
// memberships, source ranges, members and citations before packet serialization.
fn budget(value: &Value, count: &mut usize) -> Result<(), String> {
    match value {
        Value::String(s) => text(s, true)?,
        Value::Array(values) => {
            *count = count.saturating_add(values.len());
            if *count > 65536 {
                return Err("Interpretation packet entry budget exceeded".into());
            }
            for value in values {
                budget(value, count)?;
            }
        }
        Value::Object(values) => {
            *count = count.saturating_add(values.len());
            if *count > 65536 {
                return Err("Interpretation packet entry budget exceeded".into());
            }
            for (key, value) in values {
                text(key, false)?;
                budget(value, count)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn citation(sources: &mut BTreeMap<String, Value>, source: &Value) -> Result<(), String> {
    if source.is_null() {
        return Ok(());
    }
    let id = source["factId"]
        .as_str()
        .ok_or("Missing source citation ID")?;
    text(id, false)?;
    if let Some(previous) = sources.get(id) {
        if !previous.is_null() && previous != source {
            return Err("Conflicting saved source citations".into());
        }
    }
    sources.insert(id.into(), source.clone());
    if sources.len() > MAX_CITATIONS {
        return Err("Interpretation citation limit exceeded; no input was truncated".into());
    }
    Ok(())
}

pub(super) fn packet(baseline: &Value, baseline_sha: &str) -> Result<Value, String> {
    let bundle = &baseline["bundle"];
    let entities = rows(bundle, "entities")?;
    let groups = rows(&baseline["presentation"], "groups")?;
    if entities.len() > 500 || groups.len() > 128 {
        return Err("Interpretation input exceeds 500 entities or 128 groups; no targets were silently omitted".into());
    }
    let mut sources = BTreeMap::new();
    let mut targets = Vec::new();
    let mut refs = 0_usize;
    for entity in entities {
        citation(&mut sources, &entity["source"])?;
        let members = rows(entity, "members")?;
        if members.len() > 127 {
            return Err("Interpretation entity exceeds 128 citation/member references".into());
        }
        let mut ids = BTreeSet::new();
        ids.insert(
            entity["source"]["factId"]
                .as_str()
                .ok_or("Missing entity citation")?
                .to_string(),
        );
        let mut normalized_members = Vec::new();
        for member in members {
            citation(&mut sources, &member["source"])?;
            if let Some(id) = member["source"]["factId"].as_str() {
                ids.insert(id.to_string());
            }
            normalized_members.push(
                json!({"name":member["name"],"kind":member["kind"],"source":member["source"]}),
            );
        }
        refs += ids.len() + members.len();
        targets.push(
            json!({"entityId":entity["id"],"kind":entity["kind"],"name":entity["name"],
            "symbol":entity["symbol"],"role":entity["role"],"ownerId":entity["ownerId"],
            "httpMethod":entity["httpMethod"],"routePath":entity["routePath"],
            "members":normalized_members,"evidenceIds":ids}),
        );
    }
    // Deliver only normalized source citations, never raw expressions, signatures,
    // whole evidence facts, diagrams, or source text.
    for call in rows(bundle, "calls")? {
        citation(&mut sources, &call["source"])?;
    }
    for relation in rows(bundle, "relationships")? {
        let citations = rows(relation, "sources")?;
        if citations.len() > 128 {
            return Err("Interpretation relationship citation limit exceeded".into());
        }
        refs += citations.len();
        for source in citations {
            citation(&mut sources, source)?;
        }
    }
    for group in groups {
        let ids = rows(group, "evidenceIds")?;
        let members = rows(group, "entityIds")?;
        if ids.len() > 128 || members.len() > 128 {
            return Err("Interpretation group reference limit exceeded".into());
        }
        refs += ids.len() + members.len();
        for id in ids {
            let id = id.as_str().ok_or("Invalid group citation ID")?;
            text(id, false)?;
            // Some ownership proofs exist only as group citations in the
            // portable bundle. Null explicitly means no delivered source range.
            sources.entry(id.into()).or_insert(Value::Null);
        }
    }
    refs += rows(bundle, "calls")?.len();
    if refs > MAX_REFS || sources.len() > MAX_CITATIONS {
        return Err("Interpretation aggregate citation/reference limit exceeded".into());
    }
    let evidence: Vec<_> = sources
        .into_iter()
        .map(|(id, source)| json!({"factId":id,"source":source}))
        .collect();
    let packet = json!({"schemaVersion":"ideomancer.interpretation-packet.v1","baselineSha256":baseline_sha,
        "entities":targets,"groups":groups,"evidence":evidence,
        "deliveredEntityIds":entities.iter().map(|e| e["id"].clone()).collect::<Vec<_>>(),
        "deliveredGroupIds":groups.iter().map(|g| g["id"].clone()).collect::<Vec<_>>(),
        "coverage":{"complete":true,"entityCount":entities.len(),"groupCount":groups.len(),
            "scope":"All baseline targets and known source citations. No raw source or whole evidence records. Missing semantic annotations are not evidence of absence."}});
    budget(&packet, &mut 0)?;
    if encoded(&packet)?.len() > MAX_PACKET {
        return Err("Interpretation packet exceeds 1 MiB; no input was truncated".into());
    }
    Ok(packet)
}

// V2 deliberately does not use a sliced baseline: its hash always identifies the
// complete frozen document, while authority comes only from delivered IDs.
#[cfg(test)]
pub(super) fn packet_for(
    baseline: &Value,
    baseline_sha: &str,
    entity_ids: &[String],
    group_ids: &[String],
) -> Result<Value, String> {
    PacketBuilder::new(baseline, baseline_sha)?.packet(entity_ids, group_ids)
}

pub(super) struct PacketBuilder<'a> {
    baseline: &'a Value,
    baseline_sha: &'a str,
    entities: BTreeMap<String, &'a Value>,
    groups: BTreeMap<String, &'a Value>,
    cached: BTreeMap<(bool, String, usize), Result<LocalTarget, String>>,
    #[cfg(test)]
    pub(super) packet_builds: usize,
}

pub(super) struct TargetCost {
    pub bytes: usize,
    pub evidence: BTreeMap<String, usize>,
}

#[derive(Clone)]
struct LocalTarget {
    row: Value,
    sources: BTreeMap<String, Value>,
    refs: usize,
    complete: bool,
}

fn target_index(values: &[Value]) -> Result<BTreeMap<String, &Value>, String> {
    let mut index = BTreeMap::new();
    for value in values {
        // Overlong exact IDs remain assignments, but cannot become packets.
        let id = value["id"]
            .as_str()
            .ok_or("Missing interpretation target ID")?;
        if id.is_empty() || index.insert(id.to_string(), value).is_some() {
            return Err("Empty or duplicate interpretation target ID".into());
        }
    }
    Ok(index)
}

fn normalized_source(source: &Value) -> Result<Value, String> {
    let id = source["factId"]
        .as_str()
        .ok_or("Missing source citation ID")?;
    text(id, false)?;
    let path = source["path"]
        .as_str()
        .ok_or("Missing source citation path")?;
    text(path, false)?;
    let line = source["line"]
        .as_u64()
        .ok_or("Missing source citation line")?;
    let end = source["endLine"]
        .as_u64()
        .ok_or("Missing source citation end line")?;
    if line == 0 || end < line {
        return Err("Invalid source citation range".into());
    }
    Ok(json!({"factId":id,"path":path,"line":line,"endLine":end}))
}

// Optional display fields are omitted as a whole, never truncated or substituted
// with a different meaning. Exact IDs and essential citations use no such escape.
fn display_fields(row: &Value, keys: &[&str]) -> (Value, Vec<String>) {
    let mut result = serde_json::Map::new();
    let mut omitted = Vec::new();
    for key in keys {
        let value = &row[*key];
        if value.is_null() || value.as_str().is_some_and(|s| text(s, true).is_ok()) {
            result.insert((*key).into(), value.clone());
        } else {
            result.insert((*key).into(), Value::Null);
            omitted.push((*key).to_string());
        }
    }
    (Value::Object(result), omitted)
}

fn sorted_ids<'a>(value: &'a Value, key: &str) -> Result<Vec<&'a str>, String> {
    let mut ids = rows(value, key)?
        .iter()
        .map(|id| {
            id.as_str()
                .ok_or_else(|| "Invalid context reference ID".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    ids.sort_unstable();
    if ids.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("Duplicate context reference ID".into());
    }
    Ok(ids)
}

impl<'a> PacketBuilder<'a> {
    pub(super) fn new(baseline: &'a Value, baseline_sha: &'a str) -> Result<Self, String> {
        Ok(Self {
            baseline,
            baseline_sha,
            entities: target_index(rows(&baseline["bundle"], "entities")?)?,
            groups: target_index(rows(&baseline["presentation"], "groups")?)?,
            cached: BTreeMap::new(),
            #[cfg(test)]
            packet_builds: 0,
        })
    }

    pub(super) fn entity_ids(&self) -> Vec<String> {
        self.entities.keys().cloned().collect()
    }

    pub(super) fn group_ids(&self) -> Vec<String> {
        self.groups.keys().cloned().collect()
    }

    pub(super) fn planning_overhead(&self) -> Result<usize, String> {
        // The empty document includes exactly one header. Reserve both count
        // fields' maximum decimal growth and the extra byte in true -> false.
        let empty = self.packet_document(&[], &[], Vec::new(), Vec::new(), Vec::new(), true);
        Ok(encoded(&empty)?.len() + 2 * usize::MAX.to_string().len() + 1)
    }

    pub(super) fn target_cost(&mut self, group: bool, id: &str) -> Result<TargetCost, String> {
        let local = self.local(group, id, 128)?;
        let mut evidence = BTreeMap::new();
        for (id, source) in local.sources {
            let bytes = encoded(&json!({"factId":id,"source":source}))?.len() + 1;
            evidence.insert(id, bytes);
        }
        // One row, one delivered ID and their array separators. Each evidence
        // entry also includes a separator; the final arrays need at most these.
        Ok(TargetCost {
            bytes: encoded(&local.row)?.len() + encoded(&id)?.len() + 2,
            evidence,
        })
    }

    fn entity(&self, id: &str, limit: usize) -> Result<LocalTarget, String> {
        text(id, false)?;
        let entity = self.entities.get(id).ok_or("Unknown entity target")?;
        let source = normalized_source(&entity["source"])?;
        let mut sources = BTreeMap::new();
        citation(&mut sources, &source)?;
        let (mut row, mut omitted) = display_fields(
            entity,
            &[
                "kind",
                "name",
                "symbol",
                "role",
                "ownerId",
                "httpMethod",
                "routePath",
            ],
        );
        let members = rows(entity, "members")?;
        // Order only by delivered metadata, independent of inventory array order.
        let mut ordered: Vec<_> = members.iter().collect();
        ordered.sort_by_cached_key(|member| {
            (
                member["source"]["factId"]
                    .as_str()
                    .unwrap_or("")
                    .to_string(),
                member["source"]["path"].as_str().unwrap_or("").to_string(),
                member["source"]["line"].as_u64(),
                member["source"]["endLine"].as_u64(),
                member["id"].as_str().unwrap_or("").to_string(),
                member["name"].as_str().unwrap_or("").to_string(),
                member["kind"].as_str().unwrap_or("").to_string(),
            )
        });
        let mut delivered = Vec::new();
        let mut member_field_omissions = 0usize;
        for member in ordered.into_iter().take(limit.min(127)) {
            let Ok(source) = normalized_source(&member["source"]) else {
                break;
            };
            let (mut item, fields) = display_fields(member, &["name", "kind"]);
            if !member["id"].is_null() {
                let Some(id) = member["id"].as_str().filter(|id| text(id, false).is_ok()) else {
                    break;
                };
                item["id"] = json!(id);
            }
            member_field_omissions += fields.len();
            item["context"] = json!({"omittedFieldCount":fields.len(),"omittedFields":fields,
                "omissionReason":"Unsafe or over-budget optional display fields are omitted in full."});
            citation(&mut sources, &source)?;
            item["source"] = source;
            delivered.push(item);
        }
        let complete =
            delivered.len() == members.len() && omitted.is_empty() && member_field_omissions == 0;
        if delivered.len() != members.len() {
            omitted.push("members".into());
        }
        row["entityId"] = json!(id);
        row["source"] = source;
        row["evidenceIds"] = json!(sources.keys().collect::<Vec<_>>());
        row["context"] = json!({"totalMemberCount":members.len(),"deliveredMemberCount":delivered.len(),
            "omittedMemberCount":members.len()-delivered.len(),"membersComplete":delivered.len()==members.len(),
            "omittedFieldCount":omitted.len(),"omittedFields":omitted,
            "memberOmittedFieldCount":member_field_omissions,
            "omissionReason":"Only bounded normalized member context is delivered; raw signatures are never delivered.",
            "warning":if complete {Value::Null} else {json!("Entity context is incomplete; omitted context is not evidence of absence.")}});
        let refs = sources.len() + delivered.len();
        row["members"] = json!(delivered);
        Ok(LocalTarget {
            row,
            sources,
            refs,
            complete,
        })
    }

    fn group(&self, id: &str, limit: usize) -> Result<LocalTarget, String> {
        text(id, false)?;
        let group = self.groups.get(id).ok_or("Unknown group target")?;
        let members = sorted_ids(group, "entityIds")?;
        let evidence = sorted_ids(group, "evidenceIds")?;
        let (mut row, mut omitted) = display_fields(
            group,
            &[
                "kind",
                "label",
                "path",
                "scopeLabel",
                "basis",
                "description",
                "name",
                "symbol",
                "role",
            ],
        );
        let mut sources = BTreeMap::new();
        let mut delivered_evidence = Vec::new();
        // A group proof may have no portable source range. Null retains that exact
        // known proof ID without fabricating a source or expanding global authority.
        for id in evidence.iter().take(limit.clamp(1, 128)) {
            if text(id, false).is_err() {
                break;
            }
            sources.insert((*id).to_string(), Value::Null);
            delivered_evidence.push((*id).to_string());
        }
        if !evidence.is_empty() && delivered_evidence.is_empty() {
            return Err("Group essential citation cannot fit".into());
        }
        let mut delivered_members = Vec::new();
        for id in members.iter().take(limit.min(128)) {
            if text(id, false).is_err() {
                break;
            }
            delivered_members.push((*id).to_string());
        }
        let member_fields = ["kind", "name", "symbol", "httpMethod", "routePath"];
        let mut member_context = Vec::new();
        let mut unavailable_member_metadata = 0usize;
        let mut member_field_omissions = 0usize;
        // This exact-ID join enriches only the already delivered membership
        // prefix. It grants neither entity-override nor new citation authority.
        for id in &delivered_members {
            let entity = self.entities.get(id.as_str()).copied();
            let (mut item, mut fields) =
                display_fields(entity.unwrap_or(&Value::Null), &member_fields);
            if entity.is_none() {
                unavailable_member_metadata += 1;
                fields = member_fields
                    .iter()
                    .map(|field| (*field).to_string())
                    .collect();
            }
            member_field_omissions += fields.len();
            item["entityId"] = json!(id);
            item["context"] = json!({"available":entity.is_some(),
            "complete":entity.is_some() && fields.is_empty(),
            "omittedFieldCount":fields.len(),"omittedFields":fields,
            "omissionReason":if entity.is_none() {
                "Entity metadata is unavailable in the protected baseline."
            } else {
                "Unsafe or over-budget optional display fields are omitted in full."
            }});
            member_context.push(item);
        }
        let member_context_complete = delivered_members.len() == members.len()
            && unavailable_member_metadata == 0
            && member_field_omissions == 0;
        // File-fallback groups have no proof IDs. Supply bounded member
        // declarations as context, without authorizing entity overrides.
        let mut fallback_total = 0usize;
        let mut fallback_delivered = 0usize;
        let mut fallback_available = 0usize;
        if evidence.is_empty() {
            fallback_total = members.len();
            for id in &members {
                let Some(entity) = self.entities.get(*id) else {
                    continue;
                };
                let Ok(source) = normalized_source(&entity["source"]) else {
                    continue;
                };
                fallback_available += 1;
                if fallback_delivered < limit.clamp(1, 128) {
                    citation(&mut sources, &source)?;
                    fallback_delivered += 1;
                }
            }
            if !members.is_empty() && sources.is_empty() {
                return Err("Nonempty group has no deliverable declaration citation".into());
            }
        }
        let complete = delivered_members.len() == members.len()
            && delivered_evidence.len() == evidence.len()
            && fallback_delivered == fallback_total
            && member_context_complete
            && omitted.is_empty();
        if delivered_members.len() != members.len() {
            omitted.push("entityIds".into());
        }
        if delivered_evidence.len() != evidence.len() {
            omitted.push("evidenceIds".into());
        }
        if fallback_delivered != fallback_total {
            omitted.push("declarationCitations".into());
        }
        if !member_context_complete {
            omitted.push("memberContext".into());
        }
        row["id"] = json!(id);
        row["entityIds"] = json!(delivered_members);
        row["evidenceIds"] = json!(sources.keys().collect::<Vec<_>>());
        row["context"] = json!({"totalMemberCount":members.len(),"deliveredMemberCount":delivered_members.len(),
            "omittedMemberCount":members.len()-delivered_members.len(),"membersComplete":delivered_members.len()==members.len(),
            "memberContext":member_context,"deliveredMemberContextCount":member_context.len(),
            "availableMemberMetadataCount":member_context.len()-unavailable_member_metadata,
            "unavailableMemberMetadataCount":unavailable_member_metadata,
            "memberOmittedFieldCount":member_field_omissions,"memberContextComplete":member_context_complete,
            "memberContextScope":"Read-only protected full-baseline entity metadata joined by exact delivered group member ID. Context grants no entity-override authority or citations beyond packet evidence.",
            "totalEvidenceCount":evidence.len(),"deliveredEvidenceCount":delivered_evidence.len(),
            "omittedEvidenceCount":evidence.len()-delivered_evidence.len(),
            "totalDeclarationCitationCount":fallback_total,"deliveredDeclarationCitationCount":fallback_delivered,
            "omittedDeclarationCitationCount":fallback_total.saturating_sub(fallback_delivered),
            "unavailableDeclarationCitationCount":fallback_total.saturating_sub(fallback_available),
            "omittedFieldCount":omitted.len(),"omittedFields":omitted,
            "omissionReason":"Only bounded group references, normalized member metadata and declaration context are delivered.",
            "warning":if complete {Value::Null} else {json!("Group context is incomplete; omitted context is not evidence of absence.")}});
        let refs = delivered_members.len() + member_context.len() + sources.len();
        Ok(LocalTarget {
            row,
            sources,
            refs,
            complete,
        })
    }

    fn local(&mut self, group: bool, id: &str, limit: usize) -> Result<LocalTarget, String> {
        let key = (group, id.to_string(), limit);
        if let Some(target) = self.cached.get(&key) {
            return target.clone();
        }
        let target = if group {
            self.group(id, limit)
        } else {
            self.entity(id, limit)
        };
        self.cached.insert(key, target.clone());
        target
    }

    fn bounded_packet(
        &mut self,
        entity_ids: &[String],
        group_ids: &[String],
        limit: usize,
    ) -> Result<Value, String> {
        #[cfg(test)]
        {
            self.packet_builds += 1;
        }
        if entity_ids.len() > 500 || group_ids.len() > 128 {
            return Err("Interpretation packet target count exceeded".into());
        }
        let mut entities = Vec::new();
        let mut groups = Vec::new();
        let mut sources = BTreeMap::new();
        let mut refs = 0usize;
        let mut complete = true;
        for (is_group, ids) in [(false, entity_ids), (true, group_ids)] {
            let mut seen = BTreeSet::new();
            for id in ids {
                if !seen.insert(id) {
                    return Err("Duplicate packet target ID".into());
                }
                let local = self.local(is_group, id, limit)?;
                refs += local.refs;
                complete &= local.complete;
                for (id, source) in local.sources {
                    if source.is_null() {
                        sources.entry(id).or_insert(Value::Null);
                    } else {
                        citation(&mut sources, &source)?;
                    }
                }
                if is_group {
                    groups.push(local.row);
                } else {
                    entities.push(local.row);
                }
            }
        }
        if refs > MAX_REFS || sources.len() > MAX_CITATIONS {
            return Err("Interpretation packet citation/reference limit exceeded".into());
        }
        let evidence: Vec<_> = sources
            .into_iter()
            .map(|(id, source)| json!({"factId":id,"source":source}))
            .collect();
        let packet =
            self.packet_document(entity_ids, group_ids, entities, groups, evidence, complete);
        budget(&packet, &mut 0)?;
        if encoded(&packet)?.len() > MAX_PACKET {
            return Err("Interpretation packet exceeds 1 MiB".into());
        }
        Ok(packet)
    }

    fn packet_document(
        &self,
        entity_ids: &[String],
        group_ids: &[String],
        entities: Vec<Value>,
        groups: Vec<Value>,
        evidence: Vec<Value>,
        complete: bool,
    ) -> Value {
        let bundle = &self.baseline["bundle"];
        json!({"schemaVersion":"ideomancer.interpretation-packet.v2","baselineSha256":self.baseline_sha,
            "entities":entities,"groups":groups,"evidence":evidence,
            "deliveredEntityIds":entity_ids,"deliveredGroupIds":group_ids,
            "coverage":{"sourceComplete":bundle["complete"],"complete":complete,
                "entityCount":entity_ids.len(),"groupCount":group_ids.len(),
                "totalEntityCount":self.entities.len(),"totalGroupCount":self.groups.len(),
                "sourceDiagnosticCount":bundle["diagnostics"].as_array().map_or(0, Vec::len),
                "sourceWarningCount":bundle["warnings"].as_array().map_or(0, Vec::len),
                "scope":"Only assigned targets and bounded local declaration/member/group citation context. Group members and owner/scope IDs are context, not authorized entity targets. Calls, relationships, raw source, full signatures and whole evidence records are not delivered. Complete refers only to this local context, not source completeness or project-wide coverage. Missing extraction, context or annotations never prove absence."}})
    }

    pub(super) fn packet(
        &mut self,
        entity_ids: &[String],
        group_ids: &[String],
    ) -> Result<Value, String> {
        let mut entities = entity_ids.to_vec();
        let mut groups = group_ids.to_vec();
        entities.sort();
        groups.sort();
        let mut result = self.bounded_packet(&entities, &groups, 128);
        // First let the planner split a multi-target packet. An indivisible
        // target can shed optional context down to essentials before blocking.
        if entities.len() + groups.len() == 1 {
            for limit in [64, 32, 16, 8, 4, 2, 1, 0] {
                if result.is_ok() {
                    break;
                }
                result = self.bounded_packet(&entities, &groups, limit);
            }
        }
        result
    }
}

pub(super) fn validate(
    manifest: Manifest,
    baseline: &Value,
    packet: &Value,
) -> Result<Value, String> {
    let baseline_sha = hash(&encoded(baseline)?);
    if manifest.schema_version != VERSION
        || manifest.baseline_sha256 != baseline_sha
        || packet["baselineSha256"] != baseline_sha
    {
        return Err("Interpretation baseline hash mismatch".into());
    }
    if manifest.entity_overrides.len() > 500
        || manifest.group_overrides.len() > 128
        || manifest.uncertainties.len() > 128
    {
        return Err("Interpretation override or uncertainty count exceeded".into());
    }
    let entities: BTreeSet<_> = rows(packet, "deliveredEntityIds")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let groups: BTreeSet<_> = rows(packet, "deliveredGroupIds")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let citations: BTreeSet<_> = rows(packet, "evidence")?
        .iter()
        .filter_map(|s| s["factId"].as_str())
        .collect();
    let mut refs = 0;
    let mut check_refs = |ids: &[String]| -> Result<(), String> {
        refs += ids.len();
        let unique: BTreeSet<_> = ids.iter().map(String::as_str).collect();
        if ids.is_empty()
            || ids.len() > 128
            || refs > MAX_REFS
            || unique.len() != ids.len()
            || unique.iter().any(|id| !citations.contains(id))
        {
            return Err("Override citations must be nonempty, unique, bounded and delivered in this exact packet".into());
        }
        for id in ids {
            text(id, false)?;
        }
        Ok(())
    };
    let mut seen = BTreeSet::new();
    for item in &manifest.entity_overrides {
        if !entities.contains(item.entity_id.as_str()) || !seen.insert(&item.entity_id) {
            return Err("Unknown, undelivered, duplicate or conflicting entity target".into());
        }
        for s in [&item.entity_id, &item.label, &item.rationale] {
            text(s, false)?;
        }
        for s in [&item.secondary_label, &item.description] {
            text(s, true)?;
        }
        check_refs(&item.evidence_ids)?;
    }
    let mut seen = BTreeSet::new();
    for item in &manifest.group_overrides {
        if !groups.contains(item.group_id.as_str()) || !seen.insert(&item.group_id) {
            return Err("Unknown, undelivered, duplicate or conflicting group target".into());
        }
        for s in [&item.group_id, &item.label, &item.rationale] {
            text(s, false)?;
        }
        text(&item.description, true)?;
        check_refs(&item.evidence_ids)?;
    }
    for s in &manifest.uncertainties {
        text(s, false)?;
    }
    serde_json::to_value(manifest).map_err(|_| "Cannot encode validated interpretation".into())
}

pub(super) fn response(
    success: bool,
    bytes: &[u8],
    request_id: &str,
    baseline: &Value,
    packet: &Value,
) -> Result<Value, (bool, String)> {
    let fail = || {
        (
            false,
            "Agent returned an invalid interpretation response; no automatic retry".to_string(),
        )
    };
    if let Ok(failure) = serde_json::from_slice::<Failure>(bytes) {
        if failure.protocol_version == "agent-execution.v1"
            && failure.request_id == request_id
            && failure.status == "failed"
        {
            // Never echo or persist provider error bodies, including JSON parse
            // diagnostics containing portions of an untrusted response.
            let _ = failure.error;
            return Err((
                failure.error_kind.as_deref() == Some("indeterminate"),
                "Agent reported failure; no automatic retry".into(),
            ));
        }
    }
    if !success {
        return Err(fail());
    }
    let response: Response = serde_json::from_slice(bytes).map_err(|_| fail())?;
    if response.protocol_version != "agent-execution.v1"
        || response.request_id != request_id
        || response.status != "completed"
        || text(&response.model, false).is_err()
    {
        return Err(fail());
    }
    validate(response.output, baseline, packet).map_err(|_| fail())
}

pub(super) fn schema(baseline_sha: &str) -> Value {
    let text = json!({"type":"string","maxLength":4096});
    let nonblank = json!({"type":"string","maxLength":4096,"pattern":"\\S"});
    let refs =
        json!({"type":"array","minItems":1,"maxItems":128,"uniqueItems":true,"items":nonblank});
    json!({"$schema":"http://json-schema.org/draft-07/schema#","type":"object","additionalProperties":false,
        "required":["schemaVersion","baselineSha256","entityOverrides","groupOverrides","uncertainties"],
        "properties":{"schemaVersion":{"const":VERSION},"baselineSha256":{"const":baseline_sha},
            "entityOverrides":{"type":"array","maxItems":500,"items":{"type":"object","additionalProperties":false,
                "required":["entityId","label","secondaryLabel","description","evidenceIds","rationale"],
                "properties":{"entityId":nonblank,"label":nonblank,"secondaryLabel":text,"description":text,"evidenceIds":refs,"rationale":nonblank}}},
            "groupOverrides":{"type":"array","maxItems":128,"items":{"type":"object","additionalProperties":false,
                "required":["groupId","label","description","evidenceIds","rationale"],
                "properties":{"groupId":nonblank,"label":nonblank,"description":text,"evidenceIds":refs,"rationale":nonblank}}},
            "uncertainties":{"type":"array","maxItems":128,"items":nonblank}}})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Value, Value, Value) {
        let baseline = json!({"interpretation":null});
        let sha = hash(&encoded(&baseline).unwrap());
        let packet = json!({"baselineSha256":sha,"deliveredEntityIds":["entity-a"],"deliveredGroupIds":["group-a"],"evidence":[{"factId":"fact-a"}]});
        let manifest = json!({"schemaVersion":VERSION,"baselineSha256":sha,
            "entityOverrides":[{"entityId":"entity-a","label":"Label","secondaryLabel":"","description":"","evidenceIds":["fact-a"],"rationale":"Declaration"}],
            "groupOverrides":[],"uncertainties":[]});
        (baseline, packet, manifest)
    }

    fn check(manifest: Value, baseline: &Value, packet: &Value) -> Result<Value, String> {
        validate(serde_json::from_value(manifest).unwrap(), baseline, packet)
    }

    #[test]
    fn exact_baseline_target_and_citation_bindings() {
        let (baseline, packet, manifest) = fixture();
        assert!(check(manifest.clone(), &baseline, &packet).is_ok());
        for field in ["entityId", "evidenceIds"] {
            let mut invalid = manifest.clone();
            invalid["entityOverrides"][0][field] = if field == "entityId" {
                json!("foreign")
            } else {
                json!(["foreign"])
            };
            assert!(check(invalid, &baseline, &packet).is_err());
        }
        let mut changed = baseline.clone();
        changed["changed"] = json!(true);
        assert!(check(manifest, &changed, &packet).is_err());
    }

    #[test]
    fn duplicates_empty_citations_and_text_overflow_fail() {
        let (baseline, packet, manifest) = fixture();
        for ids in [
            json!([]),
            json!(["fact-a", "fact-a"]),
            json!(vec!["fact-a"; 129]),
        ] {
            let mut invalid = manifest.clone();
            invalid["entityOverrides"][0]["evidenceIds"] = ids;
            assert!(check(invalid, &baseline, &packet).is_err());
        }
        let mut invalid = manifest.clone();
        invalid["entityOverrides"] = json!([
            manifest["entityOverrides"][0],
            manifest["entityOverrides"][0]
        ]);
        assert!(check(invalid, &baseline, &packet).is_err());
        let mut invalid = manifest;
        invalid["entityOverrides"][0]["label"] = json!("x".repeat(4097));
        assert!(check(invalid, &baseline, &packet).is_err());
    }

    #[test]
    fn empty_overlay_is_valid_draft_not_a_failure_fallback() {
        let (baseline, packet, mut manifest) = fixture();
        manifest["entityOverrides"] = json!([]);
        assert!(check(manifest, &baseline, &packet).is_ok());
        assert!(response(false, b"{}", "request", &baseline, &packet).is_err());
    }

    #[test]
    fn protocol_errors_do_not_disclose_provider_body() {
        let (baseline, packet, _) = fixture();
        let body = br#"{"protocolVersion":"agent-execution.v1","requestId":"request","status":"failed","error":"private-provider-text","errorKind":"indeterminate"}"#;
        let (uncertain, error) = response(false, body, "request", &baseline, &packet).unwrap_err();
        assert!(uncertain);
        assert!(!error.contains("private-provider-text"));
        assert!(
            serde_json::from_str::<Manifest>(r#"{"schemaVersion":"a","schemaVersion":"b"}"#)
                .is_err()
        );
    }

    #[test]
    fn group_targets_and_delivery_are_independent_of_inventory() {
        let (baseline, mut packet, mut manifest) = fixture();
        manifest["entityOverrides"] = json!([]);
        manifest["groupOverrides"] = json!([{"groupId":"group-a","label":"Group","description":"",
            "evidenceIds":["fact-a"],"rationale":"Saved grouping"}]);
        assert!(check(manifest.clone(), &baseline, &packet).is_ok());
        packet["deliveredGroupIds"] = json!([]);
        assert!(check(manifest.clone(), &baseline, &packet).is_err());
        packet["deliveredGroupIds"] = json!(["group-a"]);
        packet["evidence"] = json!([]);
        assert!(check(manifest, &baseline, &packet).is_err());
    }

    #[test]
    fn packet_limits_reject_instead_of_truncating() {
        let baseline =
            json!({"bundle":{"entities":vec![json!({});501]},"presentation":{"groups":[]}});
        assert!(packet(&baseline, "hash")
            .unwrap_err()
            .contains("500 entities"));
        let baseline =
            json!({"bundle":{"entities":[]},"presentation":{"groups":vec![json!({});129]}});
        assert!(packet(&baseline, "hash")
            .unwrap_err()
            .contains("128 groups"));
    }

    #[test]
    fn citations_are_normalized_and_never_contain_raw_call_expressions() {
        let source = json!({"factId":"fact-a","path":"module.py","line":1,"endLine":1});
        let baseline = json!({"bundle":{"entities":[{"id":"entity-a","kind":"module","name":"module",
            "symbol":"module","source":source,"members":[]}],"calls":[{"source":source,"expression":"not-delivered"}],"relationships":[]},
            "presentation":{"groups":[]}});
        let prepared = packet(&baseline, "hash").unwrap();
        assert_eq!(prepared["evidence"].as_array().unwrap().len(), 1);
        assert_eq!(prepared["evidence"][0]["source"], source);
        assert!(!String::from_utf8(encoded(&prepared).unwrap())
            .unwrap()
            .contains("not-delivered"));
        assert_eq!(prepared["coverage"]["complete"], true);
    }

    fn group_input(count: usize) -> Value {
        json!({"bundle":{"complete":true,"warnings":[],"diagnostics":[],"calls":[],"relationships":[],
            "entities":(0..count).map(|i| json!({"id":format!("opaque-{i:04}"),
                "kind":"api","name":format!("read_record_{i}"),"symbol":format!("routes.read_record_{i}"),
                "httpMethod":"GET","routePath":"/records/<int:record_id>/<uuid:revision_id>",
                "source":{"factId":format!("declaration-{i:04}"),"path":"routes.py","line":i+1,"endLine":i+1},
                "members":[],"signature":"not-delivered-signature","sourceText":"not-delivered-source",
                "expression":"not-delivered-expression"})).collect::<Vec<_>>()},
            "presentation":{"groups":[{"id":"route-group","kind":"receiver","label":"self.router",
                "path":"routes.py","entityIds":(0..count).map(|i| format!("opaque-{i:04}")).collect::<Vec<_>>(),
                "evidenceIds":["route-proof"]}]}})
    }

    #[test]
    fn group_only_packets_deliver_read_only_member_names_routes_and_converters() {
        let input = group_input(2);
        let snapshot = input.clone();
        let sha = hash(&encoded(&input).unwrap());
        let packet = packet_for(&input, &sha, &[], &["route-group".into()]).unwrap();
        assert_eq!(input, snapshot);
        assert_eq!(packet["entities"], json!([]));
        assert_eq!(packet["deliveredEntityIds"], json!([]));
        assert_eq!(packet["baselineSha256"], sha);
        assert_eq!(
            packet["evidence"],
            json!([{"factId":"route-proof","source":null}])
        );
        let context = &packet["groups"][0]["context"];
        let metadata = context["memberContext"].as_array().unwrap();
        for (i, member) in metadata.iter().enumerate() {
            let original = &input["bundle"]["entities"][i];
            assert_eq!(member["entityId"], original["id"]);
            for field in ["kind", "name", "symbol", "httpMethod", "routePath"] {
                assert_eq!(member[field], original[field]);
            }
            assert_eq!(member["context"]["available"], true);
            assert_eq!(member["context"]["complete"], true);
            assert_eq!(member["context"]["omittedFields"], json!([]));
            assert!(member.get("source").is_none());
            assert!(member.get("evidenceIds").is_none());
        }
        assert_eq!(context["availableMemberMetadataCount"], 2);
        assert_eq!(context["unavailableMemberMetadataCount"], 0);
        assert_eq!(context["memberContextComplete"], true);
        assert_eq!(packet["coverage"]["complete"], true);
        let serialized = String::from_utf8(encoded(&packet).unwrap()).unwrap();
        assert!(!serialized.contains("not-delivered"));
        let mut permuted = input.clone();
        permuted["bundle"]["entities"]
            .as_array_mut()
            .unwrap()
            .reverse();
        permuted["presentation"]["groups"][0]["entityIds"]
            .as_array_mut()
            .unwrap()
            .reverse();
        assert_eq!(
            packet,
            packet_for(&permuted, &sha, &[], &["route-group".into()]).unwrap()
        );
        let mut fallback = input;
        fallback["presentation"]["groups"][0]["evidenceIds"] = json!([]);
        let packet = packet_for(&fallback, "full", &[], &["route-group".into()]).unwrap();
        assert_eq!(
            packet["groups"][0]["context"]["memberContext"],
            json!(metadata)
        );
        assert_eq!(packet["evidence"].as_array().unwrap().len(), 2);
        assert_eq!(packet["evidence"][0]["factId"], "declaration-0000");
        assert_eq!(packet["entities"], json!([]));
    }

    #[test]
    fn group_member_metadata_uses_the_same_bounded_prefix_and_explicit_omissions() {
        let mut input = group_input(130);
        input["presentation"]["groups"][0]["entityIds"]
            .as_array_mut()
            .unwrap()
            .push(json!("missing-member"));
        input["bundle"]["entities"][0]["name"] = json!("n".repeat(4097));
        input["bundle"]["entities"][0]["routePath"] = json!("p".repeat(4097));
        let packet = packet_for(&input, "full", &[], &["route-group".into()]).unwrap();
        let group = &packet["groups"][0];
        let context = &group["context"];
        let members = context["memberContext"].as_array().unwrap();
        assert_eq!(members.len(), 128);
        assert_eq!(context["totalMemberCount"], 131);
        assert_eq!(context["deliveredMemberContextCount"], 128);
        assert_eq!(context["omittedMemberCount"], 3);
        assert_eq!(context["availableMemberMetadataCount"], 127);
        assert_eq!(context["unavailableMemberMetadataCount"], 1);
        assert_eq!(context["memberOmittedFieldCount"], 7);
        assert_eq!(context["memberContextComplete"], false);
        assert_eq!(packet["coverage"]["complete"], false);
        assert!(!context["warning"].is_null());
        for (metadata, id) in members.iter().zip(group["entityIds"].as_array().unwrap()) {
            assert_eq!(metadata["entityId"], *id);
        }
        let unavailable = &members[0];
        assert_eq!(unavailable["entityId"], "missing-member");
        assert_eq!(unavailable["context"]["available"], false);
        assert_eq!(unavailable["context"]["omittedFieldCount"], 5);
        for field in ["kind", "name", "symbol", "httpMethod", "routePath"] {
            assert!(unavailable[field].is_null());
            assert!(unavailable["context"]["omittedFields"]
                .as_array()
                .unwrap()
                .contains(&json!(field)));
        }
        let oversized = &members[1];
        assert_eq!(oversized["entityId"], "opaque-0000");
        assert!(oversized["name"].is_null() && oversized["routePath"].is_null());
        assert_eq!(
            oversized["context"]["omittedFields"],
            json!(["name", "routePath"])
        );
        assert_eq!(oversized["context"]["omittedFieldCount"], 2);
        assert_eq!(oversized["context"]["available"], true);
        assert_eq!(oversized["context"]["complete"], false);
        assert_eq!(packet["evidence"].as_array().unwrap().len(), 1);
        assert!(!members
            .iter()
            .any(|member| member["entityId"] == "opaque-0127"));
        let mut unknown = group_input(0);
        unknown["presentation"]["groups"][0]["entityIds"] = json!(["missing-member"]);
        let packet = packet_for(&unknown, "full", &[], &["route-group".into()]).unwrap();
        assert_eq!(packet["groups"][0]["context"]["membersComplete"], true);
        assert_eq!(
            packet["groups"][0]["context"]["memberContextComplete"],
            false
        );
        assert_eq!(packet["coverage"]["complete"], false);
    }

    #[test]
    fn known_group_context_neither_authorizes_entity_overrides_nor_delivers_citations() {
        let input = group_input(1);
        let sha = hash(&encoded(&input).unwrap());
        let packet = packet_for(&input, &sha, &[], &["route-group".into()]).unwrap();
        let manifest = json!({"schemaVersion":VERSION,"baselineSha256":sha,"entityOverrides":[],
            "groupOverrides":[{"groupId":"route-group","label":"Records","description":"",
                "evidenceIds":["route-proof"],"rationale":"Saved group proof"}],"uncertainties":[]});
        assert!(check(manifest.clone(), &input, &packet).is_ok());
        let mut entity_override = manifest.clone();
        entity_override["entityOverrides"] = json!([{"entityId":"opaque-0000","label":"Record reader",
            "secondaryLabel":"","description":"","evidenceIds":["route-proof"],"rationale":"Context only"}]);
        assert!(check(entity_override.clone(), &input, &packet).is_err());
        for undelivered in ["opaque-0000", "declaration-0000"] {
            let mut invalid = manifest.clone();
            invalid["groupOverrides"][0]["evidenceIds"] = json!([undelivered]);
            assert!(check(invalid, &input, &packet).is_err());
        }
        let selected = packet_for(
            &input,
            &sha,
            &["opaque-0000".into()],
            &["route-group".into()],
        )
        .unwrap();
        entity_override["entityOverrides"][0]["evidenceIds"] = json!(["declaration-0000"]);
        assert!(check(entity_override, &input, &selected).is_ok());
        assert_eq!(packet["deliveredEntityIds"], json!([]));
        assert_eq!(
            packet["evidence"],
            json!([{"factId":"route-proof","source":null}])
        );
    }

    #[test]
    fn group_member_metadata_is_charged_by_costs_and_final_packet_limits() {
        let mut input = group_input(128);
        for entity in input["bundle"]["entities"].as_array_mut().unwrap() {
            for field in ["kind", "name", "symbol", "httpMethod", "routePath"] {
                entity[field] = json!("x".repeat(4096));
            }
        }
        let mut builder = PacketBuilder::new(&input, "full").unwrap();
        let cost = builder.target_cost(true, "route-group").unwrap();
        assert!(cost.bytes > MAX_PACKET);
        assert_eq!(builder.packet_builds, 0);
        let packet = builder.packet(&[], &["route-group".into()]).unwrap();
        let context = &packet["groups"][0]["context"];
        let count = context["memberContext"].as_array().unwrap().len();
        assert!(count > 0 && count < 128);
        assert_eq!(
            packet["groups"][0]["entityIds"].as_array().unwrap().len(),
            count
        );
        assert_eq!(context["deliveredMemberContextCount"], json!(count));
        assert_eq!(context["omittedMemberCount"], json!(128 - count));
        assert_eq!(context["memberContextComplete"], false);
        assert_eq!(packet["coverage"]["complete"], false);
        assert!(encoded(&packet).unwrap().len() <= MAX_PACKET);
        budget(&packet, &mut 0).unwrap();
        assert_eq!(packet["entities"], json!([]));
        assert_eq!(
            packet["evidence"],
            json!([{"factId":"route-proof","source":null}])
        );
        let input = group_input(2);
        let mut builder = PacketBuilder::new(&input, "full").unwrap();
        let cost = builder.target_cost(true, "route-group").unwrap();
        let estimate = builder.planning_overhead().unwrap()
            + cost.bytes
            + cost.evidence.values().sum::<usize>();
        let packet = builder.packet(&[], &["route-group".into()]).unwrap();
        assert!(estimate >= encoded(&packet).unwrap().len());
    }
}
