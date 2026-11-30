//! Synthetic F3c9 first-postfix plain-Name call witnesses, not CPython parity.
//! Private phase placement, checked D+2, and unchanged Drop require source review;
//! these ordinary byte-API tests do not expose or simulate internal phases.
use std::cell::Cell;

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, DebugText, PythonVersion};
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
    assert!(std::ptr::eq(byte.original_bytes(), source.as_bytes()));
    let mut callbacks = 0;
    byte.with_module(|module, tokens| {
        callbacks += 1;
        assert_eq!(module, text.syntax(), "complete AST and vector order");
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
    let text = parse_unchecked(source, options());
    assert!(!text.errors().is_empty(), "malformed control: {source}");
    let ByteParseFailure::Rejected {
        errors,
        unsupported,
        stats,
    } = failure(source.as_bytes(), limits)
    else {
        panic!("expected diagnostics without AST: {source}");
    };
    assert_eq!(errors, text.errors());
    assert_eq!(unsupported, text.unsupported_syntax_errors());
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

fn calls(receiver: &str, count: usize) -> String {
    format!(
        "{}leaf{}",
        format!("{receiver}(").repeat(count),
        ")".repeat(count)
    )
}

fn deep() -> String {
    format!("leaf{}", ".a".repeat(24))
}

#[test]
fn f3c9_nested_plain_name_calls_fit_unchanged_256_bound() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteParseLimits::default().parser_work, 200_000);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    assert_eq!(ByteLexerLimits::default().checkpoints, 1024);
    for count in [14, 16, 18, 20] {
        let stats = accepted(
            &format!("x={}\n", calls("child", count)),
            ByteParseLimits::default(),
        );
        assert!(stats.construction_entries_peak < 256);
    }
}

#[test]
fn f3c9_true_recursive_call_depth_is_still_byte_only_resource_limited() {
    for count in [30, 48] {
        resource(
            &format!("x={}\n", calls("child", count)),
            ByteParseLimits::default(),
        );
    }
    accepted("x=child(child(leaf))\n", ByteParseLimits::default());
}

#[test]
fn f3c10_nested_name_calls_fit_dotted_decorators_and_independent_class_fields() {
    let chain = format!(
        "{}receiver.include_router(router(),prefix='/item'){}",
        "child(".repeat(14),
        ")".repeat(14)
    );
    accepted(
        &format!("@api.route('/entry',methods=['get'],tags={chain})\ndef owner():pass\n"),
        ByteParseLimits::default(),
    );
    // F3c10 separates whole class header and arguments, retaining each maximum.
    let header = accepted(
        &format!("class Owner[T:{chain}]:pass\n"),
        ByteParseLimits::default(),
    );
    let arguments = accepted(
        &format!("class Owner({chain}):pass\n"),
        ByteParseLimits::default(),
    );
    let combined = accepted(
        &format!("class Owner[T:{chain}]({chain}):pass\n"),
        ByteParseLimits::default(),
    );
    assert_eq!(
        combined.construction_entries_peak,
        header
            .construction_entries_peak
            .max(arguments.construction_entries_peak)
    );
    for (source, shallow) in [
        (
            format!("class Owner[T:{chain}](leaf):pass\n"),
            "class Owner[T:leaf](leaf):pass\n",
        ),
        (
            format!("class Owner[T:leaf]({chain}):pass\n"),
            "class Owner[T:leaf](leaf):pass\n",
        ),
    ] {
        retained(&source, shallow);
    }
}

#[test]
fn f3c9_dotted_and_grouped_nested_controls_have_individual_limits() {
    let direct = format!("x={}\n", calls("child", 6));
    let direct_stats = accepted(&direct, ByteParseLimits::default());
    for receiver in ["obj.child", "(child)"] {
        let source = format!("x={}\n", calls(receiver, 6));
        let stats = retained(&source, &format!("x={receiver}(leaf)\n"));
        assert!(stats.construction_entries_peak > direct_stats.construction_entries_peak);
        accepted(
            &direct,
            ByteParseLimits {
                parser_depth: stats.construction_entries_peak - 1,
                ..ByteParseLimits::default()
            },
        );
    }
    // Find the dotted control's actual default-bound failure, not a guessed 18.
    let mut first_failure = None;
    for count in 1..=30 {
        let source = format!("x={}\n", calls("obj.child", count));
        let mut check = || false;
        match parse_module_checked(
            source.as_bytes(),
            options(),
            ByteParseLimits::default(),
            &mut check,
        ) {
            Ok(module) => assert_eq!(module.stats().parse_invocations, 1),
            Err(error) => {
                assert_eq!(
                    error,
                    ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                );
                first_failure = Some(count);
                break;
            }
        };
    }
    assert!(first_failure.is_some());
}

