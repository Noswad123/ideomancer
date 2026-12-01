//! Private Native control integration, not grammar parity or G4 closure.
//! No allocation-injection or independent semantic-working hook; no forced OOM.
use super::super::native_target::{NativeInput, NativeScope, NativeTerminal};
use super::*;

fn sources(payloads: &[&[u8]]) -> Vec<Source> {
    payloads
        .iter()
        .enumerate()
        .map(|(index, bytes)| Source {
            path: format!("native_{index}.py"),
            module: format!("native_{index}"),
            bytes: bytes.to_vec(),
            hex: bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        })
        .collect()
}

fn native(sources: &[Source], limits: NativeLimits) -> NativeCandidateReport<'_> {
    extract_native_v1_with(sources, |_| false, limits, None).unwrap()
}

fn legacy(sources: &[Source]) -> (ByteCandidateReport<'_>, Vec<Observation>) {
    let mut outcomes = Vec::new();
    let mut trace = Vec::new();
    let report = extract_lane(
        sources,
        |_| false,
        SemanticLimits::default(),
        FactLane::Bytes,
        &mut outcomes,
        Some(&mut trace),
    )
    .unwrap();
    (ByteCandidateReport { report, outcomes }, trace)
}

fn rejecting(debit: CheckedDebit) {
    assert!(debit
        .used
        .checked_add(debit.requested)
        .is_none_or(|next| next > debit.limit));
}

fn quota(failure: NativeFailure, counter: NativeCounter) -> CheckedDebit {
    let NativeCause::Quota {
        counter: actual,
        debit,
    } = failure.cause
    else {
        panic!("expected checked quota, got {failure:?}");
    };
    assert_eq!(actual, counter);
    rejecting(debit);
    debit
}

fn terminal(sources: &[Source], limits: NativeLimits) -> (NativeTerminal, Vec<Checkpoint>) {
    let mut checkpoints = Vec::new();
    let mut trace = Vec::new();
    let error = extract_native_v1_with(
        sources,
        |at| {
            checkpoints.push(at);
            false
        },
        limits,
        Some(&mut trace),
    )
    .unwrap_err();
    assert!(
        trace.is_empty(),
        "terminal invocation must not publish replay"
    );
    assert!(matches!(
        error.primary.scope,
        NativeScope::Invocation { .. }
    ));
    assert_eq!(error.cleanup, None);
    (error, checkpoints)
}

fn isolated(
    sources: &[Source],
    limits: NativeLimits,
    counter: NativeCounter,
    phase: NativePhase,
) -> CheckedDebit {
    let (baseline, baseline_trace) = legacy(sources);
    let mut trace = Vec::new();
    let result = extract_native_v1_with(sources, |_| false, limits, Some(&mut trace)).unwrap();
    assert!(!result.complete);
    assert_eq!(result.controls.len(), 3);
    assert_eq!(result.controls[0], None);
    assert_eq!(result.controls[2], None);
    let failure = result.controls[1].expect("middle file has a typed local quota");
    assert_eq!(failure.scope, NativeScope::File { index: 1 });
    assert_eq!(failure.phase, phase);
    assert!(failure.is_file_local_quota());
    let debit = quota(failure, counter);
    let report = &result.candidate.report;
    assert_eq!(report.files[1].status, FactStatus::ResourceLimit);
    assert_eq!(report.files[1].failure, None);
    assert_eq!(report.files[1].sha256, baseline.report.files[1].sha256);
    for index in [0, 2] {
        assert_eq!(report.files[index].status, FactStatus::AcceptedFacts);
        let ByteOutcome::Parsed { stats, .. } = &result.candidate.outcomes[index] else {
            panic!("unaffected sibling must retain its accepted parse");
        };
        assert_eq!(stats.parse_invocations, 1);
        assert_eq!(
            serde_json::to_value(&report.files[index]).unwrap(),
            serde_json::to_value(&baseline.report.files[index]).unwrap(),
        );
    }
    let retained = |path: &str, kind: &str| path != sources[1].path || kind == "module";
    assert_eq!(
        report.facts,
        baseline
            .report
            .facts
            .into_iter()
            .filter(|fact| retained(&fact.path, &fact.kind))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        report.diagnostics,
        baseline
            .report
            .diagnostics
            .into_iter()
            .filter(|warning| warning.path != sources[1].path)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        trace,
        baseline_trace
            .into_iter()
            .filter(|event| match event {
                Observation::Fact { fact } => fact.path != sources[1].path,
                Observation::Warning { warning } => warning.path != sources[1].path,
            })
            .collect::<Vec<_>>()
    );
    debit
}

