//! Opt-in bounded source census. No execution, compatibility or hard-RSS claim.
use std::cell::Cell;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

use ruff_python_parser::byte::{
    parse_module_checked, parse_module_checked_profiled, ByteParseFailure, ByteParseLimits,
    DepthFailure,
};
use ruff_python_parser::lexer::byte::{
    ByteLexFailure, ResourceCause, ResourceCounter, ResourceFailure,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[test]
fn practical_adoption_credit_valid_and_unfinished_drop_are_observable() {
    use ruff_python_parser::byte::{adoption_credit_observation, AdoptionCreditProbe as C};

    let valid = adoption_credit_observation(C::Valid).unwrap();
    assert_eq!(valid.operation, Ok(()));
    assert!(valid.pay_depth_matched && valid.credit_postdated_capture);
    assert_eq!(valid.child_paths, [2, 3]);
    assert_eq!(valid.joined_paths, [14, 15]);
    assert_eq!(valid.after_scope_depth, 1);
    assert_eq!(valid.final_depth, 0);
    assert_eq!(valid.final_scope_top, 0);
    assert_eq!(valid.construction_entries, 15);
    assert_eq!(valid.first_resource, None);
    assert!(!valid.sticky_resource);

    let unfinished = adoption_credit_observation(C::UnfinishedChildDrop).unwrap();
    assert_eq!(unfinished.operation, Ok(()));
    assert_eq!(unfinished.child_paths, [2, 0]);
    assert_eq!(unfinished.after_scope_depth, 1);
    assert_eq!(unfinished.final_depth, 0);
    assert_eq!(unfinished.final_scope_top, 0);
    assert_eq!(unfinished.construction_entries, 14);
    assert_eq!(unfinished.first_resource, None);
    assert!(!unfinished.sticky_resource);
}

#[test]
fn practical_adoption_credit_provenance_rejects_before_cleanup() {
    use ruff_python_parser::byte::{adoption_credit_observation, AdoptionCreditProbe as C};

    for case in [C::PreCapture, C::AbsorbedOld, C::Foreign, C::Reused] {
        let observed = adoption_credit_observation(case).unwrap();
        assert!(observed.pay_depth_matched, "{case:?}");
        if matches!(case, C::PreCapture | C::AbsorbedOld) {
            assert!(!observed.credit_postdated_capture);
        } else {
            assert!(observed.credit_postdated_capture);
        }
        // This is the immediate pay result, not a later Drop invariant. Removing
        // first_serial validation must fail these depth-matched old-credit cases.
        assert_eq!(
            observed.operation,
            Err(ResourceCause::Invariant),
            "{case:?}"
        );
        assert_eq!(observed.first_resource, Some(ResourceCause::Invariant));
        assert!(observed.sticky_resource);
        assert_eq!(observed.final_depth, 0);
    }
}

#[test]
fn practical_adoption_credit_phase_faults_are_sticky_and_retain_maxima() {
    use ruff_python_parser::byte::{adoption_credit_observation, AdoptionCreditProbe as C};

    for case in [C::FinishOpenChild, C::ReopenWithoutPayment, C::NonLifo] {
        let observed = adoption_credit_observation(case).unwrap();
        assert_eq!(
            observed.operation,
            Err(ResourceCause::Invariant),
            "{case:?}"
        );
        assert_eq!(observed.first_resource, Some(ResourceCause::Invariant));
        assert!(observed.sticky_resource);
        assert_eq!(observed.after_scope_depth, 1);
        assert_eq!(observed.final_depth, 0);
        assert_eq!(observed.final_scope_top, 0);
        assert_eq!(observed.construction_entries, 14);
    }
}

#[test]
fn practical_adoption_one_shot_cancel_before_and_during_child_is_sticky() {
    use ruff_python_parser::byte::{adoption_cancellation_observation, AdoptionCancelPoint as P};

    for point in [P::BeforeChild, P::DuringChild] {
        let observed = adoption_cancellation_observation(point).unwrap();
        assert!(observed.cancelled);
        assert_eq!(observed.reset_completed, point == P::DuringChild);
        assert_eq!(
            observed.entries_at_cancellation,
            if point == P::DuringChild { 2 } else { 14 }
        );
        assert_eq!(observed.cancellation_hits, 1);
        assert_eq!(observed.followups_cancelled, [true; 6]);
        assert_eq!(observed.final_depth, 0);
        assert_eq!(observed.final_scope_top, 0);
        assert_eq!(observed.retained_entries, 14);
    }
}

#[cfg(unix)]
#[test]
fn practical_parser_two_mib_stack_subprocess() {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "analysis::python_ruff::byte_construction_tests::practical_parser_two_mib_stack_child",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("IDEOMANCER_ADOPTION_STACK_CHILD", "1")
        .env("RUST_BACKTRACE", "0")
        .current_dir("/")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    // TMPDIR is inherited from main's test-run lifecycle. The runner caps output,
    // kills/reaps its process group on timeout/failure, and waits for pipe closure.
    let output = crate::analysis::run_bounded_with_timeout(
        command,
        Vec::new(),
        "isolated 2 MiB parser stack probe",
        Duration::from_secs(30),
    )
    .expect("isolated parser stack regression (including abort/timeout)");
    assert!(output.len() < 16 * 1024);
    let marker = b"IDEOMANCER_STACK_PROBE_OK cases=50";
    assert!(output.windows(marker.len()).any(|window| window == marker));
}

#[cfg(unix)]
#[test]
#[ignore = "subprocess-only helper; run the ordinary practical_parser_two_mib_stack_subprocess parent"]
fn practical_parser_two_mib_stack_child() {
    assert_eq!(
        std::env::var("IDEOMANCER_ADOPTION_STACK_CHILD").as_deref(),
        Ok("1")
    );
    // Only this isolated child is affected. A stack abort must not create a core
    // artifact outside main's owned test-run directory.
    rustix::process::setrlimit(
        rustix::process::Resource::Core,
        rustix::process::Rlimit {
            current: Some(0),
            maximum: Some(0),
        },
    )
    .unwrap();
    let mut sources = Vec::new();
    for depth in [8, 32, 64, 128, 256] {
        sources.push(("unary", depth, format!("x = {}alpha\n", "-".repeat(depth))));
        sources.push((
            "groups",
            depth,
            format!("x = {}alpha{}\n", "(".repeat(depth), ")".repeat(depth)),
        ));
        sources.push((
            "powers",
            depth,
            format!("x = {}alpha\n", "alpha ** ".repeat(depth)),
        ));
        let mut dictionary = "alpha".to_owned();
        let mut comprehension = "alpha".to_owned();
        for _ in 0..depth {
            dictionary = format!("{{alpha: {dictionary}}}");
            comprehension = format!("[{comprehension} for item in stream]");
        }
        sources.push(("dictionaries", depth, format!("x = {dictionary}\n")));
        sources.push(("comprehensions", depth, format!("x = {comprehension}\n")));
    }
    assert!(sources
        .iter()
        .all(|(_, _, source)| source.len() < 16 * 1024));
    // One worker plus libtest's single test thread, never parallel parsing jobs.
    let cases = std::thread::Builder::new()
        .name("bounded-parser-stack".into())
        .stack_size(2 * 1024 * 1024)
        .spawn(move || {
            let mut cases = 0;
            for practical in [false, true] {
                for (family, depth, source) in &sources {
                    let resource = Cell::new(None);
                    let observe = |failure| resource.set(Some(failure));
                    let mut check = || false;
                    let limits = if practical {
                        ByteParseLimits::practical()
                    } else {
                        ByteParseLimits::default()
                    };
                    assert_eq!(limits.parser_depth, 256);
                    match ruff_python_parser::byte::parse_module_checked_observed(
                        source.as_bytes(),
                        super::options(),
                        limits,
                        &mut check,
                        &observe,
                    ) {
                        Ok(module) => {
                            assert!(module.stats().parser_depth_peak <= 256);
                            assert!(module.stats().construction_entries_peak <= 256);
                            drop(module);
                        }
                        Err(ByteParseFailure::Rejected {
                            errors,
                            unsupported,
                            ..
                        }) => {
                            assert!(!errors.is_empty() || !unsupported.is_empty());
                        }
                        Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit)) => {
                            assert!(
                                matches!(
                                    resource.get().map(|failure| failure.cause),
                                    Some(ResourceCause::Quota { .. })
                                ),
                                "{family}/{depth}/practical={practical}"
                            );
                        }
                        Err(error) => panic!("{family}/{depth}/practical={practical}: {error:?}"),
                    }
                    cases += 1;
                }
            }
            cases
        })
        .unwrap()
        .join()
        .expect("2 MiB parser worker panicked");
    assert_eq!(cases, 50);
    println!("IDEOMANCER_STACK_PROBE_OK cases={cases}");
}

fn flat_cases(width: usize) -> Vec<(&'static str, String)> {
    let types = (0..width)
        .map(|n| format!("T{n}"))
        .collect::<Vec<_>>()
        .join(",");
    vec![
        (
            "elif",
            format!("if a: pass\n{}else: pass\n", "elif a: pass\n".repeat(width)),
        ),
        (
            "except",
            format!(
                "try: pass\n{}else: pass\nfinally: pass\n",
                "except Error as error: consume(error)\n".repeat(width)
            ),
        ),
        ("boolean", format!("x = a{}\n", " and b".repeat(width))),
        ("comparison", format!("x = a{}\n", " < b".repeat(width))),
        (
            "subscriptitems",
            format!("x = Carrier[{}]\n", vec!["a:b:c"; width].join(",")),
        ),
        (
            "fstring",
            format!("x = f'{}'\n", "{a!r:>{w}}".repeat(width)),
        ),
        ("stringparts", format!("x = {}\n", "'a' ".repeat(width))),
        ("typeparams", format!("type Alias[{types}] = int\n")),
        (
            "withitems",
            format!(
                "with {}: pass\n",
                vec!["manager() as item"; width].join(",")
            ),
        ),
        (
            "parenthesizedwith",
            format!(
                "with ({}): pass\n",
                vec!["manager() as item"; width].join(",")
            ),
        ),
        (
            "generators",
            format!("x = [a {}]\n", "for a in stream ".repeat(width)),
        ),
        (
            "filters",
            format!(
                "x = {{a: b for a in stream {}}}\n",
                "if keep(a) ".repeat(width)
            ),
        ),
    ]
}

pub(super) fn nested_compound_source() -> String {
    let mut source = format!(
        "class Container[T](Carrier[{}]):\n def run(self):\n",
        vec!["T"; 128].join(",")
    );
    for depth in 0..4 {
        source.push_str(&format!(
            "{}for item in (value for value in stream if keep(value)):\n",
            " ".repeat(depth + 2)
        ));
    }
    source.push_str(&format!("      if a{}:\n       try:\n        with manager() as handle, other() as second:\n         return transform(handle)\n", " and b".repeat(128)));
    for name in ["FirstError", "SecondError", "ThirdError"] {
        source.push_str(&format!(
            "       except {name} as error:\n        return recover(error)\n"
        ));
    }
    source.push_str("class Sibling:\n def ping(self):\n  return finish()\n");
    source
}

