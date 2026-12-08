//! Private Native control integration, not grammar parity or G4 closure.
//! Synthetic control/context fixtures only; no allocation injection or forced OOM.
use super::super::native_target::{NativeInput, NativeScope, NativeTerminal};
use super::*;

fn projection_driver(
    limit: usize,
    cancel: bool,
    run: impl FnOnce(&mut Driver<'_>, &NativeControl, &Cell<usize>),
) {
    let control = NativeControl::new(1).unwrap();
    let working = NativeWorking {
        control: &control,
        index: 0,
        used: Cell::new(0),
        limit,
    };
    let inputs = sources(&[b""]);
    let mut sink = shared::FactSink::new(shared::SinkLimits::default());
    let polls = Cell::new(0);
    let mut check = || {
        polls.set(polls.get() + 1);
        cancel
    };
    let mut trace = Vec::new();
    let mut projection = Projection::default();
    projection.root_detailed(&mut |_| Ok(())).unwrap();
    let mut driver = Driver {
        source: &inputs[0],
        source_text: FactSource::Text(""),
        sink: &mut sink,
        check: &mut check,
        arena: Vec::new(),
        lines: Vec::new(),
        pairs: Vec::new(),
        keywords: Vec::new(),
        comments: None,
        projection,
        scope: ScopeId::default(),
        owners: Vec::new(),
        persistent_work: 0,
        owner_slots: 0,
        arena_work: 0,
        nodes: 0,
        edges: 0,
        limits: SemanticLimits::default(),
        native: Some((&control, 0)),
        semantic_working: Some(&working),
        context_limits: None,
        trace: Some(&mut trace),
    };
    run(&mut driver, &control, &polls);
    assert!(driver.owners.is_empty());
    assert_eq!((driver.nodes, driver.edges), (0, 0));
    drop(driver);
    assert_eq!(working.used.get(), 0);
    assert_eq!(sink.working(), 0);
    let (facts, warnings) = sink.into_records();
    assert!(facts.is_empty() && warnings.is_empty() && trace.is_empty());
}

#[test]
fn driver_enter_scope_depth_retains_actual_projection_bound_before_cleanup() {
    projection_driver(usize::MAX, false, |driver, control, polls| {
        // Adapter guard only, not full-input proof: bypass parsing and prepopulate
        // 256 nested scopes with unlimited helper calls, outside the live ledger.
        for _ in 0..256 {
            driver.scope = driver
                .projection
                .enter_detailed(driver.scope, "nested", usize::MAX, &mut |_| Ok(()))
                .unwrap();
        }
        let failure = projection::Failure {
            site: projection::Site::ScopeDepth,
            cause: projection::Cause::Bound {
                used: 256,
                requested: 1,
                limit: 256,
            },
        };
        let error = driver.enter("blocked", false).unwrap_err();
        assert!(matches!(&error, Error::Projection(actual) if *actual == failure));
        assert_eq!(polls.get(), 1);
        assert!(control.terminal().is_none());
        driver.record_native_error(&error);
        let primary =
            NativeFailure::invocation(NativeCause::from(failure), NativePhase::Semantic, Some(0));
        assert_eq!(control.terminal().unwrap().primary, primary);
        assert_eq!(control.terminal().unwrap().cleanup, None);
        assert!(control.local_failure(0).is_none());
        assert!(!primary.is_file_local_quota());
        assert!(matches!(driver.release(1), Err(Error::Resource)));
        let terminal = control.terminal().unwrap();
        assert_eq!(terminal.primary, primary);
        assert_eq!(
            terminal.cleanup,
            Some(NativeFailure::invocation(
                NativeCause::InternalInvariant {
                    site: InvariantSite::AccountingUnderflow,
                },
                NativePhase::PostConsume,
                Some(0),
            ))
        );
    });
}

#[test]
fn driver_drain_after_default_schedule_retains_actual_state_invariant() {
    projection_driver(usize::MAX, false, |driver, control, polls| {
        let failure = projection::Failure {
            site: projection::Site::AfterState,
            cause: projection::Cause::Invariant,
        };
        let error = driver
            .drain(
                &mut HeaderSchedule::default(),
                DefinitionKind::Function,
                true,
            )
            .unwrap_err();
        assert!(matches!(&error, Error::Projection(actual) if *actual == failure));
        assert_eq!(polls.get(), 1);
        driver.record_native_error(&error);
        assert_eq!(
            control.terminal().unwrap(),
            NativeTerminal {
                primary: NativeFailure::invocation(
                    NativeCause::from(failure),
                    NativePhase::Semantic,
                    Some(0),
                ),
                cleanup: None,
            }
        );
        assert!(control.local_failure(0).is_none());
    });
}

#[test]
fn driver_enter_persistent_overflow_retains_actual_callback_origin_without_debit() {
    projection_driver(usize::MAX, false, |driver, control, polls| {
        driver.persistent_work = usize::MAX;
        let failure = projection::Failure {
            site: projection::Site::PersistentCharge,
            cause: projection::Cause::ArithmeticOverflow,
        };
        let error = driver.enter("child", false).unwrap_err();
        assert!(matches!(&error, Error::Projection(actual) if *actual == failure));
        // Initial scope and name-hash checkpoints poll; the positive overflow
        // fails before its poll or any new positive semantic debit.
        assert_eq!(polls.get(), 2);
        assert_eq!(driver.persistent_work, usize::MAX);
        driver.record_native_error(&error);
        assert_eq!(
            control.terminal().unwrap().primary,
            NativeFailure::invocation(NativeCause::from(failure), NativePhase::Semantic, Some(0),)
        );
        assert_eq!(control.terminal().unwrap().cleanup, None);
        assert!(control.local_failure(0).is_none());
    });
}

#[test]
fn driver_enter_preserves_actual_local_working_debit_and_sticky_cancellation() {
    for cancel in [false, true] {
        projection_driver(0, cancel, |driver, control, polls| {
            let error = driver.enter("child", false).unwrap_err();
            assert!(matches!(
                (&error, cancel),
                (Error::Resource, false) | (Error::Cancelled, true)
            ));
            driver.record_native_error(&error);
            assert_eq!(driver.persistent_work, 0);
            if cancel {
                let terminal = control.terminal().unwrap();
                assert_eq!(terminal.primary.cause, NativeCause::Cancelled);
                assert_eq!(terminal.primary.phase, NativePhase::Semantic);
                assert_eq!(
                    terminal.primary.scope,
                    NativeScope::Invocation { file: Some(0) }
                );
                assert_eq!(terminal.cleanup, None);
                assert!(control.local_failure(0).is_none());
                assert_eq!(polls.get(), 1);
                assert!(matches!(driver.enter("retry", false), Err(Error::Resource)));
                assert_eq!(control.terminal(), Some(terminal));
                assert_eq!(polls.get(), 1);
            } else {
                assert_eq!(polls.get(), 3);
                assert!(control.terminal().is_none());
                let local = control.local_failure(0).unwrap();
                assert_eq!(local.scope, NativeScope::File { index: 0 });
                assert_eq!(local.phase, NativePhase::Semantic);
                let debit = quota(local, NativeCounter::SemanticWorking);
                let expected = 4
                    * (std::mem::size_of::<projection::AliasScope>()
                        + std::mem::size_of::<([u8; 32], (String, ScopeId))>()
                        + 64)
                    + "child".len();
                assert_eq!((debit.used, debit.requested, debit.limit), (0, expected, 0));
            }
        });
    }
}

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

fn conditional_rejection(bytes: &[u8], status: FactStatus, line: Option<usize>) {
    let inputs = sources(&[
        b"from builtins import eval as probe\nprobe('left')\n",
        bytes,
        b"@api.get(unknown)\ndef route(): body()\n",
    ]);
    let (old, old_trace) = legacy(&inputs);
    let mut trace = Vec::new();
    let result = extract_native_v1_with(
        &inputs,
        |_| false,
        NativeLimits::default(),
        Some(&mut trace),
    )
    .unwrap();
    assert!(!result.complete);
    assert_eq!(result.controls, vec![None; 3]);
    let report = &result.candidate.report;
    assert_eq!(
        report.identity.policy,
        "python-native-target-312-v1-private-controls-5"
    );
    assert_eq!(
        old.report.identity.policy,
        "python-ruff-private-byte-facts-22"
    );
    assert_eq!(report.facts, old.report.facts);
    assert_eq!(report.diagnostics, old.report.diagnostics);
    assert_eq!(trace, old_trace);
    for (index, input) in inputs.iter().enumerate() {
        let file = &report.files[index];
        assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&input.bytes)));
        assert_eq!(
            serde_json::to_value(file).unwrap(),
            serde_json::to_value(&old.report.files[index]).unwrap()
        );
        for outcome in [&result.candidate.outcomes[index], &old.outcomes[index]] {
            let ByteOutcome::Parsed { stats, .. } = outcome else {
                panic!("context rejection must retain an actual parse: {outcome:?}");
            };
            assert_eq!(stats.parse_invocations, 1);
        }
        if index != 1 {
            assert_eq!(file.status, FactStatus::AcceptedFacts);
        }
    }
    let file = &report.files[1];
    assert_eq!(file.status, status);
    assert_eq!(file.failure_line, line);
    assert_eq!(
        file.failure, None,
        "context diagnostics are not byte certificates"
    );
    assert_eq!((file.nodes, file.edges), (0, 0));
    let middle: Vec<_> = report
        .facts
        .iter()
        .filter(|fact| fact.path == inputs[1].path)
        .collect();
    assert_eq!(middle.len(), 1);
    assert_eq!(middle[0].kind, "module");
    assert!(report
        .diagnostics
        .iter()
        .all(|warning| warning.path != inputs[1].path));
    assert!(trace.iter().all(|event| match event {
        Observation::Fact { fact } => fact.path != inputs[1].path,
        Observation::Warning { warning } => warning.path != inputs[1].path,
    }));
    if std::str::from_utf8(bytes).is_ok() {
        let mut text_trace = Vec::new();
        let text = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut text_trace),
        )
        .unwrap();
        assert_eq!(text.identity.policy, "python-ruff-private-facts-7");
        assert_eq!(text.facts, report.facts);
        assert_eq!(text.diagnostics, report.diagnostics);
        assert_eq!(text_trace, trace);
        for (text_file, byte_file) in text.files.iter().zip(&report.files) {
            assert_eq!(
                serde_json::to_value(text_file).unwrap(),
                serde_json::to_value(byte_file).unwrap()
            );
        }
    }
    assert!(!serde_json::to_string(report)
        .unwrap()
        .contains("CONDITIONAL_PAYLOAD_SECRET"));
}

#[test]
fn root_conditional_parameter_comments_report_body_lines_in_all_six_slots() {
    let mut count = 0;
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                for (expression, prefix, line) in [
                    ("A if B\n # type:CONDITIONAL_PAYLOAD_SECRET\n else C", "", 1),
                    (
                        "\n A if B\n # type:CONDITIONAL_PAYLOAD_SECRET\n else call()",
                        "",
                        2,
                    ),
                    (
                        "\n A if B\n\n # ordinary\n # type:CONDITIONAL_PAYLOAD_SECRET\n else C + D",
                        "before()\n",
                        3,
                    ),
                ] {
                    let text = format!(
                        "{prefix}{leader}{}):pass\n",
                        slot.replace("EXPR", expression)
                    );
                    conditional_rejection(
                        text.replace('\n', newline).as_bytes(),
                        FactStatus::SyntaxError,
                        Some(line),
                    );
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 108);
}

