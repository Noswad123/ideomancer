//! Synthetic F3c3 byte-API regressions, not independent CPython or fact parity.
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
    calls: usize,
}

impl<'a> Visitor<'a> for Shape {
    fn visit_expr(&mut self, expr: &'a ast::Expr) {
        self.depth += 1;
        self.height = self.height.max(self.depth);
        self.calls += usize::from(matches!(expr, ast::Expr::Call(_)));
        visitor::walk_expr(self, expr);
        self.depth -= 1;
    }
}

fn accepted(source: &str, limits: ByteParseLimits) -> ParserStats {
    assert!(source.len() <= 8192, "bounded, debug-free synthetic source");
    let text = parse_unchecked(source, options())
        .try_into_module()
        .unwrap();
    assert!(text.errors().is_empty(), "{:?}", text.errors());
    assert!(text.unsupported_syntax_errors().is_empty());
    let mut check = || false;
    let byte = parse_module_checked(source.as_bytes(), options(), limits, &mut check).unwrap();
    let mut callbacks = 0;
    byte.with_module(|module, tokens| {
        callbacks += 1;
        assert_eq!(module, text.syntax(), "complete AST for {source}");
        assert_eq!(tokens, text.tokens(), "complete token kinds/ranges/flags");
        let mut shape = Shape::default();
        shape.visit_body(&module.body);
        // Conditional on four wrappers per entry, not a new hard-height proof.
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
    assert!(source.len() <= 8192);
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
        panic!("expected diagnostic rejection without an AST: {source}");
    };
    assert!(!errors.is_empty());
    assert_eq!(stats.parse_invocations, 1);
    stats
}

fn below_peak(stats: ParserStats) -> ByteParseLimits {
    ByteParseLimits {
        parser_depth: stats.construction_entries_peak.checked_sub(1).unwrap(),
        ..ByteParseLimits::default()
    }
}

fn retained(source: &str, shallow: &str) -> ParserStats {
    let stats = accepted(source, ByteParseLimits::default());
    let limits = below_peak(stats);
    accepted(shallow, limits);
    resource(source, limits);
    stats
}

fn decorators(child: &str, position: usize) -> String {
    (0..17)
        .map(|i| format!("@{}\n", if i == position { child } else { "leaf" }))
        .collect()
}

#[test]
fn f3c3_wide_simple_and_call_decorators_match_full_ast_and_tokens() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    for width in [129, 200] {
        for decorator in ["@decorate\n", "@decorate(one(),two())\n"] {
            for definition in ["def f():pass\n", "async def f():pass\n", "class C:pass\n"] {
                let source = format!("{}{definition}", decorator.repeat(width));
                let stats = accepted(&source, ByteParseLimits::default());
                assert!(stats.construction_entries_peak < 256);
            }
        }
    }
}

#[test]
fn f3c3_deepest_decorator_first_middle_last_preserves_maximum() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let shallow = format!("{}def f():pass\n", decorators("leaf", 0));
    let mut peak = None;
    for position in [0, 8, 16] {
        let source = format!("{}def f():pass\n", decorators(&deep, position));
        let stats = retained(&source, &shallow);
        if let Some(peak) = peak {
            assert_eq!(stats.construction_entries_peak, peak);
        }
        peak = Some(stats.construction_entries_peak);
    }
}

#[test]
fn f3c8_decorator_and_signature_parameters_have_independent_maxima() {
    // Keep the decorator larger than either independently parsed signature.
    let deep = format!("leaf{}", ".a".repeat(64));
    for definition in [
        "def f(a: annotation.a.a.a.a=default.a.a.a.a,/,*,b=tail()):pass\n",
        "async def f(a=outer(lambda x=one(),y=two(): x,last()),**kw):pass\n",
    ] {
        let shallow = format!("{}{definition}", decorators("leaf", 0));
        for position in [0, 8, 16] {
            let prefix = decorators(&deep, position);
            let stats = retained(&format!("{prefix}{definition}"), &shallow);
            let before = accepted(
                &format!("{prefix}def f():pass\n"),
                ByteParseLimits::default(),
            );
            let remainder = accepted(&shallow, ByteParseLimits::default());
            // F3c8 forks the complete decorator list from the function remainder.
            assert_eq!(
                stats.construction_entries_peak,
                before
                    .construction_entries_peak
                    .max(remainder.construction_entries_peak)
            );
        }
    }
}