#[test]
fn practical_flat_children_bound_height_while_work_and_allocation_grow() {
    let mut previous = std::collections::BTreeMap::new();
    for width in [128, 256] {
        for (family, source) in flat_cases(width) {
            let mut check = || false;
            let parsed = parse_module_checked(
                source.as_bytes(),
                super::options(),
                ByteParseLimits::practical(),
                &mut check,
            )
            .unwrap_or_else(|error| panic!("{family}/{width}: {error:?}"));
            let stats = parsed.stats();
            assert!(stats.construction_entries_peak < 256, "{family}/{width}");
            let legacy = ruff_python_parser::parse_unchecked(&source, super::options())
                .try_into_module()
                .unwrap();
            assert!(legacy.has_no_syntax_errors(), "{family}");
            parsed.with_module(|module, _| assert_eq!(module, legacy.syntax(), "{family}/{width}"));
            if let Some(old) = previous.insert(family, stats) {
                assert_eq!(
                    stats.construction_entries_peak, old.construction_entries_peak,
                    "{family}"
                );
                assert!(stats.parser_work > old.parser_work, "{family}");
                assert!(stats.parser_working > old.parser_working, "{family}");
            }
        }
    }
}

#[test]
fn strict_flat_children_keep_old_construction_guards() {
    for (family, source) in flat_cases(256) {
        let failure = Cell::new(None);
        let observe = |event| failure.set(Some(event));
        let mut check = || false;
        let result = parse_module_checked_profiled(
            source.as_bytes(),
            super::options(),
            ByteParseLimits::default(),
            &mut check,
            None,
            &observe,
        );
        assert!(
            matches!(
                result,
                Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
            ),
            "{family}"
        );
        assert!(
            matches!(
                failure.get().map(|event| event.failure.cause),
                Some(ResourceCause::Quota {
                    counter: ResourceCounter::ConstructionDepth,
                    limit: 256,
                    ..
                })
            ),
            "{family}"
        );
    }
}

#[test]
fn practical_nested_compounds_keep_siblings_and_match_legacy_ast() {
    let source = nested_compound_source();
    let mut check = || false;
    let parsed = parse_module_checked(
        source.as_bytes(),
        super::options(),
        ByteParseLimits::practical(),
        &mut check,
    )
    .unwrap();
    let legacy = ruff_python_parser::parse_unchecked(&source, super::options())
        .try_into_module()
        .unwrap();
    assert!(legacy.has_no_syntax_errors());
    parsed.with_module(|module, _| assert_eq!(module, legacy.syntax()));
}

#[test]
fn practical_compound_headers_and_real_nesting_remain_bounded() {
    for header in [
        "if {value}",
        "while {value}",
        "for item in {value}",
        "with {value}",
    ] {
        let source =
            |value: &str| format!("{}:\n consume(item)\n", header.replace("{value}", value));
        let shallow = source("a");
        let deep = source(&format!("a{}", ".field".repeat(24)));
        let mut check = || false;
        let shallow = parse_module_checked(
            shallow.as_bytes(),
            super::options(),
            ByteParseLimits::practical(),
            &mut check,
        )
        .unwrap()
        .stats();
        let mut check = || false;
        let deep_stats = parse_module_checked(
            deep.as_bytes(),
            super::options(),
            ByteParseLimits::practical(),
            &mut check,
        )
        .unwrap()
        .stats();
        assert!(deep_stats.construction_entries_peak > shallow.construction_entries_peak);
        assert!(matches!(
            parse_module_checked(
                deep.as_bytes(),
                super::options(),
                ByteParseLimits {
                    parser_depth: deep_stats.construction_entries_peak - 1,
                    ..ByteParseLimits::practical()
                },
                &mut || false
            ),
            Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
        ));
    }
    let mut source = String::new();
    for depth in 0..20 {
        source.push_str(&format!("{}if a:\n", " ".repeat(depth)));
    }
    source.push_str(&format!("{}pass\n", " ".repeat(20)));
    assert!(matches!(
        parse_module_checked(
            source.as_bytes(),
            super::options(),
            ByteParseLimits {
                parser_depth: 64,
                ..ByteParseLimits::practical()
            },
            &mut || false
        ),
        Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
    ));
}

#[test]
fn practical_scope_cancellation_stays_terminal_after_child_resets() {
    let source = nested_compound_source();
    let polls = Cell::new(0);
    let mut check = || {
        polls.set(polls.get() + 1);
        false
    };
    drop(
        parse_module_checked(
            source.as_bytes(),
            super::options(),
            ByteParseLimits::practical(),
            &mut check,
        )
        .unwrap(),
    );
    for stop in [polls.get() / 4, polls.get() / 2, polls.get() - 1] {
        let current = Cell::new(0);
        // One-shot true must latch even though later polls return false.
        let mut check = || {
            current.set(current.get() + 1);
            current.get() == stop
        };
        assert!(matches!(
            parse_module_checked(
                source.as_bytes(),
                super::options(),
                ByteParseLimits::practical(),
                &mut check
            ),
            Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
        ));
    }
}

#[test]
fn practical_deep_children_and_adoption_are_not_width_refunds() {
    for op in [" + b", " | b", ".field", "[b]", "()"] {
        let source = format!("x = a{}\n", op.repeat(300));
        let first = Cell::new(None);
        let observe = |failure| first.set(Some(failure));
        let mut check = || false;
        let result = parse_module_checked_profiled(
            source.as_bytes(),
            super::options(),
            ByteParseLimits::practical(),
            &mut check,
            None,
            &observe,
        );
        assert!(matches!(
            result,
            Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
        ));
        assert!(matches!(
            first.get().map(|failure| failure.failure.cause),
            Some(ResourceCause::Quota {
                counter: ResourceCounter::ConstructionDepth | ResourceCounter::ParserDepth,
                limit: 256,
                ..
            })
        ));
    }
    let deep = format!("{}a", "-".repeat(180));
    for index in [0, 4, 7] {
        let mut children = vec!["a".to_owned(); 8];
        children[index] = deep.clone();
        for source in [
            format!("x = {}\n", children.join(" and ")),
            format!("x = a[{}]\n", children.join(",")),
            format!("with {}: pass\n", children.join(",")),
            format!(
                "x = f'{}'\n",
                children
                    .iter()
                    .map(|child| format!("{{{child}}}"))
                    .collect::<String>()
            ),
        ] {
            assert!(matches!(
                parse_module_checked(
                    source.as_bytes(),
                    super::options(),
                    ByteParseLimits::practical(),
                    &mut || false
                ),
                Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
            ));
        }
    }
    let wide = vec!["a"; 128].join(" and ");
    for source in [
        format!("x = ({wide}){}\n", ".field".repeat(300)),
        format!("for item in a{}: pass\n", ".field".repeat(300)),
        format!("if a{}: pass\n", ".field".repeat(300)),
    ] {
        assert!(matches!(
            parse_module_checked(
                source.as_bytes(),
                super::options(),
                ByteParseLimits::practical(),
                &mut || false
            ),
            Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
        ));
    }
}

// Synthetic accepted shapes only: count all source-order AST nodes with a hard
// visitor ceiling. This exercises the conditional envelope, not a general proof.
fn accepted_join_stats(
    source: &str,
    limits: ByteParseLimits,
) -> ruff_python_parser::byte::ParserStats {
    use ruff_python_ast::visitor::source_order::{SourceOrderVisitor, TraversalSignal};
    use ruff_python_ast::AnyNodeRef;

    struct Height {
        active: usize,
        peak: usize,
        nodes: usize,
    }
    impl<'a> SourceOrderVisitor<'a> for Height {
        fn enter_node(&mut self, _node: AnyNodeRef<'a>) -> TraversalSignal {
            self.active += 1;
            self.nodes += 1;
            assert!(self.active <= 512 && self.nodes <= 8192);
            self.peak = self.peak.max(self.active);
            TraversalSignal::Traverse
        }

        fn leave_node(&mut self, _node: AnyNodeRef<'a>) {
            self.active -= 1;
        }
    }

    let mut check = || false;
    let parsed = parse_module_checked(source.as_bytes(), super::options(), limits, &mut check)
        .unwrap_or_else(|error| panic!("synthetic join control: {error:?}"));
    let legacy = ruff_python_parser::parse_unchecked(source, super::options())
        .try_into_module()
        .unwrap();
    assert!(legacy.has_no_syntax_errors());
    let stats = parsed.stats();
    parsed.with_module(|module, _| {
        assert_eq!(module, legacy.syntax());
        let mut height = Height {
            active: 1,
            peak: 1,
            nodes: 1,
        };
        height.visit_body(&module.body);
        assert_eq!(height.active, 1);
        assert!(height.peak <= 4 * limits.parser_depth + 1);
        assert!(height.peak <= 4 * stats.construction_entries_peak + 1);
    });
    stats
}

#[test]
fn practical_lexer_success_tokens_avoid_unused_diagnostic_reservations() {
    use ruff_python_parser::lexer::byte::ByteLexer;
    use ruff_python_parser::{Mode, TokenKind};

    for source in [
        b"+ , : ; == () [] {} # comment\n\n".as_slice(),
        b"alpha = 1\ntext = 'payload'\n",
    ] {
        let mut strict_check = || false;
        let mut live_check = || false;
        let mut strict = ByteLexer::new(
            source,
            Mode::Module,
            ByteParseLimits::default().lexer,
            &mut strict_check,
        )
        .unwrap();
        let mut live = ByteLexer::new(
            source,
            Mode::Module,
            ByteParseLimits::practical().lexer,
            &mut live_check,
        )
        .unwrap();
        let punctuation_only = source.starts_with(b"+");
        let mut reached_eof = false;
        for _ in 0..64 {
            // Exclude constructor ownership costs; compare the actual token step.
            let strict_before = strict.stats();
            let live_before = live.stats();
            let kind = strict.next_token().unwrap();
            assert_eq!(live.next_token().unwrap(), kind);
            assert_eq!(
                strict.current_token().unwrap(),
                live.current_token().unwrap()
            );
            assert!(strict.lexical_errors().is_empty() && live.lexical_errors().is_empty());
            let strict_delta = strict.stats().allocated - strict_before.allocated;
            let live_delta = live.stats().allocated - live_before.allocated;
            assert_eq!(strict_delta, live_delta + 256);
            if punctuation_only {
                assert_eq!(live_delta, 0);
            }
            assert_eq!(
                strict.stats().work - strict_before.work,
                live.stats().work - live_before.work
            );
            if kind == TokenKind::EndOfFile {
                reached_eof = true;
                break;
            }
        }
        assert!(reached_eof);
        for _ in 0..2 {
            let strict_before = strict.stats().allocated;
            let live_before = live.stats().allocated;
            assert_eq!(strict.next_token().unwrap(), TokenKind::EndOfFile);
            assert_eq!(live.next_token().unwrap(), TokenKind::EndOfFile);
            assert_eq!(strict.stats().allocated - strict_before, 256);
            assert_eq!(live.stats().allocated, live_before);
        }
    }
}