#[test]
fn success_preserves_legacy_records_replay_hashes_and_one_parse() {
    let sources = sources(&[
        b"from builtins import eval as probe\nprobe('literal')\n",
        b"@api.get(unknown)\ndef route(): body()\n",
        b"last('value')\n",
    ]);
    let (old, old_trace) = legacy(&sources);
    let mut trace = Vec::new();
    let result = extract_native_v1_with(
        &sources,
        |_| false,
        NativeLimits::default(),
        Some(&mut trace),
    )
    .unwrap();
    assert!(result.complete);
    assert_eq!(result.controls, vec![None; 3]);
    let report = &result.candidate.report;
    assert_eq!(report.facts, old.report.facts);
    assert_eq!(report.diagnostics, old.report.diagnostics);
    assert!(!report.diagnostics.is_empty());
    assert_eq!(trace, old_trace);
    for (index, outcome) in result.candidate.outcomes.iter().enumerate() {
        let ByteOutcome::Parsed { stats, .. } = outcome else {
            panic!("expected accepted parse: {outcome:?}");
        };
        assert_eq!(stats.parse_invocations, 1);
        assert_eq!(
            report.files[index].sha256,
            format!("{:x}", Sha256::digest(&sources[index].bytes))
        );
        assert_eq!(
            serde_json::to_value(&report.files[index]).unwrap(),
            serde_json::to_value(&old.report.files[index]).unwrap()
        );
    }
    assert_eq!(
        old.report.identity.policy,
        "python-ruff-private-byte-facts-22"
    );
    assert_eq!(
        report.identity.policy,
        "python-native-target-312-v1-private-controls-1"
    );
    assert_eq!(report.cpython_compatibility, CompatibilityStatus::Pending);
    let target = report.identity.native_target.as_ref().unwrap();
    assert_eq!(target.reference_python, "3.12.11");
    assert_eq!(target.reference_unicode, "15.0.0");
    assert_eq!(target.status, CompatibilityStatus::Pending);
    let identity = serde_json::to_value(&report.identity).unwrap();
    assert!(identity.get("pythonVersion").is_none());
    let target_json = serde_json::to_value(target).unwrap();
    assert!(target_json.get("pythonVersion").is_none());
    assert!(target_json.get("python_version").is_none());
    let opt_in = super::super::extract_native_v1_fact_candidates(&sources).unwrap();
    assert!(opt_in.complete);
    assert_eq!(
        opt_in.candidate.report.identity.policy,
        report.identity.policy
    );
    assert_eq!(opt_in.candidate.report.facts, report.facts);
    let text = super::super::extract_fact_candidates(&sources).unwrap();
    assert_eq!(text.identity.policy, "python-ruff-private-facts-7");
    assert!(text.identity.native_target.is_none());
    // Serialize the actual struct, preserving the identity's field order.
    let mut identity = result.candidate.report.identity;
    let hash = std::mem::take(&mut identity.sha256);
    assert_eq!(
        hash,
        format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&identity).unwrap())
        )
    );
}

#[test]
fn source_initialization_syntax_zero_is_incomplete_not_terminal() {
    let sources = sources(&[b"before()\n", b"\0", b"after()\n"]);
    let result = native(&sources, NativeLimits::default());
    assert!(!result.complete);
    assert_eq!(result.controls, vec![None; 3]);
    let file = &result.candidate.report.files[1];
    assert_eq!(file.status, FactStatus::SyntaxError);
    assert_eq!(file.failure_line, Some(0));
    assert_eq!(
        file.failure,
        Some(failures::Failure {
            exception: failures::Exception::SyntaxError,
            line: 0,
        })
    );
    assert_eq!(file.nodes, 0);
    assert_eq!(file.edges, 0);
    assert!(matches!(
        result.candidate.outcomes[1],
        ByteOutcome::NotParsed(_)
    ));
    assert!(result
        .candidate
        .report
        .facts
        .iter()
        .filter(|fact| fact.path == sources[1].path)
        .all(|fact| fact.kind == "module"));
    assert_eq!(
        result.candidate.report.files[2].status,
        FactStatus::AcceptedFacts
    );
}

