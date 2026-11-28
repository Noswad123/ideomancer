//! Synthetic F3c1 byte-API integration tests, not CPython or production admission.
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

fn accepted(source: &str, limits: ByteParseLimits) -> (ParserStats, Shape) {
    assert!(source.len() <= 8192, "bounded, debug-free synthetic source");
    // Text parsing is only an independent shape/token control, never the byte path.
    let text = parse_unchecked(source, options())
        .try_into_module()
        .unwrap();
    assert!(text.errors().is_empty(), "{:?}", text.errors());
    assert!(text.unsupported_syntax_errors().is_empty());
    let mut check = || false;
    let byte = parse_module_checked(source.as_bytes(), options(), limits, &mut check).unwrap();
    let mut shape = Shape::default();
    let mut callbacks = 0;
    byte.with_module(|module, tokens| {
        callbacks += 1;
        assert_eq!(module, text.syntax(), "complete AST for {source}");
        assert_eq!(tokens, text.tokens(), "complete token kinds/ranges/flags");
        shape.visit_body(&module.body);
    });
    assert_eq!(callbacks, 1);
    let stats = byte.stats();
    assert_eq!(stats.parse_invocations, 1);
    assert!(stats.parser_depth_peak <= limits.parser_depth);
    assert!(stats.construction_entries_peak <= limits.parser_depth);
    assert!(shape.height <= 4 * limits.parser_depth + 1);
    (stats, shape)
}

fn failure(source: &[u8], limits: ByteParseLimits) -> ByteParseFailure {
    assert!(source.len() <= 8192);
    let mut check = || false;
    let mut callbacks = 0;
    let error = match parse_module_checked(source, options(), limits, &mut check) {
        Ok(module) => {
            module.with_module(|_, _| callbacks += 1);
            panic!("unexpected accepted AST ({callbacks} callbacks)");
        }
        Err(error) => error,
    };
    assert_eq!(callbacks, 0);
    error
}

fn resource(source: &str, limits: ByteParseLimits) {
    assert_eq!(
        failure(source.as_bytes(), limits),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit),
        "{source}"
    );
}

fn depth64() -> ByteParseLimits {
    ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    }
}

fn arguments(child: &str, position: usize, width: usize) -> String {
    let mut items = vec!["child()"; width];
    items[position] = child;
    items.join(",")
}

#[test]
fn f3c1_wide_300_calls_match_complete_text_ast_and_tokens() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    let source = format!("x=call({})\n", vec!["child()"; 300].join(","));
    let (stats, shape) = accepted(&source, ByteParseLimits::default());
    assert_eq!(shape.calls, 301);
    assert!(stats.parser_work > 256);
    assert!(stats.construction_entries_peak < 256);
}

