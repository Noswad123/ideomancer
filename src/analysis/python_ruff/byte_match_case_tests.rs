//! Synthetic F3c6 whole-case witnesses, not CPython or semantic-compile evidence.
use std::cell::Cell;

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

fn accepted(source: &str, limits: ByteParseLimits) -> ParserStats {
    assert!(
        source.len() <= 16384,
        "bounded, debug-free legacy differential"
    );
    // Deliberately deep rejection fixtures use failure(), never this text path.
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
        assert_eq!(
            module,
            text.syntax(),
            "complete AST, fields and vector order"
        );
        assert_eq!(tokens, text.tokens(), "complete token kinds/ranges/flags");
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
    assert!(source.len() <= 65536);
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
        panic!("expected diagnostics, no AST: {source}");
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

fn cases(width: usize, case: &str) -> String {
    format!("    case {case}\n").repeat(width)
}

fn positioned(case: &str, position: usize, width: usize) -> String {
    let mut items = vec!["0:pass"; width];
    items[position] = case;
    items
        .iter()
        .map(|item| format!("    case {item}\n"))
        .collect()
}

fn indent(source: &str) -> String {
    source.lines().map(|line| format!("    {line}\n")).collect()
}

#[test]
fn f3c6_wide_simple_cases_are_independent_flat_ast_siblings() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteParseLimits::default().parser_work, 200_000);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    assert_eq!(ByteLexerLimits::default().checkpoints, 1024);
    for width in [129, 200] {
        let source = format!("match subject:\n{}", cases(width, "0:pass"));
        let stats = accepted(&source, ByteParseLimits::default());
        assert!(stats.lexer.checkpoints < 1024);
        let mut check = || false;
        let byte = parse_module_checked(
            source.as_bytes(),
            options(),
            ByteParseLimits::default(),
            &mut check,
        )
        .unwrap();
        byte.with_module(|module, _| {
            assert_eq!(module.body.len(), 1);
            let ast::Stmt::Match(stmt) = &module.body[0] else {
                panic!("match root")
            };
            assert_eq!(stmt.cases.len(), width);
            for case in &stmt.cases {
                assert!(case.guard.is_none());
                assert_eq!(case.body.len(), 1);
                assert!(matches!(case.body[0], ast::Stmt::Pass(_)));
            }
        });
    }
}

#[test]
fn f3c6_wide_guarded_cases_keep_modest_children_and_unchanged_quotas() {
    for width in [129, 200] {
        for case in ["0 if ready:pass", "0 if ready(one):pass"] {
            let stats = accepted(
                &format!("match subject:\n{}", cases(width, case)),
                ByteParseLimits::default(),
            );
            assert!(stats.lexer.checkpoints <= 1024);
            assert!(stats.parser_work < 200_000);
        }
    }
    // A 300-case probe is conditional on cumulative quotas, not a width promise.
    let source = format!("match subject:\n{}", cases(300, "0:pass"));
    let mut check = || false;
    match parse_module_checked(
        source.as_bytes(),
        options(),
        ByteParseLimits::default(),
        &mut check,
    ) {
        Ok(module) => {
            drop(module);
            accepted(&source, ByteParseLimits::default());
        }
        Err(error) => assert_eq!(
            error,
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        ),
    }
}