#[test]
fn unknown_encoding_and_unproved_payload_do_not_become_quota_or_certificate() {
    let sources = sources(&[
        b"# coding: definitely_unknown_codec\ncall()\n",
        b"x=call() # type: \xff\n",
        b"after()\n",
    ]);
    let result = native(&sources, NativeLimits::default());
    assert!(!result.complete);
    assert_eq!(result.controls, vec![None; 3]);
    assert_eq!(
        result.candidate.report.files[0].status,
        FactStatus::UnsupportedEncoding
    );
    assert_eq!(
        result.candidate.report.files[1].status,
        FactStatus::UnsupportedSyntax
    );
    for file in &result.candidate.report.files[..2] {
        assert_eq!(file.failure, None);
        assert_eq!(file.failure_line, None);
        assert_eq!(file.nodes, 0);
    }
    assert_eq!(
        result.candidate.report.files[2].status,
        FactStatus::AcceptedFacts
    );
}

#[test]
fn capture_quotas_preserve_actual_operands_before_any_parser_checkpoint() {
    let sources = sources(&[b"a()\n", b"longer()\n", b"z()\n"]);
    for (limits, counter, debit, file) in [
        (
            NativeLimits {
                files: 2,
                ..NativeLimits::default()
            },
            NativeCounter::CaptureFiles,
            CheckedDebit {
                used: 0,
                requested: 3,
                limit: 2,
            },
            None,
        ),
        (
            NativeLimits {
                raw_file_bytes: 4,
                ..NativeLimits::default()
            },
            NativeCounter::RawFileBytes,
            CheckedDebit {
                used: 0,
                requested: 9,
                limit: 4,
            },
            Some(1),
        ),
        (
            NativeLimits {
                raw_total_bytes: 12,
                ..NativeLimits::default()
            },
            NativeCounter::RawTotalBytes,
            CheckedDebit {
                used: 4,
                requested: 9,
                limit: 12,
            },
            Some(1),
        ),
    ] {
        let (error, checkpoints) = terminal(&sources, limits);
        assert_eq!(error.primary.phase, NativePhase::Capture);
        assert_eq!(error.primary.scope, NativeScope::Invocation { file });
        assert_eq!(quota(error.primary, counter), debit);
        assert!(checkpoints.iter().all(|at| *at == Checkpoint::Admission));
    }
}

#[test]
fn capture_metadata_has_typed_input_kind_and_correct_file_index() {
    for kind in [
        NativeInput::InvalidPath,
        NativeInput::DuplicatePath,
        NativeInput::InvalidModule,
    ] {
        let mut sources = sources(&[b"first()\n", b"middle()\n", b"last()\n"]);
        match kind {
            NativeInput::InvalidPath => sources[1].path = "../escape.py".into(),
            NativeInput::DuplicatePath => sources[1].path = sources[0].path.clone(),
            NativeInput::InvalidModule => sources[1].module = "bad\0module".into(),
        }
        let (error, checkpoints) = terminal(&sources, NativeLimits::default());
        assert_eq!(
            error.primary,
            NativeFailure::invocation(
                NativeCause::InvalidInput { kind },
                NativePhase::Capture,
                Some(1),
            )
        );
        assert!(checkpoints.iter().all(|at| *at == Checkpoint::Admission));
    }
}

#[test]
fn prepared_file_quota_rolls_back_only_the_middle_file() {
    let middle = format!("# {}\nmiddle()\n", "x".repeat(128));
    let sources = sources(&[b"before()\n", middle.as_bytes(), b"after()\n"]);
    let debit = isolated(
        &sources,
        NativeLimits {
            prepared_file_bytes: 64,
            ..NativeLimits::default()
        },
        NativeCounter::PreparedFileBytes,
        NativePhase::Preparation,
    );
    assert_eq!(
        debit,
        CheckedDebit {
            used: 0,
            requested: middle.len(),
            limit: 64
        }
    );
}