#[test]
fn f3c8_decorator_maximum_is_independent_of_function_return_and_body() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for definition in [
        "def f() -> result.a.a.a.a.a.a.a.a:pass\n",
        "async def f():\n    result.a.a.a.a.a.a.a.a\n",
        "def f() -> annotation():\n    result.a.a.a.a.a.a.a.a\n",
    ] {
        let shallow = format!("{}{definition}", decorators("leaf", 0));
        for position in [0, 8, 16] {
            let prefix = decorators(&deep, position);
            let stats = retained(&format!("{prefix}{definition}"), &shallow);
            let before = accepted(
                &format!("{prefix}def f():pass\n"),
                ByteParseLimits::default(),
            );
            let remainder = accepted(&shallow, ByteParseLimits::default());
            // Whole function fields are independent; saved decorator depth survives.
            assert_eq!(
                stats.construction_entries_peak,
                before
                    .construction_entries_peak
                    .max(remainder.construction_entries_peak)
            );
        }
    }
}

#[test]
fn f3c8_function_type_bounds_are_independent_but_class_fields_stay_conservative() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for definition in [
        "def f[T: bound.a.a.a.a.a.a.a.a]():pass\n",
        "class C[T: bound.a.a.a.a.a.a.a.a]:pass\n",
        "class C(base.a.a.a.a.a.a.a.a):pass\n",
        "class C(metaclass=meta.a.a.a.a.a.a.a.a):pass\n",
        "class C:\n    result.a.a.a.a.a.a.a.a\n",
    ] {
        let shallow = format!("{}{definition}", decorators("leaf", 0));
        for position in [0, 8, 16] {
            let prefix = decorators(&deep, position);
            let stats = retained(&format!("{prefix}{definition}"), &shallow);
            let baseline = if definition.starts_with("def ") {
                "def f():pass\n"
            } else {
                "class C:pass\n"
            };
            let before = accepted(&format!("{prefix}{baseline}"), ByteParseLimits::default());
            if definition.starts_with("def ") {
                let remainder = accepted(&shallow, ByteParseLimits::default());
                // Only confirmed functions gain the outer decorator-field fork.
                assert_eq!(
                    stats.construction_entries_peak,
                    before
                        .construction_entries_peak
                        .max(remainder.construction_entries_peak)
                );
            } else {
                assert!(stats.construction_entries_peak > before.construction_entries_peak);
            }
        }
    }
}

