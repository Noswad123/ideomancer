//! Synthetic F3c7 dictionary-continuation witnesses, not CPython/compile parity.
use std::cell::Cell;

use ruff_python_ast::PythonVersion;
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
    assert!(source.len() <= 16384, "bounded debug-free differential");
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
        assert_eq!(module, text.syntax(), "complete AST and item order");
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

fn dictionary(item: &str, position: usize, width: usize) -> String {
    let mut items = vec!["0:leaf"; width];
    items[position] = item;
    format!("{{{}}}", items.join(","))
}

#[test]
fn f3c7_wide_literal_pairs_match_full_ast_and_tokens() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteParseLimits::default().parser_work, 200_000);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    assert_eq!(ByteLexerLimits::default().checkpoints, 1024);
    for width in [129, 200, 300] {
        // Duplicate keys deliberately exercise AST-only syntax, not compilation.
        let source = format!("x={{{}}}\n", vec!["0:leaf"; width].join(","));
        let stats = accepted(&source, ByteParseLimits::default());
        assert!(stats.construction_entries_peak < 256);
        assert!(stats.parser_work < 200_000);
        assert!(stats.lexer.checkpoints < 1024);
    }
}

#[test]
fn f3c7_wide_unpack_leaf_and_call_items_remain_bounded() {
    for width in [129, 200, 300] {
        for item in ["**leaf", "**child()"] {
            let source = format!("x={{{}}}\n", vec![item; width].join(","));
            let stats = accepted(&source, ByteParseLimits::default());
            assert!(stats.parser_work < 200_000);
            assert!(stats.lexer.checkpoints < 1024);
        }
    }
}

#[test]
fn f3c7_wide_mixed_items_keep_modest_children() {
    for width in [129, 200, 300] {
        let items = (0..width)
            .map(|i| match i % 4 {
                0 => "0:leaf",
                1 => "**leaf",
                2 => "1:[one,two]",
                _ => "**child()",
            })
            .collect::<Vec<_>>()
            .join(",");
        let stats = accepted(&format!("x={{{items}}}\n"), ByteParseLimits::default());
        assert!(stats.parser_work < 200_000);
        assert!(stats.lexer.checkpoints < 1024);
    }
}

#[test]
fn f3c7_small_item_grammar_is_legacy_validated_before_acceptance() {
    for source in [
        "x={key():value(),**left|right,other:yes if ready else no}\n",
        "x={**(left if ready else right),key:(lambda x=leaf:x),**tail()}\n",
        "x={**child(),(key if ready else other):value,**(lambda:leaf)()}\n",
        "x={0:{1:one,**two},**child(one,two),2:(one,two)}\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c7_empty_single_and_trailing_comma_do_not_refund_first_item() {
    for source in [
        "x={}\n",
        "x={0:leaf}\n",
        "x={0:leaf,}\n",
        "x={**leaf}\n",
        "x={**leaf,}\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
    let deep = format!("leaf{}", ".a".repeat(24));
    for (item, shallow) in [
        (format!("0:{deep}"), "0:leaf"),
        (format!("**{deep}"), "**leaf"),
    ] {
        for comma in ["", ","] {
            retained(
                &format!("x={{{item}{comma}}}\n"),
                &format!("x={{{shallow}{comma}}}\n"),
            );
        }
    }
}

#[test]
fn f3c7_deep_first_full_key_value_or_unpack_stays_in_baseline() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for item in [
        format!("{deep}:leaf"),
        format!("0:{deep}"),
        format!("**{deep}"),
    ] {
        retained(
            &format!("x={}\n", dictionary(&item, 0, 129)),
            &format!("x={}\n", dictionary("0:leaf", 0, 129)),
        );
    }
}

#[test]
fn f3c7_deepest_item_first_middle_last_has_individual_peak_minus_one() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for position in [0, 64, 128] {
        for (item, shallow) in [
            (format!("{deep}:leaf"), "leaf:leaf"),
            (format!("0:{deep}"), "0:leaf"),
            (format!("**{deep}"), "**leaf"),
        ] {
            retained(
                &format!("x={}\n", dictionary(&item, position, 129)),
                &format!("x={}\n", dictionary(shallow, position, 129)),
            );
        }
    }
}

#[test]
fn f3c7_first_and_continuation_remain_conservative_not_symmetric() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for unpack in [false, true] {
        let make = |first: &str, later: &str| {
            if unpack {
                format!("x={{**{first},0:leaf,**{later},1:leaf}}\n")
            } else {
                format!("x={{0:{first},1:leaf,2:{later},3:leaf}}\n")
            }
        };
        let first = accepted(&make(&deep, "leaf"), ByteParseLimits::default());
        let later = accepted(&make("leaf", &deep), ByteParseLimits::default());
        let both = retained(&make(&deep, &deep), &make("leaf", "leaf"));
        // B includes the complete first item; no symmetric first-child refund.
        assert!(both.construction_entries_peak > first.construction_entries_peak);
        assert!(both.construction_entries_peak > later.construction_entries_peak);
    }
}