#[test]
fn prepared_total_quota_is_fatal_before_the_last_sibling() {
    let middle = format!("# {}\nmiddle()\n", "x".repeat(128));
    let sources = sources(&[b"before()\n", middle.as_bytes(), b"after()\n"]);
    let (error, checkpoints) = terminal(
        &sources,
        NativeLimits {
            prepared_total_bytes: 64,
            ..NativeLimits::default()
        },
    );
    assert_eq!(error.primary.phase, NativePhase::Preparation);
    assert_eq!(
        error.primary.scope,
        NativeScope::Invocation { file: Some(1) }
    );
    assert_eq!(
        quota(error.primary, NativeCounter::PreparedTotalBytes),
        CheckedDebit {
            used: sources[0].bytes.len(),
            requested: middle.len(),
            limit: 64
        }
    );
    assert_eq!(
        checkpoints
            .iter()
            .filter(|at| **at == Checkpoint::PostDrop)
            .count(),
        1
    );
    assert_eq!(
        checkpoints
            .iter()
            .filter(|at| **at == Checkpoint::PreParse)
            .count(),
        1
    );
}

#[test]
fn compatibility_backing_quota_is_local_with_realistic_guard_headroom() {
    let middle = format!("# {}\nmiddle()\n", "x".repeat(150 * 1024));
    let sources = sources(&[b"before('small')\n", middle.as_bytes(), b"after('small')\n"]);
    let debit = isolated(
        &sources,
        NativeLimits {
            compatibility_working: 64 * 1024,
            ..NativeLimits::default()
        },
        NativeCounter::CompatibilityBytes,
        NativePhase::Compatibility,
    );
    assert_eq!(
        debit,
        CheckedDebit {
            used: 0,
            requested: middle.len(),
            limit: 64 * 1024
        }
    );
}

#[test]
fn semantic_node_and_edge_guards_are_independent_local_checked_debits() {
    let middle = "middle()\n".repeat(80);
    let sources = sources(&[b"before()\n", middle.as_bytes(), b"after()\n"]);
    for (limits, counter) in [
        (
            NativeLimits {
                semantic_nodes: 64,
                ..NativeLimits::default()
            },
            NativeCounter::SemanticNodes,
        ),
        (
            NativeLimits {
                semantic_edges: 64,
                ..NativeLimits::default()
            },
            NativeCounter::SemanticEdges,
        ),
    ] {
        assert_eq!(
            isolated(&sources, limits, counter, NativePhase::Semantic),
            CheckedDebit {
                used: 64,
                requested: 1,
                limit: 64
            }
        );
    }
}

#[test]
fn semantic_depth_uses_actual_nested_graph_not_raw_source_size() {
    let sources = sources(&[b"before=1\n", b"a(b(c(d())))\n", b"after=1\n"]);
    let debit = isolated(
        &sources,
        NativeLimits {
            semantic_depth: 2,
            ..NativeLimits::default()
        },
        NativeCounter::SemanticDepth,
        NativePhase::Semantic,
    );
    assert_eq!(debit.used, 0);
    assert_eq!(debit.limit, 2);
    assert!(debit.requested > 2);
}

fn capacity(error: NativeTerminal, counter: NativeCounter, phase: NativePhase) -> CheckedDebit {
    assert!(matches!(
        error.primary.scope,
        NativeScope::Invocation { .. }
    ));
    assert_eq!(error.primary.phase, phase);
    let NativeCause::Capacity {
        counter: actual,
        debit: Some(debit),
    } = error.primary.cause
    else {
        panic!("expected detailed hard sink capacity: {error:?}");
    };
    assert_eq!(actual, counter);
    rejecting(debit);
    debit
}

#[test]
fn sink_baseline_fact_working_and_output_capacities_are_hard() {
    let sources = sources(&[b"first()\n", b"middle()\n", b"last()\n"]);
    for (sink, counter, phase) in [
        (
            shared::SinkLimits {
                facts: 0,
                ..shared::SinkLimits::default()
            },
            NativeCounter::SinkFacts,
            NativePhase::SinkBaseline,
        ),
        (
            shared::SinkLimits {
                working: 0,
                ..shared::SinkLimits::default()
            },
            NativeCounter::SinkWorking,
            NativePhase::SinkBaseline,
        ),
        (
            shared::SinkLimits {
                output: 0,
                ..shared::SinkLimits::default()
            },
            NativeCounter::OutputBytes,
            NativePhase::Serialize,
        ),
    ] {
        let (error, checkpoints) = terminal(
            &sources,
            NativeLimits {
                sink,
                ..NativeLimits::default()
            },
        );
        assert_eq!(error.primary.scope, NativeScope::Invocation { file: None });
        let debit = capacity(error, counter, phase);
        assert_eq!(debit.limit, 0);
        assert!(!checkpoints.contains(&Checkpoint::PreParse));
    }
}