#[test]
fn conditional_context_precedence_uses_trigger_order_not_reported_body_line() {
    let conditional = "def f(a=\n A if B\n # type:CONDITIONAL_PAYLOAD_SECRET\n else C):pass\n";
    let fstring = "value=f'{call() # type:CONDITIONAL_PAYLOAD_SECRET\n}'\n";
    for newline in ["\n", "\r\n", "\r"] {
        for (text, status, line) in [
            (format!("# type:earlier\n# type:second\n{conditional}"), FactStatus::SyntaxError, Some(1)),
            (format!("{conditional}{fstring}"), FactStatus::SyntaxError, Some(2)),
            (format!("{fstring}{conditional}"), FactStatus::SyntaxError, Some(1)),
            (format!("# type:earlier\n{fstring}{conditional}"), FactStatus::SyntaxError, Some(1)),
            // An earlier attached parameter comment is valid, not a competing
            // rejection; the later conditional still reports its own body.
            ("def f(a, # type:first\n b=A if B\n # type:CONDITIONAL_PAYLOAD_SECRET\n else C):pass\n".to_owned(), FactStatus::SyntaxError, Some(2)),
        ] {
            conditional_rejection(text.replace('\n', newline).as_bytes(), status, line);
        }
    }
}

#[test]
fn conditional_context_does_not_override_malformed_byte_payload_gate() {
    let conditional = b"def f(a=A if B\n # type:X\n else C):pass\n";
    for payload in [b"# type: \xff\n".as_slice(), b"# type: ignore[\xff]\n"] {
        for before in [true, false] {
            let bytes = if before {
                [payload, conditional].concat()
            } else {
                [conditional.as_slice(), payload].concat()
            };
            conditional_rejection(&bytes, FactStatus::UnsupportedSyntax, None);
        }
    }
}

#[test]
fn original_three_fstring_controls_report_bounded_syntax_without_certificates() {
    let mut count = 0;
    for text in [
        "value=f'{call() # type:X\n}'\n",
        "value=f'''{(\ncall() # type:X\n)}'''\n",
        "value=f'''{[\ncall() # type:X\n]}'''\n",
    ] {
        conditional_rejection(text.as_bytes(), FactStatus::SyntaxError, Some(1));
        count += 1;
    }
    assert_eq!(count, 3);
}

#[test]
fn fstring_safe_primaries_report_comment_root_or_first_unfinished_suffix() {
    for (text, line) in [
        ("value=f'{x # type:X\n}'\n", 1),
        ("value=f'{000 # type:X\n}'\n", 1),
        ("value=f'{read()() # type:X\n}'\n", 1),
        ("value=f'''{\nread() # type:X\n}'''\n", 2),
        ("value=f'''{\n(\nread() # type:X\n)}'''\n", 2),
        ("value=f'''{\n[\nread() # type:X\n]}'''\n", 2),
        ("value=f'''{\nbase\n(\ninner\n# type:X\n)}'''\n", 3),
        ("value=f'''{\nbase\n[\ninner\n# type:X\n]}'''\n", 3),
        ("value=f'{x:{width # type:X\n}}'\n", 1),
        ("value=f'''{x:ascii\n{\nwidth # type:X\n}}'''\n", 3),
    ] {
        conditional_rejection(text.as_bytes(), FactStatus::SyntaxError, Some(line));
    }
    let text = format!("value=f'{{{} # type:X\n}}'\n", "9".repeat(64));
    conditional_rejection(text.as_bytes(), FactStatus::SyntaxError, Some(1));
}

#[test]
fn fstring_unproven_expressions_and_frame_bound_are_not_quotas_or_certificates() {
    for expression in [
        "1+2",
        "x and y",
        "(lambda: x)",
        "[x for x in xs]",
        "call(x)",
        "x[1:2]",
        "{'x': x}",
        "{x}",
        "f\"{x}\"",
        "x!r",
        "x=",
        "1_0",
        "0x10",
        "(((((((((x)))))))))",
    ] {
        let text = format!("value=f'{{ {expression} # type:X\n}}'\n");
        // Keep conversion/debug tokens before the target comment. A comment
        // before either token instead follows an already proved NAME primary.
        conditional_rejection(text.as_bytes(), FactStatus::UnsupportedSyntax, None);
    }
    let text = format!("value=f'{{{} # type:X\n}}'\n", "9".repeat(65));
    conditional_rejection(text.as_bytes(), FactStatus::UnsupportedSyntax, None);
}

#[test]
fn fstring_comments_before_conversion_or_debug_report_the_first_comment() {
    for (text, line) in [
        ("value=f'{x # type:X\n!r}'\n", 1),
        ("value=f'{x # type:X\n=}'\n", 1),
        (
            "value=f'''{\nx # type:FIRST\n!r}{y # type:SECOND\n}'''\n",
            2,
        ),
    ] {
        conditional_rejection(text.as_bytes(), FactStatus::SyntaxError, Some(line));
    }
}

#[test]
fn fstring_fourth_format_field_keeps_the_earlier_lexical_compatibility_guard() {
    // Ordinary text retains its historical depth certificate; an actual type
    // comment makes precedence unresolved in both inspectors, before this pass.
    for (text, certified) in [
        ("x=f'''{a:\n{b:\n{c:\n{d\n#TC\n}}}}'''", true),
        ("x=f'''{a:\n{b:\n{c:\n{d\n# type:X\n}}}}'''", false),
    ] {
        let inputs = sources(&[text.as_bytes()]);
        let (old, old_trace) = legacy(&inputs);
        let mut trace = Vec::new();
        let result = extract_native_v1_with(
            &inputs,
            |_| false,
            NativeLimits::default(),
            Some(&mut trace),
        )
        .unwrap();
        assert!(!result.complete);
        assert_eq!(result.controls, vec![None]);
        let report = &result.candidate.report;
        assert_eq!(report.facts, old.report.facts);
        assert_eq!(report.diagnostics, old.report.diagnostics);
        assert_eq!(trace, old_trace);
        assert!(report.diagnostics.is_empty() && trace.is_empty());
        assert_eq!(report.facts.len(), 1);
        assert_eq!(report.facts[0].kind, "module");
        assert_eq!(report.facts[0].path, inputs[0].path);
        let file = &report.files[0];
        assert_eq!(
            serde_json::to_value(file).unwrap(),
            serde_json::to_value(&old.report.files[0]).unwrap()
        );
        assert_eq!(
            file.sha256,
            format!("{:x}", Sha256::digest(&inputs[0].bytes))
        );
        assert_eq!(file.status, FactStatus::UnsupportedSyntax);
        let reason = if certified {
            "f-string format field depth"
        } else {
            "competing failure precedence"
        };
        assert_eq!(file.reason, Some(reason));
        assert_eq!(file.failure, None);
        assert_eq!(file.failure_line, None);
        assert_eq!((file.nodes, file.edges), (0, 0));
        for outcome in [&result.candidate.outcomes[0], &old.outcomes[0]] {
            let ByteOutcome::Parsed { stats, .. } = outcome else {
                panic!("lexical compatibility guard must retain its parse: {outcome:?}");
            };
            assert_eq!(stats.parse_invocations, 1);
        }
        let mut text_trace = Vec::new();
        let text_report = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut text_trace),
        )
        .unwrap();
        let text_file = &text_report.files[0];
        assert_eq!(
            text_file.status,
            if certified {
                FactStatus::SyntaxError
            } else {
                FactStatus::UnsupportedSyntax
            }
        );
        assert_eq!(text_file.reason, Some(reason));
        assert_eq!(text_file.failure_line, certified.then_some(4));
        assert_eq!(
            text_file.failure,
            certified.then_some(failures::Failure {
                exception: failures::Exception::SyntaxError,
                line: 4,
            })
        );
        assert_eq!(text_file.sha256, file.sha256);
        assert_eq!((text_file.nodes, text_file.edges), (0, 0));
        assert_eq!(text_report.facts, report.facts);
        assert!(text_report.diagnostics.is_empty() && text_trace.is_empty());
    }
}

#[test]
fn fstring_first_barrier_trigger_order_does_not_rewrite_earlier_unknowns() {
    let known = "value=f'{1 # type:X\n}'\n";
    let unknown = "value=f'{1+2 # type:X\n}'\n";
    let complex = "def f(a=(A) if B\n # type:X\n else C):pass\n";
    for (text, status, line) in [
        (
            format!("{unknown}{known}"),
            FactStatus::UnsupportedSyntax,
            None,
        ),
        (
            format!("{complex}{known}"),
            FactStatus::UnsupportedSyntax,
            None,
        ),
        (
            format!("{unknown}def f(a=lambda x: A # type:X\n + B):pass\n"),
            FactStatus::UnsupportedSyntax,
            None,
        ),
        (
            format!("{unknown}def f(a=[x for x # type:X\n in xs]):pass\n"),
            FactStatus::UnsupportedSyntax,
            None,
        ),
        (
            format!("def f(a=lambda x: A # type:X\n + B):pass\n{unknown}"),
            FactStatus::SyntaxError,
            Some(2),
        ),
        (
            format!("{known}{unknown}"),
            FactStatus::SyntaxError,
            Some(1),
        ),
        (
            format!("# type:earlier\n{unknown}"),
            FactStatus::SyntaxError,
            Some(1),
        ),
        (
            format!("def f(a=A if B\n # type:X\n else C):pass\n{unknown}"),
            FactStatus::SyntaxError,
            Some(1),
        ),
        (
            "value=f'{1+2 # type:first\n}{1 # type:second\n}'\n".to_owned(),
            FactStatus::UnsupportedSyntax,
            None,
        ),
    ] {
        conditional_rejection(text.as_bytes(), status, line);
    }
}

#[test]
fn fstring_proved_comment_does_not_override_malformed_payload_gate() {
    let known = b"value=f'{1 # type:X\n}'\n".as_slice();
    for payload in [b"# type: \xff\n".as_slice(), b"# type: ignore[\xff]\n"] {
        for bytes in [[payload, known].concat(), [known, payload].concat()] {
            conditional_rejection(&bytes, FactStatus::UnsupportedSyntax, None);
        }
    }
}

#[test]
fn fstring_ordinary_ignore_and_closed_outer_comments_preserve_legacy() {
    for text in [
        "value=f'{read() # ordinary\n}'\n",
        "value=f'{read() # type:ignore[control]\n}'\n",
        "value=f'{read() # ordinary\n=}'\n",
        "def f(a: f'{read()}', # type:X\n):pass\n",
    ] {
        let inputs = sources(&[text.as_bytes()]);
        preserves_legacy(&inputs, NativeLimits::default());
    }
}

#[test]
fn fstring_context_tiny_limits_keep_actual_debits_and_terminal_cancellation() {
    let text = format!(
        "def f(a=f'{{x # type:X\n}}'):pass\n{}# {}\n",
        "# type: extra\n".repeat(8),
        "x".repeat(16 * 1024)
    );
    // One function parenthesis plus the replacement-field brace in the live
    // index stack; actual comments include the field event reserved up front.
    parameter_context_limits(&text, 1, 1, 2);
    let inputs = sources(&[b"before()\n", text.as_bytes(), b"after()\n"]);
    let debit = isolated(
        &inputs,
        NativeLimits {
            context_depth: 0,
            ..NativeLimits::default()
        },
        NativeCounter::ContextDepth,
        NativePhase::Context,
    );
    assert_eq!((debit.used, debit.requested, debit.limit), (0, 1, 0));
}

#[test]
fn root_comprehension_and_yield_parameter_comments_remain_unconsumed_in_six_slots() {
    let mut count = 0;
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for expression in [
            "[x for x # type:CONDITIONAL_PAYLOAD_SECRET\n in xs]",
            "[x for x in xs # type:CONDITIONAL_PAYLOAD_SECRET\n if x]",
            "(yield A # type:CONDITIONAL_PAYLOAD_SECRET\n)",
            "[x async # type:CONDITIONAL_PAYLOAD_SECRET\n for x in xs]",
        ] {
            let text = format!("def f({}):pass\n", slot.replace("EXPR", expression));
            conditional_rejection(text.as_bytes(), FactStatus::SyntaxError, Some(1));
            count += 1;
        }
    }
    assert_eq!(count, 24);
}