#[test]
fn f3c7_key_and_value_accumulate_as_one_whole_continuation_item() {
    let deep = format!("leaf{}", ".a".repeat(12));
    let make = |key: &str, value: &str| format!("x={{0:leaf,{key}:{value},1:leaf}}\n");
    let controls = [make(&deep, "leaf"), make("leaf", &deep)];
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
    let combined = make(&deep, &deep);
    let stats = accepted(&combined, ByteParseLimits::default());
    assert!(stats.construction_entries_peak > peak);
    resource(&combined, limits);
}

#[test]
fn f3c7_cached_first_key_deep_value_and_unpack_are_each_retained() {
    let deep = format!("leaf{}", ".a".repeat(12));
    let tail = vec!["0:leaf"; 32].join(",");
    for (source, shallow) in [
        (
            format!("x={{{deep}:{deep},{tail}}}\n"),
            format!("x={{leaf:leaf,{tail}}}\n"),
        ),
        (
            format!("x={{**{deep},{tail}}}\n"),
            format!("x={{**leaf,{tail}}}\n"),
        ),
        (
            format!("x={{{deep}:leaf,0:{deep},{tail}}}\n"),
            format!("x={{leaf:leaf,0:leaf,{tail}}}\n"),
        ),
    ] {
        retained(&source, &shallow);
    }
}

#[test]
fn f3c7_join_precedes_postfix_binary_and_later_dictionary() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for position in [0, 8, 16] {
        for (prefix, suffix) in [
            ("", ".a.a.a.a"),
            ("", "[index()][index()]"),
            ("(", ")(one,two)(last)"),
            ("(", ")+other+other+other"),
            ("(", ",{'later':leaf,**tail}).a.a"),
        ] {
            let make = |child: &str| {
                format!(
                    "x={prefix}{}{suffix}\n",
                    dictionary(&format!("0:{child}"), position, 17)
                )
            };
            retained(&make(&deep), &make("leaf"));
        }
    }
}

#[test]
fn f3c7_parent_argument_and_enclosing_statement_prefixes_are_not_erased() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let wide = dictionary("**child()", 8, 17);
    for (source, shallow) in [
        (
            format!("x={deep}({wide},last)\n"),
            format!("x=leaf({wide},last)\n"),
        ),
        (
            format!("x=outer({deep},{wide},last)\n"),
            format!("x=outer(leaf,{wide},last)\n"),
        ),
        (format!("x={deep}+{wide}\n"), format!("x=leaf+{wide}\n")),
        (
            format!("if {deep}:\n x={wide}\n pass\n"),
            format!("if leaf:\n x={wide}\n pass\n"),
        ),
        (
            format!("def f(a={deep}):\n x={wide}\n pass\n"),
            format!("def f(a=leaf):\n x={wide}\n pass\n"),
        ),
    ] {
        retained(&source, &shallow);
    }
}

#[test]
fn f3c7_seven_families_share_lifo_owner_in_decorated_case_body() {
    let make = |child: &str| {
        format!("match subject:\n case 0 if ready(one,two):\n  @decorate(one,two)\n  def inner(a=outer(lambda x=[one,{{0:leaf,1:{child},**tail}}],y=seed:x,last),b=seed):\n   child()\n   pass\n case 1:pass\n")
    };
    retained(&make(&format!("leaf{}", ".a".repeat(8))), &make("leaf"));
    accepted(&make("leaf"), ByteParseLimits::default());
}

#[test]
fn f3c7_true_first_and_continuation_attribute_depth_remains_limited() {
    let deep = format!("leaf{}", ".a".repeat(300));
    for position in [0, 8, 16] {
        for item in [
            format!("{deep}:leaf"),
            format!("0:{deep}"),
            format!("**{deep}"),
        ] {
            // Byte only: never send malicious depth through unlimited legacy parse.
            resource(
                &format!("x={}\n", dictionary(&item, position, 17)),
                ByteParseLimits::default(),
            );
        }
    }
    accepted("x={0:{1:leaf,**tail},**tail}\n", ByteParseLimits::default());
    let mut nested = "leaf".to_string();
    for _ in 0..48 {
        nested = format!("{{0:leaf,1:{nested},**tail}}");
    }
    resource(&format!("x={nested}\n"), ByteParseLimits::default());
}

#[test]
fn f3c7_eight_dictionary_sequence_composition_cycles_keep_real_path_limit() {
    let mut expression = "leaf".to_string();
    for cycle in 1..=8 {
        expression = format!("{{0:leaf,1:[one,({expression}){}],**tail}}", ".a".repeat(8));
        if cycle == 2 {
            accepted(&format!("x={expression}\n"), ByteParseLimits::default());
        }
    }
    resource(&format!("x={expression}\n"), ByteParseLimits::default());
}

#[test]
fn f3c7_missing_colon_value_comma_closer_and_relex_never_expose_ast() {
    for source in [
        "x={0:leaf,key value}\n",
        "x={0:leaf,key:}\n",
        "x={0:leaf key:value}\n",
        "x={0:leaf,**}\n",
        "x={0:leaf,**left if ready else right}\n",
        "x={0:leaf,key:value\ndef next():pass\n",
        "x={**leaf,**child(),\ndef next():pass\n",
    ] {
        let stats = rejected(source, ByteParseLimits::default());
        if source.contains("def next") {
            assert!(stats.relex_requests > 0);
            assert!(stats.relex_applied > 0);
        }
    }
}