fn assert_first_lexer_quota(
    source: &[u8],
    limits: ruff_python_parser::lexer::byte::ByteLexerLimits,
    expected: ResourceCause,
) {
    let first = Cell::new(None);
    let observe = |failure| assert!(first.replace(Some(failure)).is_none());
    let mut check = || false;
    let result = ruff_python_parser::byte::parse_module_checked_observed(
        source,
        super::options(),
        ByteParseLimits {
            lexer: limits,
            ..ByteParseLimits::practical()
        },
        &mut check,
        &observe,
    );
    assert!(matches!(
        result,
        Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
    ));
    assert_eq!(
        first.get(),
        Some(ResourceFailure {
            stage: ruff_python_parser::lexer::byte::ResourceStage::Lexer,
            cause: expected,
        })
    );
}

#[test]
fn practical_lexer_inline_errors_guard_retention_without_payload_reservation() {
    use ruff_python_parser::lexer::byte::ByteLexer;
    use ruff_python_parser::{Mode, TokenKind};

    let limits = ByteParseLimits::practical().lexer;
    let mut check = || false;
    let mut lexer = ByteLexer::new(b"$", Mode::Module, limits, &mut check).unwrap();
    let initial = lexer.stats().allocated;
    assert_eq!(lexer.next_token().unwrap(), TokenKind::Unknown);
    assert_eq!(lexer.lexical_errors().len(), 1);
    assert_eq!(lexer.stats().allocated - initial, 256);
    for diagnostics in [0, limits.diagnostics] {
        let working = if diagnostics == 0 {
            limits.working
        } else {
            initial + 255
        };
        let bounded = ruff_python_parser::lexer::byte::ByteLexerLimits {
            diagnostics,
            working,
            ..limits
        };
        let mut check = || false;
        let mut lexer = ByteLexer::new(b"$", Mode::Module, bounded, &mut check).unwrap();
        assert_eq!(lexer.next_token(), Err(ByteLexFailure::ResourceLimit));
        assert!(lexer.lexical_errors().is_empty());
        assert_eq!(lexer.stats().allocated, initial);
        assert_eq!(lexer.next_token(), Err(ByteLexFailure::ResourceLimit));
    }
    assert_first_lexer_quota(
        b"$",
        ruff_python_parser::lexer::byte::ByteLexerLimits {
            diagnostics: 0,
            ..limits
        },
        ResourceCause::Quota {
            counter: ResourceCounter::LexerDiagnostics,
            used: 0,
            requested: 1,
            limit: 0,
        },
    );
    // The parser wrapper's existing 512-byte shared-owner precharge precedes its
    // first token. The error must then fail at the actual 256-byte retention guard.
    let used = initial + 512;
    assert_first_lexer_quota(
        b"$",
        ruff_python_parser::lexer::byte::ByteLexerLimits {
            working: used + 255,
            ..limits
        },
        ResourceCause::Quota {
            counter: ResourceCounter::LexerBytes,
            used,
            requested: 256,
            limit: used + 255,
        },
    );
}

#[test]
fn practical_lexer_all_five_numeric_constructors_precharge_before_heap_and_retention() {
    use ruff_python_parser::lexer::{numeric_diagnostic_observation, NumericDiagnosticProbe as P};
    use ruff_python_parser::{lexer::byte::ByteLexerLimits, TokenKind};

    let limits = ByteParseLimits::practical().lexer;
    for case in [
        P::RadixInteger,
        P::DecimalUnderscore,
        P::FloatConversion,
        P::LeadingZeros,
        P::DecimalInteger,
    ] {
        let complete = numeric_diagnostic_observation(case, limits).unwrap();
        assert_eq!(complete.outcome, Ok(TokenKind::Unknown));
        assert_eq!(complete.allocated, 512);
        assert_eq!(complete.diagnostics, 1);
        assert_eq!(complete.followup, None);
        for (working, expected_allocated) in [(255, 0), (511, 256)] {
            let failed =
                numeric_diagnostic_observation(case, ByteLexerLimits { working, ..limits })
                    .unwrap();
            assert_eq!(failed.outcome, Err(ByteLexFailure::ResourceLimit));
            assert_eq!(failed.allocated, expected_allocated);
            assert_eq!(failed.diagnostics, 0);
            assert_eq!(failed.followup, Some(Err(ByteLexFailure::ResourceLimit)));
        }
        let no_diagnostics = numeric_diagnostic_observation(
            case,
            ByteLexerLimits {
                diagnostics: 0,
                ..limits
            },
        )
        .unwrap();
        assert_eq!(no_diagnostics.outcome, Err(ByteLexFailure::ResourceLimit));
        assert_eq!(no_diagnostics.allocated, 256);
        assert_eq!(no_diagnostics.diagnostics, 0);
        assert_eq!(
            no_diagnostics.followup,
            Some(Err(ByteLexFailure::ResourceLimit))
        );
    }
    // Both Int APIs' error types are fixed std errors, not copied input strings.
    let radix: std::num::ParseIntError = ruff_python_ast::Int::from_str_radix("", 16, "0x")
        .err()
        .unwrap();
    let decimal: std::num::ParseIntError = "_".parse::<ruff_python_ast::Int>().err().unwrap();
    for error in [radix, decimal] {
        assert!(format!("{error:?}").len() < 64);
    }
    for message in [
        "Invalid Syntax",
        "Invalid decimal literal",
        "Invalid decimal integer literal",
    ] {
        assert!(message.len() < 32);
    }
}

#[test]
fn practical_lexer_numeric_input_errors_preserve_text_and_typed_guard_order() {
    use ruff_python_parser::lexer::byte::{ByteLexer, ByteLexerLimits};
    use ruff_python_parser::{Mode, TokenKind};

    // Reachable numeric branches. Float-conversion and decimal-Int conversion
    // fallbacks are exercised by the fixed CoreLexer probe, not fake input cases.
    for source in [b"0x".as_slice(), b"1._", b"01"] {
        let limits = ByteParseLimits::practical().lexer;
        let mut check = || false;
        let mut live = ByteLexer::new(source, Mode::Module, limits, &mut check).unwrap();
        let live_start = live.stats();
        assert_eq!(live.next_token().unwrap(), TokenKind::Unknown);
        assert_eq!(live.lexical_errors().len(), 1);
        let before_payload = live.stats().allocated - 512;
        let mut strict_check = || false;
        let mut strict = ByteLexer::new(
            source,
            Mode::Module,
            ByteParseLimits::default().lexer,
            &mut strict_check,
        )
        .unwrap();
        let strict_start = strict.stats();
        assert_eq!(strict.next_token().unwrap(), TokenKind::Unknown);
        assert_eq!(strict.lexical_errors(), live.lexical_errors());
        assert_eq!(
            strict.stats().allocated - strict_start.allocated,
            live.stats().allocated - live_start.allocated
        );
        assert_eq!(
            strict.stats().work - strict_start.work,
            live.stats().work - live_start.work
        );
        for paid in [0, 256] {
            let used = before_payload + paid;
            let mut check = || false;
            let mut failed = ByteLexer::new(
                source,
                Mode::Module,
                ByteLexerLimits {
                    working: used + 255,
                    ..limits
                },
                &mut check,
            )
            .unwrap();
            assert_eq!(failed.next_token(), Err(ByteLexFailure::ResourceLimit));
            assert_eq!(failed.stats().allocated, used);
            assert!(failed.lexical_errors().is_empty());
            assert_eq!(failed.next_token(), Err(ByteLexFailure::ResourceLimit));
            let parser_used = used + 512;
            assert_first_lexer_quota(
                source,
                ByteLexerLimits {
                    working: parser_used + 255,
                    ..limits
                },
                ResourceCause::Quota {
                    counter: ResourceCounter::LexerBytes,
                    used: parser_used,
                    requested: 256,
                    limit: parser_used + 255,
                },
            );
        }
        assert_first_lexer_quota(
            source,
            ByteLexerLimits {
                diagnostics: 0,
                ..limits
            },
            ResourceCause::Quota {
                counter: ResourceCounter::LexerDiagnostics,
                used: 0,
                requested: 1,
                limit: 0,
            },
        );
    }
}

#[test]
fn practical_lexer_diagnostic_allocations_and_work_are_not_refunded_on_rewind() {
    use ruff_python_parser::lexer::byte::ByteLexer;
    use ruff_python_parser::{Mode, TokenKind};

    let mut check = || false;
    let mut lexer = ByteLexer::new(
        b"01",
        Mode::Module,
        ByteParseLimits::practical().lexer,
        &mut check,
    )
    .unwrap();
    let saved = lexer.checkpoint().unwrap();
    let before = lexer.stats();
    assert_eq!(lexer.next_token().unwrap(), TokenKind::Unknown);
    let first = lexer.stats();
    let diagnostic_snapshot = lexer.checkpoint().unwrap();
    let cloned = lexer.stats();
    assert!(cloned.allocated > first.allocated);
    drop(diagnostic_snapshot);
    lexer.rewind(saved).unwrap();
    assert!(lexer.lexical_errors().is_empty());
    let restored = lexer.stats();
    assert_eq!(restored.allocated, cloned.allocated);
    assert!(restored.work > cloned.work);
    assert_eq!(lexer.next_token().unwrap(), TokenKind::Unknown);
    assert_eq!(lexer.lexical_errors().len(), 1);
    assert_eq!(
        lexer.stats().allocated - restored.allocated,
        first.allocated - before.allocated
    );
    assert_eq!(lexer.snapshot_usage(), (0, 0));
}