#[test]
fn aggregate_sink_facts_exact_bound_and_later_emit_stop_the_invocation() {
    let sources = sources(&[b"first()\n", b"middle()\n", b"last()\n"]);
    let baseline = native(&sources, NativeLimits::default());
    let count = baseline.candidate.report.facts.len();
    let exact = native(
        &sources,
        NativeLimits {
            sink: shared::SinkLimits {
                facts: count,
                ..shared::SinkLimits::default()
            },
            ..NativeLimits::default()
        },
    );
    assert!(exact.complete);
    assert_eq!(
        exact.candidate.report.facts,
        baseline.candidate.report.facts
    );
    let first = baseline
        .candidate
        .report
        .facts
        .iter()
        .filter(|fact| fact.path == sources[0].path && fact.kind != "module")
        .count();
    assert!(first > 0);
    let limit = sources.len() + first;
    let (error, checkpoints) = terminal(
        &sources,
        NativeLimits {
            sink: shared::SinkLimits {
                facts: limit,
                ..shared::SinkLimits::default()
            },
            ..NativeLimits::default()
        },
    );
    assert_eq!(
        error.primary.scope,
        NativeScope::Invocation { file: Some(1) }
    );
    assert_eq!(
        capacity(error, NativeCounter::SinkFacts, NativePhase::SinkEmit),
        CheckedDebit {
            used: limit,
            requested: 1,
            limit
        }
    );
    assert_eq!(
        checkpoints
            .iter()
            .filter(|at| **at == Checkpoint::PostDrop)
            .count(),
        1
    );
    let (error, _) = terminal(
        &sources,
        NativeLimits {
            sink: shared::SinkLimits {
                facts: count - 1,
                ..shared::SinkLimits::default()
            },
            ..NativeLimits::default()
        },
    );
    assert_eq!(
        capacity(error, NativeCounter::SinkFacts, NativePhase::SinkEmit).limit,
        count - 1
    );
}

#[test]
fn diagnostic_warning_capacity_is_not_a_local_semantic_quota() {
    let sources = sources(&[
        b"before()\n",
        b"@api.get(unknown)\ndef route(): body()\n",
        b"after()\n",
    ]);
    let baseline = native(&sources, NativeLimits::default());
    assert!(!baseline.candidate.report.diagnostics.is_empty());
    let (error, checkpoints) = terminal(
        &sources,
        NativeLimits {
            sink: shared::SinkLimits {
                warnings: 0,
                ..shared::SinkLimits::default()
            },
            ..NativeLimits::default()
        },
    );
    assert_eq!(
        error.primary.scope,
        NativeScope::Invocation { file: Some(1) }
    );
    assert_eq!(
        capacity(error, NativeCounter::SinkWarnings, NativePhase::SinkEmit),
        CheckedDebit {
            used: 0,
            requested: 1,
            limit: 0
        }
    );
    assert_eq!(
        checkpoints
            .iter()
            .filter(|at| **at == Checkpoint::PostDrop)
            .count(),
        1
    );
}

#[test]
fn opaque_context_limits_are_terminal_without_a_guessed_quota() {
    let sources = sources(&[b"value=call() # type: int\n", b"middle()\n", b"last()\n"]);
    assert!(native(&sources, NativeLimits::default()).complete);
    for limits in [
        NativeLimits {
            context_nodes: 0,
            ..NativeLimits::default()
        },
        NativeLimits {
            context_depth: 0,
            ..NativeLimits::default()
        },
    ] {
        let (error, checkpoints) = terminal(&sources, limits);
        assert_eq!(
            error.primary,
            NativeFailure::invocation(
                NativeCause::UnclassifiedNativeBound {
                    origin: BoundOrigin::Context
                },
                NativePhase::Context,
                Some(0),
            )
        );
        assert!(!checkpoints.contains(&Checkpoint::PostDrop));
    }
}