#[test]
fn f3c7_value_pep701_version_and_syntax_channels_gate_joined_items() {
    let old = options().with_target_version(PythonVersion::PY311);
    for invalid in [false, true] {
        let source = format!(
            "x={{0:leaf,1:f\"{{\"value\"}}\",**tail{}}}\n",
            if invalid { ",2:" } else { "" }
        );
        if !invalid {
            accepted(&source, ByteParseLimits::default());
        }
        let text = parse_unchecked(&source, old.clone());
        assert_eq!(text.errors().is_empty(), !invalid);
        assert!(!text.unsupported_syntax_errors().is_empty());
        let ByteParseFailure::Rejected {
            errors,
            unsupported,
            stats,
        } = failure_with_options(source.as_bytes(), ByteParseLimits::default(), old.clone())
        else {
            panic!("version diagnostics must gate AST");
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
fn f3c7_bom_crlf_opaque_key_colon_value_unpack_comments_keep_source_identity() {
    let parts = [
        "\u{feff}x={0:leaf,\r\n key # ordinary ",
        "\r\n : # ordinary ",
        "\r\n value, ** # ordinary ",
        "\r\n child(),}\r\n",
    ];
    let control = parts.join("abc");
    accepted(&control, ByteParseLimits::default());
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
    for raw in [
        b"x={0:leaf,\xff:value}\n".as_slice(),
        b"x={0:leaf,key:\xff}\n",
        b"x={0:leaf,**\xff}\n",
    ] {
        assert!(matches!(
            failure(raw, ByteParseLimits::default()),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
    }
}

#[test]
fn f3c7_comprehensions_generators_types_mapping_patterns_and_or_stay_conservative() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    let clauses = " for item in source() if ready()".repeat(40);
    let types = (0..40)
        .map(|i| format!("T{i}:bound()"))
        .collect::<Vec<_>>()
        .join(",");
    let mapping = (0..80)
        .map(|i| format!("{i}:p{i}"))
        .collect::<Vec<_>>()
        .join(",");
    for source in [
        format!("x=[head(){clauses}]\n"),
        format!("x={{head(){clauses}}}\n"),
        format!("x=(head(){clauses})\n"),
        format!("x={{key():value(){clauses}}}\n"),
        format!("def f[{types}]():pass\n"),
        format!("match x:\n case {{{mapping}}}:pass\n"),
        format!("match x:\n case {}1:pass\n", "1|".repeat(300)),
        format!("match x:\n case ({}1)():pass\n", "1|".repeat(300)),
    ] {
        resource(&source, limits);
    }
}

#[test]
fn f3c7_one_shot_cancellation_sweeps_six_mixed_items_and_late_recovery() {
    let source = "with (manager({0:leaf,**child(),key:value,1:[one,two],2:(lambda x=seed:x),**tail})).attribute:\n pass\n";
    accepted(source, ByteParseLimits::default());
    let malformed = source.replace("**tail}", "**tail,3:}");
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
    accepted("x={0:leaf,**tail}\n", ByteParseLimits::default());
}

#[test]
fn f3c7_cumulative_work_storage_tokens_checkpoints_and_diagnostics_never_refund() {
    let source = format!(
        "with (manager({{{}}})).attribute:\n pass\n",
        vec!["0:child()"; 32].join(",")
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
    let invalid = format!("{source}x={{0:leaf,1:}}\nx={{**leaf,**}}\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    assert!(stats.parser_diagnostics > 0);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{source}x={{0:leaf,1:0xg}}\n");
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
fn f3c7_width_8_to_32_grows_cumulative_stats_not_retained_path() {
    let mut previous: Option<ParserStats> = None;
    for width in [8, 32] {
        let source = format!(
            "with (manager({{{}}})).attribute:\n pass\n",
            vec!["0:child()"; width].join(",")
        );
        let stats = accepted(&source, ByteParseLimits::default());
        if let Some(previous) = previous {
            assert!(stats.parser_work > previous.parser_work);
            assert!(stats.parser_working > previous.parser_working);
            assert!(stats.lexer.work > previous.lexer.work);
            assert!(stats.lexer.tokens > previous.lexer.tokens);
            assert!(stats.lexer.allocated > previous.lexer.allocated);
            // Plain dictionary items no longer trigger eager operator lookahead.
            // The enclosing speculative with-prefix still owns its checkpoints,
            // but increasing independent item width must not multiply them.
            assert!(stats.lexer.checkpoints > 0);
            assert_eq!(stats.lexer.checkpoints, previous.lexer.checkpoints);
            assert_eq!(stats.parser_depth_peak, previous.parser_depth_peak);
            assert_eq!(
                stats.construction_entries_peak,
                previous.construction_entries_peak
            );
        }
        previous = Some(stats);
    }
}
