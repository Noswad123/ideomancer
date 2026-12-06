use super::{encoded, hash, protocol::PacketBuilder, rows};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const MAX_BATCHES: usize = 4096;
const SOFT_BYTES: usize = 128 * 1024;
const BLOCKED: &str = "Target essentials cannot fit the bounded interpretation packet.";

pub(super) struct PreparedPlan {
    pub plan: BatchPlan,
    pub packets: BTreeMap<String, Value>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct BatchPlan {
    pub schema_version: String,
    pub policy_version: String,
    pub baseline_sha256: String,
    pub batches: Vec<PlannedBatch>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct PlannedBatch {
    pub batch_id: String,
    pub entity_ids: Vec<String>,
    pub group_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub packet_sha256: Option<String>,
    pub blocked_reason: Option<String>,
}

impl PreparedPlan {
    fn push(
        &mut self,
        entity_ids: Vec<String>,
        group_ids: Vec<String>,
        packet: Option<Value>,
    ) -> Result<(), String> {
        if self.plan.batches.len() == MAX_BATCHES {
            return Err("Interpretation plan exceeds 4096 rows; no targets were dropped".into());
        }
        let batch_id = format!("batch-{:04}", self.plan.batches.len() + 1);
        let (evidence_ids, packet_sha256, blocked_reason) = if let Some(packet) = packet {
            let evidence_ids = rows(&packet, "evidence")?
                .iter()
                .map(|row| {
                    row["factId"]
                        .as_str()
                        .map(str::to_string)
                        .ok_or_else(|| "Missing packet citation ID".to_string())
                })
                .collect::<Result<Vec<_>, _>>()?;
            let packet_sha256 = hash(&encoded(&packet)?);
            self.packets.insert(batch_id.clone(), packet);
            (evidence_ids, Some(packet_sha256), None)
        } else {
            (Vec::new(), None, Some(BLOCKED.to_string()))
        };
        self.plan.batches.push(PlannedBatch {
            batch_id,
            entity_ids,
            group_ids,
            evidence_ids,
            packet_sha256,
            blocked_reason,
        });
        Ok(())
    }

    fn flush(
        &mut self,
        builder: &mut PacketBuilder<'_>,
        targets: &[(bool, String)],
    ) -> Result<(), String> {
        if targets.is_empty() {
            return Ok(());
        }
        let mut entities = Vec::new();
        let mut groups = Vec::new();
        for (is_group, id) in targets {
            if *is_group {
                groups.push(id.clone());
            } else {
                entities.push(id.clone());
            }
        }
        match builder.packet(&entities, &groups) {
            Ok(packet) if targets.len() == 1 || encoded(&packet)?.len() <= SOFT_BYTES => {
                self.push(entities, groups, Some(packet))
            }
            Err(_) if targets.len() == 1 => self.push(entities, groups, None),
            _ => {
                // Preserve target order through both soft overruns and hard
                // failures. Only an indivisible target may become blocked.
                let middle = targets.len() / 2;
                self.flush(builder, &targets[..middle])?;
                self.flush(builder, &targets[middle..])
            }
        }
    }
}

pub(super) fn prepare(baseline: &Value, baseline_sha: &str) -> Result<PreparedPlan, String> {
    let mut builder = PacketBuilder::new(baseline, baseline_sha)?;
    let targets: Vec<_> = builder
        .entity_ids()
        .into_iter()
        .map(|id| (false, id))
        .chain(builder.group_ids().into_iter().map(|id| (true, id)))
        .collect();
    let mut prepared = PreparedPlan {
        plan: BatchPlan {
            schema_version: "ideomancer.interpretation-batch-plan.v1".into(),
            policy_version: "interpretation-batches-1".into(),
            baseline_sha256: baseline_sha.into(),
            batches: Vec::new(),
        },
        packets: BTreeMap::new(),
    };
    let overhead = builder.planning_overhead()?;
    let mut pending = Vec::new();
    let mut entity_count = 0usize;
    let mut group_count = 0usize;
    let mut estimated_bytes = overhead;
    let mut sources = BTreeMap::<String, usize>::new();
    for target in targets {
        let cost = match builder.target_cost(target.0, &target.1) {
            Ok(cost) => cost,
            Err(_) => {
                prepared.flush(&mut builder, &pending)?;
                pending.clear();
                entity_count = 0;
                group_count = 0;
                estimated_bytes = overhead;
                sources.clear();
                // Full-context normalization can fail for optional context.
                // Retain the standalone builder's context-reduction path.
                prepared.flush(&mut builder, std::slice::from_ref(&target))?;
                continue;
            }
        };
        let additional_bytes = cost.bytes
            + cost
                .evidence
                .iter()
                .map(|(id, bytes)| bytes.saturating_sub(sources.get(id).copied().unwrap_or(0)))
                .sum::<usize>();
        if !pending.is_empty()
            && (estimated_bytes + additional_bytes > SOFT_BYTES
                || (!target.0 && entity_count == 100)
                || (target.0 && group_count == 16))
        {
            prepared.flush(&mut builder, &pending)?;
            pending.clear();
            entity_count = 0;
            group_count = 0;
            estimated_bytes = overhead;
            sources.clear();
        }
        estimated_bytes += cost.bytes;
        for (id, bytes) in cost.evidence {
            let previous = sources.entry(id).or_default();
            estimated_bytes += bytes.saturating_sub(*previous);
            *previous = (*previous).max(bytes);
        }
        if target.0 {
            group_count += 1;
        } else {
            entity_count += 1;
        }
        pending.push(target);
    }
    prepared.flush(&mut builder, &pending)?;
    Ok(prepared)
}

#[cfg(test)]
mod tests {
    use super::super::protocol;
    use super::*;
    use serde_json::json;
    use std::collections::BTreeSet;

    fn source(id: &str) -> Value {
        json!({"factId":id,"path":"synthetic.py","line":1,"endLine":1})
    }

    fn entity(index: usize) -> Value {
        let id = format!("entity-{index:04}");
        json!({"id":id,"kind":"class","name":id,"symbol":id,
            "source":source(&format!("fact-{index:04}")),"members":[]})
    }

    fn baseline(entities: usize, groups: usize) -> Value {
        json!({"bundle":{"complete":true,"entities":(0..entities).map(entity).collect::<Vec<_>>(),
            "calls":[],"relationships":[],"diagnostics":[],"warnings":[]},
            "presentation":{"groups":(0..groups).map(|i| json!({"id":format!("group-{i:04}"),
                "label":"Group","entityIds":[],"evidenceIds":[format!("group-proof-{i:04}")]})).collect::<Vec<_>>()}})
    }

    fn assert_assignments(prepared: &PreparedPlan, entities: usize, groups: usize) {
        let mut seen_entities = BTreeSet::new();
        let mut seen_groups = BTreeSet::new();
        for (index, row) in prepared.plan.batches.iter().enumerate() {
            assert_eq!(row.batch_id, format!("batch-{:04}", index + 1));
            for id in &row.entity_ids {
                assert!(seen_entities.insert(id));
            }
            for id in &row.group_ids {
                assert!(seen_groups.insert(id));
            }
            if let Some(packet) = prepared.packets.get(&row.batch_id) {
                assert_eq!(
                    row.packet_sha256.as_deref(),
                    Some(hash(&encoded(packet).unwrap()).as_str())
                );
                assert!(row.blocked_reason.is_none());
                assert_eq!(packet["deliveredEntityIds"], json!(row.entity_ids));
                assert_eq!(packet["deliveredGroupIds"], json!(row.group_ids));
                assert!(encoded(packet).unwrap().len() <= 1024 * 1024);
                assert!(row.entity_ids.len() <= 500 && row.group_ids.len() <= 128);
            } else {
                assert!(row.packet_sha256.is_none());
                assert_eq!(row.blocked_reason.as_deref(), Some(BLOCKED));
            }
        }
        assert_eq!(seen_entities.len(), entities);
        assert_eq!(seen_groups.len(), groups);
    }

    #[test]
    fn partitions_large_inventory_and_uses_exact_metadata_and_hashes() {
        let baseline = baseline(501, 129);
        let sha = hash(&encoded(&baseline).unwrap());
        let prepared = prepare(&baseline, &sha).unwrap();
        assert_assignments(&prepared, 501, 129);
        assert!(prepared.plan.batches.len() > 8);
        assert_eq!(
            prepared.plan.schema_version,
            "ideomancer.interpretation-batch-plan.v1"
        );
        assert_eq!(prepared.plan.policy_version, "interpretation-batches-1");
        assert_eq!(prepared.plan.baseline_sha256, sha);
        for packet in prepared.packets.values() {
            assert_eq!(packet["baselineSha256"], sha);
            assert!(packet["entities"].as_array().unwrap().len() <= 100);
            assert!(packet["groups"].as_array().unwrap().len() <= 16);
        }
        let mut encoded_plan = serde_json::to_value(&prepared.plan).unwrap();
        assert!(encoded_plan["batches"][0].get("packet").is_none());
        encoded_plan["unexpected"] = json!(true);
        assert!(serde_json::from_value::<BatchPlan>(encoded_plan).is_err());
        let mut encoded_row = serde_json::to_value(&prepared.plan.batches[0]).unwrap();
        encoded_row["unexpected"] = json!(true);
        assert!(serde_json::from_value::<PlannedBatch>(encoded_row).is_err());
    }

    #[test]
    fn byte_target_splits_before_count_target_and_hard_cap_still_applies() {
        let mut baseline = baseline(20, 0);
        for entity in baseline["bundle"]["entities"].as_array_mut().unwrap() {
            for key in ["name", "symbol", "role", "httpMethod", "routePath"] {
                entity[key] = json!("x".repeat(4096));
            }
        }
        let prepared = prepare(&baseline, "full-baseline").unwrap();
        assert_assignments(&prepared, 20, 0);
        assert!(prepared.plan.batches.len() >= 4);
        for packet in prepared.packets.values() {
            assert!(encoded(packet).unwrap().len() <= SOFT_BYTES);
        }
        let ids = (0..501)
            .map(|i| format!("entity-{i:04}"))
            .collect::<Vec<_>>();
        assert!(protocol::packet_for(&baseline, "hash", &ids, &[]).is_err());
        let ids = (0..129)
            .map(|i| format!("group-{i:04}"))
            .collect::<Vec<_>>();
        assert!(protocol::packet_for(&baseline, "hash", &[], &ids).is_err());
        let mut large = baseline.clone();
        let template = large["bundle"]["entities"][0].clone();
        large["bundle"]["entities"] = json!((0..100)
            .map(|i| {
                let mut entity = template.clone();
                entity["id"] = json!(format!("entity-{i:04}"));
                entity
            })
            .collect::<Vec<_>>());
        let ids = (0..100)
            .map(|i| format!("entity-{i:04}"))
            .collect::<Vec<_>>();
        assert!(protocol::packet_for(&large, "hash", &ids, &[])
            .unwrap_err()
            .contains("1 MiB"));
    }

    #[test]
    fn large_context_and_oversized_display_fields_are_explicit_not_blocked() {
        let mut baseline = baseline(150, 1);
        baseline["bundle"]["entities"][0]["members"] =
            json!((0..200).map(|i| json!({
            "id":format!("member-{i:04}"),"name":"Member","kind":"method",
            "source":source(&format!("member-fact-{i:04}")),"signature":"private-raw-signature"
        })).collect::<Vec<_>>());
        baseline["bundle"]["entities"][0]["name"] = json!("x".repeat(4097));
        baseline["presentation"]["groups"][0]["entityIds"] = json!((0..150)
            .map(|i| format!("entity-{i:04}"))
            .collect::<Vec<_>>());
        baseline["presentation"]["groups"][0]["evidenceIds"] = json!((0..150)
            .map(|i| format!("proof-{i:04}"))
            .collect::<Vec<_>>());
        baseline["presentation"]["groups"][0]["label"] = json!("x".repeat(4097));
        let packet = protocol::packet_for(
            &baseline,
            "full",
            &["entity-0000".into()],
            &["group-0000".into()],
        )
        .unwrap();
        let entity = &packet["entities"][0];
        assert!(entity["name"].is_null());
        assert_eq!(entity["members"].as_array().unwrap().len(), 127);
        assert_eq!(entity["context"]["totalMemberCount"], 200);
        assert_eq!(entity["context"]["deliveredMemberCount"], 127);
        assert_eq!(entity["context"]["omittedMemberCount"], 73);
        assert_eq!(entity["context"]["membersComplete"], false);
        assert!(entity["context"]["omittedFields"]
            .as_array()
            .unwrap()
            .contains(&json!("name")));
        let group = &packet["groups"][0];
        assert!(group["label"].is_null());
        assert_eq!(group["context"]["deliveredMemberCount"], 128);
        assert_eq!(group["context"]["omittedMemberCount"], 22);
        assert_eq!(group["context"]["deliveredEvidenceCount"], 128);
        assert_eq!(group["context"]["omittedEvidenceCount"], 22);
        assert_eq!(packet["coverage"]["complete"], false);
        assert!(!String::from_utf8(encoded(&packet).unwrap())
            .unwrap()
            .contains("private-raw-signature"));
        assert!(!packet["evidence"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["factId"] == "member-fact-0127"));
    }

    #[test]
    fn indivisible_context_can_shrink_to_fit_and_essential_failures_are_isolated() {
        let mut baseline = baseline(3, 0);
        baseline["bundle"]["entities"][0]["members"] = json!((0..127).map(|i| json!({
            "name":"n".repeat(4096),"kind":"k".repeat(4096),
            "source":{"factId":format!("member-{i:04}"),"path":"p".repeat(4096),"line":1,"endLine":1}
        })).collect::<Vec<_>>());
        baseline["bundle"]["entities"][1]["source"]["factId"] = json!("x".repeat(4097));
        let prepared = prepare(&baseline, "full").unwrap();
        assert_assignments(&prepared, 3, 0);
        assert_eq!(prepared.plan.batches.len(), 3);
        let packet = &prepared.packets["batch-0001"];
        assert_eq!(packet["coverage"]["complete"], false);
        assert!(packet["entities"][0]["members"].as_array().unwrap().len() < 127);
        assert!(encoded(packet).unwrap().len() > SOFT_BYTES);
        assert!(prepared.plan.batches[1].blocked_reason.is_some());
        assert!(prepared.plan.batches[2].blocked_reason.is_none());
        baseline["bundle"]["entities"][0]["id"] = json!("z".repeat(4097));
        let prepared = prepare(&baseline, "full").unwrap();
        assert_eq!(
            prepared
                .plan
                .batches
                .iter()
                .filter(|row| row.blocked_reason.is_some())
                .count(),
            2
        );
    }

    #[test]
    fn local_authority_source_privacy_and_partial_source_are_preserved() {
        let mut baseline = baseline(2, 1);
        baseline["bundle"]["complete"] = json!(false);
        baseline["bundle"]["diagnostics"] = json!([{"message":"not-delivered-diagnostic"}]);
        baseline["bundle"]["warnings"] = json!(["not-delivered-warning"]);
        baseline["bundle"]["calls"] =
            json!([{"source":source("foreign-call"),"expression":"not-delivered-call"}]);
        baseline["bundle"]["relationships"] = json!([{"sources":[source("foreign-relation")]}]);
        baseline["presentation"]["groups"][0]["entityIds"] = json!(["entity-0001"]);
        baseline["presentation"]["groups"][0]["evidenceIds"] = json!([]);
        let sha = hash(&encoded(&baseline).unwrap());
        let packet = protocol::packet_for(&baseline, &sha, &[], &["group-0000".into()]).unwrap();
        assert_eq!(packet["coverage"]["sourceComplete"], false);
        assert_eq!(packet["coverage"]["complete"], true);
        assert_eq!(packet["coverage"]["sourceDiagnosticCount"], 1);
        assert_eq!(packet["coverage"]["sourceWarningCount"], 1);
        assert_eq!(packet["coverage"]["entityCount"], 0);
        assert_eq!(packet["coverage"]["totalEntityCount"], 2);
        assert_eq!(packet["evidence"][0]["factId"], "fact-0001");
        let serialized = String::from_utf8(encoded(&packet).unwrap()).unwrap();
        for forbidden in [
            "not-delivered",
            "foreign-call",
            "foreign-relation",
            "fact-0000",
        ] {
            assert!(!serialized.contains(forbidden));
        }
        let manifest = json!({"schemaVersion":"ideomancer.interpretation.v1","baselineSha256":sha,
            "entityOverrides":[],"groupOverrides":[{"groupId":"group-0000","label":"Group",
            "description":"","evidenceIds":["fact-0001"],"rationale":"Declaration"}],"uncertainties":[]});
        assert!(protocol::validate(
            serde_json::from_value(manifest.clone()).unwrap(),
            &baseline,
            &packet
        )
        .is_ok());
        let response = json!({"protocolVersion":"agent-execution.v1","requestId":"request",
            "model":"synthetic-model","status":"completed","output":manifest});
        assert!(protocol::response(
            true,
            &encoded(&response).unwrap(),
            "request",
            &baseline,
            &packet
        )
        .is_ok());
        let mut foreign = manifest.clone();
        foreign["entityOverrides"] = json!([{"entityId":"entity-0001","label":"Not authorized",
            "secondaryLabel":"","description":"","evidenceIds":["fact-0001"],"rationale":"Context only"}]);
        assert!(
            protocol::validate(serde_json::from_value(foreign).unwrap(), &baseline, &packet)
                .is_err()
        );
        let mut foreign = manifest;
        foreign["groupOverrides"][0]["evidenceIds"] = json!(["fact-0000"]);
        assert!(
            protocol::validate(serde_json::from_value(foreign).unwrap(), &baseline, &packet)
                .is_err()
        );
    }

    #[test]
    fn planning_is_deterministic_does_not_mutate_input_and_handles_empty_targets() {
        let original = baseline(103, 19);
        let snapshot = original.clone();
        let first = prepare(&original, "fixed-full-hash").unwrap();
        assert_eq!(original, snapshot);
        let mut permuted = original;
        permuted["bundle"]["entities"]
            .as_array_mut()
            .unwrap()
            .reverse();
        permuted["presentation"]["groups"]
            .as_array_mut()
            .unwrap()
            .reverse();
        let second = prepare(&permuted, "fixed-full-hash").unwrap();
        assert_eq!(
            encoded(&first.plan).unwrap(),
            encoded(&second.plan).unwrap()
        );
        assert_eq!(first.packets, second.packets);
        let empty = prepare(&baseline(0, 0), "empty").unwrap();
        assert!(empty.plan.batches.is_empty() && empty.packets.is_empty());
        let groups = prepare(&baseline(0, 20), "groups").unwrap();
        assert_assignments(&groups, 0, 20);
        assert!(groups
            .plan
            .batches
            .iter()
            .all(|row| row.blocked_reason.is_none()));
        let mut duplicate = baseline(2, 0);
        duplicate["bundle"]["entities"][1] = duplicate["bundle"]["entities"][0].clone();
        assert!(prepare(&duplicate, "hash").is_err());
    }

    #[test]
    fn plan_row_limit_is_explicit_instead_of_dropping_targets() {
        let mut baseline = baseline(4097, 0);
        for entity in baseline["bundle"]["entities"].as_array_mut().unwrap() {
            entity["source"] = Value::Null;
        }
        assert!(prepare(&baseline, "hash")
            .err()
            .unwrap()
            .contains("4096 rows"));
    }

    #[test]
    fn unknown_group_context_is_not_authority_and_available_citations_still_work() {
        let mut baseline = baseline(1, 1);
        baseline["presentation"]["groups"][0]["entityIds"] =
            json!(["a-unknown-context", "entity-0000"]);
        baseline["presentation"]["groups"][0]["evidenceIds"] = json!([]);
        let packet = protocol::packet_for(&baseline, "full", &[], &["group-0000".into()]).unwrap();
        assert_eq!(packet["evidence"][0]["factId"], "fact-0000");
        assert_eq!(packet["deliveredEntityIds"], json!([]));
        assert_eq!(
            packet["groups"][0]["context"]["unavailableDeclarationCitationCount"],
            1
        );
        assert_eq!(packet["coverage"]["complete"], false);
        baseline["bundle"]["entities"] = json!([]);
        let prepared = prepare(&baseline, "full").unwrap();
        assert_assignments(&prepared, 0, 1);
        assert!(prepared.plan.batches[0].blocked_reason.is_some());
    }

    #[test]
    fn target_costs_charge_one_header_and_shared_evidence_without_prefix_packets() {
        let mut input = baseline(100, 1);
        for entity in input["bundle"]["entities"].as_array_mut().unwrap() {
            entity["source"] = source("shared-fact");
            entity["name"] = json!("Escaped \"label\"\nwith Unicode: \u{03bb}");
        }
        input["presentation"]["groups"][0]["evidenceIds"] = json!(["shared-fact"]);
        let mut builder = PacketBuilder::new(&input, "full").unwrap();
        let overhead = builder.planning_overhead().unwrap();
        let targets: Vec<_> = builder
            .entity_ids()
            .into_iter()
            .map(|id| (false, id))
            .chain(builder.group_ids().into_iter().map(|id| (true, id)))
            .collect();
        let mut estimated = overhead;
        let mut source_bytes = BTreeMap::<String, usize>::new();
        let mut all_rows = 0usize;
        for (group, id) in &targets {
            let cost = builder.target_cost(*group, id).unwrap();
            all_rows += cost.bytes;
            estimated += cost.bytes;
            for (id, bytes) in cost.evidence {
                let previous = source_bytes.entry(id).or_default();
                estimated += bytes.saturating_sub(*previous);
                *previous = (*previous).max(bytes);
            }
        }
        assert_eq!(builder.packet_builds, 0);
        assert_eq!(source_bytes.len(), 1);
        assert_eq!(
            estimated,
            overhead + all_rows + source_bytes.values().sum::<usize>()
        );
        assert!(estimated < SOFT_BYTES);
        let mut prepared = prepare(&baseline(0, 0), "full").unwrap();
        prepared.flush(&mut builder, &targets).unwrap();
        assert_eq!(builder.packet_builds, 1);
        assert_assignments(&prepared, 100, 1);
        let packet = &prepared.packets["batch-0001"];
        assert!(estimated >= encoded(packet).unwrap().len());
        assert_eq!(packet["evidence"].as_array().unwrap().len(), 1);
        assert!(!packet["evidence"][0]["source"].is_null());
    }

    #[test]
    fn final_flush_splits_soft_overruns_and_hard_failures_without_losing_targets() {
        let mut input = baseline(20, 0);
        for entity in input["bundle"]["entities"].as_array_mut().unwrap() {
            for key in ["name", "symbol", "role", "httpMethod", "routePath"] {
                entity[key] = json!("x".repeat(4096));
            }
        }
        let mut builder = PacketBuilder::new(&input, "full").unwrap();
        let targets: Vec<_> = builder
            .entity_ids()
            .into_iter()
            .map(|id| (false, id))
            .collect();
        let mut prepared = prepare(&baseline(0, 0), "full").unwrap();
        prepared.flush(&mut builder, &targets).unwrap();
        assert_assignments(&prepared, 20, 0);
        assert!(prepared.plan.batches.len() > 1);
        assert!(builder.packet_builds < 2 * prepared.plan.batches.len());
        for packet in prepared.packets.values() {
            assert!(encoded(packet).unwrap().len() <= SOFT_BYTES);
        }
        input["bundle"]["entities"][5]["source"] = Value::Null;
        let mut builder = PacketBuilder::new(&input, "full").unwrap();
        let mut prepared = prepare(&baseline(0, 0), "full").unwrap();
        prepared.flush(&mut builder, &targets).unwrap();
        assert_assignments(&prepared, 20, 0);
        assert_eq!(
            prepared
                .plan
                .batches
                .iter()
                .filter(|row| row.blocked_reason.is_some())
                .count(),
            1
        );
        let blocked = prepared
            .plan
            .batches
            .iter()
            .find(|row| row.blocked_reason.is_some())
            .unwrap();
        assert_eq!(blocked.entity_ids, vec!["entity-0005"]);
        for packet in prepared.packets.values() {
            assert!(encoded(packet).unwrap().len() <= SOFT_BYTES);
        }
    }
}