#[test]
fn practical_lexer_diagnostic_policy_keeps_cancel_and_source_faults_sticky() {
    use ruff_python_parser::lexer::byte::ByteLexer;
    use ruff_python_parser::{Mode, TokenKind};

    for source in [b"$".as_slice(), b"01", b"alpha = 1\n"] {
        let polls = Cell::new(0);
        let mut baseline_check = || {
            polls.set(polls.get() + 1);
            false
        };
        let mut baseline = ByteLexer::new(
            source,
            Mode::Module,
            ByteParseLimits::practical().lexer,
            &mut baseline_check,
        )
        .unwrap();
        let checkpoint = baseline.checkpoint().unwrap();
        let mut done = false;
        for _ in 0..64 {
            if baseline.next_token().unwrap() == TokenKind::EndOfFile {
                done = true;
                break;
            }
        }
        assert!(done);
        drop(checkpoint);
        drop(baseline);
        for stop in 1..=polls.get() {
            let mut calls = 0;
            let mut check = || {
                calls += 1;
                calls == stop
            };
            let mut lexer = match ByteLexer::new(
                source,
                Mode::Module,
                ByteParseLimits::practical().lexer,
                &mut check,
            ) {
                Ok(lexer) => lexer,
                Err(ByteLexFailure::Cancelled) => continue,
                Err(error) => panic!("unexpected constructor failure: {error:?}"),
            };
            let saved = match lexer.checkpoint() {
                Ok(saved) => Some(saved),
                Err(ByteLexFailure::Cancelled) => None,
                Err(error) => panic!("unexpected checkpoint failure: {error:?}"),
            };
            let mut cancelled = false;
            for _ in 0..64 {
                match lexer.next_token() {
                    Err(ByteLexFailure::Cancelled) => {
                        cancelled = true;
                        break;
                    }
                    Ok(TokenKind::EndOfFile) => break,
                    Ok(_) => {}
                    Err(error) => panic!("unexpected lexing failure: {error:?}"),
                }
            }
            assert!(cancelled);
            assert_eq!(lexer.next_token(), Err(ByteLexFailure::Cancelled));
            assert_eq!(lexer.current_token(), Err(ByteLexFailure::Cancelled));
            assert_eq!(lexer.take_value(), Err(ByteLexFailure::Cancelled));
            assert!(matches!(lexer.checkpoint(), Err(ByteLexFailure::Cancelled)));
            if let Some(saved) = saved {
                assert_eq!(lexer.rewind(saved), Err(ByteLexFailure::Cancelled));
            }
        }
    }
    let mut check = || false;
    let mut lexer = ByteLexer::new(
        b"\xff",
        Mode::Module,
        ByteParseLimits::practical().lexer,
        &mut check,
    )
    .unwrap();
    let saved = lexer.checkpoint().unwrap();
    let fault = lexer.next_token().unwrap_err();
    assert!(matches!(fault, ByteLexFailure::Source(_)));
    assert_eq!(lexer.next_token(), Err(fault.clone()));
    assert!(lexer.lexical_errors().is_empty());
    let allocated = lexer.stats().allocated;
    let work = lexer.stats().work;
    // Owned restoration may clear a source fault, but never its charged work.
    lexer.rewind(saved).unwrap();
    assert_eq!(lexer.stats().allocated, allocated);
    assert!(lexer.stats().work > work);
    assert_eq!(lexer.next_token(), Err(fault));
}

#[test]
fn practical_lexer_diagnostic_policy_keeps_module_channels_and_token_scaled_bounds() {
    use ruff_python_parser::lexer::byte::ByteLexer;
    use ruff_python_parser::{Mode, TokenKind};

    for source in [
        "0x\n",
        "1._\n",
        "01\n",
        "0b2\n",
        "1__2\n",
        "1e+\n",
        "$\n",
        "f'{alpha!}'\n",
    ] {
        let legacy = ruff_python_parser::parse_unchecked(source, super::options());
        for limits in [ByteParseLimits::default(), ByteParseLimits::practical()] {
            let mut check = || false;
            let result =
                parse_module_checked(source.as_bytes(), super::options(), limits, &mut check);
            let Err(ByteParseFailure::Rejected {
                errors,
                unsupported,
                ..
            }) = result
            else {
                panic!("malformed fixture admitted");
            };
            assert_eq!(errors.as_slice(), legacy.errors());
            assert_eq!(unsupported.as_slice(), legacy.unsupported_syntax_errors());
        }
    }
    let source = "alpha = 1\ntext = 'payload'\nconsume(alpha) # comment\n".repeat(256);
    assert!(source.len() < 100_000);
    let mut results = Vec::new();
    for limits in [
        ByteParseLimits::default().lexer,
        ByteParseLimits::practical().lexer,
    ] {
        let mut check = || false;
        let mut lexer =
            ByteLexer::new(source.as_bytes(), Mode::Module, limits, &mut check).unwrap();
        let start = lexer.stats();
        let mut eof = false;
        for _ in 0..10_000 {
            if lexer.next_token().unwrap() == TokenKind::EndOfFile {
                eof = true;
                break;
            }
        }
        assert!(eof && lexer.lexical_errors().is_empty());
        let stats = lexer.stats();
        results.push((
            stats.allocated - start.allocated,
            stats.work - start.work,
            stats.tokens,
        ));
    }
    assert_eq!(results[0].2, results[1].2);
    assert_eq!(results[0].1, results[1].1);
    assert_eq!(results[0].0 - results[1].0, results[0].2 * 256);
    accepted_join_stats(&source, ByteParseLimits::practical());
}

#[test]
fn practical_empty_continuations_skip_only_two_guard_debits_per_plain_atom() {
    use ruff_python_parser::lexer::byte::CheckpointPolicy;

    let count = 128;
    let source = "alpha\n".repeat(count);
    let strict = accepted_join_stats(&source, ByteParseLimits::default());
    let practical = accepted_join_stats(&source, ByteParseLimits::practical());
    // Each atom has no postfix and no Pratt continuation: exactly two absent
    // helper entries, not a smaller debit or a quota increase for actual nodes.
    assert_eq!(
        strict.parser_working - practical.parser_working,
        count * 2 * 512
    );
    assert_eq!(strict.parser_work - practical.parser_work, count * 2);
    assert!(practical.lexer.allocated < strict.lexer.allocated);
    assert!(practical.lexer.work < strict.lexer.work);

    // Practical's larger nonbinding work allowance must NOT activate shortcuts.
    // The closed Cumulative path retains exactly the default strict statistics.
    let mut frozen = ByteParseLimits::practical();
    frozen.lexer.checkpoint_policy = CheckpointPolicy::Cumulative;
    assert_eq!(accepted_join_stats(&source, frozen), strict);
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteParseLimits::practical().parser_depth, 256);
    assert_eq!(
        ByteParseLimits::practical().parser_working,
        32 * 1024 * 1024
    );
    assert_eq!(ByteParseLimits::practical().lexer.working, 32 * 1024 * 1024);
}

#[test]
fn practical_empty_continuations_reduce_ordinary_file_cumulative_charges() {
    let source =
        "plain = alpha\nattribute = alpha.field\nliteral = 1\nsmall = call(alpha)\n".repeat(256);
    assert!(source.len() < 100_000);
    let strict = accepted_join_stats(&source, ByteParseLimits::default());
    let practical = accepted_join_stats(&source, ByteParseLimits::practical());
    // Ledger reductions only: these counters do not measure live memory or RSS.
    assert!(practical.parser_working * 100 <= strict.parser_working * 90);
    assert!(practical.lexer.allocated * 100 <= strict.lexer.allocated * 90);
    assert!(practical.parser_work * 100 <= strict.parser_work * 95);
    assert!(practical.lexer.work < strict.lexer.work);
    assert_eq!(practical.parse_invocations, 1);
}

#[test]
fn practical_empty_continuations_preserve_operator_binding_and_ast() {
    for source in [
        "x = alpha + beta * gamma + delta\n",
        "x = alpha ** beta ** gamma\n",
        "x = alpha * beta + gamma\n",
        "x = alpha and beta or gamma\n",
        "x = alpha < beta <= gamma\n",
        "x = alpha is beta\nx = alpha is not beta\nx = alpha not in gamma\n",
        "for item in source: consume(item)\n",
        "x = [item for item in source if keep(item)]\n",
        "x = factory(alpha).field[beta](gamma)\n",
        "x = (alpha)\nx = [alpha, beta]\nx = {alpha: beta}\n",
    ] {
        accepted_join_stats(source, ByteParseLimits::default());
        accepted_join_stats(source, ByteParseLimits::practical());
    }
}

#[test]
fn practical_empty_continuations_never_turn_one_shot_cancel_into_success() {
    for source in [
        "alpha\n",
        "x = 1\n",
        "x = call(alpha)\n",
        "x = alpha + beta * gamma\n",
    ] {
        let polls = Cell::new(0);
        let mut check = || {
            polls.set(polls.get() + 1);
            false
        };
        drop(
            parse_module_checked(
                source.as_bytes(),
                super::options(),
                ByteParseLimits::practical(),
                &mut check,
            )
            .unwrap(),
        );
        // Sweep actual control polls, including the zero-debit shortcut boundary
        // and scope finish. Later false callbacks cannot clear the first true.
        for stop in 1..=polls.get() {
            let mut calls = 0;
            let mut check = || {
                calls += 1;
                calls == stop
            };
            assert!(
                matches!(
                    parse_module_checked(
                        source.as_bytes(),
                        super::options(),
                        ByteParseLimits::practical(),
                        &mut check
                    ),
                    Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
                ),
                "poll {stop}"
            );
        }
    }
}

#[test]
fn practical_empty_continuations_preserve_faults_and_rejection_channels() {
    for source in [
        b"alpha is \xff\n".as_slice(),
        b"alpha not \xff\n",
        b"alpha \xff\n",
        b"alpha beta\n",
        b"call(alpha beta)\n",
        b"alpha +\n",
        b"alpha is\n",
        b"alpha not beta\n",
        b"value[alpha beta]\n",
        b"type Alias[T = int] = T\n",
    ] {
        let mut strict_check = || false;
        let strict = parse_module_checked(
            source,
            super::options(),
            ByteParseLimits::default(),
            &mut strict_check,
        );
        let mut practical_check = || false;
        let practical = parse_module_checked(
            source,
            super::options(),
            ByteParseLimits::practical(),
            &mut practical_check,
        );
        match (strict, practical) {
            (Err(ByteParseFailure::Input(left)), Err(ByteParseFailure::Input(right))) => {
                assert_eq!(left, right)
            }
            (
                Err(ByteParseFailure::View {
                    range: left_range,
                    error: left,
                }),
                Err(ByteParseFailure::View {
                    range: right_range,
                    error: right,
                }),
            ) => {
                assert_eq!(left_range, right_range);
                assert_eq!(left, right);
            }
            (
                Err(ByteParseFailure::Rejected {
                    errors: left,
                    unsupported: left_version,
                    ..
                }),
                Err(ByteParseFailure::Rejected {
                    errors: right,
                    unsupported: right_version,
                    ..
                }),
            ) => {
                assert_eq!(left, right);
                assert_eq!(left_version, right_version);
            }
            (left, right) => panic!("changed source fault/rejection channel: {left:?} / {right:?}"),
        }
    }
}

