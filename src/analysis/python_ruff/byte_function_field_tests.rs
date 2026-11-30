//! Synthetic F3c8 function-field witnesses, not CPython or compile parity.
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
    // Malicious-depth fixtures never use this unlimited legacy path.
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

fn calls(wraps: usize) -> String {
    format!("{}leaf{}", "child(".repeat(wraps), ")".repeat(wraps))
}

fn indent(source: &str) -> String {
    source.lines().map(|line| format!("    {line}\n")).collect()
}

fn function(prefix: &str, fields: [&str; 4]) -> String {
    let [header, default, returns, body] = fields;
    format!("{prefix}def f[T:{header}](a:annotation={default},/,*,b=seed)->{returns}:\n    x={body}\n    pass\n")
}

fn independent_fields(prefix: &str) {
    let deep = calls(10);
    let shallow = accepted(&function(prefix, ["leaf"; 4]), ByteParseLimits::default());
    let mut peaks = Vec::new();
    for field in 0..4 {
        let mut fields = ["leaf"; 4];
        fields[field] = &deep;
        peaks.push(
            accepted(&function(prefix, fields), ByteParseLimits::default())
                .construction_entries_peak,
        );
    }
    let combined = accepted(&function(prefix, [&deep; 4]), ByteParseLimits::default());
    assert_eq!(
        combined.construction_entries_peak,
        *peaks.iter().max().unwrap()
    );
    // Measured separate-field charges exceed the unchanged ceiling if added.
    // This is not a minimal AST-height or runtime stack measurement.
    assert!(
        shallow.construction_entries_peak
            + peaks
                .iter()
                .map(|peak| peak - shallow.construction_entries_peak)
                .sum::<usize>()
            > 256
    );
}

#[test]
fn f3c8_plain_function_fields_fit_unchanged_256_bound() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteParseLimits::default().parser_work, 200_000);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    assert_eq!(ByteLexerLimits::default().checkpoints, 1024);
    independent_fields("");
}

#[test]
fn f3c8_async_function_fields_match_complete_ast_and_tokens() {
    independent_fields("async ");
}

#[test]
fn f3c8_decorated_function_fields_match_complete_ast_and_tokens() {
    independent_fields("@decorate(one,two)\n");
}

#[test]
fn f3c8_decorated_async_fields_match_complete_ast_and_tokens() {
    independent_fields("@decorate(one,two)\nasync ");
}

#[test]
fn f3c8_parameters_return_and_body_are_independent_without_decorators() {
    let deep = calls(10);
    for keyword in ["def", "async def"] {
        let make = |default: &str, returns: &str, body: &str| {
            format!("{keyword} f(a:annotation={default},/,*args:leaf,b=seed,**kw:leaf)->{returns}:\n    return {body}\n")
        };
        let controls = [
            make(&deep, "leaf", "leaf"),
            make("leaf", &deep, "leaf"),
            make("leaf", "leaf", &deep),
        ];
        let peak = controls
            .iter()
            .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
            .max()
            .unwrap();
        let stats = accepted(&make(&deep, &deep, &deep), ByteParseLimits::default());
        assert_eq!(stats.construction_entries_peak, peak);
    }
}

#[test]
fn f3c8_three_decorators_handoff_does_not_fund_later_function_fields() {
    let deep = calls(10);
    let prefix = format!("@{deep}\n@{deep}\n@{deep}\n");
    for async_prefix in ["", "async "] {
        let combined = accepted(
            &function(&format!("{prefix}{async_prefix}"), [&deep; 4]),
            ByteParseLimits::default(),
        );
        let decorator = accepted(
            &function(&format!("{prefix}{async_prefix}"), ["leaf"; 4]),
            ByteParseLimits::default(),
        );
        let fields = accepted(
            &function(&format!("@leaf\n@leaf\n@leaf\n{async_prefix}"), [&deep; 4]),
            ByteParseLimits::default(),
        );
        assert_eq!(
            combined.construction_entries_peak,
            decorator
                .construction_entries_peak
                .max(fields.construction_entries_peak)
        );
    }
}

#[test]
fn f3c8_single_decorator_real_depth_fails_before_any_handoff() {
    for deep in [format!("leaf{}", ".a".repeat(300)), calls(30)] {
        for declaration in ["def f():pass", "async def f():pass", "class C:pass"] {
            resource(
                &format!("@{deep}\n@leaf\n{declaration}\n"),
                ByteParseLimits::default(),
            );
        }
    }
}

