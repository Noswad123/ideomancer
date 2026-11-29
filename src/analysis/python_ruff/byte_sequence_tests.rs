//! Synthetic F3c4 byte-parser regressions, not CPython or fact-parity evidence.
use std::cell::Cell;

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, PythonVersion};
use ruff_python_parser::byte::{
    parse_module_checked, ByteParseFailure, ByteParseLimits, ParserStats,
};
use ruff_python_parser::lexer::byte::{ByteLexFailure, ByteLexerLimits};
use ruff_python_parser::{parse_unchecked, Mode, ParseOptions, TokenKind};

fn options() -> ParseOptions {
    ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true)
}

#[derive(Default)]
struct Shape {
    depth: usize,
    height: usize,
}

impl<'a> Visitor<'a> for Shape {
    fn visit_expr(&mut self, expr: &'a ast::Expr) {
        self.depth += 1;
        self.height = self.height.max(self.depth);
        visitor::walk_expr(self, expr);
        self.depth -= 1;
    }
}

fn accepted(source: &str, limits: ByteParseLimits) -> ParserStats {
    assert!(
        source.len() <= 16384,
        "bounded, debug-free synthetic source"
    );
    let text = parse_unchecked(source, options())
        .try_into_module()
        .unwrap();
    assert!(text.errors().is_empty(), "{source}: {:?}", text.errors());
    assert!(text.unsupported_syntax_errors().is_empty());
    let mut check = || false;
    let byte = parse_module_checked(source.as_bytes(), options(), limits, &mut check)
        .unwrap_or_else(|error| panic!("{error:?} for bounded fixture: {source}"));
    let mut callbacks = 0;
    byte.with_module(|module, tokens| {
        callbacks += 1;
        assert_eq!(module, text.syntax(), "complete AST for {source}");
        assert_eq!(tokens, text.tokens(), "complete token kinds/ranges/flags");
        let mut shape = Shape::default();
        shape.visit_body(&module.body);
        // Conditional on the existing four-wrappers-per-entry argument, not proof.
        assert!(shape.height <= 4 * limits.parser_depth + 1);
    });
    assert_eq!(callbacks, 1);
    let stats = byte.stats();
    assert_eq!(stats.parse_invocations, 1);
    assert!(stats.parser_depth_peak <= limits.parser_depth);
    assert!(stats.construction_entries_peak <= limits.parser_depth);
    stats
}

fn failure_with_options(
    source: &[u8],
    limits: ByteParseLimits,
    parse_options: ParseOptions,
) -> ByteParseFailure {
    assert!(source.len() <= 16384);
    let mut check = || false;
    let mut callbacks = 0;
    let error = match parse_module_checked(source, parse_options, limits, &mut check) {
        Ok(module) => {
            module.with_module(|_, _| callbacks += 1);
            panic!("unexpected accepted AST ({callbacks} callbacks)");
        }
        Err(error) => error,
    };
    assert_eq!(callbacks, 0);
    error
}

fn failure(source: &[u8], limits: ByteParseLimits) -> ByteParseFailure {
    failure_with_options(source, limits, options())
}

fn resource(source: &str, limits: ByteParseLimits) {
    assert_eq!(
        failure(source.as_bytes(), limits),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit),
        "{source}"
    );
}

fn rejected(source: &str, limits: ByteParseLimits) -> ParserStats {
    let ByteParseFailure::Rejected { errors, stats, .. } = failure(source.as_bytes(), limits)
    else {
        panic!("expected diagnostics without an AST: {source}");
    };
    assert!(!errors.is_empty());
    assert_eq!(stats.parse_invocations, 1);
    stats
}

fn retained(source: &str, shallow: &str) -> ParserStats {
    let stats = accepted(source, ByteParseLimits::default());
    let limits = ByteParseLimits {
        parser_depth: stats.construction_entries_peak.checked_sub(1).unwrap(),
        ..ByteParseLimits::default()
    };
    accepted(shallow, limits);
    resource(source, limits);
    stats
}