#[test]
fn root_comprehension_generator_and_yield_relocations_use_the_actual_comment_line() {
    // Header, element, comment and following token deliberately occupy different
    // lines. In particular, Yield's normalized AST ends before its open group.
    for (leader, expression, newline, line) in [
        ("def f(", "\n [\n x\n for\n x # type:X\n in xs]", "\n", 5),
        (
            "def f(",
            "\n [\n x\n for\n x\n in\n xs # type:X\n if x]",
            "\r\n",
            7,
        ),
        (
            "async def f(",
            "\n [x\n async\n # type:X\n for x in xs]",
            "\r",
            4,
        ),
        ("def f(", "\n (yield\n A\n # type:X\n)", "\n", 4),
        (
            "def f(",
            "\n (match for case # ordinary\n # type:ignore[prefix]\n # type:X\n in type)",
            "\r\n",
            4,
        ),
        ("async def f(", "(x for x in xs # type:X\n if x)", "\r", 1),
    ] {
        let text = format!("{leader}a={expression}):pass\n");
        conditional_rejection(
            text.replace('\n', newline).as_bytes(),
            FactStatus::SyntaxError,
            Some(line),
        );
    }
}

#[test]
fn generator_prefix_states_reject_before_in_after_iterable_and_before_async_for() {
    for expression in [
        "(x for x # type:X\n in xs)",
        "(x for x in xs # type:X\n if x)",
        "(x async # type:X\n for x in xs)",
    ] {
        let text = format!("def f(a={expression}):pass\n");
        conditional_rejection(text.as_bytes(), FactStatus::SyntaxError, Some(1));
    }
}

#[test]
fn comprehension_context_preserves_trigger_order_and_malformed_payload_gate() {
    let root = "def f(a=\n [x for x\n # type:CONDITIONAL_PAYLOAD_SECRET\n in xs]):pass\n";
    let fstring = "value=f'{call() # type:X\n}'\n";
    for (text, status, line) in [
        (
            format!("# type:earlier\n{root}"),
            FactStatus::SyntaxError,
            Some(1),
        ),
        (format!("{root}{fstring}"), FactStatus::SyntaxError, Some(3)),
        (format!("{fstring}{root}"), FactStatus::SyntaxError, Some(1)),
        (
            format!("# type:earlier\n{fstring}{root}"),
            FactStatus::SyntaxError,
            Some(1),
        ),
        (
            format!("a=1 # type:attached\n{root}"),
            FactStatus::SyntaxError,
            Some(4),
        ),
        (
            "def f(a=(yield A # type:first\n # type:second\n)):pass\n".to_owned(),
            FactStatus::SyntaxError,
            Some(1),
        ),
    ] {
        conditional_rejection(text.as_bytes(), status, line);
    }
    for payload in [b"# type: \xff\n".as_slice(), b"# type: ignore[\xff]\n"] {
        for before in [true, false] {
            let bytes = if before {
                [payload, root.as_bytes()].concat()
            } else {
                [root.as_bytes(), payload].concat()
            };
            conditional_rejection(&bytes, FactStatus::UnsupportedSyntax, None);
        }
    }
}

#[test]
fn unproved_comprehension_and_yield_prefixes_keep_legacy_fallback_without_certificates() {
    for expression in [
        "[call() for x # type:X\n in xs]",
        "[x for (x, y) # type:X\n in xs]",
        "[x for x in call() # type:X\n if x]",
        "[x for \u{03b1} # type:X\n in xs]",
        "([x for x # type:X\n in xs])",
        "[{x for x # type:X\n in xs}]",
        "{x: x for x # type:X\n in xs}",
        "(yield from xs # type:X\n)",
        "(yield call() # type:X\n)",
    ] {
        let text = format!("def f(a={expression}):pass\n");
        let inputs = sources(&[text.as_bytes()]);
        let (old, _) = legacy(&inputs);
        let file = &old.report.files[0];
        assert!(matches!(
            file.status,
            FactStatus::SyntaxError | FactStatus::UnsupportedSyntax
        ));
        // Some ordinary fallbacks already diagnose SyntaxError. Do not turn
        // conservative prefix exclusions into a new UnsupportedSyntax contract.
        conditional_rejection(text.as_bytes(), file.status, file.failure_line);
    }
}

#[test]
fn comprehension_and_yield_ignore_ordinary_and_closed_outer_comments_preserve_arg_spans() {
    // These are Module-AST positives, not compiler-context/executability claims.
    for expression in [
        "[x for x MARK\n in xs]",
        "(x for x in xs MARK\n if x)",
        "[x async MARK\n for x in xs]",
        "(yield A MARK\n)",
    ] {
        for comment in ["# ordinary", "# type:ignore[control]"] {
            let text = format!("def f(a: {}):pass\n", expression.replace("MARK", comment));
            let inputs = sources(&[text.as_bytes()]);
            preserves_legacy(&inputs, NativeLimits::default());
            let result = native(&inputs, NativeLimits::default());
            let parameters: Vec<_> = result
                .candidate
                .report
                .facts
                .iter()
                .filter(|fact| matches!(fact.kind.as_str(), "parameter" | "parameter_annotation"))
                .collect();
            assert_eq!(parameters.len(), 2);
            for fact in parameters {
                assert_eq!((fact.line, fact.end_line), (1, 2));
            }
        }
    }
    for expression in ["[x for x in xs]", "(x for x in xs)", "(yield A)"] {
        let text = format!("def f(a: {expression}, # type:CONDITIONAL_PAYLOAD_SECRET\n):pass\n");
        let inputs = sources(&[text.as_bytes()]);
        preserves_legacy(&inputs, NativeLimits::default());
        let result = native(&inputs, NativeLimits::default());
        let parameters: Vec<_> = result
            .candidate
            .report
            .facts
            .iter()
            .filter(|fact| matches!(fact.kind.as_str(), "parameter" | "parameter_annotation"))
            .collect();
        assert_eq!(parameters.len(), 2);
        for fact in parameters {
            assert_eq!((fact.line, fact.end_line), (1, 1));
        }
        assert!(!serde_json::to_string(&result.candidate.report)
            .unwrap()
            .contains("CONDITIONAL_PAYLOAD_SECRET"));
    }
}

#[test]
fn root_lambda_parameter_comments_report_header_or_following_lines_in_all_six_slots() {
    let mut count = 0;
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                for expression in [
                    "lambda x\n # type:CONDITIONAL_PAYLOAD_SECRET\n : x",
                    "lambda x: A # type:CONDITIONAL_PAYLOAD_SECRET\n + B",
                ] {
                    let text = format!("{leader}{}):pass\n", slot.replace("EXPR", expression));
                    conditional_rejection(
                        text.replace('\n', newline).as_bytes(),
                        FactStatus::SyntaxError,
                        Some(2),
                    );
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 72);
}

#[test]
fn root_lambda_parameter_relocations_and_default_free_ascii_headers() {
    let mut count = 0;
    for newline in ["\n", "\r\n", "\r"] {
        for (expression, line) in [
            ("lambda\n # type:X\n : A", 2),
            (
                "lambda first, second, /, *args, keyword, **kwargs\n # type:X\n : first",
                2,
            ),
            (
                "lambda first, second, /, *args, keyword, **kwargs: A # type:X\n .attr",
                2,
            ),
            ("lambda: A # type:X\n [index]", 2),
            ("\n lambda x\n\n # type:X\n : x", 4),
            ("lambda x:\n A\n # type:X\n\n +B", 5),
        ] {
            let text = format!("def f(a={expression}):pass\n");
            conditional_rejection(
                text.replace('\n', newline).as_bytes(),
                FactStatus::SyntaxError,
                Some(line),
            );
            count += 1;
        }
    }
    assert_eq!(count, 18);
}

#[test]
fn lambda_parameter_proof_keeps_defaults_nested_grouped_and_non_ascii_prefixes_excluded() {
    for expression in [
        "lambda x=seed\n # type:X\n : x",
        "lambda x=seed: A # type:X\n + B",
        "lambda x: lambda y: A # type:X\n + B",
        "(lambda x: A # type:X\n + B)",
        "lambda x: (A) # type:X\n + B",
        "lambda \u{03b1}\n # type:X\n : A",
        "lambda x: \u{03b1} # type:X\n + B",
        "lambda x: A if B\n # type:X\n else C",
        "A if (lambda: B)()\n # type:X\n else C",
    ] {
        let text = format!("def f(a={expression}):pass\n");
        conditional_rejection(text.as_bytes(), FactStatus::UnsupportedSyntax, None);
    }
}

#[test]
fn lambda_context_precedence_keeps_fstring_barriers_and_unconsumed_actual_comments() {
    let lambda = "def f(a=lambda x:\n A\n # type:X\n\n + B):pass\n";
    let fstring = "value=f'{call() # type:X\n}'\n";
    for newline in ["\n", "\r\n", "\r"] {
        for (text, status, line) in [
            (
                format!("{lambda}{fstring}"),
                FactStatus::SyntaxError,
                Some(5),
            ),
            (
                format!("{fstring}{lambda}"),
                FactStatus::SyntaxError,
                Some(1),
            ),
            (
                format!("# type:earlier\n{lambda}"),
                FactStatus::SyntaxError,
                Some(1),
            ),
            (
                format!("# type:earlier\n{fstring}{lambda}"),
                FactStatus::SyntaxError,
                Some(1),
            ),
            // The first comment may be tentatively consumed as a parameter
            // comment; the second actual comment is still the next token.
            (
                "def f(a=lambda x: A # type:first\n # type:second\n + B):pass\n".to_owned(),
                FactStatus::SyntaxError,
                Some(2),
            ),
        ] {
            conditional_rejection(text.replace('\n', newline).as_bytes(), status, line);
        }
    }
}

#[test]
fn lambda_context_does_not_override_malformed_byte_payload_gate() {
    for lambda in [
        b"def f(a=lambda x\n # type:X\n : x):pass\n".as_slice(),
        b"def f(a=lambda x: A # type:X\n + B):pass\n",
    ] {
        for payload in [b"# type: \xff\n".as_slice(), b"# type: ignore[\xff]\n"] {
            for before in [true, false] {
                let bytes = if before {
                    [payload, lambda].concat()
                } else {
                    [lambda, payload].concat()
                };
                conditional_rejection(&bytes, FactStatus::UnsupportedSyntax, None);
            }
        }
    }
}

#[test]
fn closed_lambda_parameter_comments_preserve_legacy_and_outer_arg_spans() {
    let mut count = 0;
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                let text = format!(
                    "{leader}{}, # type:CONDITIONAL_PAYLOAD_SECRET\n):pass\n",
                    slot.replace(
                        "EXPR",
                        "lambda first, second, /, *args, keyword, **kwargs: first"
                    )
                );
                let text = text.replace('\n', newline);
                let inputs = sources(&[text.as_bytes()]);
                preserves_legacy(&inputs, NativeLimits::default());
                let result = native(&inputs, NativeLimits::default());
                let parameters: Vec<_> = result
                    .candidate
                    .report
                    .facts
                    .iter()
                    .filter(|fact| fact.kind == "parameter")
                    .collect();
                assert_eq!(parameters.len(), 1);
                assert_eq!((parameters[0].line, parameters[0].end_line), (1, 1));
                assert!(!serde_json::to_string(&result.candidate.report)
                    .unwrap()
                    .contains("CONDITIONAL_PAYLOAD_SECRET"));
                count += 1;
            }
        }
    }
    assert_eq!(count, 36);
}