fn prospective_adoption_cases() -> Vec<(&'static str, String)> {
    let deep = format!("alpha{}", ".inner".repeat(24));
    let mut key_nested = deep.clone();
    let mut value_nested = deep.clone();
    let mut balanced = "alpha".to_owned();
    for _ in 0..5 {
        key_nested = format!("{{({key_nested}): beta}}");
        value_nested = format!("{{alpha: {value_nested}}}");
        balanced = format!("{{({balanced}): {balanced}}}");
    }
    let mut cases = vec![
        ("nested-deep-keys", format!("x = {key_nested}\n")),
        ("nested-deep-values", format!("x = {value_nested}\n")),
        ("balanced-dictionary", format!("x = {balanced}\n")),
        ("dictcomp-union", format!("x = {{item.key: build(item.value) for item in source if keep(item)}} | {{alpha: {balanced}}}\n")),
        ("deep-lhs-adoptions", format!("x = ({deep}){}\n", "(alpha).field[beta]".repeat(8))),
        ("binary-left-associativity", "x = alpha + beta * gamma + delta\n".into()),
        ("binary-right-associativity", "x = alpha ** beta ** gamma\n".into()),
    ];
    for position in [0, 4, 7] {
        let mut arguments = vec!["alpha".to_owned(); 8];
        arguments[position] = balanced.clone();
        cases.push((
            "fluent-deep-child",
            format!(
                "x = factory{}\n",
                arguments
                    .iter()
                    .map(|arg| format!("({arg}).field[beta]"))
                    .collect::<String>()
            ),
        ));
        let mut items = vec!["alpha: beta".to_owned(); 8];
        items[position] = format!("({balanced}): {balanced}");
        cases.push((
            "dictionary-deep-item",
            format!("x = {{{}}}\n", items.join(",")),
        ));
    }
    for (head, iter) in [(&deep, &balanced), (&balanced, &deep)] {
        cases.push((
            "listcomp-independent-head",
            format!("x = [{head} for item in {iter} if keep(item)]\n"),
        ));
        cases.push((
            "setcomp-independent-head",
            format!("x = {{{head} for item in {iter} if keep(item)}}\n"),
        ));
        cases.push((
            "dictcomp-independent-head",
            format!("x = {{{head}: {head} for item in {iter} if keep(item)}}\n"),
        ));
        cases.push((
            "genexpr-independent-head",
            format!("x = ({head} for item in {iter} if keep(item))\n"),
        ));
        cases.push((
            "call-genexpr-independent-head",
            format!("x = consume({head} for item in {iter} if keep(item))\n"),
        ));
    }
    cases
}

fn malformed_adoption_cases() -> [&'static str; 8] {
    [
        "x = alpha + *beta\n",
        "x = alpha | | beta\n",
        "x = factory(key=alpha, beta)\n",
        "x = factory(key=)\n",
        "x = alpha..field\n",
        "x = alpha[beta gamma]\n",
        "x = {alpha beta}\n",
        "x = [head for item source]\n",
    ]
}

#[test]
fn practical_prospective_independent_children_match_complete_legacy_ast() {
    for (family, source) in prospective_adoption_cases() {
        assert!(source.len() < 100_000, "{family}");
        let stats = accepted_join_stats(&source, ByteParseLimits::practical());
        assert!(stats.construction_entries_peak <= 256, "{family}");
    }
}

#[test]
fn practical_true_adoption_chains_grow_construction_not_only_active_depth() {
    for suffix in [" + beta", " | beta", " ** beta", "()", ".field", "[beta]"] {
        for composed in [false, true] {
            let mut previous = 0;
            let head = if composed { "[alpha, beta]" } else { "alpha" };
            let suffix = if composed {
                match suffix {
                    " + beta" => " + [alpha, beta]",
                    " | beta" => " | [alpha, beta]",
                    " ** beta" => " ** [alpha, beta]",
                    _ => suffix,
                }
            } else {
                suffix
            };
            for width in [2, 4, 8, 16] {
                let source = format!("x = {head}{}\n", suffix.repeat(width));
                let stats = accepted_join_stats(&source, ByteParseLimits::practical());
                assert!(
                    stats.construction_entries_peak > previous,
                    "{suffix}/{width}"
                );
                previous = stats.construction_entries_peak;
                // Empty helpers no longer force a gap for plain chains. A
                // completed list prefix still distinguishes construction from
                // active depth, including in every right-associative operand.
                if composed {
                    assert!(
                        stats.construction_entries_peak > stats.parser_depth_peak,
                        "{suffix}/{width}"
                    );
                }
                let first = Cell::new(None);
                let observe = |failure| assert!(first.replace(Some(failure)).is_none());
                let mut check = || false;
                let result = parse_module_checked_profiled(
                    source.as_bytes(),
                    super::options(),
                    ByteParseLimits {
                        parser_depth: stats.construction_entries_peak - 1,
                        ..ByteParseLimits::practical()
                    },
                    &mut check,
                    None,
                    &observe,
                );
                assert!(matches!(
                    result,
                    Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
                ));
                assert!(
                    matches!(first.get().map(|failure| failure.failure.cause), Some(ResourceCause::Quota {
                    counter: ResourceCounter::ConstructionDepth | ResourceCounter::ParserDepth,
                    used, requested: 1, limit,
                }) if used == limit && limit == stats.construction_entries_peak - 1)
                );
                if composed {
                    assert!(matches!(
                        first.get().map(|failure| failure.failure.cause),
                        Some(ResourceCause::Quota {
                            counter: ResourceCounter::ConstructionDepth,
                            ..
                        })
                    ));
                }
            }
        }
    }
}

#[test]
fn practical_prospective_deep_lhs_and_argument_maxima_survive_later_adoptions() {
    let deep = format!("alpha{}", ".inner".repeat(24));
    let mut previous = 0;
    for count in [1, 4, 8, 16] {
        let source = format!("x = ({deep}){}\n", "(beta).field[gamma]".repeat(count));
        let stats = accepted_join_stats(&source, ByteParseLimits::practical());
        assert!(stats.construction_entries_peak > previous);
        previous = stats.construction_entries_peak;
    }
    for position in [0, 4, 7] {
        for family in ["call", "subscript", "binary"] {
            let make = |child: &str| {
                let mut children = vec!["alpha".to_owned(); 8];
                children[position] = child.to_owned();
                let expression = match family {
                    "call" => format!(
                        "factory{}",
                        children
                            .iter()
                            .map(|arg| format!("({arg})"))
                            .collect::<String>()
                    ),
                    "subscript" => format!(
                        "alpha{}",
                        children
                            .iter()
                            .map(|arg| format!("[{arg}]"))
                            .collect::<String>()
                    ),
                    "binary" => children.join(" + "),
                    _ => unreachable!(),
                };
                format!("x = ({expression}){{adopt}}\n")
            };
            assert_post_join_boundary(&make(&deep), &make("alpha"));
        }
    }
}

#[test]
fn practical_prospective_malformed_pratt_and_containers_keep_diagnostics() {
    for source in malformed_adoption_cases() {
        let legacy = ruff_python_parser::parse_unchecked(source, super::options());
        let mut check = || false;
        let result = parse_module_checked(
            source.as_bytes(),
            super::options(),
            ByteParseLimits::practical(),
            &mut check,
        );
        let Err(ByteParseFailure::Rejected {
            errors,
            unsupported,
            ..
        }) = result
        else {
            panic!("malformed source admitted");
        };
        assert_eq!(errors.as_slice(), legacy.errors());
        assert_eq!(unsupported.as_slice(), legacy.unsupported_syntax_errors());
    }
}

// The marker is after a complete joined expression, never inside the deep child.
// Both isolated costs must fit the SAME cap, so neither an already-failing child
// nor an independently over-budget suffix can supply a false-positive witness.
fn assert_post_join_boundary(deep_template: &str, shallow_template: &str) {
    const MARKER: &str = "{adopt}";
    assert_eq!(deep_template.matches(MARKER).count(), 1);
    assert_eq!(shallow_template.matches(MARKER).count(), 1);
    let limits = ByteParseLimits::practical();
    let prefix = deep_template.replace(MARKER, "");
    let prefix_stats = accepted_join_stats(&prefix, limits);
    let prefix_peak = prefix_stats
        .construction_entries_peak
        .max(prefix_stats.parser_depth_peak);
    let offset = deep_template.find(MARKER).unwrap();
    let mut witnessed = false;
    for count in [2, 4, 8, 16, 24] {
        let suffix = ".tail".repeat(count);
        let shallow = shallow_template.replace(MARKER, &suffix);
        let full = deep_template.replace(MARKER, &suffix);
        let shallow_stats = accepted_join_stats(&shallow, limits);
        let full_stats = accepted_join_stats(&full, limits);
        let cap = prefix_peak
            .max(shallow_stats.construction_entries_peak)
            .max(shallow_stats.parser_depth_peak);
        if full_stats
            .construction_entries_peak
            .max(full_stats.parser_depth_peak)
            <= cap
        {
            continue;
        }
        assert!(cap < limits.parser_depth);
        let bounded = ByteParseLimits {
            parser_depth: cap,
            ..limits
        };
        accepted_join_stats(&prefix, bounded);
        accepted_join_stats(&shallow, bounded);

        let first = Cell::new(None);
        let calls = Cell::new(0);
        let observe = |failure| {
            assert!(first.replace(Some(failure)).is_none());
            calls.set(calls.get() + 1);
        };
        let mut check = || false;
        let result = parse_module_checked_profiled(
            full.as_bytes(),
            super::options(),
            bounded,
            &mut check,
            None,
            &observe,
        );
        assert!(matches!(
            result,
            Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
        ));
        assert_eq!(calls.get(), 1);
        let failure: DepthFailure = first.get().unwrap();
        assert!(matches!(failure.failure.cause, ResourceCause::Quota {
            counter: ResourceCounter::ConstructionDepth | ResourceCounter::ParserDepth,
            used, requested: 1, limit,
        } if used == cap && limit == cap));
        assert!(
            failure.range.start().to_usize() >= offset,
            "failure preceded adoption"
        );
        assert!(failure.range.start().to_usize() <= offset + suffix.len());
        witnessed = true;
        break;
    }
    assert!(
        witnessed,
        "no discriminating post-join boundary within bounded suffix search"
    );
}

#[test]
fn practical_successful_children_survive_flat_joins_before_adoption() {
    let deep = format!("a{}", ".inner".repeat(24));
    accepted_join_stats(&format!("x = {deep}\n"), ByteParseLimits::practical());
    for position in [0, 4, 7] {
        let mut children = vec!["a".to_owned(); 8];
        children[position] = deep.clone();
        let shallow = vec!["a".to_owned(); 8];
        for family in ["boolean", "comparison", "subscript", "fstring"] {
            let make = |children: &[String]| {
                let expression = match family {
                    "boolean" => children.join(" and "),
                    "comparison" => children.join(" < "),
                    "subscript" => format!("Carrier[{}]", children.join(",")),
                    "fstring" => format!(
                        "f'{}'",
                        children
                            .iter()
                            .map(|child| format!("{{{child}!r:>{{width}}}}"))
                            .collect::<String>()
                    ),
                    _ => unreachable!(),
                };
                format!("x = ({expression}){{adopt}}\n")
            };
            assert_post_join_boundary(&make(&children), &make(&shallow));
        }
    }
}

