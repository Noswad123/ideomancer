//! Synthetic F3c2 byte-parser regressions, not CPython or production admission.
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
        // Conditional on the parser's four-wrappers-per-entry proof, not RSS.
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

fn parameters(width: usize, default: bool) -> String {
    (0..width)
        .map(|i| {
            if default {
                format!("p{i}=child()")
            } else {
                format!("p{i}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn positioned(child: &str, position: usize, annotation: bool) -> String {
    (0..17)
        .map(|i| {
            let value = if i == position { child } else { "leaf" };
            if annotation {
                format!("p{i}:{value}")
            } else {
                format!("p{i}={value}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn f3c2_wide_function_and_lambda_parameters_match_full_text_ast_and_tokens() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    for width in [129, 300] {
        for default in [false, true] {
            let source = format!("def f({}):pass\n", parameters(width, default));
            let stats = accepted(&source, ByteParseLimits::default());
            assert!(stats.construction_entries_peak < 256);
        }
    }
    accepted(
        &format!("x=lambda {}: body()\n", parameters(129, true)),
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c2_empty_single_all_five_groups_and_duplicate_names_keep_syntax_policy() {
    for source in [
        "def f():pass\n",
        "def f(a):pass\n",
        "def f(a: note()=value()):pass\n",
        "def f(a: ann()=one(),/,b: ann()=two(),*args: ann(),c: ann()=three(),**kw: ann()):pass\n",
        "def f(a,/,b,*,c: ann()=value(),**kw: ann()):pass\n",
        "x=lambda: body()\n",
        "x=lambda a: a\n",
        "x=lambda a=one(),/,b=two(),*args,c=three(),**kw: body()\n",
        // AST-only parsing does not introduce compiler-level duplicate-name checks.
        "def f(a,a):pass\n",
        "x=lambda a,a: a\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c2_nested_call_and_parameter_scopes_share_lifo_ownership() {
    for source in [
        "def f(a=outer(one(),lambda x=inner(two(),three()),y=lambda z=last(): z: x,four()),b=tail()):pass\n",
        "x=outer(first(),lambda a=inner(lambda b=leaf(),c=other(): b,last()),d=tail(): body(a),last())\n",
        "def f(a: outer(lambda x=one(),y=two(): x,last())=inner(lambda z=three(): z),*,b=tail()):pass\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c2_deepest_default_and_annotation_first_middle_last_retain_same_peak() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for annotation in [false, true] {
        let shallow = format!("def f({}):pass\n", positioned("leaf", 0, annotation));
        let mut peak = None;
        for position in [0, 8, 16] {
            let source = format!("def f({}):pass\n", positioned(&deep, position, annotation));
            let stats = retained(&source, &shallow);
            if let Some(peak) = peak {
                assert_eq!(stats.construction_entries_peak, peak);
            }
            peak = Some(stats.construction_entries_peak);
        }
    }
}

#[test]
fn f3c8_parameter_maximum_is_independent_of_return_and_body_then_rejoins_parent() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for tail in [
        " -> result.a.a.a.a.a.a.a.a:pass\n",
        ":\n    result.a.a.a.a.a.a.a.a\n",
        " -> annotation():\n    result.a.a.a.a.a.a.a.a\n",
    ] {
        for annotation in [false, true] {
            let shallow = format!("def f({}){tail}", positioned("leaf", 0, annotation));
            for position in [0, 8, 16] {
                let source = format!("def f({}){tail}", positioned(&deep, position, annotation));
                let stats = retained(&source, &shallow);
                let before = accepted(
                    &format!("def f({}):pass\n", positioned(&deep, position, annotation)),
                    ByteParseLimits::default(),
                );
                // F3c8 separates whole function fields, not annotation/default
                // children within one parameter. The deeper parameter dominates.
                assert_eq!(
                    stats.construction_entries_peak,
                    before.construction_entries_peak
                );
            }
        }
    }
    let make = |parameter: &str, later: &str| {
        format!("if ready:\n    def f(a={parameter}):pass\nelse:\n    x={later}\n")
    };
    let before = accepted(&make(&deep, "leaf"), ByteParseLimits::default());
    let both = retained(&make(&deep, &deep), &make("leaf", &deep));
    // Independence ends at the function join: the parent's later branch still
    // accumulates against the completed declaration's retained maximum.
    assert!(both.construction_entries_peak > before.construction_entries_peak);
}

#[test]
fn f3c2_lambda_parameter_maximum_survives_body_and_outer_call_continuations() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for (prefix, suffix) in [
        ("x=lambda ", ": body.a.a.a.a.a.a.a.a\n"),
        (
            "x=outer(first(),lambda ",
            ": body(),last()).a.a.a.a.a.a.a.a\n",
        ),
        ("x=(lambda ", ": body())(one(),two())[index()].a.a.a.a\n"),
    ] {
        let shallow = format!("{prefix}{}{suffix}", positioned("leaf", 0, false));
        for position in [0, 8, 16] {
            retained(
                &format!("{prefix}{}{suffix}", positioned(&deep, position, false)),
                &shallow,
            );
        }
    }
}

#[test]
fn f3c2_annotation_and_default_are_one_indivisible_parameter_item() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let source = format!("def f(a:{deep}={deep},b=leaf):pass\n");
    let stats = accepted(&source, ByteParseLimits::default());
    let limits = below_peak(stats);
    accepted(&format!("def f(a:{deep}=leaf,b=leaf):pass\n"), limits);
    accepted(&format!("def f(a:leaf={deep},b=leaf):pass\n"), limits);
    resource(&source, limits);
}

#[test]
fn f3c2_vararg_and_kwarg_annotation_charges_are_not_lost() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for (source, shallow) in [
        (
            format!("def f(a,*args:{deep},b=leaf,**kw:leaf): result.a.a.a.a\n"),
            "def f(a,*args:leaf,b=leaf,**kw:leaf): result.a.a.a.a\n",
        ),
        (
            format!("def f(a,*args:leaf,b=leaf,**kw:{deep}): result.a.a.a.a\n"),
            "def f(a,*args:leaf,b=leaf,**kw:leaf): result.a.a.a.a\n",
        ),
    ] {
        retained(&source, shallow);
    }
}

#[test]
fn f3c2_discarded_varargs_and_overwritten_kwargs_keep_all_recovery_maxima() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for (source, shallow) in [
        (
            format!("def f(*a:leaf,*b:{deep},*c:leaf): result.a.a.a.a\n"),
            "def f(*a:leaf,*b:leaf,*c:leaf): result.a.a.a.a\n",
        ),
        (
            format!("def f(**a:{deep},**b:leaf,**c:leaf): result.a.a.a.a\n"),
            "def f(**a:leaf,**b:leaf,**c:leaf): result.a.a.a.a\n",
        ),
        (
            format!("def f(p:{deep},*a:leaf,*b:leaf,*c:leaf): result.a.a.a.a\n"),
            "def f(p:leaf,*a:leaf,*b:leaf,*c:leaf): result.a.a.a.a\n",
        ),
        (
            format!("def f(p:{deep},**a:leaf,**b:leaf,**c:leaf): result.a.a.a.a\n"),
            "def f(p:leaf,**a:leaf,**b:leaf,**c:leaf): result.a.a.a.a\n",
        ),
    ] {
        let stats = rejected(&source, ByteParseLimits::default());
        let limits = below_peak(stats);
        assert!(
            rejected(shallow, limits).construction_entries_peak < stats.construction_entries_peak
        );
        resource(&source, limits);
    }
}

#[test]
fn f3c2_slash_and_bare_star_empty_callbacks_preserve_saved_parameter_maximum() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for tail in ["/,b:leaf", "*,b:leaf", "/,*,b:leaf"] {
        retained(
            &format!("def f(a:{deep},{tail}): result.a.a.a.a\n"),
            &format!("def f(a:leaf,{tail}): result.a.a.a.a\n"),
        );
    }
    retained(
        &format!("x=lambda a={deep},/,*,b=leaf: result.a.a.a.a\n"),
        "x=lambda a=leaf,/,*,b=leaf: result.a.a.a.a\n",
    );
}

#[test]
fn f3c2_numeric_depth_default_stays_256_and_deep_paths_still_reject() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    accepted(
        &format!("def f({}):pass\n", parameters(300, true)),
        ByteParseLimits::default(),
    );
    for source in [
        format!("def f(a:leaf{}):pass\n", ".a".repeat(300)),
        format!("def f(a=leaf{}):pass\n", ".a".repeat(300)),
        format!("def f(a=callee{}(one(),two())):pass\n", ".a".repeat(300)),
    ] {
        resource(&source, ByteParseLimits::default());
    }
    // Bound recursive grammar independently; never feed a huge legacy recursion.
    let mut nested = "leaf".to_string();
    for _ in 0..32 {
        nested = format!("call(lambda a={nested}: a)");
    }
    resource(
        &format!("def f(a={nested}):pass\n"),
        ByteParseLimits {
            parser_depth: 64,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c7_flat_patterns_type_parameters_and_comprehensions_do_not_gain_forks() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    let type_parameters = (0..40)
        .map(|i| format!("T{i}: bound()"))
        .collect::<Vec<_>>()
        .join(",");
    let clauses = (0..20)
        .map(|i| format!(" for item{i} in source()"))
        .collect::<String>();
    for source in [
        format!(
            "def f(a=child()):\n    match x:\n        case [{}]:child()\n",
            vec!["1"; 300].join(",")
        ),
        format!("def f[{type_parameters}](a=child()):pass\n"),
        format!("def f(a={{key():child(){clauses}}}):pass\n"),
        format!("def f(a=[child(){clauses}]):pass\n"),
        format!("def f(a={{child(){clauses}}}):pass\n"),
    ] {
        resource(&source, limits);
    }
}

#[test]
fn f3c2_missing_comma_closer_trailing_star_and_version_diagnostics_gate_ast() {
    for source in [
        "def f(a=one() b=two()):pass\n",
        "def f(a=one():pass\n",
        "def f(a=one(),*):pass\n",
        "x=lambda a=one(),*: body()\n",
    ] {
        rejected(source, ByteParseLimits::default());
    }
    for source in ["def f(a=one(),/):pass\n", "x=lambda a=one(),/: a\n"] {
        accepted(source, ByteParseLimits::default());
        let ByteParseFailure::Rejected {
            errors,
            unsupported,
            stats,
        } = failure_with_options(
            source.as_bytes(),
            ByteParseLimits::default(),
            options().with_target_version(PythonVersion::PY37),
        )
        else {
            panic!("PY37 positional-only parameters must gate the callback");
        };
        assert!(errors.is_empty());
        assert!(!unsupported.is_empty());
        assert_eq!(stats.parse_invocations, 1);
    }
}

#[test]
fn f3c2_unclosed_parameters_relex_without_exposing_recovery_ast() {
    let stats = rejected(
        "def f(a=one()\ndef next():pass\n",
        ByteParseLimits::default(),
    );
    assert!(stats.relex_requests > 0);
    assert!(stats.relex_applied > 0);
}

#[test]
fn f3c2_parameter_comments_are_opaque_and_original_bom_crlf_bytes_are_retained() {
    let prefix = format!("\u{feff}def f({},\r\n", parameters(65, true));
    let suffix = format!("\r\n{}):pass\r\n", parameters(64, true));
    // Ordinary comments only: lexical acceptance says nothing about type payloads.
    let source = [
        prefix.as_bytes(),
        b"# ordinary \xff\xc0\xaf",
        suffix.as_bytes(),
    ]
    .concat();
    let mut check = || false;
    let module =
        parse_module_checked(&source, options(), ByteParseLimits::default(), &mut check).unwrap();
    assert!(std::ptr::eq(module.original_bytes(), source.as_slice()));
    module.with_module(|module, tokens| {
        let mut shape = Shape::default();
        shape.visit_body(&module.body);
        assert_eq!(shape.calls, 129);
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind() == TokenKind::Comment)
                .count(),
            1
        );
    });
    let invalid = [prefix.as_bytes(), b"\xff", suffix.as_bytes()].concat();
    assert!(matches!(
        failure(&invalid, ByteParseLimits::default()),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
}

#[test]
fn f3c2_one_shot_cancellation_sweeps_parameter_and_call_scope_transitions() {
    let source = b"def f(a=one(),b=inner(two(),three()),c=lambda x=leaf(),y=other(): x,d=tail(),e=last(),f=end()):pass\n";
    let polls = Cell::new(0);
    let mut count = || {
        polls.set(polls.get() + 1);
        false
    };
    let module =
        parse_module_checked(source, options(), ByteParseLimits::default(), &mut count).unwrap();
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
fn f3c2_source_fault_and_terminal_resource_after_earlier_large_item_stay_failed() {
    let deep = format!("leaf{}", ".a".repeat(24));
    let prefix = format!("def f(a={deep},b=inner(one(),two()),c=");
    let invalid = [prefix.as_bytes(), b"\xff", b",d=last()):pass\n"].concat();
    assert!(matches!(
        failure(&invalid, ByteParseLimits::default()),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
    let source = format!("{prefix}lambda x=leaf(),y=other(): body(),d=last()):pass\n");
    let stats = accepted(&source, ByteParseLimits::default());
    resource(
        &source,
        ByteParseLimits {
            parser_work: stats.parser_work - 1,
            ..ByteParseLimits::default()
        },
    );
    // A new independent parse is unaffected by the failed owner's unwinding.
    accepted("def f(a=one(),b=two()):pass\n", ByteParseLimits::default());
}

#[test]
fn f3c2_parameter_width_does_not_reset_cumulative_work_storage_or_checkpoints() {
    let source = format!(
        "def f({}):pass\nwith (manager(one(),two())).attribute:\n    pass\n",
        parameters(64, true)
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
}

#[test]
fn f3c2_parameter_siblings_preserve_parser_and_lexer_diagnostic_quotas() {
    let prefix = format!("def f({}):pass\n", parameters(64, true));
    let invalid = format!("{prefix}def g(*a,*b,**c,**d):pass\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    assert!(stats.parser_diagnostics > 1);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{prefix}def g(a=0xg):pass\n");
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
fn f3c2_width_16_to_64_grows_cumulative_stats_not_maximum_path_depth() {
    let mut previous: Option<ParserStats> = None;
    for width in [16, 64] {
        let source = format!(
            "def f({}):pass\nwith (manager(one(),two())).attribute:\n    pass\n",
            parameters(width, true)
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
