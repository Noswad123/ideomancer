//! Synthetic F3c10 whole-class-field witnesses, not CPython or compile parity.
//! Closed phase placement, actual baselines and max-only Drop need source review;
//! these bounded public byte-API tests do not expose private phase misuse hooks.
//! The conditional four-wrapper envelope is not a stack, RSS or AST-height proof.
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

fn accepted_with_options(
    source: &str,
    limits: ByteParseLimits,
    parse_options: ParseOptions,
) -> ParserStats {
    assert!(source.len() <= 16384, "bounded debug-free differential");
    // Truly deep fixtures use only the checked byte path, never legacy parsing.
    let text = parse_unchecked(source, parse_options.clone())
        .try_into_module()
        .unwrap();
    assert!(text.errors().is_empty(), "{source}: {:?}", text.errors());
    assert!(text.unsupported_syntax_errors().is_empty());
    let mut check = || false;
    let byte = parse_module_checked(source.as_bytes(), parse_options, limits, &mut check)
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

fn accepted(source: &str, limits: ByteParseLimits) -> ParserStats {
    accepted_with_options(source, limits, options())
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
    assert!(source.len() <= 16384);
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

fn calls(count: usize) -> String {
    format!("{}leaf{}", "child(".repeat(count), ")".repeat(count))
}

fn deep() -> String {
    // Keep composed parent/child positives below the unchanged default ceiling;
    // derive their rejecting limits independently from each measured peak.
    format!("leaf{}", ".a".repeat(16))
}

fn indent(source: &str) -> String {
    source.lines().map(|line| format!("    {line}\n")).collect()
}

fn class(prefix: &str, fields: [&str; 3]) -> String {
    let [header, arguments, body] = fields;
    format!(
        "{prefix}class C[T:{header}]({arguments},metaclass=meta(leaf)):\n    x={body}\n    pass\n"
    )
}

fn independent_fields(prefix: &str) {
    for count in [10, 12, 14] {
        let child = calls(count);
        let mut peaks = [0; 3];
        for field in 0..3 {
            let mut fields = ["leaf"; 3];
            fields[field] = &child;
            peaks[field] = accepted(&class(prefix, fields), ByteParseLimits::default())
                .construction_entries_peak;
        }
        let combined = accepted(&class(prefix, [&child; 3]), ByteParseLimits::default());
        assert_eq!(
            combined.construction_entries_peak,
            *peaks.iter().max().unwrap()
        );
    }
}

#[test]
fn f3c10_plain_class_fields_use_independently_derived_maximum() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteParseLimits::default().parser_work, 200_000);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    assert_eq!(ByteLexerLimits::default().checkpoints, 1024);
    // Plain-Name calls inside fields already qualify under F3c9.
    independent_fields("");
}

#[test]
fn f3c10_decorated_class_fields_match_complete_ast_and_tokens() {
    independent_fields("@decorate(one,two)\n");
}

#[test]
fn f3c10_decorator_handoff_uses_actual_saved_baseline() {
    let child = calls(14);
    for count in [1, 3] {
        let prefix = format!("@{child}\n").repeat(count);
        let shallow_prefix = "@leaf\n".repeat(count);
        let decorator = accepted(&class(&prefix, ["leaf"; 3]), ByteParseLimits::default());
        let fields = accepted(
            &class(&shallow_prefix, [&child; 3]),
            ByteParseLimits::default(),
        );
        let combined = accepted(&class(&prefix, [&child; 3]), ByteParseLimits::default());
        assert_eq!(
            combined.construction_entries_peak,
            decorator
                .construction_entries_peak
                .max(fields.construction_entries_peak)
        );
    }
}

#[test]
fn f3c10_absent_header_and_optional_arguments_do_not_erase_baselines() {
    for prefix in ["", "@decorate(one,two)\n"] {
        for header in ["", "[T:leaf]"] {
            for arguments in ["", "()", "(leaf)"] {
                let make = |body: &str| {
                    format!("{prefix}class C{header}{arguments}:\n    x={body}\n    pass\n")
                };
                retained(&make(&deep()), &make("leaf"));
            }
        }
        for arguments in ["", "()"] {
            retained(
                &format!("{prefix}class C[T:{}]{arguments}:pass\n", deep()),
                &format!("{prefix}class C[T:leaf]{arguments}:pass\n"),
            );
        }
    }
    accepted("class A:pass\nclass B():pass\n", ByteParseLimits::default());
}