#[test]
fn f3c3_deep_decorator_callee_is_not_erased_by_wide_arguments() {
    let args = vec!["child()"; 129].join(",");
    let source = format!("@callee{}({args})\n@last\ndef f():pass\n", ".a".repeat(24));
    let shallow = format!("@callee({args})\n@last\ndef f():pass\n");
    retained(&source, &shallow);
    resource(
        &format!("@callee{}({args})\n@last\ndef f():pass\n", ".a".repeat(300)),
        ByteParseLimits::default(),
    );
    let args = vec!["child()"; 40].join(",");
    let mut callee = "leaf".to_string();
    for _ in 0..4 {
        callee = format!("({callee}.a.a.a.a.a)({args})");
    }
    retained(
        &format!("@{callee}\n@last\ndef f():pass\n"),
        &format!("@leaf({args})\n@last\ndef f():pass\n"),
    );
    for _ in 0..4 {
        callee = format!("({callee}.a.a.a.a.a)({args})");
    }
    resource(
        &format!("@{callee}\n@last\ndef f():pass\n"),
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c3_decorator_calls_and_lambda_parameters_share_checked_lifo_owner() {
    for source in [
        "@outer(one(),lambda x=inner(two(),three()),y=lambda z=last(): z: x,four())\n@tail()\ndef f(a=call(lambda b=leaf(),c=other(): b)):pass\n",
        "@(lambda a=outer(lambda b=inner(one(),two()),c=last(): b),d=tail(): body(a))(first(),last())\n@final\nasync def f(a: note()=value()):pass\n",
        "@outer(first(),lambda a=inner(lambda b=leaf(),c=other(): b,last()),d=tail(): body(a),last())\n@done\nclass C(base(),metaclass=meta()):pass\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c8_nested_decorated_function_body_is_independent_of_outer_decorators() {
    // The independent nested body must not dominate the deep/shallow control.
    let deep = format!("leaf{}", ".a".repeat(64));
    let make = |outer: &str| {
        format!(
            "@{outer}\n@last\ndef f(a=one()):\n    @inner(lambda x=two(),y=three(): x)\n    @tail\n    def g(b=four()):\n        result.a.a.a.a.a.a.a.a\n"
        )
    };
    let stats = retained(&make(&deep), &make("leaf"));
    let header = accepted(
        &format!("@{deep}\n@last\ndef f(a=one()):pass\n"),
        ByteParseLimits::default(),
    );
    let body = accepted(&make("leaf"), ByteParseLimits::default());
    // The nested function lives in the independent outer body field, rather
    // than adding its construction path to the completed outer decorators.
    assert_eq!(
        stats.construction_entries_peak,
        header
            .construction_entries_peak
            .max(body.construction_entries_peak)
    );
    let deep = format!("leaf{}", ".a".repeat(24));
    let make = |decorator: &str, later: &str| {
        format!("if ready:\n    @{decorator}\n    def f():pass\nelse:\n    x={later}\n")
    };
    let before = accepted(&make(&deep, "leaf"), ByteParseLimits::default());
    let both = retained(&make(&deep, &deep), &make("leaf", &deep));
    // The outer decorator maximum rejoins after the function returns, before
    // the enclosing compound statement continues into its later branch.
    assert!(both.construction_entries_peak > before.construction_entries_peak);
}

#[test]
fn f3c3_deep_attributes_and_mixed_reductions_before_and_after_still_reject() {
    resource(
        &format!("@value{}\n@last\ndef f():pass\n", ".a".repeat(300)),
        ByteParseLimits::default(),
    );
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    for expression in [
        format!("value{}{}", ".a".repeat(40), "+value".repeat(32)),
        format!(
            "((value{}){}){}",
            ".a".repeat(24),
            ".a".repeat(24),
            ".a".repeat(24)
        ),
    ] {
        for source in [
            format!("@({expression})\n@last\ndef f():pass\n"),
            format!("@first\n@({expression})\ndef f():pass\n"),
            format!("{expression}\n@first\ndef f():pass\n"),
            format!("@first\ndef f():\n    {expression}\n"),
        ] {
            resource(&source, limits);
        }
    }
}

#[test]
fn f3c3_discarded_decorator_recovery_cannot_bypass_construction_accounting() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let source = format!("{}x=value.a.a.a.a.a.a.a.a\n", decorators(&deep, 0));
    let shallow = format!("{}x=value.a.a.a.a.a.a.a.a\n", decorators("leaf", 0));
    let stats = rejected(&source, ByteParseLimits::default());
    let limits = below_peak(stats);
    rejected(&shallow, limits);
    resource(&source, limits);
    // Recovery drops the list, so final-AST-only validation would miss this path.
    resource(
        &format!("@leaf{}\n@last\nx=1\n", ".a".repeat(300)),
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c3_whole_decorator_errors_newline_closer_and_eof_gate_ast() {
    let prefix = "@decorate(one(),two())\n".repeat(129);
    // Each item includes expression validation, reserve/push and newline handling.
    for tail in [
        "@*items\ndef f():pass\n",
        "@\ndef f():pass\n",
        "@leaf def f():pass\n",
        "@call(one()\ndef f():pass\n",
        "@leaf\n",
        "@",
        "",
        "x=1\n",
        "@call(one() two())\ndef f():pass\n",
    ] {
        rejected(&format!("{prefix}{tail}"), ByteParseLimits::default());
    }
    let invalid = [prefix.as_bytes(), b"@\xff\ndef f():pass\n"].concat();
    assert!(matches!(
        failure(&invalid, ByteParseLimits::default()),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
    let stats = rejected(
        &format!("{prefix}@call(one()\ndef f():pass\n"),
        ByteParseLimits::default(),
    );
    assert!(stats.relex_requests > 0);
    assert!(stats.relex_applied > 0);
}

#[test]
fn f3c3_pre_py39_relaxed_decorators_gate_only_version_channel() {
    for expression in ["buttons[0].connect", "foo().bar()", "(lambda x=one(): x)"] {
        let source = format!("@first\n@{expression}\n@last\ndef f():pass\n");
        accepted(&source, ByteParseLimits::default());
        let old_options = options().with_target_version(PythonVersion::PY38);
        let legacy = parse_unchecked(&source, old_options.clone());
        assert!(legacy.errors().is_empty());
        assert!(!legacy.unsupported_syntax_errors().is_empty());
        let ByteParseFailure::Rejected {
            errors,
            unsupported,
            stats,
        } = failure_with_options(source.as_bytes(), ByteParseLimits::default(), old_options)
        else {
            panic!("relaxed decorator must gate the validated callback on PY38");
        };
        assert_eq!(errors, legacy.errors());
        assert_eq!(unsupported, legacy.unsupported_syntax_errors());
        assert_eq!(stats.parse_invocations, 1);
    }
    let source = "@buttons.clicked.connect(one(),key=two())\n@plain\ndef f():pass\n";
    for ast_only in [false, true] {
        let old_options = options()
            .with_target_version(PythonVersion::PY38)
            .with_ast_only(ast_only);
        let legacy = parse_unchecked(source, old_options.clone())
            .try_into_module()
            .unwrap();
        assert!(legacy.errors().is_empty());
        assert!(legacy.unsupported_syntax_errors().is_empty());
        let mut check = || false;
        let byte = parse_module_checked(
            source.as_bytes(),
            old_options,
            ByteParseLimits::default(),
            &mut check,
        )
        .unwrap();
        byte.with_module(|module, tokens| {
            assert_eq!(module, legacy.syntax());
            assert_eq!(tokens, legacy.tokens());
        });
    }
}

#[test]
fn f3c3_or_recovery_precharges_survive_before_and_after_decorators() {
    for pattern in [
        format!("{}1", "1|".repeat(300)),
        format!("({}1)()", "1|".repeat(300)),
    ] {
        let statement = format!("match x:\n case {pattern}:pass\n");
        for source in [
            format!("{statement}@decorate\ndef f():pass\n"),
            format!("@decorate\ndef f():pass\n{statement}"),
        ] {
            resource(&source, ByteParseLimits::default());
        }
    }
    rejected(
        "@decorate\ndef f():pass\nmatch x:\n case (1|2)():pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c7_unaudited_type_parameters_comprehensions_and_flat_patterns_stay_conservative() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    let types = (0..40)
        .map(|i| format!("T{i}: bound()"))
        .collect::<Vec<_>>()
        .join(",");
    let clauses = (0..20)
        .map(|i| format!(" for item{i} in source()"))
        .collect::<String>();
    for source in [
        format!("@decorate\ndef f[{types}]():pass\n"),
        format!("@decorate({{key():child(){clauses}}})\ndef f():pass\n"),
        format!("@decorate([child(){clauses}])\ndef f():pass\n"),
        format!("@decorate({{child(){clauses}}})\ndef f():pass\n"),
        format!(
            "@decorate\ndef f():\n    match x:\n        case [{}]:child()\n",
            vec!["1"; 300].join(",")
        ),
    ] {
        resource(&source, limits);
    }
}

#[test]
fn f3c3_bom_crlf_and_opaque_parenthesized_comments_retain_original_bytes() {
    let prefix = format!("\u{feff}{}@(decorate(\r\n", "@leaf\r\n".repeat(129));
    let suffix = b"\r\nchild(),other()))\r\n@last\r\nasync def f():pass\r\n";
    let source = [prefix.as_bytes(), b"# ordinary \xff\xc0\xaf", suffix].concat();
    let mut check = || false;
    let module =
        parse_module_checked(&source, options(), ByteParseLimits::default(), &mut check).unwrap();
    assert!(std::ptr::eq(module.original_bytes(), source.as_slice()));
    module.with_module(|module, tokens| {
        let mut shape = Shape::default();
        shape.visit_body(&module.body);
        assert_eq!(shape.calls, 3);
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind() == TokenKind::Comment)
                .count(),
            1
        );
    });
    let invalid = [prefix.as_bytes(), b"\xff", suffix].concat();
    assert!(matches!(
        failure(&invalid, ByteParseLimits::default()),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
}

#[test]
fn f3c3_one_shot_cancellation_covers_decorator_joins_and_body_with_rewinds() {
    let source = b"@one\n@outer(first(),last())\n@(lambda x=inner(two(),three()),y=tail(): x)\n@four()\n@five\n@six()\ndef f(a=call(lambda b=leaf(),c=other(): b),d=end()):\n    with (manager(one(),two())).attribute:\n        pass\n";
    let polls = Cell::new(0);
    let mut count = || {
        polls.set(polls.get() + 1);
        false
    };
    let module =
        parse_module_checked(source, options(), ByteParseLimits::default(), &mut count).unwrap();
    assert!(module.stats().lexer.checkpoints > 0);
    let total = polls.get();
    drop(module);
    assert!(
        (2..15000).contains(&total),
        "bounded poll schedule: {total}"
    );
    for threshold in 1..=total {
        let calls = Cell::new(0);
        let mut check = || {
            calls.set(calls.get() + 1);
            calls.get() == threshold
        };
        assert!(
            matches!(
                parse_module_checked(source, options(), ByteParseLimits::default(), &mut check),
                Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
            ),
            "one-shot cancellation lost at {threshold}/{total}"
        );
    }
}

#[test]
fn f3c3_wide_decorators_do_not_reset_cumulative_resource_quotas() {
    let source = format!(
        "{}def f():\n    with (manager(one(),two())).attribute:\n        pass\n",
        "@decorate(one(),two())\n".repeat(64)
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
    accepted("@one\n@two()\ndef f():pass\n", ByteParseLimits::default());
}

#[test]
fn f3c3_whole_decorator_version_newline_and_lexer_diagnostic_budgets_stay_enforced() {
    let prefix = "@decorate(one(),two())\n".repeat(64);
    for tail in ["@one def f():pass\n", "def f(*a,*b,**c,**d):pass\n"] {
        let source = format!("{prefix}{tail}");
        let stats = rejected(&source, ByteParseLimits::default());
        assert!(stats.parser_diagnostics > 0);
        resource(
            &source,
            ByteParseLimits {
                parser_diagnostics: stats.parser_diagnostics - 1,
                ..ByteParseLimits::default()
            },
        );
    }
    let source = format!("{prefix}@buttons[0].connect\ndef f():pass\n");
    let error = failure_with_options(
        source.as_bytes(),
        ByteParseLimits {
            parser_diagnostics: 0,
            ..ByteParseLimits::default()
        },
        options().with_target_version(PythonVersion::PY38),
    );
    assert_eq!(
        error,
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
    );
    let lexical = format!("{prefix}@call(0xg)\ndef f():pass\n");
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
fn f3c3_width_16_to_64_grows_cumulative_stats_not_maximum_path() {
    let mut previous: Option<ParserStats> = None;
    for width in [16, 64] {
        let source = format!(
            "{}def f(a=one(),b=two()):\n    with (manager(one(),two())).attribute:\n        pass\n",
            "@decorate(one(),two())\n".repeat(width)
        );
        let stats = accepted(&source, ByteParseLimits::default());
        if let Some(previous) = previous {
            assert!(stats.parser_work > previous.parser_work);
            assert!(stats.parser_working > previous.parser_working);
            assert!(stats.lexer.work > previous.lexer.work);
            assert!(stats.lexer.tokens > previous.lexer.tokens);
            assert!(stats.lexer.allocated > previous.lexer.allocated);
            assert!(stats.lexer.checkpoints >= previous.lexer.checkpoints);
            assert_eq!(stats.parser_depth_peak, previous.parser_depth_peak);
            assert_eq!(
                stats.construction_entries_peak,
                previous.construction_entries_peak
            );
        }
        assert!(stats.lexer.checkpoints > 0);
        assert!(stats.parser_depth_peak <= 256);
        assert!(stats.construction_entries_peak <= 256);
        previous = Some(stats);
    }
}

#[test]
fn f3c3_bounded_nested_decorator_recursion_rejects_without_legacy_deep_parse() {
    let mut expression = "leaf".to_string();
    for _ in 0..32 {
        expression = format!("call(lambda a={expression}: a)");
    }
    // Do not run the unbounded text parser on this recursive rejection control.
    resource(
        &format!("@{expression}\n@last\ndef f():pass\n"),
        ByteParseLimits {
            parser_depth: 64,
            ..ByteParseLimits::default()
        },
    );
}