#[test]
fn opaque_parser_and_lexer_work_limits_are_terminal_without_stats_inference() {
    let sources = sources(&[b"call('literal')\n", b"middle()\n", b"last()\n"]);
    let mut parser = NativeLimits::default();
    parser.parse.parser_work = 0;
    let mut lexer = NativeLimits::default();
    lexer.parse.lexer.work = 0;
    for limits in [parser, lexer] {
        let (error, checkpoints) = terminal(&sources, limits);
        assert_eq!(
            error.primary,
            NativeFailure::invocation(
                NativeCause::UnclassifiedNativeBound {
                    origin: BoundOrigin::LexParse
                },
                NativePhase::LexParse,
                Some(0),
            )
        );
        assert!(!checkpoints.contains(&Checkpoint::Semantic));
        assert!(!checkpoints.contains(&Checkpoint::PostDrop));
    }
}

#[test]
fn report_reservation_failure_retains_capacity_debit_and_is_never_partial() {
    let sources = sources(&[b"first()\n", b"middle()\n", b"last()\n"]);
    let (error, checkpoints) = terminal(
        &sources,
        NativeLimits {
            report_bytes: 1,
            ..NativeLimits::default()
        },
    );
    assert_eq!(error.primary.phase, NativePhase::Serialize);
    assert_eq!(error.primary.scope, NativeScope::Invocation { file: None });
    let NativeCause::Capacity {
        counter: NativeCounter::ReportBytes,
        debit: Some(debit),
    } = error.primary.cause
    else {
        panic!("report capacity must retain its actual rejected debit: {error:?}");
    };
    assert_eq!(debit.limit, 1);
    assert!(debit.requested > debit.limit.saturating_sub(debit.used));
    assert!(!checkpoints.contains(&Checkpoint::PreParse));
}

#[test]
fn cancellation_at_first_and_last_observed_tick_of_every_applicable_checkpoint() {
    let populated = sources(&[
        b"first('literal')\n",
        b"@api.get(unknown)\ndef route(): body()\n",
        b"last()\n",
    ]);
    let phases = [
        Checkpoint::Admission,
        Checkpoint::Identity,
        Checkpoint::Hash,
        Checkpoint::Decode,
        Checkpoint::PreParse,
        Checkpoint::Token,
        Checkpoint::PostParse,
        Checkpoint::Compatibility,
        Checkpoint::Semantic,
        Checkpoint::PostConsume,
        Checkpoint::PostDrop,
        Checkpoint::Output,
        Checkpoint::Final,
    ];
    for input in [populated.as_slice(), &[]] {
        let mut observed = Vec::new();
        let baseline = extract_native_v1_with(
            input,
            |at| {
                observed.push(at);
                false
            },
            NativeLimits::default(),
            None,
        )
        .unwrap();
        assert!(baseline.complete);
        for at in phases {
            let count = observed.iter().filter(|seen| **seen == at).count();
            if !input.is_empty() {
                assert!(count > 0, "fixture must exercise {at:?}");
            }
            if count == 0 {
                continue;
            }
            for target in [1, count] {
                let mut tick = 0;
                let mut trace = Vec::new();
                let error = extract_native_v1_with(
                    input,
                    |seen| {
                        if seen == at {
                            tick += 1;
                            tick == target
                        } else {
                            false
                        }
                    },
                    NativeLimits::default(),
                    Some(&mut trace),
                )
                .unwrap_err();
                assert_eq!(
                    error.primary.cause,
                    NativeCause::Cancelled,
                    "{at:?}@{target}"
                );
                assert_eq!(
                    error.primary.phase,
                    NativePhase::from_checkpoint(at),
                    "{at:?}@{target}"
                );
                assert!(matches!(
                    error.primary.scope,
                    NativeScope::Invocation { .. }
                ));
                assert_eq!(error.cleanup, None);
                assert!(trace.is_empty(), "{at:?}@{target}");
            }
        }
    }
}