#[test]
fn f3c10_header_keeps_whole_type_parameter_list_and_defaults() {
    let child = deep();
    for defaults in [false, true] {
        let make = |first: &str, second: &str| {
            if defaults {
                format!("class C[T:{first}={second}]:pass\n")
            } else {
                format!("class C[T:{first},U:{second}]:pass\n")
            }
        };
        let parse_options = if defaults {
            options().with_target_version(PythonVersion::PY313)
        } else {
            options()
        };
        let peak = [make(&child, "leaf"), make("leaf", &child)]
            .iter()
            .map(|source| {
                accepted_with_options(source, ByteParseLimits::default(), parse_options.clone())
                    .construction_entries_peak
            })
            .max()
            .unwrap();
        let source = make(&child, &child);
        let both =
            accepted_with_options(&source, ByteParseLimits::default(), parse_options.clone());
        assert!(both.construction_entries_peak > peak);
        let limits = ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        };
        accepted_with_options(&make("leaf", "leaf"), limits, parse_options.clone());
        assert_eq!(
            failure_with_options(source.as_bytes(), limits, parse_options),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
    let types = (0..40)
        .map(|i| format!("T{i}:bound()"))
        .collect::<Vec<_>>()
        .join(",");
    resource(
        &format!("class C[{types}]:pass\n"),
        ByteParseLimits {
            parser_depth: 64,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c10_arguments_keep_old_base_keyword_sibling_forks() {
    let child = calls(14);
    let make = |base: &str, meta: &str| format!("class C({base},metaclass={meta}):pass\n");
    let peak = [make(&child, "leaf"), make("leaf", &child)]
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let combined = accepted(&make(&child, &child), ByteParseLimits::default());
    assert_eq!(combined.construction_entries_peak, peak);
    accepted(
        "class C(first(),*bases(),metaclass=meta(),**keywords()):pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c10_invalid_keyword_name_and_value_remain_one_charged_item() {
    let child = deep();
    let source = format!("class C({child}={child}):pass\n");
    let stats = rejected(&source, ByteParseLimits::default());
    let limits = ByteParseLimits {
        parser_depth: stats.construction_entries_peak - 1,
        ..ByteParseLimits::default()
    };
    accepted(&format!("class C(key={child}):pass\n"), limits);
    resource(&source, limits);
    rejected(
        "class C(inner()=value()):pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c10_generator_head_clauses_and_argument_validation_stay_whole() {
    let child = deep();
    let make = |head: &str, source: &str| {
        format!("class C({head} for item in {source} if ready()):pass\n")
    };
    let peak = [make(&child, "leaf"), make("leaf", &child)]
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let both = retained(&make(&child, &child), &make("leaf", "leaf"));
    assert!(both.construction_entries_peak > peak);
    resource(
        &make(&child, &child),
        ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        },
    );
    for source in [
        "class C(head() for item in source(),):pass\n",
        "class C(head() for item in source(),last):pass\n",
        "class C(first,head() for item in source()):pass\n",
        "class C(base:pass\n",
    ] {
        rejected(source, ByteParseLimits::default());
    }
    accepted(
        "class C((head() for item in source()),last):pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c10_duplicate_keywords_preserve_both_constructors_and_ast_only_modes() {
    let source = "@d\nclass C(base(),metaclass=first(),metaclass=second()):pass\n";
    for ast_only in [true, false] {
        let parse_options = options().with_ast_only(ast_only);
        let text = parse_unchecked(source, parse_options.clone());
        assert_eq!(text.errors().is_empty(), ast_only);
        assert!(text.unsupported_syntax_errors().is_empty());
        if ast_only {
            accepted_with_options(source, ByteParseLimits::default(), parse_options);
        } else {
            let ByteParseFailure::Rejected {
                errors,
                unsupported,
                ..
            } = failure_with_options(source.as_bytes(), ByteParseLimits::default(), parse_options)
            else {
                panic!("duplicate keyword must gate AST in non-AST-only mode")
            };
            assert_eq!(errors, text.errors());
            assert_eq!(unsupported, text.unsupported_syntax_errors());
        }
    }
    let default_options =
        ParseOptions::from(Mode::Module).with_target_version(PythonVersion::PY312);
    assert!(!parse_unchecked(source, default_options.clone())
        .errors()
        .is_empty());
    assert!(matches!(
        failure_with_options(
            source.as_bytes(),
            ByteParseLimits::default(),
            default_options
        ),
        ByteParseFailure::Rejected { .. }
    ));
}

#[test]
fn f3c10_type_defaults_syntax_and_version_channels_independently_gate_ast() {
    for types in ["T=leaf", "*Ts=tuple", "**P=Params"] {
        for invalid in [false, true] {
            let source = format!(
                "@d\nclass C[{types}](base()):\n    {}\n",
                if invalid { "x=" } else { "pass" }
            );
            for ast_only in [true, false] {
                let parse_options = options().with_ast_only(ast_only);
                let text = parse_unchecked(&source, parse_options.clone());
                assert_eq!(text.errors().is_empty(), !invalid);
                assert!(!text.unsupported_syntax_errors().is_empty());
                let ByteParseFailure::Rejected {
                    errors,
                    unsupported,
                    stats,
                } = failure_with_options(
                    source.as_bytes(),
                    ByteParseLimits::default(),
                    parse_options.clone(),
                )
                else {
                    panic!("version must gate AST")
                };
                assert_eq!(errors, text.errors());
                assert_eq!(unsupported, text.unsupported_syntax_errors());
                assert_eq!(stats.parse_invocations, 1);
                if !invalid {
                    accepted_with_options(
                        &source,
                        ByteParseLimits::default(),
                        parse_options.with_target_version(PythonVersion::PY313),
                    );
                }
            }
            resource(
                &source,
                ByteParseLimits {
                    parser_diagnostics: 0,
                    ..ByteParseLimits::default()
                },
            );
        }
    }
}

#[test]
fn f3c10_invalid_declarations_finish_without_reset_before_recursive_recovery() {
    let child = deep();
    for tail in [
        "x=VALUE\n",
        "async with VALUE:pass\n",
        "async class C(VALUE):pass\n",
    ] {
        let make = |decorator: &str, value: &str| {
            format!("@{decorator}\n{}", tail.replace("VALUE", value))
        };
        let controls = [make(&child, "leaf"), make("leaf", &child)];
        let peak = controls
            .iter()
            .map(|source| rejected(source, ByteParseLimits::default()).construction_entries_peak)
            .max()
            .unwrap();
        let limits = ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        };
        for source in controls {
            rejected(&source, limits);
        }
        let both = rejected(&make(&child, &child), ByteParseLimits::default());
        assert!(both.construction_entries_peak > peak);
        resource(&make(&child, &child), limits);
    }
    for source in [
        "async class C:pass\n",
        "@d\nasync class C:pass\n",
        "@d\nx=leaf\ndef recovered():pass\n",
        "@d\nfrom module import name\ndef recovered():pass\n",
        "@d\nasync with manager:pass\ndef recovered():pass\n",
        "@d\nwith manager:pass\ndef recovered():pass\n",
    ] {
        rejected(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c10_real_single_field_and_nested_class_depth_is_byte_only_resource_limited() {
    let child = format!("leaf{}", ".a".repeat(300));
    for source in [
        format!("class C[T:{child}]:pass\n"),
        format!("@{child}\nclass C:pass\n"),
        format!("class C:\n    x={child}\n"),
        format!("class C({child}):pass\n"),
    ] {
        resource(&source, ByteParseLimits::default());
    }
    let mut source = String::new();
    for depth in 0..48 {
        source.push_str(&format!("{}class C:\n", " ".repeat(depth)));
    }
    source.push_str(&format!("{}pass\n", " ".repeat(48)));
    resource(&source, ByteParseLimits::default());
    accepted(
        "class Outer:\n    class Inner:\n        pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c10_largest_header_arguments_body_and_decorator_positions_keep_peak() {
    let child = deep();
    for field in 0..4 {
        for position in [0, 1, 2] {
            let make = |value: &str| {
                let mut decorators = ["leaf"; 3];
                let mut bounds = ["leaf"; 3];
                let mut arguments = ["leaf"; 3];
                let mut body = ["leaf"; 3];
                match field {
                    0 => bounds[position] = value,
                    1 => arguments[position] = value,
                    2 => body[position] = value,
                    _ => decorators[position] = value,
                }
                format!(
                    "@{}\nclass C[T:{},U:{},V:{}]({},metaclass=meta):\n{}",
                    decorators.join("\n@"),
                    bounds[0],
                    bounds[1],
                    bounds[2],
                    arguments.join(","),
                    body.map(|expr| format!("    x={expr}\n")).join("")
                )
            };
            retained(&make(&child), &make("leaf"));
        }
    }
}

#[test]
fn f3c10_entire_body_includes_compound_headers_and_all_branches() {
    let child = deep();
    let make = |header: &str, branch: &str| {
        format!("class C[T:leaf](leaf):\n    if {header}:\n        pass\n    else:\n        with manager({branch}):pass\n    pass\n")
    };
    let peak = [make(&child, "leaf"), make("leaf", &child)]
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let both = retained(&make(&child, &child), &make("leaf", "leaf"));
    assert!(both.construction_entries_peak > peak);
    resource(
        &make(&child, &child),
        ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c10_nested_classes_join_inner_children_without_erasing_parent_path() {
    let child = deep();
    let make = |parent: &str, inner: &str| {
        format!("def outer(a=seed)->leaf:\n    class Outer[T:bound()](base()):\n        if {parent}:\n{}        else:pass\n", indent(&indent(&indent(&class("@decorate(one,two)\n", [inner; 3])))))
    };
    let parent = accepted(&make(&child, "leaf"), ByteParseLimits::default());
    let inner = accepted(&make("leaf", &child), ByteParseLimits::default());
    let both = retained(&make(&child, &child), &make("leaf", "leaf"));
    assert!(both.construction_entries_peak > parent.construction_entries_peak);
    assert!(both.construction_entries_peak > inner.construction_entries_peak);
    let nested = class("@d\n", [&calls(10); 3]);
    accepted(
        &format!("def outer(a={})->leaf:\n{}", calls(10), indent(&nested)),
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c10_class_and_decorator_max_join_before_outer_else_continuation() {
    let child = deep();
    for field in 0..4 {
        let make = |first: &str, later: &str| {
            let mut fields = ["leaf"; 3];
            let prefix = if field == 3 {
                format!("@{first}\n")
            } else {
                String::new()
            };
            if field < 3 {
                fields[field] = first;
            }
            format!(
                "if ready:\n{}else:\n    with manager({later}):pass\n",
                indent(&class(&prefix, fields))
            )
        };
        let peak = [make(&child, "leaf"), make("leaf", &child)]
            .iter()
            .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
            .max()
            .unwrap();
        let both = retained(&make(&child, &child), &make("leaf", "leaf"));
        assert!(both.construction_entries_peak > peak);
        resource(
            &make(&child, &child),
            ByteParseLimits {
                parser_depth: peak,
                ..ByteParseLimits::default()
            },
        );
    }
}

#[test]
fn f3c10_saved_arguments_survive_body_and_parent_function_compound_continuation() {
    // The ambiguous with-prefix is parsed speculatively too; keep the positive
    // bounded without refunding that work or the saved class-field maximum.
    let child = deep();
    let later_child = format!("leaf{}", ".a".repeat(8));
    for field in 0..4 {
        let make = |first: &str, later: &str| {
            let mut fields = ["leaf"; 3];
            let prefix = if field == 3 {
                format!("@{first}\n")
            } else {
                String::new()
            };
            if field < 3 {
                fields[field] = first;
            }
            format!("def outer(a=seed)->leaf:\n    while ready:\n{}    else:\n        with (manager({later})).attribute:pass\n    pass\n", indent(&indent(&class(&prefix, fields))))
        };
        let peak = [make(&child, "leaf"), make("leaf", &later_child)]
            .iter()
            .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
            .max()
            .unwrap();
        let both = retained(&make(&child, &later_child), &make("leaf", "leaf"));
        assert!(both.construction_entries_peak > peak);
        resource(
            &make(&child, &later_child),
            ByteParseLimits {
                parser_depth: peak,
                ..ByteParseLimits::default()
            },
        );
    }
}

#[test]
fn f3c10_all_ten_families_share_lifo_owner_with_modest_nested_fields() {
    let make = |child: &str| {
        format!("@decorate(one,two)\ndef outer[T:bound()](a=seed,b=tail)->result():\n    match subject:\n        case 0 if ready(one,two):\n            @decorate(one,two)\n            class C[U:bound()](base(),metaclass=meta()):\n                async def inner(a=outer(lambda x=[one,{{0:leaf,1:child({child}),**tail}}],y=seed:x,last),b=seed)->result():\n                    child(leaf)\n                    pass\n        case 1:pass\n    pass\n")
    };
    accepted(&make("leaf"), ByteParseLimits::default());
    retained(&make(&format!("leaf{}", ".a".repeat(8))), &make("leaf"));
}

#[test]
fn f3c10_comprehensions_type_lists_and_mapping_or_precharges_remain_excluded() {
    let mapping = (0..80)
        .map(|i| format!("{i}:p{i}"))
        .collect::<Vec<_>>()
        .join(",");
    for source in [
        format!(
            "class C:\n    x=[head(){}]\n",
            " for item in source()".repeat(40)
        ),
        format!(
            "class C:\n    match subject:\n        case {}1:pass\n",
            "1|".repeat(300)
        ),
        format!(
            "class C:\n    match subject:\n        case ({}1)():pass\n",
            "1|".repeat(300)
        ),
        format!("class C:\n    match subject:\n        case {{{mapping}}}:pass\n"),
    ] {
        resource(
            &source,
            ByteParseLimits {
                parser_depth: 64,
                ..ByteParseLimits::default()
            },
        );
    }
    rejected(
        "class C:\n    match subject:\n        case (1|2)():pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c10_width_grows_cumulative_work_storage_tokens_and_checkpoints() {
    let mut previous: Option<ParserStats> = None;
    for width in [8, 32] {
        let arguments = ["child(leaf)"; 32][..width].join(",");
        let body = "    with (manager(one)).attribute:pass\n".repeat(width);
        let source = format!(
            "{}class C({arguments}):\n{body}",
            "@decorate(one,two)\n".repeat(width)
        );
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
fn f3c10_fields_never_fund_cumulative_quotas_or_diagnostics() {
    let source = "@decorate(one,two)\nclass C[T:bound()](base(),metaclass=meta()):\n    with (manager(one,two)).attribute:pass\n    pass\n";
    let stats = accepted(source, ByteParseLimits::default());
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
        resource(source, limits);
    }
    let invalid = format!("{source}class Bad(key=):pass\ndef other()->:pass\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    assert!(stats.parser_diagnostics > 0);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{source}class Bad(0xg):pass\n");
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
fn f3c10_faults_relex_and_late_errors_preserve_saved_field_maxima() {
    let child = deep();
    for field in 0..4 {
        let mut fields = ["leaf"; 3];
        let prefix = if field == 3 {
            format!("@{child}\n")
        } else {
            "@d\n".to_owned()
        };
        if field < 3 {
            fields[field] = &child;
        }
        let first = class(&prefix, fields);
        let shallow = class("@d\n", ["leaf"; 3]);
        for suffix in [
            "class Bad[T:]:pass\n",
            "class Bad(key=):pass\n",
            "class Bad\n    pass\n",
            "class Bad:\n    x=call(one()\ndef recovered():pass\n",
            "@d\nasync class Bad:pass\n",
            "def bad(a=):pass\n",
        ] {
            let source = format!("{first}{suffix}");
            let stats = rejected(&source, ByteParseLimits::default());
            if suffix.contains("def recovered") {
                assert!(stats.relex_requests > 0);
                assert!(stats.relex_applied > 0);
            }
            let limits = ByteParseLimits {
                parser_depth: stats.construction_entries_peak - 1,
                ..ByteParseLimits::default()
            };
            rejected(&format!("{shallow}{suffix}"), limits);
            resource(&source, limits);
        }
        for suffix in [
            b"@\xff\nclass Bad:pass\n".as_slice(),
            b"class Bad[T:\xff]:pass\n",
            b"class Bad(\xff):pass\n",
            b"class Bad:\n    x=\xff\n",
        ] {
            assert!(matches!(
                failure(
                    &[first.as_bytes(), suffix].concat(),
                    ByteParseLimits::default()
                ),
                ByteParseFailure::Input(ByteLexFailure::Source(_))
            ));
        }
    }
    for template in [
        "@VALUE\nclass C[T:",
        "class C[T:VALUE](",
        "class C(VALUE):\n    x=",
        "class C:\n    x=VALUE\n    x=",
    ] {
        let source = format!("{}\n", template.replace("VALUE", &child));
        let stats = rejected(&source, ByteParseLimits::default());
        let limits = ByteParseLimits {
            parser_depth: stats.construction_entries_peak - 1,
            ..ByteParseLimits::default()
        };
        rejected(&format!("{}\n", template.replace("VALUE", "leaf")), limits);
        resource(&source, limits);
    }
}

#[test]
fn f3c10_bom_crlf_opaque_comments_keep_original_identity_and_views() {
    let parts = [
        "\u{feff}@(decorate # ordinary ",
        "\r\n)\r\nclass C[T:(bound # ordinary ",
        "\r\n)]((base # ordinary ",
        "\r\n),metaclass=(meta # ordinary ",
        "\r\n)):\r\n    # ordinary ",
        "\r\n    x=leaf\r\n",
    ];
    let control = parts.join("abc");
    accepted(&control, ByteParseLimits::default());
    let mut raw = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        if index != 0 {
            raw.extend_from_slice(b"\xff\xc0\xaf");
        }
        raw.extend_from_slice(part.as_bytes());
    }
    let text = parse_unchecked(&control, options())
        .try_into_module()
        .unwrap();
    let mut check = || false;
    let mut byte =
        parse_module_checked(&raw, options(), ByteParseLimits::default(), &mut check).unwrap();
    assert!(std::ptr::eq(byte.original_bytes(), raw.as_slice()));
    let mut names = Vec::new();
    let mut callbacks = 0;
    byte.with_module(|module, tokens| {
        callbacks += 1;
        assert_eq!(module, text.syntax());
        assert_eq!(tokens, text.tokens());
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind() == TokenKind::Comment)
                .count(),
            5
        );
        names.extend(
            tokens
                .iter()
                .filter(|token| token.kind() == TokenKind::Name)
                .map(|token| token.as_tuple().1),
        );
    });
    assert_eq!(callbacks, 1);
    assert!(!names.is_empty());
    for range in names {
        let original = &raw[range.start().to_usize()..range.end().to_usize()];
        let view = byte.source_text(range).unwrap();
        assert_eq!(view.as_bytes(), original);
        assert_eq!(view.as_ptr(), original.as_ptr());
    }
    for source in [
        b"class C[T:\xff]:pass\n".as_slice(),
        b"class C(base,metaclass=\xff):pass\n",
        b"class C:\n    x=\xff\n",
    ] {
        assert!(matches!(
            failure(source, ByteParseLimits::default()),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
    }
}

#[test]
fn f3c10_one_shot_cancellation_survives_mixed_class_function_and_error_drops() {
    let valid = "@d\nclass C[T:b](base,metaclass=m):\n    def f(a=v)->r:pass\n@d\nasync def g():pass\nclass Empty():pass\n";
    let invalid = "@d\nclass C[T:b](base):\n    def f(a=v)->r:pass\n@d\nasync class Bad:pass\nclass Last(key=):pass\n";
    accepted(valid, ByteParseLimits::default());
    rejected(invalid, ByteParseLimits::default());
    for source in [valid, invalid] {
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
            let mut callbacks = 0;
            if threshold <= total {
                match result {
                    Err(error) => assert_eq!(
                        error,
                        ByteParseFailure::Input(ByteLexFailure::Cancelled),
                        "lost one-shot cancellation {threshold}/{total}"
                    ),
                    Ok(module) => {
                        module.with_module(|_, _| callbacks += 1);
                        panic!("cancelled parse exposed {callbacks} callbacks");
                    }
                }
                assert_eq!(callbacks, 0);
            } else if source == valid {
                result.unwrap().with_module(|_, _| callbacks += 1);
                assert_eq!(callbacks, 1);
            } else {
                assert!(matches!(result, Err(ByteParseFailure::Rejected { .. })));
                assert_eq!(callbacks, 0);
            }
        }
    }
    accepted("class Fresh:pass\n", ByteParseLimits::default());
}