fn sequence(family: usize, items: &str) -> String {
    match family {
        0 => format!("[{items}]"),
        1 => format!("({items},)"),
        2 => format!("{{{items}}}"),
        _ => unreachable!(),
    }
}

fn positioned(child: &str, position: usize, width: usize) -> String {
    let mut items = vec!["leaf"; width];
    items[position] = child;
    items.join(",")
}

#[test]
fn f3c4_wide_129_and_300_lists_tuples_sets_match_full_ast_and_tokens() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    for width in [129, 300] {
        for family in 0..3 {
            let expression = sequence(family, &vec!["child()"; width].join(","));
            let stats = accepted(&format!("x={expression}\n"), ByteParseLimits::default());
            assert!(stats.construction_entries_peak < 256);
        }
    }
}

#[test]
fn f3c4_three_nested_family_groups_keep_width_bounded() {
    for family in 0..3 {
        let inner = sequence(family, &vec!["child()"; 300].join(","));
        let middle = sequence((family + 1) % 3, &format!("{inner},leaf,{inner}"));
        let outer = sequence((family + 2) % 3, &format!("leaf,{middle},leaf"));
        accepted(&format!("x={outer}\n"), ByteParseLimits::default());
    }
}

#[test]
fn f3c4_audited_tuple_callers_and_destructuring_preserve_contexts() {
    let values = vec!["child()"; 300].join(",");
    // Target validation has its own unchanged conservative entry charges; this
    // slice optimizes construction, not a subsequent whole-target validation walk.
    let targets = (0..129)
        .map(|i| format!("a{i}"))
        .collect::<Vec<_>>()
        .join(",");
    for source in [
        format!("x={values}\n"),
        format!("({targets})=values\n"),
        format!("[{targets}]=values\n"),
        format!("{targets}=values\n"),
        format!("match {values}:\n case _:pass\n"),
        format!("return {values}\n"),
    ] {
        accepted(&source, ByteParseLimits::default());
    }
    let targets = (0..300)
        .map(|i| format!("a{i}"))
        .collect::<Vec<_>>()
        .join(",");
    resource(&format!("({targets})=values\n"), ByteParseLimits::default());
}

#[test]
fn f3c4_starred_and_conditional_contexts_use_accepted_text_grammar() {
    for source in [
        "x=[*first(),middle() if ready() else other(),*last()]\n",
        "x=(*first(),middle() if ready() else other(),*last())\n",
        "x={*first(),middle() if ready() else other(),*last()}\n",
        "x=first(),*middle(),last() if ready() else other()\n",
        "match first(),*middle(),last():\n case _:pass\n",
        "first,*middle,last=values\n",
        "[first,*middle,last]=values\n",
        "x=[one(),two()] if ready() else (three(),four())\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c4_empty_singleton_and_trailing_comma_do_not_erase_first_child() {
    for source in [
        "x=[]\n",
        "x=()\n",
        "x={}\n",
        "x=[leaf]\n",
        "x=(leaf,)\n",
        "x={leaf}\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
    let deep = format!("leaf{}", ".a".repeat(24));
    for (prefix, suffix) in [
        ("[", "]"),
        ("[", ",]"),
        ("(", ",)"),
        ("{", "}"),
        ("{", ",}"),
        ("([", "],[]).a.a.a.a"),
        ("([", "],()).a.a.a.a"),
    ] {
        retained(
            &format!("x={prefix}{deep}{suffix}\n"),
            &format!("x={prefix}leaf{suffix}\n"),
        );
    }
}

#[test]
fn f3c4_deep_first_then_many_shallow_keeps_all_baseline_charges() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for family in 0..3 {
        retained(
            &format!("x={}\n", sequence(family, &positioned(&deep, 0, 300))),
            &format!("x={}\n", sequence(family, &positioned("leaf", 0, 300))),
        );
    }
}

#[test]
fn f3c4_shallow_first_deep_middle_or_last_has_individually_derived_limit() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for family in 0..3 {
        for position in [150, 299] {
            retained(
                &format!(
                    "x={}\n",
                    sequence(family, &positioned(&deep, position, 300))
                ),
                &format!(
                    "x={}\n",
                    sequence(family, &positioned("leaf", position, 300))
                ),
            );
        }
    }
}