#[test]
fn practical_successful_compound_fields_keep_joined_child_maxima() {
    // Statements cannot be postfix operands. Put the discriminating adoption
    // inside each selected whole field, and compare the complete returned AST.
    let deep = format!("a{}", ".inner".repeat(24));
    for selected in 0..5 {
        let make = |child: &str| {
            let mut fields = vec!["a".to_owned(); 5];
            fields[selected] = format!("({child} and b and c){{adopt}}");
            format!(
                "if {}:\n x = {}\nelif {}:\n x = {}\nelse:\n x = {}\n",
                fields[0], fields[1], fields[2], fields[3], fields[4]
            )
        };
        assert_post_join_boundary(&make(&deep), &make("a"));
    }
    for selected in 0..5 {
        let make = |child: &str| {
            let mut fields = vec!["a".to_owned(); 5];
            fields[selected] = format!("({child} and b and c){{adopt}}");
            format!(
                "try:\n x = {}\nexcept {} as error:\n x = {}\nelse:\n x = {}\nfinally:\n x = {}\n",
                fields[0], fields[1], fields[2], fields[3], fields[4]
            )
        };
        assert_post_join_boundary(&make(&deep), &make("a"));
    }
}

#[test]
fn practical_with_rewind_preserves_measured_charges_and_terminal_guards() {
    use ruff_python_parser::byte::{
        token_stream_observation, TokenStreamAction as A, TokenStreamObservation as O,
    };

    let source = "with (manager()).field as target: pass\n";
    let stats = accepted_join_stats(source, ByteParseLimits::practical());
    assert!(stats.lexer.checkpoints > 0);
    assert!(stats.token_history_restored > 0);
    let measured_depth = stats.construction_entries_peak.max(stats.parser_depth_peak);
    for counter in [
        ResourceCounter::ParserWork,
        ResourceCounter::ParserBytes,
        ResourceCounter::ConstructionDepth,
    ] {
        let mut limits = ByteParseLimits::practical();
        let cap = match counter {
            ResourceCounter::ParserWork => {
                limits.parser_work = stats.parser_work - 1;
                limits.parser_work
            }
            ResourceCounter::ParserBytes => {
                limits.parser_working = stats.parser_working - 1;
                limits.parser_working
            }
            ResourceCounter::ConstructionDepth => {
                limits.parser_depth = measured_depth - 1;
                limits.parser_depth
            }
            _ => unreachable!(),
        };
        let mut exact = limits;
        match counter {
            ResourceCounter::ParserWork => exact.parser_work = cap + 1,
            ResourceCounter::ParserBytes => exact.parser_working = cap + 1,
            ResourceCounter::ConstructionDepth => exact.parser_depth = cap + 1,
            _ => unreachable!(),
        }
        accepted_join_stats(source, exact);
        let first = Cell::new(None);
        let calls = Cell::new(0);
        let observe = |failure| {
            assert!(first.replace(Some(failure)).is_none());
            calls.set(calls.get() + 1);
        };
        let mut check = || false;
        let result = ruff_python_parser::byte::parse_module_checked_observed(
            source.as_bytes(),
            super::options(),
            limits,
            &mut check,
            &observe,
        );
        assert!(matches!(
            result,
            Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
        ));
        assert_eq!(calls.get(), 1);
        let ResourceCause::Quota {
            counter: actual,
            used,
            requested,
            limit,
        } = first.get().unwrap().cause
        else {
            panic!("expected actual quota operands");
        };
        assert!(
            actual == counter
                || (counter == ResourceCounter::ConstructionDepth
                    && actual == ResourceCounter::ParserDepth)
        );
        assert_eq!(limit, cap);
        assert!(used <= limit && requested > limit - used);
    }

    // The stream helper retries terminal cache/relex/bump/checkpoint operations
    // and the saved rewind itself; a cleared failure becomes InvalidState.
    let actions = [
        A::Checkpoint(0),
        A::Peek2,
        A::Bump,
        A::Rewind(0),
        A::Checkpoint(0),
        A::Peek2,
        A::Stats,
    ];
    let observations = token_stream_observation(
        source.as_bytes(),
        &actions,
        ByteParseLimits::practical(),
        &mut || false,
    )
    .unwrap();
    let stream_stats = observations
        .iter()
        .find_map(|observation| match observation {
            O::Stats(stats) => Some(*stats),
            _ => None,
        })
        .unwrap();
    assert!(stream_stats.token_history_restored > 0);
    assert!(stream_stats.parser_work > 0);
    assert!(matches!(
        token_stream_observation(
            source.as_bytes(),
            &actions,
            ByteParseLimits {
                parser_work: stream_stats.parser_work - 1,
                ..ByteParseLimits::practical()
            },
            &mut || false,
        ),
        Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
    ));
}

#[test]
fn practical_recovery_and_version_channels_remain_authoritative() {
    for source in [
        "try: pass\nexcept Error: pass\nexcept* Other: pass\n",
        "if a:\nelse: pass\n",
        "with (a as): pass\n",
        "x = f'{a!}'\n",
        "x = a[one two]\n",
        "type Alias[T = int] = T\n",
        "x = t'{a}'\n",
    ] {
        let legacy = ruff_python_parser::parse_unchecked(source, super::options());
        let mut check = || false;
        let result = parse_module_checked(
            source.as_bytes(),
            super::options(),
            ByteParseLimits::practical(),
            &mut check,
        );
        let Err(ByteParseFailure::Rejected {
            errors,
            unsupported,
            ..
        }) = result
        else {
            panic!("fixture must be rejected");
        };
        assert_eq!(errors.as_slice(), legacy.errors());
        assert_eq!(unsupported.as_slice(), legacy.unsupported_syntax_errors());
    }
}