#[test]
fn lambda_context_tiny_limits_keep_actual_local_debits_and_terminal_cancellation() {
    // Leave enough index headroom for the small siblings' semantic storage.
    let text = format!(
        "def f(a=lambda x: A # type:X\n + B):pass\n{}# {}\n",
        "# type: extra\n".repeat(8),
        "x".repeat(16 * 1024)
    );
    parameter_context_limits(&text, 2, 1, 1);
}

#[test]
fn generator_context_tiny_limits_keep_actual_local_debits_and_terminal_cancellation() {
    let text = format!(
        "def f(a=(x for x # type:X\n in xs)):pass\n{}# {}\n",
        "# type: extra\n".repeat(8),
        "x".repeat(16 * 1024)
    );
    parameter_context_limits(&text, 1, 2, 2);
}

fn parameter_context_limits(text: &str, line: usize, parens: usize, depth: usize) {
    let index_live = (text.len() + 1) * std::mem::size_of::<usize>()
        + 4 * std::mem::size_of::<(TokenKind, TextRange)>()
        + 4 * parens * std::mem::size_of::<super::Paren>();
    let temporary = 4 * depth * std::mem::size_of::<(TokenKind, Option<usize>)>();
    // Admit the actual one-Def/delimiter index peak. Nine actual comments
    // require more Context reserve than the released temporary stack charge.
    assert_eq!(text.matches("# type:").count(), 9);
    let index_peak = index_live + temporary;
    let inputs = sources(&[b"before()\n", text.as_bytes(), b"after()\n"]);
    for (limits, counter, phase) in [
        (
            NativeLimits {
                context_nodes: 0,
                ..NativeLimits::default()
            },
            NativeCounter::ContextNodes,
            NativePhase::Context,
        ),
        (
            semantic_limits(index_peak),
            NativeCounter::SemanticWorking,
            NativePhase::Context,
        ),
    ] {
        let debit = isolated(&inputs, limits, counter, phase);
        assert!(debit.requested > 0);
        if counter == NativeCounter::SemanticWorking {
            assert_eq!(debit.used, index_live);
            assert_eq!(debit.limit, index_peak);
            assert!(debit.requested > temporary);
        }
    }
    let single = sources(&[text.as_bytes()]);
    for limits in [
        NativeLimits {
            semantic_nodes: 0,
            ..NativeLimits::default()
        },
        NativeLimits::default(),
    ] {
        let result = native(&single, limits);
        assert_eq!(result.controls, vec![None]);
        assert_eq!(
            result.candidate.report.files[0].status,
            FactStatus::SyntaxError
        );
        assert_eq!(result.candidate.report.files[0].failure_line, Some(line));
        assert_eq!(result.candidate.report.files[0].failure, None);
    }
    let denied = native(&single, semantic_limits(0));
    let failure = denied.controls[0].unwrap();
    assert_eq!(failure.scope, NativeScope::File { index: 0 });
    assert_eq!(failure.phase, NativePhase::Semantic);
    assert_eq!(quota(failure, NativeCounter::SemanticWorking).limit, 0);
    for checkpoint in [
        Checkpoint::Semantic,
        Checkpoint::PostConsume,
        Checkpoint::PostDrop,
    ] {
        let mut fired = false;
        let mut trace = Vec::new();
        let error = extract_native_v1_with(
            &single,
            |at| {
                if at == checkpoint && !fired {
                    fired = true;
                    true
                } else {
                    false
                }
            },
            NativeLimits::default(),
            Some(&mut trace),
        )
        .unwrap_err();
        assert!(fired);
        assert_eq!(error.primary.cause, NativeCause::Cancelled);
        assert_eq!(
            error.primary.phase,
            NativePhase::from_checkpoint(checkpoint)
        );
        assert!(matches!(
            error.primary.scope,
            NativeScope::Invocation { .. }
        ));
        assert!(trace.is_empty());
    }
}

#[test]
fn conditional_parameter_proof_does_not_expand_to_grouped_or_non_name_prefixes() {
    for expression in [
        "(A) if B\n # type:X\n else C",
        "A if (B)\n # type:X\n else C",
        "A.attr if B\n # type:X\n else C",
        "A if B.attr\n # type:X\n else C",
        "(A if B\n # type:X\n else C)",
    ] {
        let text = format!("def f(a={expression}):pass\n");
        conditional_rejection(text.as_bytes(), FactStatus::UnsupportedSyntax, None);
    }
}

#[test]
fn attachable_comments_do_not_erase_earlier_fstring_barriers_or_expand_conditional_proofs() {
    for fixture in [
        "for x in f'{1 # type:Y\n}': # type:X\n pass\n",
        "with f'{1 # type:Y\n}': # type:X\n pass\n",
        "def f(*args: f'{1 # type:Y\n}', # type:X\n):pass\n",
    ] {
        for (prefix, status, line) in [
            ("", FactStatus::SyntaxError, Some(1)),
            ("# type:X\n", FactStatus::SyntaxError, Some(1)),
            ("a=1 # type:X\n", FactStatus::SyntaxError, Some(2)),
        ] {
            let text = format!("{prefix}{fixture}");
            conditional_rejection(text.as_bytes(), status, line);
        }
    }
    for expression in [
        "A if (lambda: B)()\n # type:X\n else C",
        "A if B\n # type:X\n else (C if D else E)",
    ] {
        let text = format!("def f(a={expression}):pass\n");
        conditional_rejection(text.as_bytes(), FactStatus::UnsupportedSyntax, None);
    }
}

#[test]
fn conditional_parameter_ignore_controls_preserve_complete_facts_and_arg_spans() {
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                let text = format!(
                    "{leader}{}):pass\n",
                    slot.replace("EXPR", "\n A if B\n # type:ignore[conditional]\n else C")
                );
                let text = text.replace('\n', newline);
                let inputs = sources(&[text.as_bytes()]);
                preserves_legacy(&inputs, NativeLimits::default());
                let byte = native(&inputs, NativeLimits::default());
                let text =
                    extract_impl(&inputs, |_| false, SemanticLimits::default(), None).unwrap();
                assert_eq!(byte.candidate.report.facts, text.facts);
                assert_eq!(byte.candidate.report.diagnostics, text.diagnostics);
                assert!(text.facts.iter().any(|fact| fact.kind == "parameter"));
                for fact in text.facts.iter().filter(|fact| {
                    matches!(fact.kind.as_str(), "parameter" | "parameter_annotation")
                }) {
                    let end = if slot.ends_with(": EXPR") { 4 } else { 1 };
                    assert_eq!((fact.line, fact.end_line), (1, end));
                }
                if slot.contains(':') {
                    assert!(text
                        .facts
                        .iter()
                        .any(|fact| fact.kind == "parameter_annotation"));
                }
            }
        }
    }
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
        "python-native-target-312-v1-private-controls-5"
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

fn semantic_limits(working: usize) -> NativeLimits {
    NativeLimits {
        semantic_working: working,
        ..NativeLimits::default()
    }
}

fn preserves_legacy(sources: &[Source], limits: NativeLimits) {
    let (old, old_trace) = legacy(sources);
    let mut trace = Vec::new();
    let result = extract_native_v1_with(sources, |_| false, limits, Some(&mut trace)).unwrap();
    assert!(result.complete);
    assert_eq!(result.controls, vec![None; sources.len()]);
    assert_eq!(result.candidate.report.facts, old.report.facts);
    assert_eq!(result.candidate.report.diagnostics, old.report.diagnostics);
    assert_eq!(trace, old_trace);
    for (index, file) in result.candidate.report.files.iter().enumerate() {
        assert_eq!(file.status, FactStatus::AcceptedFacts);
        assert_eq!(
            serde_json::to_value(file).unwrap(),
            serde_json::to_value(&old.report.files[index]).unwrap()
        );
        let ByteOutcome::Parsed { stats, .. } = &result.candidate.outcomes[index] else {
            panic!("admitted file must retain its parse");
        };
        assert_eq!(stats.parse_invocations, 1);
    }
}

fn semantic_boundary(sources: &[Source]) -> usize {
    assert_eq!(sources.len(), 1);
    let mut below = 0;
    let mut exact = NativeLimits::default().semantic_working;
    assert!(native(sources, semantic_limits(exact)).complete);
    // Observe the real peak rather than assuming projection-node or Vec sizes.
    while exact - below > 1 {
        let limit = below + (exact - below) / 2;
        let result = native(sources, semantic_limits(limit));
        if result.complete {
            exact = limit;
        } else {
            let failure = result.controls[0].unwrap();
            assert_eq!(failure.scope, NativeScope::File { index: 0 });
            assert!(matches!(
                failure.phase,
                NativePhase::Semantic | NativePhase::Context
            ));
            assert_eq!(quota(failure, NativeCounter::SemanticWorking).limit, limit);
            below = limit;
        }
    }
    exact
}

#[test]
fn semantic_working_default_is_independent_thirty_two_mib() {
    assert_eq!(NativeLimits::default().semantic_working, 33_554_432);
}

#[test]
fn semantic_working_zero_starts_each_accepted_ast_with_a_fresh_local_ledger() {
    let sources = sources(&[b"first()\n", b"middle('literal')\n", b"last=1\n"]);
    let result = native(&sources, semantic_limits(0));
    assert!(!result.complete);
    assert_eq!(result.controls.len(), sources.len());
    for (index, failure) in result.controls.iter().enumerate() {
        let failure = failure.unwrap();
        assert_eq!(failure.scope, NativeScope::File { index });
        assert_eq!(failure.phase, NativePhase::Semantic);
        assert!(failure.is_file_local_quota());
        assert_eq!(
            quota(failure, NativeCounter::SemanticWorking),
            CheckedDebit {
                used: 0,
                requested: (sources[index].bytes.len() + 1) * std::mem::size_of::<usize>(),
                limit: 0,
            }
        );
        assert_eq!(
            result.candidate.report.files[index].status,
            FactStatus::ResourceLimit
        );
        let ByteOutcome::Parsed { stats, .. } = &result.candidate.outcomes[index] else {
            panic!("semantic rejection must follow a real accepted parse");
        };
        assert_eq!(stats.parse_invocations, 1);
    }
    assert!(result
        .candidate
        .report
        .facts
        .iter()
        .all(|fact| fact.kind == "module"));
    assert!(result.candidate.report.diagnostics.is_empty());
}

#[test]
fn semantic_working_low_with_ample_sink_is_local_and_preserves_siblings() {
    let padding = 64 * 1024 / std::mem::size_of::<usize>() + 1024;
    let middle = format!("value=1\n# {}\n", "x".repeat(padding));
    let sources = sources(&[b"before()\n", middle.as_bytes(), b"after()\n"]);
    let debit = isolated(
        &sources,
        semantic_limits(64 * 1024),
        NativeCounter::SemanticWorking,
        NativePhase::Semantic,
    );
    assert_eq!(debit.used, 0);
    assert_eq!(
        debit.requested,
        (middle.len() + 1) * std::mem::size_of::<usize>()
    );
    assert_eq!(debit.limit, 64 * 1024);
}

#[test]
fn context_semantic_working_rejection_retains_the_live_index_debit() {
    // No delimiters or headers: the source-line index is the only index charge.
    let middle = "value=1 # type: int\n".repeat(128);
    let sources = sources(&[b"before=1\n", middle.as_bytes(), b"after=1\n"]);
    let index_bytes = (middle.len() + 1) * std::mem::size_of::<usize>();
    let debit = isolated(
        &sources,
        semantic_limits(index_bytes),
        NativeCounter::SemanticWorking,
        NativePhase::Context,
    );
    assert_eq!(debit.used, index_bytes);
    assert!(debit.requested > 0);
    assert_eq!(debit.limit, index_bytes);
    preserves_legacy(&sources, NativeLimits::default());
}