#[test]
fn f3c1_empty_single_multiple_and_nested_argument_scopes() {
    for source in [
        "x=call()\n",
        "x=call(child())\n",
        "x=call(one(),two(),three())\n",
        "x=call(inner(one(),two()),inner(),inner(other(child()),last()))\n",
        "x=call(first(),*items(),key=value(),**mapping())\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c1_largest_first_middle_last_with_shallow_and_nested_lists() {
    let child = format!("inner({})", "[[[leaf()]]],".repeat(12));
    let mut expected = None;
    for position in [0, 20, 40] {
        let source = format!("x=call({})\n", arguments(&child, position, 41));
        let (stats, shape) = accepted(&source, ByteParseLimits::default());
        let observation = (shape.height, shape.calls, stats.construction_entries_peak);
        if let Some(expected) = expected {
            assert_eq!(observation, expected, "argument order must not lose maxima");
        }
        expected = Some(observation);
    }
}

#[test]
fn f3c1_any_deep_child_rejects_at_64_in_every_position() {
    for child in [
        format!("value{}", ".a".repeat(48)),
        format!("{}value{}", "[".repeat(24), "]".repeat(24)),
        format!("{}value{}", "call(".repeat(16), ")".repeat(16)),
    ] {
        // The tail makes the attribute case exceed 64 without a huge fixture.
        let child = format!("{child}{}", ".a".repeat(24));
        for position in [0, 12, 24] {
            resource(
                &format!("x=call({})\n", arguments(&child, position, 25)),
                depth64(),
            );
        }
    }
}

#[test]
fn f3c1_deep_callee_is_not_erased_by_wide_shallow_arguments() {
    let shallow = vec!["child()"; 40].join(",");
    accepted(&format!("x=callee({shallow})\n"), depth64());
    resource(
        &format!("x=callee{}({shallow})\n", ".a".repeat(48)),
        depth64(),
    );
}

#[test]
fn f3c1_join_retains_deepest_child_before_every_continuation() {
    let deep = format!("value{}", ".a".repeat(24));
    for (prefix, suffix) in [
        ("call(", ").a.a.a.a.a.a.a.a"),
        ("[call(", ")].a.a.a.a.a.a.a.a"),
        ("(call(", "))+other+other+other+other"),
        ("call(", ")[index()][index()]"),
        ("(call(", "))(child())(child())"),
        ("base.a+call(", ").a.a.a.a.a.a.a.a"),
    ] {
        let make = |position| format!("x={prefix}{}{suffix}\n", arguments(&deep, position, 17));
        let last = make(16);
        let (control, shape) = accepted(&last, ByteParseLimits::default());
        let (child, _) = accepted(&format!("x={deep}\n"), ByteParseLimits::default());
        assert!(control.construction_entries_peak > child.construction_entries_peak);
        let limits = ByteParseLimits {
            parser_depth: control.construction_entries_peak - 1,
            ..ByteParseLimits::default()
        };
        // A shallow replacement fits: rejection must retain the earlier deep item,
        // not merely reflect a large common prefix or suffix.
        let shallow = format!("x={prefix}{}{suffix}\n", vec!["child()"; 17].join(","));
        accepted(&shallow, limits);
        for position in [0, 8, 16] {
            let source = make(position);
            let (stats, actual) = accepted(&source, ByteParseLimits::default());
            assert_eq!(actual.height, shape.height);
            assert_eq!(
                stats.construction_entries_peak,
                control.construction_entries_peak
            );
            resource(&source, limits);
        }
    }
}

#[test]
fn f3c1_nested_call_cycles_retain_outer_callee_and_argument_paths() {
    let mut expression = "value".to_string();
    for _ in 0..8 {
        expression = format!("({expression}.a.a.a.a.a)(child(),child(),child())");
    }
    resource(&format!("x={expression}\n"), depth64());
    let mut expression = "value".to_string();
    for _ in 0..8 {
        expression = format!("outer(child(),{expression}.a.a.a.a.a,child())");
    }
    resource(&format!("x={expression}\n"), depth64());
}

#[test]
fn f3c1_original_mixed_reduction_and_grouped_attribute_guards_remain() {
    for source in [
        format!("x=value{}{}\n", ".a".repeat(40), "+value".repeat(32)),
        format!(
            "x=((value{}){}){}\n",
            ".a".repeat(24),
            ".a".repeat(24),
            ".a".repeat(24)
        ),
    ] {
        resource(&source, depth64());
    }
}

#[test]
fn f3c1_keyword_name_and_value_are_one_indivisible_item() {
    accepted(
        "x=call(key=child(),other=inner(one(),two()))\n",
        ByteParseLimits::default(),
    );
    let deep = format!("value{}", ".a".repeat(24));
    let source = format!("x=call({deep}={deep})\n");
    let ByteParseFailure::Rejected { stats, errors, .. } =
        failure(source.as_bytes(), ByteParseLimits::default())
    else {
        panic!("invalid keyword name must reject without exposing its discarded AST");
    };
    assert!(!errors.is_empty());
    let limits = ByteParseLimits {
        parser_depth: stats.construction_entries_peak - 1,
        ..ByteParseLimits::default()
    };
    accepted(&format!("x=call(key={deep})\n"), limits);
    resource(&source, limits);
    resource(
        &format!("x=call(value{}=name)\n", ".a".repeat(48)),
        ByteParseLimits {
            parser_depth: 32,
            ..ByteParseLimits::default()
        },
    );
}

#[test]
fn f3c1_generator_head_and_clauses_continue_charging_one_argument() {
    accepted(
        "x=call(head() for item in source() if ready())\n",
        ByteParseLimits::default(),
    );
    accepted(
        "x=call(first(),(head() for item in source()),last())\n",
        ByteParseLimits::default(),
    );
    let deep = format!("value{}", ".a".repeat(24));
    let source = format!("x=call({deep} for item in {deep} if ready())\n");
    let (stats, _) = accepted(&source, ByteParseLimits::default());
    let limits = ByteParseLimits {
        parser_depth: stats.construction_entries_peak - 1,
        ..ByteParseLimits::default()
    };
    accepted(&format!("x=call({deep})\n"), limits);
    resource(&source, limits);
}

#[test]
fn f3c1_parameters_decorators_suites_and_general_containers_do_not_fork() {
    let parameters = (0..40)
        .map(|i| format!("p{i}=child()"))
        .collect::<Vec<_>>()
        .join(",");
    for source in [
        format!("def function({parameters}):pass\n"),
        format!("{}def function():pass\n", "@decorate\n".repeat(40)),
        format!("if ready:\n{}", "    child()\n".repeat(40)),
        format!("x=[{}]\n", vec!["child()"; 40].join(",")),
        format!("x=({})\n", vec!["child()"; 40].join(",")),
        format!("x={{{}}}\n", vec!["child()"; 40].join(",")),
    ] {
        resource(&source, depth64());
    }
}

#[test]
fn f3c1_both_diagnostic_channels_gate_ast_access_after_wide_arguments() {
    let wide = vec!["child()"; 40].join(",");
    for tail in [
        "x=call(one() two())\n",
        "x=call(one()\n",
        "x='unterminated\n",
    ] {
        let source = format!("x=call({wide})\n{tail}");
        let ByteParseFailure::Rejected { errors, stats, .. } =
            failure(source.as_bytes(), ByteParseLimits::default())
        else {
            panic!("ordinary syntax/lexical errors must reject with no AST");
        };
        assert!(!errors.is_empty());
        assert_eq!(stats.parse_invocations, 1);
    }
    let source = format!("x=call({wide})\ntype Alias[T = int] = T\n");
    let ByteParseFailure::Rejected {
        errors,
        unsupported,
        stats,
    } = failure(source.as_bytes(), ByteParseLimits::default())
    else {
        panic!("version-only diagnostics must also gate AST access");
    };
    assert!(errors.is_empty());
    assert!(!unsupported.is_empty());
    assert_eq!(stats.parse_invocations, 1);
}

#[test]
fn f3c1_unclosed_arguments_relex_and_return_only_rejection_stats() {
    let ByteParseFailure::Rejected { errors, stats, .. } = failure(
        b"x=call(one()\ndef next():pass\n",
        ByteParseLimits::default(),
    ) else {
        panic!("expected diagnostics-only recovery rejection");
    };
    assert!(!errors.is_empty());
    assert_eq!(stats.parse_invocations, 1);
    assert!(stats.relex_requests > 0);
    assert!(stats.relex_applied > 0);
}

#[test]
fn f3c1_or_patterns_are_not_argument_siblings_before_recovery_folding() {
    for source in [
        format!("match x:\n case {}1:pass\n", "1|".repeat(300)),
        format!("match x:\n case ({}1)():pass\n", "1|".repeat(300)),
    ] {
        resource(&source, ByteParseLimits::default());
    }
    assert!(matches!(
        failure(
            b"match x:\n case (1|2)():pass\n",
            ByteParseLimits::default()
        ),
        ByteParseFailure::Rejected { .. }
    ));
}

#[test]
fn f3c1_wide_raw_byte_comments_stay_opaque_but_noncomments_fault() {
    let prefix = format!("x=call({},", vec!["child()"; 150].join(","));
    let suffix = format!("\n{})\n", vec!["child()"; 150].join(","));
    let source = [
        prefix.as_bytes(),
        b"# ordinary \xff\xc0\xaf",
        suffix.as_bytes(),
    ]
    .concat();
    let mut check = || false;
    let module =
        parse_module_checked(&source, options(), ByteParseLimits::default(), &mut check).unwrap();
    let mut shape = Shape::default();
    module.with_module(|ast, tokens| {
        shape.visit_body(&ast.body);
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind() == TokenKind::Comment)
                .count(),
            1
        );
    });
    assert_eq!(shape.calls, 301);
    assert!(std::ptr::eq(module.original_bytes(), source.as_slice()));
    let invalid = [prefix.as_bytes(), b"\xff", suffix.as_bytes()].concat();
    assert!(matches!(
        failure(&invalid, ByteParseLimits::default()),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
}

#[test]
fn f3c1_one_shot_cancellation_sweeps_siblings_and_ambiguous_with_rewinds() {
    for source in [
        "x=call(inner(one(),two(),three()),child(),last())\n",
        "with (manager(inner(one(),two()),child())).attribute:\n    pass\n",
    ] {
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
        if source.starts_with("with") {
            assert!(module.stats().lexer.checkpoints > 0);
        }
        let total = polls.get();
        drop(module);
        assert!(
            (2..5000).contains(&total),
            "bounded actual poll schedule: {total}"
        );
        for threshold in 1..=total {
            let calls = Cell::new(0);
            let mut check = || {
                calls.set(calls.get() + 1);
                calls.get() == threshold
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
                "one-shot cancellation lost at {threshold}/{total}"
            );
        }
    }
}

#[test]
fn f3c1_width_keeps_all_cumulative_quotas_enforced_at_lower_limits() {
    let source = format!(
        "with (manager({})).attribute:\n    pass\n",
        vec!["child()"; 40].join(",")
    );
    let (stats, _) = accepted(&source, ByteParseLimits::default());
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
    let invalid = format!("x=call({})\nx=)\nx=)\n", vec!["child()"; 40].join(","));
    let ByteParseFailure::Rejected { stats, .. } =
        failure(invalid.as_bytes(), ByteParseLimits::default())
    else {
        panic!("diagnostic control must reject");
    };
    assert!(stats.parser_diagnostics > 1);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("x=call({})\nx=0xg\n", vec!["child()"; 40].join(","));
    assert!(matches!(
        failure(lexical.as_bytes(), ByteParseLimits::default()),
        ByteParseFailure::Rejected { .. }
    ));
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
fn f3c1_width_grows_work_tokens_allocations_and_checkpoints_not_path_depth() {
    let mut previous: Option<ParserStats> = None;
    for width in [1, 4, 12, 32] {
        // The ambiguous with-prefix exercises real checkpoints and speculative
        // reparsing, without granting suite sibling resets.
        let items = vec!["inner(child(),other())"; width].join(",");
        let source = format!("with (manager({items})).attribute:\n    pass\n");
        let (stats, shape) = accepted(&source, ByteParseLimits::default());
        assert_eq!(shape.calls, 1 + 3 * width);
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
        previous = Some(stats);
    }
}