#[test]
fn f3c10_class_decorator_and_base_keep_independent_maxima_and_parent_join() {
    // Preserve the original overlarge-field rejection: it must fail before a
    // later class handoff could help, regardless of field independence.
    let overlarge = format!("leaf{}", ".a".repeat(140));
    resource(
        &format!("@{overlarge}\nclass C({overlarge}):pass\n"),
        ByteParseLimits::default(),
    );
    // Each field must first fit independently before testing max composition.
    let deep = format!("leaf{}", ".a".repeat(48));
    let peak = [
        format!("@{deep}\nclass C(leaf):pass\n"),
        format!("@leaf\nclass C({deep}):pass\n"),
    ]
    .iter()
    .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
    .max()
    .unwrap();
    let both = accepted(
        &format!("@{deep}\nclass C({deep}):pass\n"),
        ByteParseLimits::default(),
    );
    assert_eq!(both.construction_entries_peak, peak);
    // The completed declaration must rejoin before its parent's continuation.
    let make = |first: &str, later: &str| {
        format!("if ready:\n    @{first}\n    class C({first}):pass\nelse:\n    with manager({later}):pass\n")
    };
    let later = format!("leaf{}", ".a".repeat(24));
    let parent = retained(&make(&later, &later), &make("leaf", "leaf"));
    for source in [make(&later, "leaf"), make("leaf", &later)] {
        let control = accepted(&source, ByteParseLimits::default());
        assert!(parent.construction_entries_peak > control.construction_entries_peak);
    }
    // Nested functions keep their existing independent whole fields.
    accepted(
        &format!("class C(base):\n{}", indent(&function("", [&calls(8); 4]))),
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c10_confirmed_class_handoff_fits_independent_max_at_reduced_limit() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let make = |decorator: &str, base: &str| format!("@{decorator}\nclass C({base}):pass\n");
    let controls = [make(&deep, "leaf"), make("leaf", &deep)];
    let function_control = format!("@{deep}\ndef f(a={deep}):pass\n");
    let function_peak =
        accepted(&function_control, ByteParseLimits::default()).construction_entries_peak;
    let class_peak = controls
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let peak = class_peak.max(function_peak);
    let limits = ByteParseLimits {
        parser_depth: peak,
        ..ByteParseLimits::default()
    };
    for source in controls {
        accepted(&source, limits);
    }
    accepted(&function_control, limits);
    let both = accepted(&make(&deep, &deep), limits);
    assert_eq!(both.construction_entries_peak, class_peak);
    retained(&make(&deep, "leaf"), &make("leaf", "leaf"));
    retained(&make("leaf", &deep), &make("leaf", "leaf"));
    // Neither the class field join nor the outer decorator join erases the
    // maximum before the enclosing compound statement parses its else branch.
    let parent = |decorator: &str, base: &str, later: &str| {
        format!(
            "if ready:\n{}else:\n    with manager({later}):pass\n",
            indent(&make(decorator, base))
        )
    };
    let controls = [parent(&deep, &deep, "leaf"), parent("leaf", "leaf", &deep)];
    let peak = controls
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let both = retained(
        &parent(&deep, &deep, &deep),
        &parent("leaf", "leaf", "leaf"),
    );
    assert!(both.construction_entries_peak > peak);
    resource(
        &parent(&deep, &deep, &deep),
        ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c8_invalid_declaration_keeps_decorator_max_before_recursive_recovery() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for tail in [
        "x=VALUE\n",
        "async with VALUE:pass\n",
        "async class C(VALUE):pass\n",
    ] {
        let make = |decorator: &str, value: &str| {
            format!("@{decorator}\n{}", tail.replace("VALUE", value))
        };
        let controls = [make(&deep, "leaf"), make("leaf", &deep)];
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
        let both = rejected(&make(&deep, &deep), ByteParseLimits::default());
        assert!(both.construction_entries_peak > peak);
        resource(&make(&deep, &deep), limits);
    }
    rejected("@x=\ndef f():pass\n", ByteParseLimits::default());
}

#[test]
fn f3c8_each_largest_field_and_decorator_position_retains_individual_peak() {
    let deep = format!("leaf{}", ".a".repeat(32));
    for field in 0..4 {
        let mut fields = ["leaf"; 4];
        fields[field] = &deep;
        for position in [0, 1, 2] {
            let mut decorators = ["leaf"; 3];
            let prefix = format!("@{}\n", decorators.join("\n@"));
            retained(&function(&prefix, fields), &function(&prefix, ["leaf"; 4]));
            decorators[position] = &deep;
            retained(
                &function(&format!("@{}\n", decorators.join("\n@")), ["leaf"; 4]),
                &function(&prefix, ["leaf"; 4]),
            );
        }
    }
    for position in [0, 4, 8] {
        let make = |child: &str| {
            let types = (0..9)
                .map(|i| format!("T{i}:{}", if i == position { child } else { "leaf" }))
                .collect::<Vec<_>>()
                .join(",");
            let parameters = (0..9)
                .map(|i| format!("a{i}={}", if i == position { child } else { "leaf" }))
                .collect::<Vec<_>>()
                .join(",");
            let body = (0..9)
                .map(|i| format!("    x={}\n", if i == position { child } else { "leaf" }))
                .collect::<String>();
            format!("def f[{types}]({parameters})->{child}:\n{body}")
        };
        retained(&make(&deep), &make("leaf"));
    }
}

#[test]
fn f3c8_parameter_annotation_and_default_remain_one_whole_item() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for position in [0, 4, 8] {
        let make = |annotation: &str, default: &str| {
            let mut parameters = (0..9).map(|i| format!("a{i}=leaf")).collect::<Vec<_>>();
            parameters[position] = format!("a{position}:{annotation}={default}");
            format!("def f({})->leaf:pass\n", parameters.join(","))
        };
        let peak = [make(&deep, "leaf"), make("leaf", &deep)]
            .iter()
            .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
            .max()
            .unwrap();
        let combined = retained(&make(&deep, &deep), &make("leaf", "leaf"));
        assert!(combined.construction_entries_peak > peak);
        resource(
            &make(&deep, &deep),
            ByteParseLimits {
                parser_depth: peak,
                ..ByteParseLimits::default()
            },
        );
    }
}

#[test]
fn f3c8_header_and_empty_optional_return_never_erase_an_overlarge_field() {
    let deep = format!("leaf{}", ".a".repeat(300));
    for source in [
        format!("def f[T:{deep}]():pass\n"),
        format!("def f(a:{deep}=leaf):pass\n"),
        format!("def f(a=leaf)->{deep}:pass\n"),
        format!("def f():\n    x={deep}\n"),
    ] {
        resource(&source, ByteParseLimits::default());
    }
    let types = (0..40)
        .map(|i| format!("T{i}:bound()"))
        .collect::<Vec<_>>()
        .join(",");
    resource(
        &format!("def f[{types}]():pass\n"),
        ByteParseLimits {
            parser_depth: 64,
            ..ByteParseLimits::default()
        },
    );
    retained(
        &format!("def f[T:leaf{}]():pass\n", ".a".repeat(32)),
        "def f[T:leaf]():pass\n",
    );
    accepted(
        "def f():pass\nasync def g(a=leaf):pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c8_return_binary_or_and_real_nested_calls_have_no_internal_reset() {
    for expression in [format!("{}leaf", "leaf|".repeat(300)), calls(30)] {
        resource(
            &format!("def f()->{expression}:pass\n"),
            ByteParseLimits::default(),
        );
    }
    retained(
        &format!("def f()->{}leaf:pass\n", "leaf|".repeat(24)),
        "def f()->leaf:pass\n",
    );
    // Genuine 48-level recursive functions are byte-only, not legacy controls.
    let mut source = String::new();
    for depth in 0..48 {
        source.push_str(&format!("{}def f():\n", " ".repeat(depth)));
    }
    source.push_str(&format!("{}pass\n", " ".repeat(48)));
    resource(&source, ByteParseLimits::default());
}

#[test]
fn f3c8_body_compound_header_and_branches_remain_one_whole_phase() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let make = |header: &str, branch: &str| {
        format!("def f(a=leaf)->leaf:\n    if {header}:\n        pass\n    else:\n        with manager({branch}):pass\n    pass\n")
    };
    let peak = [make(&deep, "leaf"), make("leaf", &deep)]
        .iter()
        .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
        .max()
        .unwrap();
    let combined = retained(&make(&deep, &deep), &make("leaf", "leaf"));
    assert!(combined.construction_entries_peak > peak);
    resource(
        &make(&deep, &deep),
        ByteParseLimits {
            parser_depth: peak,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c8_nested_function_scopes_keep_the_independent_parent_compound_path() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let make = |header: &str, child: &str| {
        format!(
            "def outer(a=seed)->leaf:\n    if {header}:\n{}    else:pass\n",
            indent(&indent(&function("@decorate(one,two)\n", [child; 4])))
        )
    };
    let parent = accepted(&make(&deep, "leaf"), ByteParseLimits::default());
    let child = accepted(&make("leaf", &deep), ByteParseLimits::default());
    let both = retained(&make(&deep, &deep), &make("leaf", "leaf"));
    assert!(both.construction_entries_peak > parent.construction_entries_peak);
    assert!(both.construction_entries_peak > child.construction_entries_peak);
}

#[test]
fn f3c8_function_and_decorator_max_join_before_parent_else_continuation() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for field in 0..5 {
        let make = |first: &str, later: &str| {
            let mut fields = ["leaf"; 4];
            let prefix = if field == 4 {
                format!("@{first}\n")
            } else {
                String::new()
            };
            if field < 4 {
                fields[field] = first;
            }
            format!(
                "if ready:\n{}else:\n    with manager({later}):pass\n",
                indent(&function(&prefix, fields))
            )
        };
        let controls = [make(&deep, "leaf"), make("leaf", &deep)];
        let peak = controls
            .iter()
            .map(|source| accepted(source, ByteParseLimits::default()).construction_entries_peak)
            .max()
            .unwrap();
        let both = retained(&make(&deep, &deep), &make("leaf", "leaf"));
        assert!(both.construction_entries_peak > peak);
        resource(
            &make(&deep, &deep),
            ByteParseLimits {
                parser_depth: peak,
                ..ByteParseLimits::default()
            },
        );
    }
}

#[test]
fn f3c8_eight_families_share_lifo_owner_with_nested_small_functions() {
    let make = |child: &str| {
        format!("@decorate(one,two)\ndef outer[T:bound()](a=seed,b=tail)->result():\n    match subject:\n        case 0 if ready(one,two):\n            @decorate(one,two)\n            async def inner(a=outer(lambda x=[one,{{0:leaf,1:{child},**tail}}],y=seed:x,last),b=seed)->result():\n                child()\n                pass\n        case 1:pass\n    pass\n")
    };
    retained(&make(&format!("leaf{}", ".a".repeat(8))), &make("leaf"));
    accepted(&make("leaf"), ByteParseLimits::default());
}

#[test]
fn f3c8_width_8_to_32_grows_cumulative_stats_not_retained_depth() {
    let mut previous: Option<ParserStats> = None;
    for width in [8, 32] {
        let parameters = (0..width)
            .map(|i| format!("a{i}=leaf"))
            .collect::<Vec<_>>()
            .join(",");
        let args = vec!["child()"; width].join(",");
        let pairs = vec!["0:leaf"; width].join(",");
        let source = format!("{}def f({parameters})->leaf:\n    value=outer({args},[{args}],{{{pairs}}})\n    match subject:\n{}{}", "@decorate(one,two)\n".repeat(width), "        case 0:\n            with (manager(one)).attribute:pass\n".repeat(width), "    child()\n".repeat(width));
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
fn f3c8_cumulative_quotas_and_checkpoints_are_never_funded_by_fields() {
    let source = "@decorate(one,two)\ndef f[T:bound()](a=child(),b=seed)->result():\n    with (manager(one,two)).attribute:pass\n    pass\n";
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
    let invalid = format!("{source}def bad(a=):pass\ndef other()->:pass\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    assert!(stats.parser_diagnostics > 0);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{source}def bad(a=0xg):pass\n");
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
fn f3c8_faults_recovery_and_error_drop_preserve_large_earlier_maxima() {
    let deep = format!("leaf{}", ".a".repeat(32));
    for template in [
        "@decorate(one,two)\ndef f[T:VALUE](a=",
        "@decorate(one,two)\ndef f(a=VALUE)->",
        "@decorate(one,two)\ndef f()->VALUE:\n    x=",
        "@decorate(one,two)\ndef f():\n    x=VALUE\n    x=",
    ] {
        let prefix = template.replace("VALUE", &deep);
        assert!(matches!(
            failure(
                &[prefix.as_bytes(), b"\xff\n"].concat(),
                ByteParseLimits::default()
            ),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
        let source = format!("{prefix}\n");
        let stats = rejected(&source, ByteParseLimits::default());
        let limits = ByteParseLimits {
            parser_depth: stats.construction_entries_peak - 1,
            ..ByteParseLimits::default()
        };
        rejected(&format!("{}\n", template.replace("VALUE", "leaf")), limits);
        resource(&source, limits);
    }
    for field in 0..4 {
        let mut fields = ["leaf"; 4];
        fields[field] = &deep;
        let first = function("@decorate(one,two)\n", fields);
        let shallow = function("@decorate(one,two)\n", ["leaf"; 4]);
        for suffix in [
            "def bad(a=):pass\n",
            "def bad[T:]():pass\n",
            "def bad()->:pass\n",
            "def bad()\n    pass\n",
            "def bad():\n    x=call(one()\ndef next():pass\n",
            "@leaf\nx=\n",
            "@leaf\nasync with manager:pass\n",
            "@leaf\nasync class C:pass\n",
        ] {
            let source = format!("{first}{suffix}");
            let stats = rejected(&source, ByteParseLimits::default());
            if suffix.contains("def next") {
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
        // Source faults in every later phase must stay terminal on guard Drop.
        for suffix in [
            b"@\xff\ndef bad():pass\n".as_slice(),
            b"def bad[\xff]():pass\n",
            b"def bad(a=\xff):pass\n",
            b"def bad()->\xff:pass\n",
            b"def bad():\n    x=\xff\n",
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
}

#[test]
fn f3c8_header_type_defaults_version_and_syntax_channels_gate_ast() {
    for types in ["T=leaf", "*Ts=tuple", "**P=Params"] {
        for invalid in [false, true] {
            let source = format!(
                "@decorate(one)\ndef f[{types}](a=child())->result():\n    {}\n",
                if invalid { "x=" } else { "pass" }
            );
            let py313 = options().with_target_version(PythonVersion::PY313);
            let text313 = parse_unchecked(&source, py313.clone());
            assert!(text313.unsupported_syntax_errors().is_empty());
            assert_eq!(text313.errors().is_empty(), !invalid);
            if !invalid {
                let mut check = || false;
                let byte = parse_module_checked(
                    source.as_bytes(),
                    py313,
                    ByteParseLimits::default(),
                    &mut check,
                )
                .unwrap();
                let text313 = text313.try_into_module().unwrap();
                byte.with_module(|module, tokens| {
                    assert_eq!(module, text313.syntax());
                    assert_eq!(tokens, text313.tokens());
                });
            }
            let text = parse_unchecked(&source, options());
            assert_eq!(text.errors().is_empty(), !invalid);
            assert!(!text.unsupported_syntax_errors().is_empty());
            let ByteParseFailure::Rejected {
                errors,
                unsupported,
                stats,
            } = failure(source.as_bytes(), ByteParseLimits::default())
            else {
                panic!("version must gate AST")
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
}

#[test]
fn f3c8_bom_crlf_opaque_comments_in_every_field_keep_source_identity() {
    let parts = [
        "\u{feff}@(decorate # ordinary ",
        "\r\n)\r\ndef f[T: (bound # ordinary ",
        "\r\n)](a=(seed # ordinary ",
        "\r\n))->(result # ordinary ",
        "\r\n):\r\n    # ordinary ",
        "\r\n    return leaf\r\n",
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
            5
        );
    });
}

#[test]
fn f3c8_bounded_one_shot_cancellation_survives_all_field_and_fallback_drops() {
    let valid = "@d\ndef f[T:b](a=v)->r:pass\nclass C:pass\nasync def g():pass\n";
    accepted(valid, ByteParseLimits::default());
    let invalid = "@d\ndef f(a=v)->r:pass\n@d\nclass C:pass\n@d\nasync with m:pass\n";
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
    accepted("def f():pass\n", ByteParseLimits::default());
}