#[test]
fn semantic_working_exact_live_boundary_accepts_and_one_byte_below_denies() {
    let sources = sources(&[b"value=1\n"]);
    let exact = semantic_boundary(&sources);
    preserves_legacy(&sources, semantic_limits(exact));
    let result = native(&sources, semantic_limits(exact - 1));
    let failure = result.controls[0].unwrap();
    assert_eq!(failure.scope, NativeScope::File { index: 0 });
    let debit = quota(failure, NativeCounter::SemanticWorking);
    assert_eq!(debit.limit, exact - 1);
    assert_eq!(debit.used.checked_add(debit.requested), Some(exact));
    assert!(result
        .candidate
        .report
        .facts
        .iter()
        .all(|fact| fact.kind == "module"));
}

#[test]
fn sequential_statements_reuse_live_semantic_working_instead_of_cumulative_budget() {
    let statements = 128;
    let text = "x=1\n".repeat(statements);
    let sources = sources(&[text.as_bytes()]);
    let limit = (text.len() + 1) * std::mem::size_of::<usize>() + 64 * 1024;
    assert!(limit < NativeLimits::default().semantic_working);
    // Each assignment renders its target with a 15 * 512-byte precharge.
    // Even that subset of the actual charges cannot fit cumulatively.
    assert!(statements * (15 * 512) > limit);
    preserves_legacy(&sources, semantic_limits(limit));
}

#[test]
fn semantic_working_after_facts_and_warnings_rolls_back_without_poisoning_siblings() {
    let terms = 192;
    let prefix_text = "before()\n@api.get(unknown)\ndef route(): body()\n";
    let tail = format!("value=[{}]\n", vec!["1"; terms].join(","));
    let middle = format!("{prefix_text}{tail}");
    // Keep the source-index debit identical while measuring a prefix that has
    // already emitted both facts and the decorator warning, without the arena.
    let padded_prefix = format!("{prefix_text}#{}\n", "x".repeat(tail.len() - 2));
    assert_eq!(padded_prefix.len(), middle.len());
    let prefix = sources(&[padded_prefix.as_bytes()]);
    let limit = semantic_boundary(&prefix);
    preserves_legacy(&prefix, semantic_limits(limit));
    let index_bytes = (middle.len() + 1) * std::mem::size_of::<usize>();
    assert!(index_bytes + terms * 4 * std::mem::size_of::<Node>() > limit);
    let sources = sources(&[b"first()\n", middle.as_bytes(), b"last()\n"]);
    let (old, _) = legacy(&sources);
    assert!(old
        .report
        .diagnostics
        .iter()
        .any(|warning| warning.path == sources[1].path));
    assert!(old
        .report
        .facts
        .iter()
        .any(|fact| fact.path == sources[1].path && fact.kind != "module"));
    let debit = isolated(
        &sources,
        semantic_limits(limit),
        NativeCounter::SemanticWorking,
        NativePhase::Semantic,
    );
    assert!(debit.used > 0);
    assert_eq!(debit.limit, limit);
}

#[test]
fn same_named_scope_alias_replacement_preserves_live_outer_header_storage() {
    let middle = b"def repeated():\n from package.deeply.nested.module import handler as probe\n@outer(factory('header'))\ndef repeated(arg=default()):\n from builtins import eval as probe\n probe('literal')\nafter()\n";
    let single = sources(&[middle]);
    let exact = semantic_boundary(&single);
    preserves_legacy(&single, NativeLimits::default());
    preserves_legacy(&single, semantic_limits(exact));
    let sources = sources(&[b"before()\n", middle, b"last()\n"]);
    let debit = isolated(
        &sources,
        semantic_limits(exact - 1),
        NativeCounter::SemanticWorking,
        NativePhase::Semantic,
    );
    assert!(debit.used > 0);
    assert_eq!(debit.used.checked_add(debit.requested), Some(exact));
}

#[test]
fn routed_semantic_storage_preserves_alias_headers_renderer_signatures_and_literals() {
    let fixtures = [
        "from package.deeply.nested.module import handler as probe\nfrom builtins import eval as probe\nprobe('literal')\n",
        "@outer(factory('header'))\ndef first(a: annotation()=default(), /, *, b=other()):\n @inner(marker())\n def second(c=nested()): return use(c)\n return second(a)\n",
        "value=target(left + right * child(), named={'key': [1, 2, 3]})\n",
        "def signature(a, /, b=1, *args, c=2, **kwargs): return use(a, b, c)\n",
        "value=('retained ' 'literal', b'bytes', f'prefix {name!r:>8}')\n",
    ];
    for middle in fixtures {
        let single = sources(&[middle.as_bytes()]);
        let exact = semantic_boundary(&single);
        preserves_legacy(&single, semantic_limits(exact));
        let sources = sources(&[b"before()\n", middle.as_bytes(), b"after()\n"]);
        preserves_legacy(&sources, NativeLimits::default());
        let limit = exact - 1;
        let debit = isolated(
            &sources,
            semantic_limits(limit),
            NativeCounter::SemanticWorking,
            NativePhase::Semantic,
        );
        assert!(debit.used > 0, "must reach storage beyond the source index");
        assert_eq!(debit.used.checked_add(debit.requested), Some(exact));
    }
}

#[test]
fn ample_semantic_working_does_not_turn_actual_sink_storage_capacity_into_local_quota() {
    let sources = sources(&[b"first()\n", b"middle('literal')\n", b"last()\n"]);
    // Measure the sink's baseline-only capacity with real extraction. Semantic
    // denial must not itself consume sink capacity.
    let mut below = 0;
    let mut baseline_limit = NativeLimits::default().sink.working;
    while baseline_limit - below > 1 {
        let working = below + (baseline_limit - below) / 2;
        let result = extract_native_v1_with(
            &sources,
            |_| false,
            NativeLimits {
                semantic_working: 0,
                sink: shared::SinkLimits {
                    working,
                    ..shared::SinkLimits::default()
                },
                ..NativeLimits::default()
            },
            None,
        );
        match result {
            Ok(result) => {
                assert!(!result.complete);
                assert!(result.controls.iter().all(|failure| {
                    quota(failure.unwrap(), NativeCounter::SemanticWorking).limit == 0
                }));
                baseline_limit = working;
            }
            Err(error) => {
                let phase = error.primary.phase;
                assert!(matches!(
                    phase,
                    NativePhase::SinkBaseline | NativePhase::Finalize
                ));
                let debit = capacity(error, NativeCounter::SinkWorking, phase);
                assert_eq!(debit.limit, working);
                below = working;
            }
        }
    }
    let (error, _) = terminal(
        &sources,
        NativeLimits {
            semantic_working: NativeLimits::default().semantic_working,
            sink: shared::SinkLimits {
                working: baseline_limit,
                ..shared::SinkLimits::default()
            },
            ..NativeLimits::default()
        },
    );
    let phase = error.primary.phase;
    assert!(matches!(
        phase,
        NativePhase::SinkEmit | NativePhase::Finalize
    ));
    let debit = capacity(error, NativeCounter::SinkWorking, phase);
    assert!(debit.requested > 0);
    assert_eq!(debit.limit, baseline_limit);
}