#[test]
fn f3c4_first_and_continuation_are_explicitly_conservative_not_symmetric() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for family in 0..3 {
        let make = |first: &str, later: &str| {
            format!(
                "x={}\n",
                sequence(family, &format!("{first},leaf,{later},leaf"))
            )
        };
        let first = accepted(&make(&deep, "leaf"), ByteParseLimits::default());
        let later = accepted(&make("leaf", &deep), ByteParseLimits::default());
        let both = retained(&make(&deep, &deep), &make("leaf", "leaf"));
        // B already includes the first child: first + worst continuation is allowed.
        // Neither equal first/later peaks nor an earlier inferred B is required.
        assert!(both.construction_entries_peak > first.construction_entries_peak);
        assert!(both.construction_entries_peak > later.construction_entries_peak);
    }
}

#[test]
fn f3c4_nested_first_and_later_maxima_share_lifo_owner_with_calls_and_headers() {
    let deep = format!("leaf{}", ".a".repeat(4));
    for family in 0..3 {
        for position in [0, 8, 16] {
            for in_decorator in [false, true] {
                let make = |child: &str| {
                    let inner = sequence(family, &positioned(child, position, 17));
                    let outer = sequence(
                        (family + 1) % 3,
                        &format!("{inner},call(one(),leaf),last()"),
                    );
                    if in_decorator {
                        format!("@decorate(first(),{outer},last())\ndef f(a=call(lambda x=[one(),two()],y=tail(): x,last())):pass\n")
                    } else {
                        format!("@decorate\ndef f(a=outer(lambda x={outer},y=tail(): x,last()),b=last()):pass\n")
                    }
                };
                retained(&make(&deep), &make("leaf"));
            }
        }
    }
}

#[test]
fn f3c4_join_precedes_postfix_binary_and_grouping_continuations() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for family in 0..3 {
        for position in [0, 8, 16] {
            for (prefix, suffix) in [
                ("", ".a.a.a.a.a.a.a.a"),
                ("", "[index()][index()]"),
                ("(", ")(one(),two())(last())"),
                ("(", ")+other+other+other+other"),
                ("((", ")).a.a.a.a"),
            ] {
                let make = |child: &str| {
                    format!(
                        "x={prefix}{}{suffix}\n",
                        sequence(family, &positioned(child, position, 17))
                    )
                };
                let stats = retained(&make(&deep), &make("leaf"));
                let before = accepted(
                    &format!("x={}\n", sequence(family, &positioned(&deep, position, 17))),
                    ByteParseLimits::default(),
                );
                assert!(stats.construction_entries_peak > before.construction_entries_peak);
            }
        }
    }
}

#[test]
fn f3c4_cached_call_receiver_and_parent_prefix_are_never_erased() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for family in 0..3 {
        let wide = sequence(family, &vec!["child()"; 129].join(","));
        for (prefix, suffix) in [("", ""), ("(", ")")] {
            retained(
                &format!("x={prefix}{deep}{suffix}({wide},last())\n"),
                &format!("x={prefix}leaf{suffix}({wide},last())\n"),
            );
        }
        retained(&format!("x={deep}+{wide}\n"), &format!("x=leaf+{wide}\n"));
    }
}

#[test]
fn f3c4_300_attributes_first_or_later_still_hit_default_resource_limit() {
    let deep = format!("leaf{}", ".a".repeat(300));
    for family in 0..3 {
        for position in [0, 64, 128] {
            resource(
                &format!(
                    "x={}\n",
                    sequence(family, &positioned(&deep, position, 129))
                ),
                ByteParseLimits::default(),
            );
        }
    }
}