#[test]
fn cancellation_after_an_earlier_local_quota_is_still_invocation_terminal() {
    let middle = format!("# {}\nmiddle()\n", "x".repeat(128));
    let sources = sources(&[b"before()\n", middle.as_bytes(), b"after()\n"]);
    let limits = || NativeLimits {
        prepared_file_bytes: 64,
        ..NativeLimits::default()
    };
    let baseline = native(&sources, limits());
    assert!(baseline.controls[1].unwrap().is_file_local_quota());
    let mut drops = 0;
    let mut trace = Vec::new();
    let error = extract_native_v1_with(
        &sources,
        |at| {
            if at == Checkpoint::PostDrop {
                drops += 1;
            }
            at == Checkpoint::PostDrop && drops == 2
        },
        limits(),
        Some(&mut trace),
    )
    .unwrap_err();
    assert_eq!(drops, 2);
    assert_eq!(error.primary.cause, NativeCause::Cancelled);
    assert_eq!(error.primary.phase, NativePhase::PostDrop);
    assert!(matches!(
        error.primary.scope,
        NativeScope::Invocation { .. }
    ));
    assert!(trace.is_empty());
}

#[test]
fn legacy_tiny_semantic_limit_and_cancellation_still_return_resource_reports() {
    let sources = sources(&[b"first()\n", b"middle()\n", b"last()\n"]);
    let mut outcomes = Vec::new();
    let old = extract_lane(
        &sources,
        |_| false,
        SemanticLimits {
            nodes: 0,
            ..SemanticLimits::default()
        },
        FactLane::Bytes,
        &mut outcomes,
        None,
    )
    .unwrap();
    assert!(old
        .files
        .iter()
        .all(|file| file.status == FactStatus::ResourceLimit));
    let local = native(
        &sources,
        NativeLimits {
            semantic_nodes: 0,
            ..NativeLimits::default()
        },
    );
    assert!(!local.complete);
    assert!(local
        .controls
        .iter()
        .all(|failure| failure.unwrap().is_file_local_quota()));
    let old = extract_lane(
        &sources,
        |at| at == Checkpoint::Semantic,
        SemanticLimits::default(),
        FactLane::Bytes,
        &mut outcomes,
        None,
    )
    .unwrap();
    assert!(old
        .files
        .iter()
        .all(|file| file.status == FactStatus::ResourceLimit));
    let error = extract_native_v1_with(
        &sources,
        |at| at == Checkpoint::Semantic,
        NativeLimits::default(),
        None,
    )
    .unwrap_err();
    assert_eq!(error.primary.cause, NativeCause::Cancelled);
    assert!(matches!(
        error.primary.scope,
        NativeScope::Invocation { .. }
    ));
    assert_eq!(old.identity.policy, "python-ruff-private-byte-facts-22");
}

#[test]
fn controller_rejects_fabricated_debits_and_preserves_overflow_operands() {
    let failure = NativeFailure::file_quota(
        0,
        NativePhase::Semantic,
        NativeCounter::SemanticNodes,
        1,
        1,
        2,
    );
    assert_eq!(
        failure,
        NativeFailure::invocation(
            NativeCause::InternalInvariant {
                site: InvariantSite::InvalidDebit
            },
            NativePhase::Semantic,
            Some(0),
        )
    );
    assert_eq!(
        NativeFailure::invocation(
            NativeCause::Quota {
                counter: NativeCounter::SemanticNodes,
                debit: CheckedDebit {
                    used: 1,
                    requested: 1,
                    limit: 2
                },
            },
            NativePhase::Semantic,
            Some(0)
        ),
        failure
    );
    let control = NativeControl::new(1).unwrap();
    control.record(failure);
    assert_eq!(control.local_failure(0), None);
    assert_eq!(control.terminal().unwrap().primary, failure);
    let overflow = NativeFailure::invocation(
        NativeCause::Quota {
            counter: NativeCounter::RawTotalBytes,
            debit: CheckedDebit {
                used: usize::MAX,
                requested: 1,
                limit: usize::MAX,
            },
        },
        NativePhase::Capture,
        Some(0),
    );
    assert_eq!(
        quota(overflow, NativeCounter::RawTotalBytes),
        CheckedDebit {
            used: usize::MAX,
            requested: 1,
            limit: usize::MAX
        }
    );
    assert_eq!(overflow.scope, NativeScope::Invocation { file: Some(0) });
}