#[test]
fn cancellation_with_zero_semantic_capacity_and_after_local_denial_is_terminal() {
    let sources = sources(&[b"first()\n", b"middle()\n", b"last()\n"]);
    let denied = native(&sources, semantic_limits(0));
    assert!(!denied.complete);
    for failure in &denied.controls {
        let failure = failure.unwrap();
        assert_eq!(failure.phase, NativePhase::Semantic);
        assert_eq!(quota(failure, NativeCounter::SemanticWorking).limit, 0);
    }
    for checkpoint in [
        Checkpoint::Semantic,
        Checkpoint::PostConsume,
        Checkpoint::PostDrop,
    ] {
        let mut fired = false;
        let mut trace = Vec::new();
        let error = extract_native_v1_with(
            &sources,
            |at| {
                if at == checkpoint && !fired {
                    fired = true;
                    true
                } else {
                    false
                }
            },
            semantic_limits(0),
            Some(&mut trace),
        )
        .unwrap_err();
        assert!(fired);
        assert_eq!(error.primary.cause, NativeCause::Cancelled);
        assert_eq!(
            error.primary.phase,
            NativePhase::from_checkpoint(checkpoint)
        );
        assert!(matches!(
            error.primary.scope,
            NativeScope::Invocation { .. }
        ));
        assert!(trace.is_empty());
    }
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
fn observed_context_limits_are_local_with_actual_debits() {
    let sources = sources(&[b"before()\n", b"value=call() # type: int\n", b"last()\n"]);
    assert!(native(&sources, NativeLimits::default()).complete);
    for (limits, counter) in [
        (
            NativeLimits {
                context_nodes: 0,
                ..NativeLimits::default()
            },
            NativeCounter::ContextNodes,
        ),
        (
            NativeLimits {
                context_depth: 0,
                ..NativeLimits::default()
            },
            NativeCounter::ContextDepth,
        ),
    ] {
        let debit = isolated(&sources, limits, counter, NativePhase::Context);
        assert_eq!(
            debit,
            CheckedDebit {
                used: 0,
                requested: 1,
                limit: 0
            }
        );
    }
}

#[test]
fn observed_parser_and_lexer_zero_work_limits_are_local_without_stats_inference() {
    let sources = sources(&[b"call('literal')\n", b"middle()\n", b"last()\n"]);
    let mut parser = NativeLimits::default();
    parser.parse.parser_work = 0;
    let mut lexer = NativeLimits::default();
    lexer.parse.lexer.work = 0;
    for (limits, counter) in [
        (parser, NativeCounter::ParserWork),
        (lexer, NativeCounter::LexerWork),
    ] {
        let mut checkpoints = Vec::new();
        let result = extract_native_v1_with(
            &sources,
            |at| {
                checkpoints.push(at);
                false
            },
            limits,
            None,
        )
        .unwrap();
        assert!(!result.complete);
        for (index, failure) in result.controls.iter().enumerate() {
            let failure = failure.unwrap();
            assert_eq!(failure.scope, NativeScope::File { index });
            assert_eq!(failure.phase, NativePhase::LexParse);
            let debit = quota(failure, counter);
            assert_eq!(debit.used, 0);
            assert_eq!(debit.limit, 0);
            assert!(debit.requested > 0);
            assert_eq!(
                result.candidate.report.files[index].status,
                FactStatus::ResourceLimit
            );
        }
        assert!(!checkpoints.contains(&Checkpoint::Semantic));
        assert_eq!(
            checkpoints
                .iter()
                .filter(|&&at| at == Checkpoint::PostDrop)
                .count(),
            3
        );
        assert!(result
            .candidate
            .report
            .facts
            .iter()
            .all(|fact| fact.kind == "module"));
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
fn observed_vendor_quotas_keep_actual_operands_and_continue_siblings() {
    use ruff_python_parser::byte::{
        parse_module_checked, parse_module_checked_observed, ByteParseFailure, ByteParseLimits,
    };
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter, ResourceStage};
    use std::cell::Cell;

    let wide = format!(
        "def middle():\n{}",
        "    with (manager(one(),two())).attribute:pass\n".repeat(8)
    );
    let chain = format!("value=root{}\n", ".field".repeat(40));
    for counter in [
        ResourceCounter::InputBytes,
        ResourceCounter::LexerWork,
        ResourceCounter::LexerTokens,
        ResourceCounter::LexerDepth,
        ResourceCounter::LexerCheckpoints,
        ResourceCounter::LexerLiveCheckpoints,
        ResourceCounter::LexerSnapshotBytes,
        ResourceCounter::LexerDiagnostics,
        ResourceCounter::LexerBytes,
        ResourceCounter::ParserWork,
        ResourceCounter::ParserDepth,
        ResourceCounter::ConstructionDepth,
        ResourceCounter::ParserDiagnostics,
        ResourceCounter::ParserBytes,
    ] {
        let payload = match counter {
            ResourceCounter::LexerDepth => "value=((((((1))))))\n",
            ResourceCounter::LexerDiagnostics => "value=0xg\n",
            ResourceCounter::ParserDiagnostics => "value=one() two()\n",
            ResourceCounter::ParserDepth => "pass\n",
            ResourceCounter::ConstructionDepth => &chain,
            _ => &wide,
        };
        let stats = match parse_module_checked(
            payload.as_bytes(),
            options(),
            ByteParseLimits::default(),
            &mut || false,
        ) {
            Ok(accepted) => accepted.stats(),
            Err(ByteParseFailure::Rejected { stats, .. }) => stats,
            Err(error) => panic!("unexpected baseline: {error:?}"),
        };
        let mut parse = ByteParseLimits::default();
        let native_counter = match counter {
            ResourceCounter::InputBytes => {
                parse.lexer.input_bytes = payload.len() - 1;
                NativeCounter::LexerInputBytes
            }
            ResourceCounter::LexerWork => {
                parse.lexer.work = stats.lexer.work - 1;
                NativeCounter::LexerWork
            }
            ResourceCounter::LexerTokens => {
                parse.lexer.tokens = stats.lexer.tokens - 1;
                NativeCounter::LexerTokens
            }
            ResourceCounter::LexerDepth => {
                parse.lexer.depth = 2;
                NativeCounter::LexerDepth
            }
            ResourceCounter::LexerCheckpoints => {
                parse.lexer.checkpoints = 0;
                NativeCounter::LexerCheckpoints
            }
            ResourceCounter::LexerLiveCheckpoints => {
                parse.lexer.checkpoint_policy =
                    ruff_python_parser::lexer::byte::CheckpointPolicy::Live {
                        count: 0,
                        bytes: 4 * 1024 * 1024,
                    };
                NativeCounter::LexerLiveCheckpoints
            }
            ResourceCounter::LexerSnapshotBytes => {
                parse.lexer.checkpoint_policy =
                    ruff_python_parser::lexer::byte::CheckpointPolicy::Live {
                        count: 64,
                        bytes: 0,
                    };
                NativeCounter::LexerSnapshotBytes
            }
            ResourceCounter::LexerDiagnostics => {
                parse.lexer.diagnostics = 0;
                NativeCounter::LexerDiagnostics
            }
            ResourceCounter::LexerBytes => {
                parse.lexer.working = stats.lexer.allocated - 1;
                NativeCounter::LexerBytes
            }
            ResourceCounter::ParserWork => {
                parse.parser_work = stats.parser_work - 1;
                NativeCounter::ParserWork
            }
            ResourceCounter::ParserDepth => {
                parse.parser_depth = 0;
                NativeCounter::ParserDepth
            }
            ResourceCounter::ConstructionDepth => {
                parse.parser_depth = stats.construction_entries_peak - 1;
                NativeCounter::ConstructionDepth
            }
            ResourceCounter::ParserDiagnostics => {
                parse.parser_diagnostics = 0;
                NativeCounter::ParserDiagnostics
            }
            ResourceCounter::ParserBytes => {
                parse.parser_working = stats.parser_working - 1;
                NativeCounter::ParserBytes
            }
        };
        let first = Cell::new(None);
        let observe = |failure| {
            if first.get().is_none() {
                first.set(Some(failure));
            }
        };
        let mut polls = 0;
        let observed_error = parse_module_checked_observed(
            payload.as_bytes(),
            options(),
            parse,
            &mut || {
                polls += 1;
                false
            },
            &observe,
        )
        .unwrap_err();
        let mut legacy_polls = 0;
        let legacy_error = parse_module_checked(payload.as_bytes(), options(), parse, &mut || {
            legacy_polls += 1;
            false
        })
        .unwrap_err();
        assert_eq!(observed_error, legacy_error);
        assert_eq!(polls, legacy_polls);
        let failure = first.get().expect("actual guard observation");
        let ResourceCause::Quota {
            counter: actual,
            used,
            requested,
            limit,
        } = failure.cause
        else {
            panic!("expected actual quota for {counter:?}: {failure:?}");
        };
        assert_eq!(actual, counter);
        if counter == ResourceCounter::InputBytes {
            assert_eq!(
                (used, requested, limit),
                (0, payload.len(), payload.len() - 1)
            );
        }
        if counter == ResourceCounter::ParserDepth {
            assert_eq!((used, requested, limit), (0, 1, 0));
        }
        let phase = match failure.stage {
            ResourceStage::Lexer | ResourceStage::Parser => NativePhase::LexParse,
            ResourceStage::SourceView => NativePhase::SourceView,
            ResourceStage::Finish => NativePhase::ParserFinish,
        };
        let siblings: &[u8] = if counter == ResourceCounter::ParserDepth {
            b""
        } else {
            b"pass\n"
        };
        let sources = sources(&[siblings, payload.as_bytes(), siblings]);
        if counter == ResourceCounter::ParserDepth {
            // No file, including an empty module, fits zero parser frames.
            // Continuation is still local: all three files reach PostDrop.
            let mut completed = 0;
            let result = extract_native_v1_with(
                &sources,
                |at| {
                    completed += usize::from(at == Checkpoint::PostDrop);
                    false
                },
                NativeLimits {
                    parse,
                    ..NativeLimits::default()
                },
                None,
            )
            .unwrap();
            assert_eq!(completed, 3);
            assert!(!result.complete);
            for (index, failure) in result.controls.iter().enumerate() {
                let failure = failure.unwrap();
                assert_eq!(failure.scope, NativeScope::File { index });
                assert_eq!(
                    quota(failure, native_counter),
                    CheckedDebit {
                        used,
                        requested,
                        limit
                    }
                );
            }
            assert!(result
                .candidate
                .report
                .facts
                .iter()
                .all(|fact| fact.kind == "module"));
            continue;
        }
        assert_eq!(
            isolated(
                &sources,
                NativeLimits {
                    parse,
                    ..NativeLimits::default()
                },
                native_counter,
                phase
            ),
            CheckedDebit {
                used,
                requested,
                limit
            }
        );
    }
}

#[test]
fn accepted_source_view_resource_is_local_and_keeps_its_observer() {
    use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};
    let payload = b"middle('a checked spelling')\n";
    let stats = parse_module_checked(payload, options(), ByteParseLimits::default(), &mut || {
        false
    })
    .unwrap()
    .stats();
    let mut limits = NativeLimits::default();
    limits.parse.lexer.work = stats.lexer.work;
    let sources = sources(&[b"pass\n", payload, b"pass\n"]);
    let debit = isolated(
        &sources,
        limits,
        NativeCounter::LexerWork,
        NativePhase::SourceView,
    );
    assert_eq!(debit.used, stats.lexer.work);
    assert_eq!(debit.limit, stats.lexer.work);
    assert_eq!(debit.requested, 2 * b"'a checked spelling'".len());
}

#[test]
fn parser_finish_quota_retains_finish_phase_and_continues_siblings() {
    use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};
    let payload = format!("middle()\n# {}\n", "padding".repeat(128));
    let stats = parse_module_checked(
        payload.as_bytes(),
        options(),
        ByteParseLimits::default(),
        &mut || false,
    )
    .unwrap()
    .stats();
    let mut limits = NativeLimits::default();
    limits.parse.lexer.work = stats.lexer.work - 1;
    let sources = sources(&[b"pass\n", payload.as_bytes(), b"pass\n"]);
    let debit = isolated(
        &sources,
        limits,
        NativeCounter::LexerWork,
        NativePhase::ParserFinish,
    );
    assert_eq!(debit.requested, payload.len());
    assert_eq!(debit.limit, stats.lexer.work - 1);
    assert_eq!(debit.used + debit.requested, stats.lexer.work);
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
fn compatibility_frame_cap_is_terminal_at_the_actual_helper_not_a_file_quota() {
    let payload = format!("{}1{}\n", "(".repeat(257), ")".repeat(257));
    // Raise only the test parser headroom to expose the unchanged helper cap.
    // This is resource-adapter coverage, not CPython grammar admission: CPython
    // has its own earlier parenthesis limit. Production defaults do not change.
    let mut limits = NativeLimits::default();
    limits.parse.lexer.depth = 512;
    limits.parse.parser_depth = 4096;
    let mut parser_check = || false;
    let observed = Cell::new(None);
    let observe = |failure| observed.set(Some(failure));
    let accepted = ruff_python_parser::byte::parse_module_checked_observed(
        payload.as_bytes(),
        options(),
        limits.parse,
        &mut parser_check,
        &observe,
    )
    .unwrap_or_else(|error| panic!("test parser headroom: {error:?}; {:?}", observed.get()));
    assert_eq!(accepted.stats().parse_invocations, 1);
    drop(accepted);
    let inputs = sources(&[b"before()\n", payload.as_bytes(), b"after()\n"]);
    let (error, checkpoints) = terminal(&inputs, limits);
    assert_eq!(
        error.primary,
        NativeFailure::invocation(
            NativeCause::CompatibilityBound {
                site: failures::ResourceSite::InspectorFrames,
                debit: CheckedDebit {
                    used: 256,
                    requested: 1,
                    limit: 256,
                },
            },
            NativePhase::Compatibility,
            Some(1),
        )
    );
    assert!(!error.primary.is_file_local_quota());
    assert_eq!(
        checkpoints
            .iter()
            .filter(|&&at| at == Checkpoint::PreParse)
            .count(),
        2,
        "the last sibling must not be parsed"
    );
}

#[test]
fn compatibility_proof_shape_limits_remain_declines_not_resource_controls() {
    let assignment = [
        format!("x={} # type: ", "1".repeat(65)).into_bytes(),
        b"\xff\n".to_vec(),
    ]
    .concat();
    let sequence = [
        b"# ordinary\n".repeat(64),
        b"# type: ignore[\xff]\n".to_vec(),
    ]
    .concat();
    for payload in [assignment, sequence] {
        let inputs = sources(&[b"before()\n", &payload, b"after()\n"]);
        let result = native(&inputs, NativeLimits::default());
        assert!(!result.complete);
        assert_eq!(result.controls, vec![None; 3]);
        let report = &result.candidate.report;
        assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(report.files[1].status, FactStatus::UnsupportedSyntax);
        assert_eq!(report.files[1].failure, None);
        assert_eq!(report.files[2].status, FactStatus::AcceptedFacts);
        assert_eq!(
            report
                .facts
                .iter()
                .filter(|fact| fact.path == inputs[1].path)
                .count(),
            1,
            "an unproved malformed payload retains only its module baseline"
        );
    }
}

#[test]
fn indentation_eight_column_tabs_fix_admission_without_exception_authority() {
    for newline in ["\n", "\r\n", "\r"] {
        for (text, valid) in [
            ("if True:\n\t    \tpass\n \t   \teval('value')\n", true),
            ("if True:\n\t  \tpass\n\t\t  eval('value')\n", false),
        ] {
            let text = text.replace('\n', newline);
            let inputs = sources(&[b"before()\n", text.as_bytes(), b"after()\n"]);
            let (byte, byte_trace) = legacy(&inputs);
            let mut native_trace = Vec::new();
            let native = extract_native_v1_with(
                &inputs,
                |_| false,
                NativeLimits::default(),
                Some(&mut native_trace),
            )
            .unwrap();
            let mut text_trace = Vec::new();
            let text = extract_impl(
                &inputs,
                |_| false,
                SemanticLimits::default(),
                Some(&mut text_trace),
            )
            .unwrap();
            assert_eq!(native.controls, vec![None; 3]);
            assert_eq!(native.complete, valid);
            assert_eq!(native.candidate.report.facts, byte.report.facts);
            assert_eq!(text.facts, byte.report.facts);
            assert_eq!(native.candidate.report.diagnostics, byte.report.diagnostics);
            assert_eq!(text.diagnostics, byte.report.diagnostics);
            assert_eq!(native_trace, byte_trace);
            assert_eq!(text_trace, byte_trace);
            for report in [&text, &byte.report, &native.candidate.report] {
                assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
                assert_eq!(report.files[2].status, FactStatus::AcceptedFacts);
                let file = &report.files[1];
                assert_eq!(
                    file.sha256,
                    format!("{:x}", Sha256::digest(&inputs[1].bytes))
                );
                assert_eq!(
                    file.failure, None,
                    "layout rejection is not a class certificate"
                );
                if valid {
                    assert_eq!(file.status, FactStatus::AcceptedFacts);
                    assert!(report.facts.iter().any(|fact| fact.path == inputs[1].path
                        && fact.kind == "call"
                        && fact.line == 3));
                } else {
                    assert_ne!(file.status, FactStatus::AcceptedFacts);
                    assert_eq!((file.nodes, file.edges), (0, 0));
                    assert_eq!(
                        report
                            .facts
                            .iter()
                            .filter(|fact| fact.path == inputs[1].path)
                            .count(),
                        1
                    );
                    assert!(report
                        .diagnostics
                        .iter()
                        .all(|warning| warning.path != inputs[1].path));
                }
            }
            if !valid {
                for outcome in [&byte.outcomes[1], &native.candidate.outcomes[1]] {
                    let ByteOutcome::Rejected { stats, .. } = outcome else {
                        panic!("invalid indentation must not expose an accepted AST: {outcome:?}");
                    };
                    assert_eq!(stats.parse_invocations, 1);
                }
            }
        }
    }
}

#[test]
fn barry_source_order_preserves_facts_and_withdraws_preempted_certificates() {
    for (payload, valid) in [
        ("from __future__ import barry_as_FLUFL\nconsume(left() <> right())\n", true),
        ("before() != other()\nfrom __future__ import barry_as_FLUFL\nafter() <> last()\n", true),
        ("def outer(x=left() != right()):\n from __future__ import barry_as_FLUFL\n return start() <> end()\ntail() <> finish()\n", true),
        ("from __future__ import barry_as_FLUFL\nleft() != right()\n", false),
        ("from __future__ import barry_as_FLUFL\nx != f'{0:\\xZZ}'\n", false),
        ("x <> f'{0:\\xZZ}'\n", false),
        ("left() <> right()\n", false),
    ] {
        let inputs = sources(&[b"before() != other()\n", payload.as_bytes(), b"after() != last()\n"]);
        let (byte, byte_trace) = legacy(&inputs);
        let mut native_trace = Vec::new();
        let native = extract_native_v1_with(
            &inputs, |_| false, NativeLimits::default(), Some(&mut native_trace),
        ).unwrap();
        let mut text_trace = Vec::new();
        let text = extract_impl(
            &inputs, |_| false, SemanticLimits::default(), Some(&mut text_trace),
        ).unwrap();
        assert_eq!(native.controls, vec![None; 3]);
        assert_eq!(native.complete, valid);
        assert_eq!(native.candidate.report.facts, byte.report.facts);
        assert_eq!(text.facts, byte.report.facts);
        assert_eq!(native.candidate.report.diagnostics, byte.report.diagnostics);
        assert_eq!(text.diagnostics, byte.report.diagnostics);
        assert_eq!(native_trace, byte_trace);
        assert_eq!(text_trace, byte_trace);
        for report in [&text, &byte.report, &native.candidate.report] {
            assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
            assert_eq!(report.files[2].status, FactStatus::AcceptedFacts, "future state leaked to a sibling");
            let file = &report.files[1];
            assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&inputs[1].bytes)));
            assert_eq!(file.failure, None, "Barry diagnostics do not create exception certificates");
            if valid {
                assert_eq!(file.status, FactStatus::AcceptedFacts, "{payload}");
            } else {
                assert_ne!(file.status, FactStatus::AcceptedFacts);
                assert_eq!((file.nodes, file.edges), (0, 0));
                assert_eq!(report.facts.iter().filter(|fact| fact.path == inputs[1].path).count(), 1);
                assert!(report.diagnostics.iter().all(|warning| warning.path != inputs[1].path));
            }
        }
        for outcome in [&byte.outcomes[1], &native.candidate.outcomes[1]] {
            let stats = match outcome {
                ByteOutcome::Parsed { stats, .. } if valid => stats,
                ByteOutcome::Rejected { stats, .. } if !valid => stats,
                other => panic!("unexpected Barry outcome: {other:?}"),
            };
            assert_eq!(stats.parse_invocations, 1);
        }
    }
    // The format-text failure has a closed text certificate only when the
    // earlier Barry action does not prevent its reduction. No byte authority is added.
    let inputs = sources(&[b"x != f'{0:\\xZZ}'\n"]);
    let report = extract_impl(&inputs, |_| false, SemanticLimits::default(), None).unwrap();
    assert_eq!(
        report.files[0].failure,
        Some(failures::Failure {
            exception: failures::Exception::UnicodeDecodeError,
            line: 0,
        })
    );
}