#[test]
fn f3c9_excluded_receivers_keep_complete_first_argument_path() {
    for receiver in [
        "(child)",
        "obj.child",
        "items[index]",
        "child()",
        "child().a[index]",
    ] {
        retained(
            &format!("x={receiver}({})\n", deep()),
            &format!("x={receiver}(leaf)\n"),
        );
    }
    // Descendant plain-Name calls can qualify even in an excluded receiver's args.
    for receiver in ["(child)", "obj.child", "items[index]", "child()"] {
        accepted(
            &format!("x={receiver}({})\n", calls("inner", 6)),
            ByteParseLimits::default(),
        );
    }
}

#[test]
fn f3c9_soft_keywords_and_recovered_hard_keywords_are_not_original_name() {
    // Raw lexer provenance is Match/Case/Type; the parser's output tokens later
    // reclassify these valid expression identifiers as Name.
    for (name, kind) in [
        ("match", TokenKind::Match),
        ("case", TokenKind::Case),
        ("type", TokenKind::Type),
    ] {
        let source = format!("x={name}(leaf)\n");
        let mut raw = ruff_python_parser::lexer::lex(&source, Mode::Module);
        assert!(std::iter::from_fn(|| Some(raw.next_token()))
            .take(8)
            .any(|token| token == kind));
        retained(&format!("x={name}({})\n", deep()), &source);
        accepted(
            &format!("x={name}({})\n", calls("inner", 4)),
            ByteParseLimits::default(),
        );
    }
    for source in ["x=else(leaf)\n", "x=class(leaf)\n", "x=(leaf) else(leaf)\n"] {
        rejected(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c9_bare_name_non_name_and_grouped_atoms_never_gain_generic_reset() {
    for atom in ["child", "(child)", "(123)", "None", "[leaf]", "{0:leaf}"] {
        retained(
            &format!("x={atom}{}\n", ".a".repeat(24)),
            &format!("x={atom}.a\n"),
        );
    }
    for source in [
        format!("x=(leaf{})(leaf)\n", ".a".repeat(300)),
        format!("x=(child)({})\n", calls("obj.inner", 30)),
    ] {
        resource(&source, ByteParseLimits::default());
    }
}

#[test]
fn f3c9_first_call_keeps_binary_parent_and_cached_receiver_prefixes() {
    let child = calls("child", 4);
    for (source, shallow) in [
        (
            format!("x={}+{child}\n", deep()),
            format!("x=leaf+{child}\n"),
        ),
        (
            format!("x={}({child},last)\n", deep()),
            format!("x=leaf({child},last)\n"),
        ),
        (
            format!("x=items[{}]({child})\n", deep()),
            format!("x=items[leaf]({child})\n"),
        ),
        (
            format!("x=outer({}, {child},last)\n", deep()),
            format!("x=outer(leaf,{child},last)\n"),
        ),
    ] {
        retained(&source, &shallow);
    }
}

#[test]
fn f3c9_first_call_joins_before_every_later_postfix_adoption() {
    for suffix in [".a.a.a.a", "[index][index]", "(last)", ".a[index](last)"] {
        retained(
            &format!("x=child({}){suffix}\n", deep()),
            &format!("x=child(leaf){suffix}\n"),
        );
    }
    for receiver in ["child()", "child().a[index]"] {
        retained(
            &format!("x={receiver}({})\n", deep()),
            &format!("x={receiver}(leaf)\n"),
        );
    }
    for between in ["", ".a[index]"] {
        let make = |first: &str, second: &str| format!("x=child({first}){between}({second})\n");
        let peak = [make(&deep(), "leaf"), make("leaf", &deep())]
            .iter()
            .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
            .max()
            .unwrap();
        let both = retained(&make(&deep(), &deep()), &make("leaf", "leaf"));
        assert!(both.construction_entries_peak > peak);
        resource(
            &make(&deep(), &deep()),
            ByteParseLimits {
                parser_depth: peak,
                ..ByteParseLimits::default()
            },
        );
    }
}

#[test]
fn f3c9_empty_first_call_cannot_reuse_reset_in_long_postfix_chains() {
    for suffix in ["()", ".a", "[index]"] {
        for prefix in ["child", "child()"] {
            resource(
                &format!("x={prefix}{}\n", suffix.repeat(300)),
                ByteParseLimits::default(),
            );
        }
        resource(
            &format!("x=child{}(leaf)\n", suffix.repeat(300)),
            ByteParseLimits::default(),
        );
    }
    accepted("x=child()().a[index](leaf)\n", ByteParseLimits::default());
}

#[test]
fn f3c9_join_precedes_binary_grouping_and_parent_argument_continuations() {
    for (prefix, suffix) in [
        ("", "+other+other+other"),
        ("(", ")"),
        ("[", ",last].a"),
        ("outer(", ",last)"),
        ("(", ",last)[index]"),
    ] {
        retained(
            &format!("x={prefix}child({}){suffix}\n", deep()),
            &format!("x={prefix}child(leaf){suffix}\n"),
        );
    }
}

#[test]
fn f3c9_join_keeps_header_and_while_body_whole_paths() {
    for template in [
        "if child(VALUE):\n with manager(tail):pass\n",
        "while child(VALUE):\n with manager(tail):pass\n",
        "while ready:\n x=child(VALUE).a\n pass\n",
        "def f(a=child(VALUE))->leaf:\n pass\n",
        "def f()->child(VALUE):\n pass\n",
    ] {
        retained(
            &template.replace("VALUE", &deep()),
            &template.replace("VALUE", "leaf"),
        );
    }
    let make =
        |header: &str, body: &str| format!("while child({header}):\n with manager({body}):pass\n");
    let peak = [make(&deep(), "leaf"), make("leaf", &deep())]
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let both = retained(&make(&deep(), &deep()), &make("leaf", "leaf"));
    assert!(both.construction_entries_peak > peak);
    resource(
        &make(&deep(), &deep()),
        ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c9_rich_whole_arguments_keep_order_and_largest_position() {
    for source in [
        "x=child(first(),*items(),key=value(),**mapping())\n",
        "x=child(head() for item in source() if ready())\n",
        "x=child(first(),(head() for item in source()),last())\n",
        "x=child((lambda x=seed,y=tail:x),a if ready else b,key=(a:=inner()))\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
    for position in [0, 4, 8] {
        let make = |child: &str| {
            let mut items = ["leaf"; 9];
            items[position] = child;
            format!("x=outer({})\n", items.join(","))
        };
        retained(&make(&format!("child({})", deep())), &make("child(leaf)"));
    }
}

#[test]
fn f3c9_keyword_name_and_value_remain_one_charged_item() {
    let source = format!("x=child({0}={0})\n", deep());
    let stats = rejected(&source, ByteParseLimits::default());
    let limits = ByteParseLimits {
        parser_depth: stats.construction_entries_peak - 1,
        ..ByteParseLimits::default()
    };
    accepted(&format!("x=child(key={})\n", deep()), limits);
    resource(&source, limits);
    rejected("x=child(inner()=value())\n", ByteParseLimits::default());
}

#[test]
fn f3c9_generator_head_and_clauses_remain_one_charged_argument() {
    let source = format!("x=child({0} for item in {0} if ready())\n", deep());
    let stats = retained(&source, "x=child(leaf for item in leaf if ready())\n");
    let limits = ByteParseLimits {
        parser_depth: stats.construction_entries_peak - 1,
        ..ByteParseLimits::default()
    };
    accepted(&format!("x=child({})\n", deep()), limits);
}

#[test]
fn f3c9_parameter_annotation_and_default_stay_indivisible() {
    let make = |annotation: &str, default: &str| {
        format!("def f(a:{annotation}={default})->child(leaf):pass\n")
    };
    let peak = [make(&deep(), "leaf"), make("leaf", &deep())]
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let both = retained(&make(&deep(), &deep()), &make("leaf", "leaf"));
    assert!(both.construction_entries_peak > peak);
    resource(
        &make(&deep(), &deep()),
        ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c9_all_nine_families_nest_with_lifo_owner_and_valid_grammar() {
    let make = |value: &str| {
        format!("@decorate(one,two)\ndef outer[T:bound()](a=seed,b=tail)->result():\n match subject:\n  case 0 if ready(one,two):\n   @decorate(one,two)\n   async def inner(a=outer(lambda x=[one,{{0:leaf,1:child({value}),**tail}}],y=seed:x,last),b=seed)->result():\n    child(leaf)\n    pass\n  case 1:pass\n pass\n")
    };
    accepted(&make("leaf"), ByteParseLimits::default());
    retained(&make(&format!("leaf{}", ".a".repeat(8))), &make("leaf"));
}

#[test]
fn f3c9_or_recovery_and_generic_regions_keep_precharges() {
    for source in [
        format!("match child(leaf):\n case {}1:pass\n", "1|".repeat(300)),
        format!("match child(leaf):\n case ({}1)():pass\n", "1|".repeat(300)),
        format!("x=child([head(){}])\n", " for item in source()".repeat(40)),
    ] {
        resource(&source, ByteParseLimits::default());
    }
    rejected(
        "match child(leaf):\n case (1|2)():pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c9_width_8_to_32_grows_cumulative_stats_not_retained_path() {
    let mut previous: Option<ParserStats> = None;
    for width in [8, 32] {
        let args = vec!["inner(child(leaf)).a[index]"; width].join(",");
        // Real ambiguous-with checkpoints grow too, without changing arg shapes.
        let body = " with (manager(leaf)).attribute:pass\n".repeat(width);
        let source = format!("with (manager({args})).attribute:\n{body}");
        let stats = accepted(&source, ByteParseLimits::default());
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
fn f3c9_cumulative_quotas_tokens_checkpoints_and_diagnostics_never_refund() {
    let source = format!(
        "with (manager({})).attribute:\n pass\n",
        ["inner(child(leaf))"; 8].join(",")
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
    let invalid = format!("{source}x=child(key=)\nx=child(one two)\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    assert!(stats.parser_diagnostics > 0);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{source}x=child(0xg)\n");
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
fn f3c9_one_shot_cancel_sweeps_six_calls_first_join_and_late_postfix_error() {
    let valid = "x=child(child(child(child(child(child(leaf)))))).a[index](tail)\n";
    accepted(valid, ByteParseLimits::default());
    let invalid = valid.replace("[index]", "[index,:");
    rejected(&invalid, ByteParseLimits::default());
    for source in [valid, invalid.as_str()] {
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
        assert_eq!(result.is_ok(), source == valid);
        drop(result);
        let total = polls.get();
        assert!((5..8000).contains(&total), "bounded actual polls: {total}");
        for threshold in 1..=total + 1 {
            let polls = Cell::new(0);
            let mut check = || {
                polls.set(polls.get() + 1);
                polls.get() == threshold
            };
            let result = parse_module_checked(
                source.as_bytes(),
                options(),
                ByteParseLimits::default(),
                &mut check,
            );
            if threshold <= total {
                assert!(
                    matches!(
                        result,
                        Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
                    ),
                    "lost one-shot cancellation {threshold}/{total}"
                );
            } else {
                assert_eq!(result.is_ok(), source == valid);
                if source != valid {
                    assert!(matches!(result, Err(ByteParseFailure::Rejected { .. })));
                }
            }
        }
    }
}

#[test]
fn f3c9_malformed_arguments_relex_source_faults_and_late_drops_gate_ast() {
    for source in [
        "x=child(one two)\n",
        "x=child(inner(leaf)\ndef next():pass\n",
        "x=child(head() for item in source(),last)\n",
        "x=child(key=)\n",
        "x=child(leaf).\n",
    ] {
        let stats = rejected(source, ByteParseLimits::default());
        if source.contains("def next") {
            assert!(stats.relex_requests > 0);
            assert!(stats.relex_applied > 0);
        }
    }
    for suffix in [")(", ").a[", ",key=", ")\nx="] {
        let source = format!("x=child({}{suffix}\n", deep());
        let shallow = format!("x=child(leaf{suffix}\n");
        let stats = rejected(&source, ByteParseLimits::default());
        let limits = ByteParseLimits {
            parser_depth: stats.construction_entries_peak - 1,
            ..ByteParseLimits::default()
        };
        rejected(&shallow, limits);
        resource(&source, limits);
    }
    for prefix in [
        "x=child(",
        "x=child(leaf,",
        "x=child(leaf).a[",
        "x=child(leaf)\nx=",
    ] {
        assert!(matches!(
            failure(
                &[prefix.as_bytes(), b"\xff\n"].concat(),
                ByteParseLimits::default()
            ),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
    }
    accepted("x=child(leaf)\n", ByteParseLimits::default());
}

#[test]
fn f3c9_syntax_and_unsupported_version_both_gate_joined_call_ast() {
    for invalid in [false, true] {
        let source = format!(
            "def f[T=child(leaf)](a=child(leaf))->child(leaf):\n {}\n",
            if invalid { "x=child(key=)" } else { "pass" }
        );
        let text = parse_unchecked(&source, options());
        assert_eq!(text.errors().is_empty(), !invalid);
        assert!(!text.unsupported_syntax_errors().is_empty());
        let ByteParseFailure::Rejected {
            errors,
            unsupported,
            stats,
        } = failure(source.as_bytes(), ByteParseLimits::default())
        else {
            panic!("version must gate AST");
        };
        assert_eq!(errors, text.errors());
        assert_eq!(unsupported, text.unsupported_syntax_errors());
        assert_eq!(stats.parse_invocations, 1);
        resource(
            &source,
            ByteParseLimits {
                parser_diagnostics: 0,
                ..ByteParseLimits::default()
            },
        );
    }
}

#[test]
fn f3c9_bom_crlf_opaque_argument_comments_preserve_original_offsets() {
    let parts = [
        "\u{feff}x=child( # ordinary ",
        "\r\n inner(leaf),key=child( # ordinary ",
        "\r\n leaf))\r\n",
    ];
    let control = parts.join("abc");
    accepted(&control, ByteParseLimits::default());
    let raw = [
        parts[0].as_bytes(),
        b"\xff\xc0\xaf",
        parts[1].as_bytes(),
        b"\xff\xc0\xaf",
        parts[2].as_bytes(),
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
            2
        );
    });
    for raw in [b"x=child(\xff)\n".as_slice(), b"x=child(leaf).\xff\n"] {
        assert!(matches!(
            failure(raw, ByteParseLimits::default()),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
    }
}

#[test]
fn f3c9_fstring_calls_keep_source_backed_debug_identity_and_text_views() {
    accepted(
        "x=f'{child(inner(leaf))!r:{width(leaf)}}'\n",
        ByteParseLimits::default(),
    );
    #[derive(Default)]
    struct DebugRanges(Vec<ast::DebugSourceRanges>);
    impl<'a> Visitor<'a> for DebugRanges {
        fn visit_interpolated_string_element(
            &mut self,
            element: &'a ast::InterpolatedStringElement,
        ) {
            if let ast::InterpolatedStringElement::Interpolation(value) = element {
                if let Some(debug) = &value.debug_text {
                    let DebugText::Source(spans) = debug else {
                        panic!("byte debug must be source backed");
                    };
                    self.0.push(spans.clone());
                }
            }
            visitor::walk_interpolated_string_element(self, element);
        }
    }
    // No full AST equality against legacy DebugText::Text/debug constants.
    let source = b"\xef\xbb\xbfx=f'{ child(inner(leaf)) =!r}'\r\n";
    let mut check = || false;
    let mut byte =
        parse_module_checked(source, options(), ByteParseLimits::default(), &mut check).unwrap();
    assert!(std::ptr::eq(byte.original_bytes(), source.as_slice()));
    let mut ranges = DebugRanges::default();
    byte.with_module(|module, _| ranges.visit_body(&module.body));
    assert_eq!(ranges.0.len(), 1);
    let spans = &ranges.0[0];
    assert_eq!(spans.owner(), byte.source_id());
    let parts = byte.debug_bytes(spans).unwrap();
    assert_eq!(parts.expression, b"child(inner(leaf))");
    for (range, bytes) in [
        (spans.leading(), parts.leading),
        (spans.expression(), parts.expression),
        (spans.trailing(), parts.trailing),
    ] {
        let original = &source[range.start().to_usize()..range.end().to_usize()];
        assert_eq!(bytes, original);
        assert_eq!(bytes.as_ptr(), original.as_ptr());
    }
    let view = byte.source_text(spans.expression()).unwrap();
    assert_eq!(view, "child(inner(leaf))");
    assert_eq!(
        view.as_ptr(),
        source[spans.expression().start().to_usize()..].as_ptr()
    );
}