#[test]
fn f3c6_small_pattern_families_are_validated_by_actual_legacy_parser() {
    for pattern in [
        "Value.member",
        "None",
        "[first,*rest,last]",
        "{'key': value, **rest}",
        "Record(first, field=second)",
        "1|2|3",
        "(1|2) as captured",
        "f'{value}'",
    ] {
        accepted(
            &format!(
                "match subject:\n{}",
                cases(8, &format!("{pattern} if ready:pass"))
            ),
            ByteParseLimits::default(),
        );
    }
    accepted(
        "match subject:\n    case True:pass\n    case False:pass\n    case [*rest]:pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c6_inline_and_indented_bodies_preserve_all_case_fields_and_order() {
    accepted(
        "match subject(one):\n    case [first,*rest] if guard(first):one();two();pass\n    case Record(field=value):\n        three()\n        if ready:\n            four()\n        else:\n            five()\n    case {'key': value} as whole if last:\n        six()\n        seven()\n",
        ByteParseLimits::default(),
    );
    for width in [8, 32] {
        accepted(
            &format!(
                "match subject:\n    case 0:{}\n    case 1:\n{}",
                vec!["child()"; width].join(";"),
                "        child()\n".repeat(width)
            ),
            ByteParseLimits::default(),
        );
    }
}

#[test]
fn f3c6_missing_case_early_return_and_empty_bad_bodies_never_expose_ast() {
    for source in [
        "match subject:\n    pass\n",
        "match subject:\n",
        "match subject:\n    case 0:\n",
        "match subject:\n    case 0:\n    case 1:pass\n",
        "match subject:\n    case 0:pass\n    case 1:\n        # empty\n",
        "match subject:\n    match other:\n        case 0:pass\n",
    ] {
        rejected(source, ByteParseLimits::default());
    }
    accepted(
        "match subject:\n    case 0:pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c6_subject_deep_callee_and_enclosing_match_prefix_are_retained() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for subject in [deep.clone(), format!("{deep}(one,two)")] {
        retained(
            &format!("match {subject}:\n{}", cases(32, "0:pass")),
            &format!("match leaf:\n{}", cases(32, "0:pass")),
        );
    }
    for (prefix, suffix) in [("def f(a=", "):\n"), ("if ", ":\n"), ("with ", ":\n")] {
        let body = indent(&format!("match subject:\n{}", cases(8, "0:pass")));
        retained(
            &format!("{prefix}{deep}{suffix}{body}"),
            &format!("{prefix}leaf{suffix}{body}"),
        );
    }
}

#[test]
fn f3c6_deepest_whole_case_first_middle_last_has_individual_peak_minus_one() {
    let deep = format!("Value{}", ".a".repeat(24));
    for position in [0, 16, 32] {
        for case in [
            format!("{deep}:pass"),
            format!("0 if {deep}:pass"),
            format!("0:x={deep}"),
        ] {
            retained(
                &format!("match subject:\n{}", positioned(&case, position, 33)),
                &format!("match subject:\n{}", positioned("0:pass", position, 33)),
            );
        }
    }
    // No claim that these conservative peaks recover the minimal AST height.
}

#[test]
fn f3c6_pattern_guard_and_body_accumulate_as_one_indivisible_item() {
    // Keep the combined fixture below the unchanged default ceiling, then lower
    // only this test's limit to distinguish it from the individual controls.
    let deep = format!("Value{}", ".a".repeat(16));
    let make = |pattern: &str, guard: &str, body: &str| {
        format!(
            "match subject:\n    case {pattern} if {guard}:x={body}\n{}",
            cases(8, "0:pass")
        )
    };
    let controls = [
        make(&deep, "leaf", "leaf"),
        make("0", &deep, "leaf"),
        make("0", "leaf", &deep),
    ];
    let peak = controls
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let limits = ByteParseLimits {
        parser_depth: peak,
        ..ByteParseLimits::default()
    };
    for source in &controls {
        accepted(source, limits);
    }
    let combined = make(&deep, &deep, &deep);
    let stats = accepted(&combined, ByteParseLimits::default());
    assert!(stats.construction_entries_peak > peak);
    resource(&combined, limits);
}

#[test]
fn f3c6_nested_suite_width_cannot_erase_earlier_pattern_or_guard() {
    let deep = format!("Value{}", ".a".repeat(24));
    for inline in [false, true] {
        let body = if inline {
            format!("{}\n", vec!["child()"; 32].join(";"))
        } else {
            format!("\n{}", "        child()\n".repeat(32))
        };
        for (pattern, guard) in [(&deep[..], "leaf"), ("0", &deep[..])] {
            retained(
                &format!(
                    "match subject:\n    case {pattern} if {guard}:{body}{}",
                    cases(8, "0:pass")
                ),
                &format!(
                    "match subject:\n    case 0 if leaf:{body}{}",
                    cases(8, "0:pass")
                ),
            );
        }
    }
}

#[test]
fn f3c6_nested_match_is_one_outer_case_and_retains_its_outer_path() {
    let deep = format!("Value{}", ".a".repeat(16));
    for position in [0, 4, 8] {
        let make = |pattern: &str, guard: &str, inner: &str| {
            let nested = format!(
                "{pattern} if {guard}:\n{}",
                indent(&format!(
                    "    match inner:\n{}",
                    indent(&positioned(&format!("0:x={inner}"), 4, 9))
                ))
            );
            format!(
                "match subject:\n{}",
                positioned(nested.trim_end(), position, 9)
            )
        };
        retained(&make(&deep, &deep, &deep), &make("0", "leaf", "leaf"));
        let outer = accepted(&make(&deep, &deep, "leaf"), ByteParseLimits::default());
        let both = accepted(&make(&deep, &deep, &deep), ByteParseLimits::default());
        assert!(both.construction_entries_peak > outer.construction_entries_peak);
    }
}

#[test]
fn f3c6_join_precedes_dedent_parent_else_function_and_later_compound() {
    let deep = format!("leaf{}", ".a".repeat(20));
    for suffix in [
        "",
        "else:\n    x=leaf\n",
        "else:\n    with manager(leaf):pass\n",
    ] {
        let make = |child: &str| {
            format!(
                "if ready:\n{}{suffix}",
                indent(&format!(
                    "match subject:\n{}",
                    positioned(&format!("0:x={child}"), 0, 17)
                ))
            )
        };
        retained(&make(&deep), &make("leaf"));
    }
    let make = |first: &str, later: &str| {
        format!(
            "def f():\n    if ready:\n{}    else:\n        with manager({later}):pass\n    pass\n",
            indent(&indent(&format!(
                "match subject:\n{}",
                positioned(&format!("0:x={first}"), 0, 17)
            )))
        )
    };
    let first = accepted(&make(&deep, "leaf"), ByteParseLimits::default());
    let both = retained(&make(&deep, &deep), &make("leaf", "leaf"));
    assert!(both.construction_entries_peak > first.construction_entries_peak);
    retained(
        &format!(
            "def f():\n{}x=leaf\n",
            indent(&format!(
                "match subject:\n{}",
                positioned(&format!("0:x={deep}"), 0, 17)
            ))
        ),
        &format!(
            "def f():\n{}x=leaf\n",
            indent(&format!("match subject:\n{}", cases(17, "0:x=leaf")))
        ),
    );
}

#[test]
fn f3c6_six_families_share_lifo_owner_in_valid_decorated_case_body() {
    let make = |child: &str| {
        format!("match subject:\n    case 0 if ready(one,two):\n        @decorate(one,two)\n        def inner(a=outer(lambda x=[one,{child}],y=tail: x,last),b=seed):\n            child()\n            pass\n    case 1:pass\n")
    };
    retained(&make(&format!("leaf{}", ".a".repeat(8))), &make("leaf"));
    accepted(&make("leaf"), ByteParseLimits::default());
}

#[test]
fn f3c6_true_deep_attributes_or_fold_and_pattern_width_remain_limited() {
    let deep = format!("Value{}", ".a".repeat(300));
    for source in [
        format!("match {deep}:\n    case 0:pass\n"),
        format!("match subject:\n    case 0 if {deep}:pass\n"),
        format!("match subject:\n    case {deep}():pass\n"),
        format!("match subject:\n    case {}1:pass\n", "1|".repeat(300)),
        format!("match subject:\n    case ({}1)():pass\n", "1|".repeat(300)),
        format!(
            "match subject:\n    case [{}]:pass\n",
            vec!["1"; 300].join(",")
        ),
        format!(
            "match subject:\n    case Record({}):pass\n",
            vec!["1"; 300].join(",")
        ),
    ] {
        resource(&source, ByteParseLimits::default());
    }
}

#[test]
fn f3c6_dict_comprehension_generator_and_type_parameter_lists_are_not_enabled() {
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
    for statement in [
        format!("x={{{dict}}}"),
        format!("x=[head(){clauses}]"),
        format!("x={{head(){clauses}}}"),
        format!("x=(head(){clauses})"),
        format!("x={{key():value(){clauses}}}"),
        format!("def inner[{types}]():pass"),
    ] {
        resource(
            &format!("match subject:\n    case 0:\n        {statement}\n    case 1:pass\n"),
            limits,
        );
    }
}

#[test]
fn f3c6_ambiguous_match_fallback_and_with_speculation_do_not_refund() {
    let deep = format!("leaf{}", ".a".repeat(24));
    retained(&format!("match({deep})\n"), "match(leaf)\n");
    for position in [0, 4, 8] {
        let make = |child: &str| {
            format!("match subject:\n{}", positioned(&format!("0:\n        match({child})\n        with (manager({child})).attribute:\n            pass"), position, 9))
        };
        let stats = retained(&make(&deep), &make("leaf"));
        assert!(stats.lexer.checkpoints > 0);
        resource(
            &make(&deep),
            ByteParseLimits {
                lexer: ByteLexerLimits {
                    checkpoints: stats.lexer.checkpoints - 1,
                    ..ByteLexerLimits::default()
                },
                ..ByteParseLimits::default()
            },
        );
    }
}

#[test]
fn f3c6_recovery_and_source_faults_cannot_clear_large_earlier_case_paths() {
    let deep = format!("Value{}", ".a".repeat(24));
    for first in [
        format!("{deep}:pass"),
        format!("0 if {deep}:pass"),
        format!("0:x={deep}"),
    ] {
        for suffix in [
            "    case 1\n        pass\n",
            "    case 1 if:pass\n",
            "    case :pass\n",
            "  case 1:pass\n",
            "    case 1:x=call(one()\ndef next():pass\n",
            "    case 1:x=[one(),\ndef next():pass\n",
        ] {
            let source = format!(
                "match subject:\n    case {first}\n{}{suffix}",
                cases(8, "0:pass")
            );
            let stats = rejected(&source, ByteParseLimits::default());
            if suffix.contains("def next") {
                assert!(stats.relex_requests > 0);
                assert!(stats.relex_applied > 0);
            }
            let limits = ByteParseLimits {
                parser_depth: stats.construction_entries_peak - 1,
                ..ByteParseLimits::default()
            };
            rejected(
                &format!(
                    "match subject:\n    case 0:pass\n{}{suffix}",
                    cases(8, "0:pass")
                ),
                limits,
            );
            resource(&source, limits);
        }
        let prefix = format!(
            "match subject:\n    case {first}\n{}    case 1:x=",
            cases(8, "0:pass")
        );
        assert!(matches!(
            failure(
                &[prefix.as_bytes(), b"\xff\n"].concat(),
                ByteParseLimits::default()
            ),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
    }
}

#[test]
fn f3c6_pre_py310_version_and_both_diagnostic_channels_gate_joined_cases() {
    let old = options().with_target_version(PythonVersion::PY39);
    for invalid in [false, true] {
        // Keyword subject avoids the old soft-keyword identifier ambiguity path.
        let source = format!(
            "match True:\n{}{}",
            cases(32, "0:pass"),
            if invalid { "    case 1 if:pass\n" } else { "" }
        );
        let text = parse_unchecked(&source, old.clone());
        assert_eq!(text.errors().is_empty(), !invalid);
        assert!(!text.unsupported_syntax_errors().is_empty());
        let ByteParseFailure::Rejected {
            errors,
            unsupported,
            stats,
        } = failure_with_options(source.as_bytes(), ByteParseLimits::default(), old.clone())
        else {
            panic!("version must gate AST")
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
                old.clone()
            ),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
}

#[test]
fn f3c6_bom_crlf_opaque_pattern_guard_body_comments_keep_original_offsets() {
    let parts = [
        "\u{feff}match subject:\r\n    case (\r\n        Value.member # ordinary ",
        "\r\n    ) if (ready # ordinary ",
        "\r\n    ):\r\n        # ordinary ",
        "\r\n        child()\r\n    case 0:pass\r\n",
    ];
    let control = parts.join("abc");
    let raw = [
        parts[0].as_bytes(),
        b"\xff\xc0\xaf",
        parts[1].as_bytes(),
        b"\xff\xc0\xaf",
        parts[2].as_bytes(),
        b"\xff\xc0\xaf",
        parts[3].as_bytes(),
    ]
    .concat();
    accepted(&control, ByteParseLimits::default());
    let text = parse_unchecked(&control, options())
        .try_into_module()
        .unwrap();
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
                .filter(|token| token.kind() == TokenKind::Comment)
                .count(),
            3
        );
    });
    assert!(matches!(
        failure(
            b"match subject:\n    case \xff:pass\n",
            ByteParseLimits::default()
        ),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
}

#[test]
fn f3c6_one_shot_cancellation_sweeps_six_cases_and_late_recovery_join() {
    let source = "match subject:\n    case Value.member if ready(one):pass\n    case [first,*rest]:x=[one,two]\n    case Record(field=value):\n        @decorate(one)\n        def f(a=lambda x=leaf: x):pass\n    case {'key': value}:\n        with (manager(one)).attribute:pass\n    case 1|2:match(value)\n    case _ if last:pass\n";
    accepted(source, ByteParseLimits::default());
    let malformed = format!("{source}    case 3 if:pass\n");
    for source in [source, malformed.as_str()] {
        let polls = Cell::new(0);
        let mut count = || {
            polls.set(polls.get() + 1);
            false
        };
        let result = parse_module_checked(
            source.as_bytes(),
            options(),
            ByteParseLimits::default(),
            &mut count,
        );
        if source == malformed {
            assert!(matches!(&result, Err(ByteParseFailure::Rejected { .. })));
        } else {
            assert!(result.as_ref().unwrap().stats().lexer.checkpoints > 0);
        }
        drop(result);
        let total = polls.get();
        assert!((5..20000).contains(&total), "bounded actual polls: {total}");
        // Includes the last polls after case-list join and recovery finalization.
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
    }
    accepted(
        "match subject:\n    case 0:pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c6_cumulative_work_storage_tokens_checkpoints_and_diagnostics_never_reset() {
    let source = format!(
        "match subject:\n{}",
        cases(
            32,
            "0 if ready(one):\n        with (manager(two)).attribute:pass"
        )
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
    let invalid = format!("{source}    case 1 if:pass\n    case 2 if:pass\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{source}    case 1:x=0xg\n");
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
    accepted(
        "match subject:\n    case 0:pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c6_width_8_to_32_grows_cumulative_stats_not_retained_path() {
    let mut previous: Option<ParserStats> = None;
    for width in [8, 32] {
        let stats = accepted(
            &format!(
                "match subject:\n{}",
                cases(
                    width,
                    "0 if ready(one):\n        with (manager(two)).attribute:pass"
                )
            ),
            ByteParseLimits::default(),
        );
        if let Some(previous) = previous {
            assert!(stats.parser_work > previous.parser_work);
            assert!(stats.parser_working > previous.parser_working);
            assert!(stats.lexer.work > previous.lexer.work);
            assert!(stats.lexer.tokens > previous.lexer.tokens);
            assert!(stats.lexer.allocated > previous.lexer.allocated);
            assert!(stats.lexer.checkpoints > previous.lexer.checkpoints);
            assert_eq!(stats.parser_depth_peak, previous.parser_depth_peak);
            assert_eq!(
                stats.construction_entries_peak,
                previous.construction_entries_peak
            );
        }
        previous = Some(stats);
    }
}

#[test]
fn f3c6_two_nested_matches_fit_but_48_real_nested_matches_use_byte_only_failure() {
    accepted("match outer:\n    case 0:\n        match inner:\n            case 0:pass\n            case 1:pass\n    case 1:pass\n", ByteParseLimits::default());
    let mut source = String::new();
    for depth in 0..48 {
        source.push_str(&format!(
            "{}match subject:\n{}case 0:\n",
            "    ".repeat(2 * depth),
            "    ".repeat(2 * depth + 1)
        ));
    }
    source.push_str(&format!("{}pass\n", "    ".repeat(96)));
    resource(&source, ByteParseLimits::default());
}