#[cfg(unix)]
#[test]
#[ignore = "explicit trusted CPython 3.12.11; bounded independent admission and selected ownership shapes/spans"]
fn practical_construction_selected_ast_matches_cpython() {
    use ruff_python_ast as ast;
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_text_size::Ranged;

    fn span(node: &impl Ranged) -> Value {
        json!([node.start().to_usize(), node.end().to_usize()])
    }
    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
                if let ast::Stmt::If(n) = stmt {
                    // Normalize Ruff's flat elif clauses to CPython's nested If
                    // records. The upstream default walker bypasses the clause
                    // hook and visits its test twice, so walk these children once.
                    self.0.push(json!([
                        "if-test",
                        span(n.test.as_ref()),
                        n.body.iter().map(span).collect::<Vec<_>>()
                    ]));
                    self.visit_expr(&n.test);
                    self.visit_body(&n.body);
                    for clause in &n.elif_else_clauses {
                        self.visit_elif_else_clause(clause);
                    }
                    return;
                }
                let row = match stmt {
                    ast::Stmt::For(n) => Some(json!([
                        "For",
                        span(n),
                        span(n.target.as_ref()),
                        span(n.iter.as_ref()),
                        n.body.iter().map(span).collect::<Vec<_>>(),
                        n.orelse.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Stmt::While(n) => Some(json!([
                        "While",
                        span(n),
                        span(n.test.as_ref()),
                        n.body.iter().map(span).collect::<Vec<_>>(),
                        n.orelse.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Stmt::Try(n) => Some(json!([
                        "Try",
                        span(n),
                        n.body.iter().map(span).collect::<Vec<_>>(),
                        n.handlers.iter().map(span).collect::<Vec<_>>(),
                        n.orelse.iter().map(span).collect::<Vec<_>>(),
                        n.finalbody.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Stmt::With(n) => Some(json!([
                        "With",
                        span(n),
                        n.body.iter().map(span).collect::<Vec<_>>()
                    ])),
                    _ => None,
                };
                if let Some(row) = row {
                    self.0.push(row);
                }
                visitor::walk_stmt(self, stmt);
            }
            fn visit_elif_else_clause(&mut self, clause: &'a ast::ElifElseClause) {
                if let Some(test) = &clause.test {
                    self.0.push(json!([
                        "if-test",
                        span(test),
                        clause.body.iter().map(span).collect::<Vec<_>>()
                    ]));
                }
                visitor::walk_elif_else_clause(self, clause);
            }
            fn visit_except_handler(&mut self, handler: &'a ast::ExceptHandler) {
                let ast::ExceptHandler::ExceptHandler(n) = handler;
                self.0.push(json!([
                    "ExceptHandler",
                    span(n),
                    n.type_.as_deref().map(span),
                    n.name.as_ref().map(|name| name.id.as_str()),
                    n.body.iter().map(span).collect::<Vec<_>>()
                ]));
                visitor::walk_except_handler(self, handler);
            }
            fn visit_with_item(&mut self, item: &'a ast::WithItem) {
                self.0.push(json!([
                    "withitem",
                    span(&item.context_expr),
                    item.optional_vars.as_deref().map(span)
                ]));
                visitor::walk_with_item(self, item);
            }
            fn visit_comprehension(&mut self, n: &'a ast::Comprehension) {
                self.0.push(json!([
                    "comprehension",
                    span(&n.target),
                    span(&n.iter),
                    n.ifs.iter().map(span).collect::<Vec<_>>(),
                    n.is_async
                ]));
                visitor::walk_comprehension(self, n);
            }
            fn visit_interpolated_string_element(
                &mut self,
                element: &'a ast::InterpolatedStringElement,
            ) {
                if let ast::InterpolatedStringElement::Interpolation(n) = element {
                    self.0.push(json!([
                        "FormattedValue",
                        span(n.expression.as_ref()),
                        n.conversion as i8,
                        n.format_spec.as_ref().map(|spec| spec.elements.len())
                    ]));
                }
                visitor::walk_interpolated_string_element(self, element);
            }
            fn visit_type_param(&mut self, n: &'a ast::TypeParam) {
                if let ast::TypeParam::TypeVar(n) = n {
                    self.0.push(json!([
                        "TypeVar",
                        span(n),
                        n.name.id.as_str(),
                        n.bound.as_deref().map(span)
                    ]));
                }
                visitor::walk_type_param(self, n);
            }
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                let row = match expr {
                    ast::Expr::Name(n) => Some(json!([
                        "Name",
                        span(n),
                        n.id.as_str(),
                        format!("{:?}", n.ctx)
                    ])),
                    ast::Expr::BoolOp(n) => Some(json!([
                        "BoolOp",
                        span(n),
                        format!("{:?}", n.op),
                        n.values.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Expr::BinOp(n) => Some(json!([
                        "BinOp",
                        span(n),
                        format!("{:?}", n.op),
                        span(n.left.as_ref()),
                        span(n.right.as_ref())
                    ])),
                    ast::Expr::Attribute(n) => Some(json!([
                        "Attribute",
                        span(n),
                        span(n.value.as_ref()),
                        n.attr.id.as_str(),
                        format!("{:?}", n.ctx)
                    ])),
                    ast::Expr::Dict(n) => Some(json!([
                        "Dict",
                        span(n),
                        n.items
                            .iter()
                            .map(|item| json!([item.key.as_ref().map(span), span(&item.value)]))
                            .collect::<Vec<_>>()
                    ])),
                    ast::Expr::Compare(n) => Some(json!([
                        "Compare",
                        span(n),
                        span(n.left.as_ref()),
                        n.ops.iter().map(|op| format!("{op:?}")).collect::<Vec<_>>(),
                        n.comparators.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Expr::Subscript(n) => Some(json!([
                        "Subscript",
                        span(n),
                        span(n.value.as_ref()),
                        span(n.slice.as_ref()),
                        format!("{:?}", n.ctx)
                    ])),
                    ast::Expr::Slice(n) => Some(json!([
                        "Slice",
                        span(n),
                        n.lower.as_deref().map(span),
                        n.upper.as_deref().map(span),
                        n.step.as_deref().map(span)
                    ])),
                    ast::Expr::Tuple(n) => Some(json!([
                        "Tuple",
                        span(n),
                        n.elts.iter().map(span).collect::<Vec<_>>(),
                        format!("{:?}", n.ctx)
                    ])),
                    ast::Expr::Call(n) => Some(json!([
                        "Call",
                        span(n),
                        span(n.func.as_ref()),
                        n.arguments
                            .args
                            .iter()
                            .map(|arg| match arg {
                                // CPython includes the enclosing call's parentheses
                                // in a bare generator argument's wrapper span. Bind
                                // this selected signature to its actual head instead.
                                ast::Expr::Generator(n) =>
                                    json!(["generator-head", span(n.elt.as_ref())]),
                                _ => span(arg),
                            })
                            .collect::<Vec<_>>()
                    ])),
                    ast::Expr::ListComp(n) => Some(json!([
                        "ListComp",
                        span(n),
                        span(n.elt.as_ref()),
                        n.generators.len()
                    ])),
                    ast::Expr::SetComp(n) => Some(json!([
                        "SetComp",
                        span(n),
                        span(n.elt.as_ref()),
                        n.generators.len()
                    ])),
                    ast::Expr::DictComp(n) => Some(json!([
                        "DictComp",
                        span(n),
                        span(n.key.as_ref()),
                        span(n.value.as_ref()),
                        n.generators.len()
                    ])),
                    ast::Expr::Generator(n) => Some(json!([
                        "GeneratorExp",
                        span(n.elt.as_ref()),
                        n.generators.len()
                    ])),
                    _ => None,
                };
                if let Some(row) = row {
                    self.0.push(row);
                }
                visitor::walk_expr(self, expr);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        nodes.0.sort_by_key(Value::to_string);
        nodes.0
    }

    let mut cases: Vec<(String, String, bool)> = Vec::new();
    for width in [1, 128] {
        cases.extend(
            flat_cases(width)
                .into_iter()
                .map(|(family, source)| (format!("{family}/{width}"), source, true)),
        );
    }
    cases.push(("nested".into(), nested_compound_source(), true));
    cases.extend(
        prospective_adoption_cases()
            .into_iter()
            .map(|(family, source)| (family.into(), source, true)),
    );
    cases.extend(
        malformed_adoption_cases()
            .into_iter()
            .enumerate()
            .map(|(index, source)| (format!("adoption-negative/{index}"), source.into(), false)),
    );
    for (label, source) in [
        (
            "while",
            "while check(a):\n if guard(a): consume(a)\nelse: finish()\n",
        ),
        ("for-else", "for a in stream: consume(a)\nelse: finish()\n"),
        (
            "with-rewind",
            "with (manager()).field as target: consume(target)\n",
        ),
    ] {
        cases.push((label.into(), source.into(), true));
    }
    for (index, source) in [
        "try: pass\nexcept Error: pass\nexcept* Other: pass\n",
        "if a:\nelse: pass\n",
        "with (a as): pass\n",
        "x = f'{a!}'\n",
        "x = a[one two]\n",
        "type Alias[T = int] = T\n",
        "x = t'{a}'\n",
    ]
    .into_iter()
    .enumerate()
    {
        cases.push((format!("negative/{index}"), source.into(), false));
    }
    assert!((19..=100).contains(&cases.len()));
    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
source = bytes(json.load(sys.stdin))
try:
    tree = ast.parse(source, type_comments=True)
except SyntaxError:
    json.dump({'accepted': False}, sys.stdout)
else:
    starts = [0]
    for i, byte in enumerate(source):
        if byte == 10: starts.append(i + 1)
    def span(n):
        return None if n is None else [starts[n.lineno-1] + n.col_offset, starts[n.end_lineno-1] + n.end_col_offset]
    def spans(ns): return [span(n) for n in ns]
    rows = []
    for n in ast.walk(tree):
        kind = type(n).__name__
        row = None
        if isinstance(n, ast.If): row = ['if-test', span(n.test), spans(n.body)]
        elif isinstance(n, ast.For): row = [kind, span(n), span(n.target), span(n.iter), spans(n.body), spans(n.orelse)]
        elif isinstance(n, ast.While): row = [kind, span(n), span(n.test), spans(n.body), spans(n.orelse)]
        elif isinstance(n, ast.Try): row = [kind, span(n), spans(n.body), spans(n.handlers), spans(n.orelse), spans(n.finalbody)]
        elif isinstance(n, ast.With): row = [kind, span(n), spans(n.body)]
        elif isinstance(n, ast.ExceptHandler): row = [kind, span(n), span(n.type), n.name, spans(n.body)]
        elif isinstance(n, ast.withitem): row = [kind, span(n.context_expr), span(n.optional_vars)]
        elif isinstance(n, ast.comprehension): row = [kind, span(n.target), span(n.iter), spans(n.ifs), bool(n.is_async)]
        elif isinstance(n, ast.FormattedValue): row = [kind, span(n.value), n.conversion, None if n.format_spec is None else len(n.format_spec.values)]
        elif isinstance(n, ast.TypeVar): row = [kind, span(n), n.name, span(n.bound)]
        elif isinstance(n, ast.Name): row = [kind, span(n), n.id, type(n.ctx).__name__]
        elif isinstance(n, ast.BoolOp): row = [kind, span(n), type(n.op).__name__, spans(n.values)]
        elif isinstance(n, ast.BinOp): row = [kind, span(n), type(n.op).__name__, span(n.left), span(n.right)]
        elif isinstance(n, ast.Attribute): row = [kind, span(n), span(n.value), n.attr, type(n.ctx).__name__]
        elif isinstance(n, ast.Dict): row = [kind, span(n), [[span(k), span(v)] for k, v in zip(n.keys, n.values)]]
        elif isinstance(n, ast.Compare): row = [kind, span(n), span(n.left), [type(op).__name__ for op in n.ops], spans(n.comparators)]
        elif isinstance(n, ast.Subscript): row = [kind, span(n), span(n.value), span(n.slice), type(n.ctx).__name__]
        elif isinstance(n, ast.Slice): row = [kind, span(n), span(n.lower), span(n.upper), span(n.step)]
        elif isinstance(n, ast.Tuple): row = [kind, span(n), spans(n.elts), type(n.ctx).__name__]
        elif isinstance(n, ast.Call): row = [kind, span(n), span(n.func), [['generator-head', span(a.elt)] if isinstance(a, ast.GeneratorExp) else span(a) for a in n.args]]
        elif isinstance(n, (ast.ListComp, ast.SetComp)): row = [kind, span(n), span(n.elt), len(n.generators)]
        elif isinstance(n, ast.GeneratorExp): row = [kind, span(n.elt), len(n.generators)]
        elif isinstance(n, ast.DictComp): row = [kind, span(n), span(n.key), span(n.value), len(n.generators)]
        if row is not None: rows.append(row)
    json.dump({'accepted': True, 'nodes': rows}, sys.stdout)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 required");
    assert!(python.is_absolute() && python.is_file());
    for (label, source, positive) in &cases {
        assert!(source.len() < 100_000);
        let mut command = std::process::Command::new(&python);
        command
            .args(["-I", "-S", "-B", "-c", script])
            .current_dir("/")
            .env_clear()
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        if let Some(tmpdir) = std::env::var_os("TMPDIR") {
            command.env("TMPDIR", tmpdir);
        }
        let output = crate::analysis::run_bounded(
            command,
            serde_json::to_vec(source.as_bytes()).unwrap(),
            "construction AST oracle",
        )
        .unwrap();
        let reference: Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(
            reference["accepted"].as_bool(),
            Some(*positive),
            "reference {label}"
        );
        let mut check = || false;
        match parse_module_checked(
            source.as_bytes(),
            super::options(),
            ByteParseLimits::practical(),
            &mut check,
        ) {
            Ok(module) => {
                assert!(*positive, "unexpected admission {label}");
                let mut expected: Vec<Value> =
                    serde_json::from_value(reference["nodes"].clone()).unwrap();
                expected.sort_by_key(Value::to_string);
                module.with_module(|module, _| assert_eq!(signature(module), expected, "{label}"));
            }
            Err(ByteParseFailure::Rejected { .. }) => {
                assert!(!*positive, "unexpected rejection {label}")
            }
            Err(error) => panic!("{label}: {error:?}"),
        }
    }
    eprintln!("construction oracle: {} synthetic cases; selected ownership shapes/child spans and admission only; generator wrapper spans normalized to heads, not full AST/literal/diagnostic parity or G4 closure", cases.len());
}

#[test]
fn depth_observation_equivalence_and_single_callback() {
    for practical in [false, true] {
        for depth in [0, 1, 8, 256] {
            let limits = ByteParseLimits {
                parser_depth: depth,
                ..if practical {
                    ByteParseLimits::practical()
                } else {
                    ByteParseLimits::default()
                }
            };
            let first = Cell::new(None);
            let calls = Cell::new(0);
            let observe = |failure| {
                assert!(first.replace(Some(failure)).is_none());
                calls.set(calls.get() + 1);
            };
            let legacy_polls = Cell::new(0);
            let mut legacy_check = || {
                legacy_polls.set(legacy_polls.get() + 1);
                false
            };
            let profiled_polls = Cell::new(0);
            let mut profiled_check = || {
                profiled_polls.set(profiled_polls.get() + 1);
                false
            };
            let legacy = parse_module_checked(
                b"x = a[b] and c\n",
                super::options(),
                limits,
                &mut legacy_check,
            );
            let profiled = parse_module_checked_profiled(
                b"x = a[b] and c\n",
                super::options(),
                limits,
                &mut profiled_check,
                None,
                &observe,
            );
            match (legacy, profiled) {
                (Ok(legacy), Ok(profiled)) => {
                    assert_eq!(legacy.stats(), profiled.stats());
                    assert_eq!(calls.get(), 0);
                }
                (Err(legacy), Err(profiled)) => {
                    assert_eq!(legacy, profiled);
                    assert_eq!(calls.get(), 1);
                    let failure: DepthFailure = first.get().unwrap();
                    assert!(failure.range.end().to_usize() <= b"x = a[b] and c\n".len());
                    assert!(
                        failure.site.file().ends_with("parser/mod.rs")
                            || failure.site.file().ends_with("parser/expression.rs")
                            || failure.site.file().ends_with("parser/statement.rs")
                    );
                    assert!(matches!(failure.failure.cause, ResourceCause::Quota {
                        counter: ResourceCounter::ParserDepth | ResourceCounter::ConstructionDepth,
                        requested: 1, limit, ..
                    } if limit == depth));
                }
                _ => panic!("observation changed the parse outcome"),
            }
            assert_eq!(legacy_polls.get(), profiled_polls.get());
        }
    }
}

#[test]
fn depth_observation_precedes_forward_cancel_without_changing_priority() {
    let first = Cell::new(None);
    let calls = Cell::new(0);
    let resource = Cell::new(None);
    let observe_resource = |failure| resource.set(Some(failure));
    let observe = |failure| {
        first.set(Some(failure));
        calls.set(calls.get() + 1);
    };
    let mut check = || first.get().is_some();
    let result = parse_module_checked_profiled(
        b"pass\n",
        super::options(),
        ByteParseLimits {
            parser_depth: 0,
            ..ByteParseLimits::practical()
        },
        &mut check,
        Some(&observe_resource),
        &observe,
    );
    assert_eq!(
        result.unwrap_err(),
        ByteParseFailure::Input(ByteLexFailure::Cancelled)
    );
    assert_eq!(calls.get(), 1);
    let failure = first.get().unwrap();
    assert_eq!(failure.active_depth, 0);
    assert_eq!(failure.construction_entries, 0);
    assert_eq!(resource.get(), Some(failure.failure));
    assert_eq!(
        failure.failure.cause,
        ResourceCause::Quota {
            counter: ResourceCounter::ParserDepth,
            used: 0,
            requested: 1,
            limit: 0,
        }
    );
}

#[test]
fn earlier_work_guard_and_cancellation_do_not_invent_depth_failures() {
    for cancel in [false, true] {
        let calls = Cell::new(0);
        let observe = |_| calls.set(calls.get() + 1);
        let mut check = || cancel;
        let result = parse_module_checked_profiled(
            b"pass\n",
            super::options(),
            ByteParseLimits {
                parser_work: 0,
                parser_depth: 0,
                ..ByteParseLimits::practical()
            },
            &mut check,
            None,
            &observe,
        );
        assert_eq!(
            result.unwrap_err(),
            ByteParseFailure::Input(if cancel {
                ByteLexFailure::Cancelled
            } else {
                ByteLexFailure::ResourceLimit
            })
        );
        assert_eq!(calls.get(), 0);
    }
}

#[test]
fn construction_observation_reports_current_counts_and_production_site() {
    let source = format!("x = a{}\n", " and b".repeat(64));
    let first = Cell::new(None);
    let observe = |failure| assert!(first.replace(Some(failure)).is_none());
    let limits = ByteParseLimits {
        parser_depth: 32,
        ..ByteParseLimits::default()
    };
    let mut legacy_check = || false;
    let mut check = || false;
    let legacy = parse_module_checked(
        source.as_bytes(),
        super::options(),
        limits,
        &mut legacy_check,
    );
    let profiled = parse_module_checked_profiled(
        source.as_bytes(),
        super::options(),
        limits,
        &mut check,
        None,
        &observe,
    );
    assert_eq!(legacy.unwrap_err(), profiled.unwrap_err());
    let failure = first.get().unwrap();
    assert_eq!(
        failure.failure.cause,
        ResourceCause::Quota {
            counter: ResourceCounter::ConstructionDepth,
            used: 32,
            requested: 1,
            limit: 32,
        }
    );
    assert_eq!(failure.construction_entries, 32);
    assert!(failure.active_depth < failure.construction_entries);
    assert!(failure.site.file().ends_with("parser/expression.rs"));
    assert!(failure.site.line() > 0);
    assert!(failure.range.end().to_usize() <= source.len());
}

fn resource_json(failure: ResourceFailure) -> Value {
    let cause = match failure.cause {
        ResourceCause::Quota {
            counter,
            used,
            requested,
            limit,
        } => json!({
            "counter": format!("{counter:?}"), "used": used,
            "requested": requested, "limit": limit,
        }),
        cause => json!({"kind": format!("{cause:?}")}),
    };
    json!({"stage": format!("{:?}", failure.stage), "cause": cause})
}

fn profile(bytes: &[u8], start: Instant) -> Value {
    let first = Cell::new(None);
    let resource = Cell::new(None);
    let observe = |failure| {
        assert!(first.replace(Some(failure)).is_none());
    };
    let observe_resource = |failure| {
        assert!(resource.replace(Some(failure)).is_none());
    };
    let mut check = || start.elapsed() >= Duration::from_secs(60);
    let result = parse_module_checked_profiled(
        bytes,
        super::options(),
        ByteParseLimits::practical(),
        &mut check,
        Some(&observe_resource),
        &observe,
    );
    let (status, stats) = match result {
        Ok(module) => ("accepted", Some(module.stats())),
        Err(ByteParseFailure::Rejected { stats, .. }) => ("rejected", Some(stats)),
        Err(ByteParseFailure::Input(ByteLexFailure::Cancelled)) => ("cancelled", None),
        Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit)) => ("resource_limit", None),
        Err(_) => ("other_failure", None),
    };
    let depth = first.get().map(|failure: DepthFailure| json!({
        "resource": resource_json(failure.failure),
        "start": failure.range.start().to_usize(),
        "end": failure.range.end().to_usize(),
        "line": super::logical_line(bytes, failure.range.start().to_usize()).0,
        "token": format!("{:?}", failure.token),
        "site": {"file": failure.site.file(), "line": failure.site.line(), "column": failure.site.column()},
        "active_depth": failure.active_depth,
        "construction_entries": failure.construction_entries,
    }));
    json!({
        "status": status, "coordinate_domain": "parser_input_bytes_utf8",
        "bytes": bytes.len(), "sha256": format!("{:x}", Sha256::digest(bytes)),
        "first_depth_failure": depth,
        "first_resource_failure": resource.get().map(resource_json),
        "stats": stats.map(|stats| json!({
            "parser_work": stats.parser_work, "parser_working": stats.parser_working,
            "active_depth_peak": stats.parser_depth_peak,
            "construction_entries_peak": stats.construction_entries_peak,
            "lexer_work": stats.lexer.work,
        })),
    })
}

#[test]
#[ignore = "opt-in bounded synthetic construction-width census; not an all-pass gate"]
fn profile_synthetic_native_construction_widths() {
    let start = Instant::now();
    let mut cases = 0;
    let mut depth_failures = 0;
    for width in [1, 8, 32, 64, 128] {
        let names = (0..width)
            .map(|n| format!("T{n}"))
            .collect::<Vec<_>>()
            .join(", ");
        for (family, source) in [
            (
                "elif",
                format!("if a: pass\n{}", "elif a: pass\n".repeat(width)),
            ),
            (
                "except",
                format!("try: pass\n{}", "except E: pass\n".repeat(width)),
            ),
            ("subscripts", format!("x = a{}\n", "[b]".repeat(width))),
            (
                "subscriptitems",
                format!("x = Carrier[{}]\n", vec!["T"; width].join(",")),
            ),
            ("booleans", format!("x = a{}\n", " and b".repeat(width))),
            ("comparisons", format!("x = a{}\n", " < b".repeat(width))),
            ("fstringfields", format!("x = f'{}'\n", "{a}".repeat(width))),
            ("adjacentstrings", format!("x = {}\n", "'a' ".repeat(width))),
            ("typeparam", format!("type Alias[{names}] = int\n")),
            (
                "withitems",
                format!("with {}: pass\n", vec!["a"; width].join(", ")),
            ),
        ] {
            assert!(source.len() < 100_000);
            let report = profile(source.as_bytes(), start);
            cases += 1;
            depth_failures += usize::from(!report["first_depth_failure"].is_null());
            println!(
                "{}",
                json!({"family": family, "width": width, "profile": report})
            );
        }
    }
    println!(
        "{}",
        json!({"summary": {"cases": cases, "depth_failures": depth_failures}})
    );
}

// The explicit cap also applies if a trusted file grows during the read.
fn bounded_read(path: &Path, limit: usize, read_total: &mut usize) -> Option<Vec<u8>> {
    let metadata = fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > limit as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    let mut file = File::open(path).ok()?;
    let result = (&mut file).take(limit as u64).read_to_end(&mut bytes);
    *read_total += bytes.len();
    result.ok()?;
    if bytes.len() as u64 != metadata.len() || file.metadata().ok()?.len() != metadata.len() {
        return None;
    }
    Some(bytes)
}

#[test]
#[ignore = "requires explicit trusted absolute JSON file list; reads only, never imports or executes"]
fn profile_selected_native_construction_failures() {
    const FILE_LIMIT: usize = 1024 * 1024;
    const TOTAL_LIMIT: usize = 16 * 1024 * 1024;
    let list = std::env::var_os("IDEOMANCER_NATIVE_PROFILE_FILES").expect(
        "set IDEOMANCER_NATIVE_PROFILE_FILES to an absolute JSON file containing a path array",
    );
    let list = Path::new(&list);
    assert!(list.is_absolute(), "profile list must be absolute");
    let list_bytes = bounded_read(list, 2 * FILE_LIMIT, &mut 0)
        .expect("regular non-symlink list <=2 MiB required");
    let paths: Vec<String> =
        serde_json::from_slice(&list_bytes).expect("JSON string array required");
    assert!(paths.len() <= 5000, "at most 5000 paths");
    let mut unique = std::collections::BTreeSet::new();
    for path in &paths {
        let path = Path::new(path);
        assert!(path.is_absolute() && path.as_os_str().len() <= 4096);
        assert_eq!(path.extension().and_then(|s| s.to_str()), Some("py"));
        assert!(!path
            .components()
            .any(|part| part.as_os_str() == ".ideomancer"));
        assert!(unique.insert(path), "duplicate selected path");
    }
    let start = Instant::now();
    let mut total = 0;
    let mut depth_failures = 0;
    for path in &paths {
        let selected = Path::new(path);
        // Canonical equality also rejects symlinked ancestors and non-normal paths.
        let mut report = if start.elapsed() >= Duration::from_secs(60) {
            json!({"status": "aggregate_deadline"})
        } else if fs::canonicalize(selected).ok().as_deref() != Some(selected) {
            json!({"status": "noncanonical_or_unavailable"})
        } else if let Some(bytes) =
            bounded_read(selected, FILE_LIMIT.min(TOTAL_LIMIT - total), &mut total)
        {
            if std::str::from_utf8(&bytes).is_err() {
                json!({"status": "non_utf8_skipped", "bytes": bytes.len()})
            } else {
                profile(&bytes, start)
            }
        } else {
            json!({"status": "unavailable_or_byte_limit"})
        };
        depth_failures += usize::from(
            report
                .get("first_depth_failure")
                .is_some_and(|v| !v.is_null()),
        );
        report["path"] = json!(path);
        println!("{report}");
    }
    println!(
        "{}",
        json!({
            "summary": {"selected": paths.len(), "bytes_read": total, "depth_failures": depth_failures,
                "cooperative_seconds": 60, "hard_rss_bound": false}
        })
    );
}