#[test]
fn f3c4_eight_composition_cycles_reject_despite_wide_shallow_siblings() {
    for family in 0..3 {
        let mut expression = "leaf".to_string();
        for cycle in 1..=8 {
            expression = sequence(
                family,
                &format!(
                    "{},({expression}){}",
                    vec!["leaf"; 32].join(","),
                    ".a".repeat(24)
                ),
            );
            if cycle == 2 {
                let stats = accepted(&format!("x={expression}\n"), ByteParseLimits::default());
                assert!(stats.construction_entries_peak <= 256);
            }
        }
        // No unbounded legacy parse on the deliberately rejected composition.
        resource(&format!("x={expression}\n"), ByteParseLimits::default());
    }
}

#[test]
fn f3c4_missing_comma_closer_and_relex_gate_recovery_ast() {
    for source in [
        "x=[one() two()]\n",
        "x=(one() two())\n",
        "x={one() two()}\n",
        "x=[one()\ndef next():pass\n",
        "x=(one(),\ndef next():pass\n",
        "x={one(),\ndef next():pass\n",
    ] {
        let stats = rejected(source, ByteParseLimits::default());
        if source.contains("def next") {
            assert!(stats.relex_requests > 0);
            assert!(stats.relex_applied > 0);
        }
    }
}