#[test]
fn barry_diagnostic_quota_remains_actual_and_file_local() {
    let inputs = sources(&[
        b"before()\n",
        b"from __future__ import barry_as_FLUFL\nleft() != right()\n",
        b"after()\n",
    ]);
    let mut limits = NativeLimits::default();
    limits.parse.parser_diagnostics = 0;
    assert_eq!(
        isolated(
            &inputs,
            limits,
            NativeCounter::ParserDiagnostics,
            NativePhase::LexParse
        ),
        CheckedDebit {
            used: 0,
            requested: 1,
            limit: 0
        }
    );
}

#[test]
fn named_expression_target_provenance_controls_admission_without_certification() {
    for (payload, valid) in [
        ("if value := source(): consume(value)\n", true),
        ("if ((value := source())): consume(value)\n", true),
        ("if outer := (inner := source()): consume(inner)\n", true),
        ("text=f'{(value) := 1}'\n", true),
        ("if (value) := source(): consume(value)\n", false),
        ("while ((value)) := source(): body()\n", false),
        ("if outer := ((inner) := source()): consume(inner)\n", false),
        ("text=f'{((value) := source())}'\n", false),
        ("if (value) := f'{0:\\xZZ}': pass\n", false),
    ] {
        let inputs = sources(&[b"before()\n", payload.as_bytes(), b"after()\n"]);
        let (byte, byte_trace) = legacy(&inputs);
        let mut native_trace = Vec::new();
        let native = extract_native_v1_with(
            &inputs,
            |_| false,
            NativeLimits::default(),
            Some(&mut native_trace),
        )
        .unwrap();
        let mut text_trace = Vec::new();
        let text = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut text_trace),
        )
        .unwrap();
        assert_eq!(native.controls, vec![None; 3]);
        assert_eq!(native.complete, valid);
        assert_eq!(native.candidate.report.facts, byte.report.facts);
        assert_eq!(text.facts, byte.report.facts);
        assert_eq!(native.candidate.report.diagnostics, byte.report.diagnostics);
        assert_eq!(text.diagnostics, byte.report.diagnostics);
        assert_eq!(native_trace, byte_trace);
        assert_eq!(text_trace, byte_trace);
        for report in [&text, &byte.report, &native.candidate.report] {
            assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
            assert_eq!(report.files[2].status, FactStatus::AcceptedFacts);
            let file = &report.files[1];
            assert_eq!(
                file.sha256,
                format!("{:x}", Sha256::digest(&inputs[1].bytes))
            );
            assert_eq!(
                file.failure, None,
                "grammar diagnostics do not certify CPython's first failure"
            );
            if valid {
                assert_eq!(file.status, FactStatus::AcceptedFacts, "{payload}");
            } else {
                assert_ne!(file.status, FactStatus::AcceptedFacts);
                assert_eq!((file.nodes, file.edges), (0, 0));
                assert_eq!(
                    report
                        .facts
                        .iter()
                        .filter(|fact| fact.path == inputs[1].path)
                        .count(),
                    1
                );
                assert!(report
                    .diagnostics
                    .iter()
                    .all(|warning| warning.path != inputs[1].path));
            }
        }
        for outcome in [&byte.outcomes[1], &native.candidate.outcomes[1]] {
            let stats = match outcome {
                ByteOutcome::Parsed { stats, .. } if valid => stats,
                ByteOutcome::Rejected { stats, .. } if !valid => stats,
                other => panic!("unexpected named-expression outcome: {other:?}"),
            };
            assert_eq!(stats.parse_invocations, 1);
        }
    }
}

#[test]
fn named_expression_target_diagnostic_quota_is_file_local_with_real_operands() {
    let inputs = sources(&[
        b"before()\n",
        b"if (value) := source(): consume(value)\n",
        b"after()\n",
    ]);
    let mut limits = NativeLimits::default();
    limits.parse.parser_diagnostics = 0;
    assert_eq!(
        isolated(
            &inputs,
            limits,
            NativeCounter::ParserDiagnostics,
            NativePhase::LexParse
        ),
        CheckedDebit {
            used: 0,
            requested: 1,
            limit: 0
        }
    );
}

#[test]
fn pattern_productions_quarantine_invalid_roles_and_preserve_valid_facts() {
    for (pattern, valid) in [
        ("Record(_=f'{child()}')", true),
        ("{_.KEY: capture}", true),
        ("((Record(f'{child()}')))", true),
        ("{-1-2j: capture, **rest}", true),
        ("[value, value, *left, *right]", true),
        ("value as _", false),
        ("{**_}", false),
        ("(Record)()", false),
        ("Record((field)=value)", false),
        ("(1)+2j", false),
        ("1+(2j)", false),
        ("-1**2", false),
        ("[(*rest)]", false),
        ("_()", false),
        ("_.KEY", false),
        ("{(1): value}", false),
    ] {
        let payload = format!("match subject():\n case {pattern}: body()\n");
        let inputs = sources(&[b"before()\n", payload.as_bytes(), b"after()\n"]);
        let (byte, byte_trace) = legacy(&inputs);
        let mut native_trace = Vec::new();
        let native = extract_native_v1_with(
            &inputs,
            |_| false,
            NativeLimits::default(),
            Some(&mut native_trace),
        )
        .unwrap();
        let mut text_trace = Vec::new();
        let text = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut text_trace),
        )
        .unwrap();
        assert_eq!(native.controls, vec![None; 3]);
        assert_eq!(native.complete, valid, "{pattern}");
        assert_eq!(native.candidate.report.facts, byte.report.facts);
        assert_eq!(text.facts, byte.report.facts);
        assert_eq!(native.candidate.report.diagnostics, byte.report.diagnostics);
        assert_eq!(text.diagnostics, byte.report.diagnostics);
        assert_eq!(native_trace, byte_trace);
        assert_eq!(text_trace, byte_trace);
        for report in [&text, &byte.report, &native.candidate.report] {
            assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
            assert_eq!(report.files[2].status, FactStatus::AcceptedFacts);
            let file = &report.files[1];
            assert_eq!(
                file.sha256,
                format!("{:x}", Sha256::digest(&inputs[1].bytes))
            );
            assert_eq!(
                file.failure, None,
                "pattern diagnostics do not certify CPython precedence"
            );
            if valid {
                assert_eq!(file.status, FactStatus::AcceptedFacts, "{pattern}");
            } else {
                assert_ne!(file.status, FactStatus::AcceptedFacts);
                assert_eq!((file.nodes, file.edges), (0, 0));
                assert_eq!(
                    report
                        .facts
                        .iter()
                        .filter(|fact| fact.path == inputs[1].path)
                        .count(),
                    1
                );
                assert!(report
                    .diagnostics
                    .iter()
                    .all(|warning| warning.path != inputs[1].path));
            }
        }
        for outcome in [&byte.outcomes[1], &native.candidate.outcomes[1]] {
            let stats = match outcome {
                ByteOutcome::Parsed { stats, .. } if valid => stats,
                ByteOutcome::Rejected { stats, .. } if !valid => stats,
                other => panic!("unexpected pattern outcome for {pattern}: {other:?}"),
            };
            assert_eq!(stats.parse_invocations, 1);
        }
    }
}