#[test]
fn f3c4_set_named_expression_version_channel_is_inside_whole_item() {
    for source in [
        "x={value := one(),leaf}\n",
        "x={leaf,value := one(),last()}\n",
    ] {
        accepted(source, ByteParseLimits::default());
        let old = options().with_target_version(PythonVersion::PY37);
        let text = parse_unchecked(source, old.clone());
        assert!(text.errors().is_empty());
        assert!(!text.unsupported_syntax_errors().is_empty());
        let ByteParseFailure::Rejected {
            errors,
            unsupported,
            stats,
        } = failure_with_options(source.as_bytes(), ByteParseLimits::default(), old.clone())
        else {
            panic!("version-only rejection must not expose an AST");
        };
        assert_eq!(errors, text.errors());
        assert_eq!(unsupported, text.unsupported_syntax_errors());
        assert_eq!(stats.parse_invocations, 1);
        assert_eq!(
            failure_with_options(
                source.as_bytes(),
                ByteParseLimits {
                    parser_diagnostics: 0,
                    ..ByteParseLimits::default()
                },
                old
            ),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
}

#[test]
fn f3c4_invalid_star_and_target_validation_recovery_never_exposes_ast() {
    for source in [
        "x=[leaf,*]\n",
        "x=(leaf,*)\n",
        "x={leaf,*}\n",
        "[first,call(),last]=values\n",
        "first,call(),last=values\n",
        "[first,*middle,1]=values\n",
    ] {
        rejected(source, ByteParseLimits::default());
    }
    let deep = format!("leaf{}", ".a".repeat(24));
    let source = format!("[first,{deep},call()]=values\n");
    let stats = rejected(&source, ByteParseLimits::default());
    let limits = ByteParseLimits {
        parser_depth: stats.construction_entries_peak - 1,
        ..ByteParseLimits::default()
    };
    rejected("[first,leaf,call()]=values\n", limits);
    resource(&source, limits);
}

#[test]
fn f3c4_sequence_patterns_and_or_recovery_precharges_are_not_literal_scopes() {
    for pattern in [
        format!("{}1", "1|".repeat(300)),
        format!("({}1)()", "1|".repeat(300)),
        format!("[{}]", vec!["1"; 300].join(",")),
    ] {
        for source in [
            format!("x=[one(),two()]\nmatch x:\n case {pattern}:pass\n"),
            format!("match x:\n case {pattern}:pass\nx=(one(),two())\n"),
        ] {
            resource(&source, ByteParseLimits::default());
        }
    }
    rejected("match x:\n case (1|2)():pass\n", ByteParseLimits::default());
}

#[test]
fn f3c6_unaudited_dicts_comprehensions_generators_types_flat_patterns_stay_conservative() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    let dict = (0..40)
        .map(|i| format!("{i}:child()"))
        .collect::<Vec<_>>()
        .join(",");
    let types = (0..40)
        .map(|i| format!("T{i}:bound()"))
        .collect::<Vec<_>>()
        .join(",");
    let clauses = " for item in source() if ready()".repeat(40);
    for source in [
        format!("x={{{dict}}}\n"),
        format!("x=[head(){clauses}]\n"),
        format!("x={{head(){clauses}}}\n"),
        format!("x=(head(){clauses})\n"),
        format!("x={{key():value(){clauses}}}\n"),
        format!("def f[{types}]():pass\n"),
        format!("match x:\n case [{}]:child()\n", vec!["1"; 300].join(",")),
    ] {
        resource(&source, limits);
    }
}

#[test]
fn f3c4_original_bom_crlf_opaque_comment_spans_and_late_source_faults() {
    for family in 0..3 {
        let (open, close) = [("[", "]"), ("(", ",)"), ("{", "}")][family];
        let prefix = format!("\u{feff}x={open}one(),\r\n");
        let suffix = format!("\r\ntwo(),last(){close}\r\n");
        let raw = [
            prefix.as_bytes(),
            b"# ordinary \xff\xc0\xaf",
            suffix.as_bytes(),
        ]
        .concat();
        // Independently authored equal-length comment control, never repaired input.
        let control = format!("{prefix}# ordinary abc{suffix}");
        let text = parse_unchecked(&control, options())
            .try_into_module()
            .unwrap();
        assert!(text.errors().is_empty());
        let mut check = || false;
        let byte =
            parse_module_checked(&raw, options(), ByteParseLimits::default(), &mut check).unwrap();
        assert!(std::ptr::eq(byte.original_bytes(), raw.as_slice()));
        byte.with_module(|module, tokens| {
            assert_eq!(module, text.syntax());
            assert_eq!(tokens, text.tokens());
            assert_eq!(
                tokens
                    .iter()
                    .filter(|t| t.kind() == TokenKind::Comment)
                    .count(),
                1
            );
        });
        for position in [0, 16] {
            let deep = format!("leaf{}", ".a".repeat(24));
            let prefix = format!("x={open}{},", positioned(&deep, position, 17));
            let invalid = [prefix.as_bytes(), b"\xff", close.as_bytes()].concat();
            assert!(matches!(
                failure(&invalid, ByteParseLimits::default()),
                ByteParseFailure::Input(ByteLexFailure::Source(_))
            ));
        }
    }
}

#[test]
fn f3c4_one_shot_cancellation_sweeps_nested_scopes_and_late_saved_maxima() {
    let source = "@decorate([one,two])\ndef f(a=[first,(lambda x={two,three},y=tail: x),last]):pass\nwith (manager([one,two])).attribute:\n pass\n";
    let polls = Cell::new(0);
    let mut count = || {
        polls.set(polls.get() + 1);
        false
    };
    let module = parse_module_checked(
        source.as_bytes(),
        options(),
        ByteParseLimits::default(),
        &mut count,
    )
    .unwrap();
    assert!(module.stats().lexer.checkpoints > 0);
    let total = polls.get();
    drop(module);
    assert!(
        (2..20000).contains(&total),
        "bounded actual poll schedule: {total}"
    );
    for threshold in 1..=total {
        let polls = Cell::new(0);
        let mut check = || {
            polls.set(polls.get() + 1);
            polls.get() == threshold
        };
        assert!(
            matches!(
                parse_module_checked(
                    source.as_bytes(),
                    options(),
                    ByteParseLimits::default(),
                    &mut check
                ),
                Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
            ),
            "lost one-shot cancellation {threshold}/{total}"
        );
    }
    for position in [0, 16] {
        let deep = format!("leaf{}", ".a".repeat(24));
        let source = format!("x=[{},last()]\n", positioned(&deep, position, 17));
        let polls = Cell::new(0);
        let mut count = || {
            polls.set(polls.get() + 1);
            false
        };
        let module = parse_module_checked(
            source.as_bytes(),
            options(),
            ByteParseLimits::default(),
            &mut count,
        )
        .unwrap();
        let total = polls.get();
        drop(module);
        assert!((5..20000).contains(&total));
        for threshold in total - 4..=total {
            let polls = Cell::new(0);
            let mut check = || {
                polls.set(polls.get() + 1);
                polls.get() == threshold
            };
            assert!(matches!(
                parse_module_checked(
                    source.as_bytes(),
                    options(),
                    ByteParseLimits::default(),
                    &mut check
                ),
                Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
            ));
        }
    }
    accepted("x=[one(),two()]\n", ByteParseLimits::default());
}

#[test]
fn f3c4_cumulative_work_storage_tokens_checkpoints_and_diagnostics_never_reset() {
    let source = format!(
        "with (manager([{}])).attribute:\n pass\n",
        vec!["child()"; 64].join(",")
    );
    let stats = accepted(&source, ByteParseLimits::default());
    assert!(stats.lexer.checkpoints > 0);
    for limits in [
        ByteParseLimits {
            parser_work: stats.parser_work - 1,
            ..ByteParseLimits::default()
        },
        ByteParseLimits {
            parser_working: stats.parser_working - 1,
            ..ByteParseLimits::default()
        },
        ByteParseLimits {
            lexer: ByteLexerLimits {
                work: stats.lexer.work - 1,
                ..ByteLexerLimits::default()
            },
            ..ByteParseLimits::default()
        },
        ByteParseLimits {
            lexer: ByteLexerLimits {
                working: stats.lexer.allocated - 1,
                ..ByteLexerLimits::default()
            },
            ..ByteParseLimits::default()
        },
        ByteParseLimits {
            lexer: ByteLexerLimits {
                tokens: stats.lexer.tokens - 1,
                ..ByteLexerLimits::default()
            },
            ..ByteParseLimits::default()
        },
        ByteParseLimits {
            lexer: ByteLexerLimits {
                checkpoints: stats.lexer.checkpoints - 1,
                ..ByteLexerLimits::default()
            },
            ..ByteParseLimits::default()
        },
    ] {
        resource(&source, limits);
    }
    let invalid = format!("{source}x=[one() two()]\nx=(one() two())\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    assert!(stats.parser_diagnostics > 0);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{source}x=[one(),0xg,last()]\n");
    rejected(&lexical, ByteParseLimits::default());
    resource(
        &lexical,
        ByteParseLimits {
            lexer: ByteLexerLimits {
                diagnostics: 0,
                ..ByteLexerLimits::default()
            },
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c4_width_16_to_64_grows_cumulative_stats_not_retained_path() {
    for family in 0..3 {
        let mut previous: Option<ParserStats> = None;
        for width in [16, 64] {
            let expression = sequence(family, &vec!["child()"; width].join(","));
            let source = format!("with (manager({expression})).attribute:\n pass\n");
            let stats = accepted(&source, ByteParseLimits::default());
            if let Some(previous) = previous {
                assert!(stats.parser_work > previous.parser_work);
                assert!(stats.parser_working > previous.parser_working);
                assert!(stats.lexer.work > previous.lexer.work);
                assert!(stats.lexer.tokens > previous.lexer.tokens);
                assert!(stats.lexer.allocated > previous.lexer.allocated);
                assert!(stats.lexer.checkpoints >= previous.lexer.checkpoints);
                // Identical first-child cost at these two widths, not positional symmetry.
                assert_eq!(stats.parser_depth_peak, previous.parser_depth_peak);
                assert_eq!(
                    stats.construction_entries_peak,
                    previous.construction_entries_peak
                );
            }
            assert!(stats.lexer.checkpoints > 0);
            previous = Some(stats);
        }
    }
}