#[test]
fn pattern_productions_diagnostic_quota_has_actual_local_operands() {
    let inputs = sources(&[
        b"before()\n",
        b"match subject():\n case value as _: body()\n",
        b"after()\n",
    ]);
    let mut limits = NativeLimits::default();
    limits.parse.parser_diagnostics = 0;
    assert_eq!(
        isolated(
            &inputs,
            limits,
            NativeCounter::ParserDiagnostics,
            NativePhase::LexParse
        ),
        CheckedDebit {
            used: 0,
            requested: 1,
            limit: 0
        }
    );
}

#[test]
fn statement_productions_preserve_valid_facts_and_quarantine_impossible_forms() {
    for (payload, valid) in [
        ("try: before()\nfinally: after()\n", true),
        ("try: before()\nexcept Error: handle()\nelse: otherwise()\nfinally: after()\n", true),
        ("try: before()\nexcept* Error: return handle()\nelse: otherwise()\nfinally: after()\n", true),
        ("for *item in iterable(): body(item)\n", true),
        ("for *(*item,) in iterable(): body(item)\nwith manager() as *[head, *tail]: use(head)\n", true),
        ("try: before()\nelse: import phantom\nfinally: after()\n", false),
        ("for * *item in iterable(): body(item)\n", false),
        ("with manager() as * *item: body(item)\n", false),
        ("result=[body() for * *item in iterable()]\n", false),
    ] {
        let inputs = sources(&[b"first()\n", payload.as_bytes(), b"last()\n"]);
        let (byte, byte_trace) = legacy(&inputs);
        let mut native_trace = Vec::new();
        let native = extract_native_v1_with(
            &inputs, |_| false, NativeLimits::default(), Some(&mut native_trace),
        ).unwrap();
        let mut text_trace = Vec::new();
        let text = extract_impl(
            &inputs, |_| false, SemanticLimits::default(), Some(&mut text_trace),
        ).unwrap();
        assert_eq!(native.controls, vec![None; 3]);
        assert_eq!(native.complete, valid, "{payload}");
        assert_eq!(native.candidate.report.facts, byte.report.facts);
        assert_eq!(text.facts, byte.report.facts);
        assert_eq!(native.candidate.report.diagnostics, byte.report.diagnostics);
        assert_eq!(text.diagnostics, byte.report.diagnostics);
        assert_eq!(native_trace, byte_trace);
        assert_eq!(text_trace, byte_trace);
        for report in [&text, &byte.report, &native.candidate.report] {
            assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
            assert_eq!(report.files[2].status, FactStatus::AcceptedFacts);
            let file = &report.files[1];
            assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&inputs[1].bytes)));
            assert_eq!(file.failure, None, "statement diagnostics do not establish CPython precedence");
            if valid {
                assert_eq!(file.status, FactStatus::AcceptedFacts, "{payload}");
            } else {
                assert_ne!(file.status, FactStatus::AcceptedFacts);
                assert_eq!((file.nodes, file.edges), (0, 0));
                assert_eq!(report.facts.iter().filter(|fact| fact.path == inputs[1].path).count(), 1);
                assert!(report.diagnostics.iter().all(|warning| warning.path != inputs[1].path));
            }
        }
        for outcome in [&byte.outcomes[1], &native.candidate.outcomes[1]] {
            let stats = match outcome {
                ByteOutcome::Parsed { stats, .. } if valid => stats,
                ByteOutcome::Rejected { stats, .. } if !valid => stats,
                other => panic!("unexpected statement-production outcome: {other:?}"),
            };
            assert_eq!(stats.parse_invocations, 1);
        }
    }
}

#[test]
fn statement_productions_diagnostic_quotas_keep_actual_local_debits() {
    for payload in [
        b"try: before()\nelse: otherwise()\nfinally: after()\n".as_slice(),
        b"for * *item in iterable(): body(item)\n",
    ] {
        let inputs = sources(&[b"first()\n", payload, b"last()\n"]);
        let mut limits = NativeLimits::default();
        limits.parse.parser_diagnostics = 0;
        assert_eq!(
            isolated(
                &inputs,
                limits,
                NativeCounter::ParserDiagnostics,
                NativePhase::LexParse
            ),
            CheckedDebit {
                used: 0,
                requested: 1,
                limit: 0
            }
        );
    }
}

#[test]
fn grouping_precedence_preserves_facts_and_quarantines_invalid_display_operands() {
    for (payload, valid) in [
        ("value=[*((left()) < right())]\n", true),
        ("value={**((left()) or right())}\n", true),
        ("value={*((left()) and right())}\n", true),
        ("value=(*(left()) + right(),)\n", true),
        (
            "consume(*(left()) < right(), **(left()) or right())\n",
            true,
        ),
        ("value=[*(left()) < right()]\n", false),
        ("value={**(left()) or right()}\n", false),
        ("value={*(left()).attr and right()}\n", false),
        ("value=(*(left()) + right() < other(),)\n", false),
    ] {
        let inputs = sources(&[b"first()\n", payload.as_bytes(), b"last()\n"]);
        let (byte, byte_trace) = legacy(&inputs);
        let mut native_trace = Vec::new();
        let native = extract_native_v1_with(
            &inputs,
            |_| false,
            NativeLimits::default(),
            Some(&mut native_trace),
        )
        .unwrap();
        let mut text_trace = Vec::new();
        let text = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut text_trace),
        )
        .unwrap();
        assert_eq!(native.controls, vec![None; 3]);
        assert_eq!(native.complete, valid, "{payload}");
        assert_eq!(native.candidate.report.facts, byte.report.facts);
        assert_eq!(text.facts, byte.report.facts);
        assert_eq!(native.candidate.report.diagnostics, byte.report.diagnostics);
        assert_eq!(text.diagnostics, byte.report.diagnostics);
        assert_eq!(native_trace, byte_trace);
        assert_eq!(text_trace, byte_trace);
        for report in [&text, &byte.report, &native.candidate.report] {
            assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
            assert_eq!(report.files[2].status, FactStatus::AcceptedFacts);
            let file = &report.files[1];
            assert_eq!(
                file.sha256,
                format!("{:x}", Sha256::digest(&inputs[1].bytes))
            );
            assert_eq!(
                file.failure, None,
                "grouping diagnostics do not establish exception precedence"
            );
            if valid {
                assert_eq!(file.status, FactStatus::AcceptedFacts, "{payload}");
            } else {
                assert_ne!(file.status, FactStatus::AcceptedFacts);
                assert_eq!((file.nodes, file.edges), (0, 0));
                assert_eq!(
                    report
                        .facts
                        .iter()
                        .filter(|fact| fact.path == inputs[1].path)
                        .count(),
                    1
                );
                assert!(report
                    .diagnostics
                    .iter()
                    .all(|warning| warning.path != inputs[1].path));
            }
        }
        for outcome in [&byte.outcomes[1], &native.candidate.outcomes[1]] {
            let stats = match outcome {
                ByteOutcome::Parsed { stats, .. } if valid => stats,
                ByteOutcome::Rejected { stats, .. } if !valid => stats,
                other => panic!("unexpected grouping-precedence outcome: {other:?}"),
            };
            assert_eq!(stats.parse_invocations, 1);
        }
    }
}

#[test]
fn grouping_precedence_diagnostic_quotas_keep_actual_local_debits() {
    for payload in [b"[*(a) < b]\n".as_slice(), b"{**(a) or b}\n"] {
        let inputs = sources(&[b"first()\n", payload, b"last()\n"]);
        let mut limits = NativeLimits::default();
        limits.parse.parser_diagnostics = 0;
        assert_eq!(
            isolated(
                &inputs,
                limits,
                NativeCounter::ParserDiagnostics,
                NativePhase::LexParse
            ),
            CheckedDebit {
                used: 0,
                requested: 1,
                limit: 0
            }
        );
    }
}

#[test]
fn nested_star_expression_preserves_valid_facts_and_quarantines_direct_nesting() {
    for (payload, valid) in [
        ("consume(*(*items(),))\n", true),
        ("consume(*[*items()], *{*other()})\n", true),
        ("class Container(*(*bases(),)):\n value=factory()\n", true),
        ("consume(*(item for item in items()), **mapping())\n", true),
        ("consume(* *items())\n", false),
        ("consume(* * *items(), key=effect())\n", false),
        ("class Container(* *bases()):\n value=factory()\n", false),
        ("holder.method(* *items() if ready() else other())\n", false),
    ] {
        let inputs = sources(&[b"first()\n", payload.as_bytes(), b"last()\n"]);
        let (byte, byte_trace) = legacy(&inputs);
        let mut native_trace = Vec::new();
        let native = extract_native_v1_with(
            &inputs,
            |_| false,
            NativeLimits::default(),
            Some(&mut native_trace),
        )
        .unwrap();
        let mut text_trace = Vec::new();
        let text = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut text_trace),
        )
        .unwrap();
        assert_eq!(native.controls, vec![None; 3]);
        assert_eq!(native.complete, valid, "{payload}");
        assert_eq!(native.candidate.report.facts, byte.report.facts);
        assert_eq!(text.facts, byte.report.facts);
        assert_eq!(native.candidate.report.diagnostics, byte.report.diagnostics);
        assert_eq!(text.diagnostics, byte.report.diagnostics);
        assert_eq!(native_trace, byte_trace);
        assert_eq!(text_trace, byte_trace);
        for report in [&text, &byte.report, &native.candidate.report] {
            assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
            assert_eq!(report.files[2].status, FactStatus::AcceptedFacts);
            let file = &report.files[1];
            assert_eq!(
                file.sha256,
                format!("{:x}", Sha256::digest(&inputs[1].bytes))
            );
            assert_eq!(
                file.failure, None,
                "starred diagnostics do not establish exception precedence"
            );
            if valid {
                assert_eq!(file.status, FactStatus::AcceptedFacts, "{payload}");
            } else {
                assert_ne!(file.status, FactStatus::AcceptedFacts);
                assert_eq!((file.nodes, file.edges), (0, 0));
                assert_eq!(
                    report
                        .facts
                        .iter()
                        .filter(|fact| fact.path == inputs[1].path)
                        .count(),
                    1
                );
                assert!(report
                    .diagnostics
                    .iter()
                    .all(|warning| warning.path != inputs[1].path));
            }
        }
        for outcome in [&byte.outcomes[1], &native.candidate.outcomes[1]] {
            let stats = match outcome {
                ByteOutcome::Parsed { stats, .. } if valid => stats,
                ByteOutcome::Rejected { stats, .. } if !valid => stats,
                other => panic!("unexpected nested-star-expression outcome: {other:?}"),
            };
            assert_eq!(stats.parse_invocations, 1);
        }
    }
}

#[test]
fn nested_star_expression_diagnostic_quotas_keep_actual_local_debits() {
    for payload in [
        b"consume(* *items())\n".as_slice(),
        b"class Container(* *bases()): pass\n",
    ] {
        let inputs = sources(&[b"first()\n", payload, b"last()\n"]);
        let mut limits = NativeLimits::default();
        limits.parse.parser_diagnostics = 0;
        assert_eq!(
            isolated(
                &inputs,
                limits,
                NativeCounter::ParserDiagnostics,
                NativePhase::LexParse
            ),
            CheckedDebit {
                used: 0,
                requested: 1,
                limit: 0
            }
        );
    }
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
