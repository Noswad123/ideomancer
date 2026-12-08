//! Synthetic F3c5 suite-accounting witnesses, not CPython or fact-parity evidence.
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
    statements: usize,
}

impl<'a> Visitor<'a> for Shape {
    fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
        self.statements += 1;
        self.depth += 1;
        self.height = self.height.max(self.depth);
        visitor::walk_stmt(self, stmt);
        self.depth -= 1;
    }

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
    // Callers never send deliberately deep rejection fixtures to the legacy parser.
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
        assert!(shape.statements > 0);
        assert_eq!(shape.depth, 0);
        // Stmt/Expr height witness only: conditional on the existing wrapper bound,
        // not a new proof covering every auxiliary AST node or machine stack frame.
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

fn body(width: usize, statement: &str) -> String {
    format!("    {statement}\n").repeat(width)
}

fn positioned(child: &str, position: usize, width: usize, inline: bool) -> String {
    let mut statements = vec!["pass"; width];
    statements[position] = child;
    if inline {
        format!("{}\n", statements.join(";"))
    } else {
        statements
            .iter()
            .map(|stmt| format!("    {stmt}\n"))
            .collect()
    }
}

#[test]
fn f3c5_wide_function_async_and_class_bodies_match_full_ast_and_tokens() {
    assert_eq!(ByteParseLimits::default().parser_depth, 256);
    assert_eq!(ByteLexerLimits::default().depth, 256);
    for width in [129, 200] {
        for header in [
            "def f(a=seed()):",
            "async def f(a=seed()):",
            "class C(base()):",
        ] {
            accepted(
                &format!("{header}\n{}", body(width, "child()")),
                ByteParseLimits::default(),
            );
        }
    }
}

#[test]
fn f3c5_wide_control_bodies_keep_small_headers_and_other_branches() {
    for width in [129, 200] {
        for (header, suffix) in [
            ("if ready():", "else:\n    pass\n"),
            ("while ready():", "else:\n    pass\n"),
            ("for item in source():", "else:\n    pass\n"),
            ("try:", "except Error:\n    pass\nfinally:\n    pass\n"),
            ("with manager():", ""),
        ] {
            accepted(
                &format!("{header}\n{}{suffix}", body(width, "child()")),
                ByteParseLimits::default(),
            );
        }
    }
    accepted(
        "async def f():\n    async for x in source():\n        child()\n        child()\n    async with manager():\n        child()\n        child()\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c5_inline_129_and_200_semicolon_bodies_are_flat_children() {
    for width in [129, 200] {
        for header in [
            "def f():",
            "async def f():",
            "class C:",
            "if ready:",
            "while ready:",
            "for x in values:",
            "with manager:",
        ] {
            accepted(
                &format!("{header}{};\n", vec!["child()"; width].join(";")),
                ByteParseLimits::default(),
            );
        }
        accepted(
            &format!(
                "try:{}\nexcept Error:pass\n",
                vec!["child()"; width].join(";")
            ),
            ByteParseLimits::default(),
        );
    }
}

#[test]
fn f3c5_300_pass_and_assignment_children_stay_within_unchanged_quotas() {
    for statement in ["pass", "x=leaf"] {
        accepted(
            &format!("def f():\n{}", body(300, statement)),
            ByteParseLimits::default(),
        );
        accepted(
            &format!("def f():{}\n", vec![statement; 300].join(";")),
            ByteParseLimits::default(),
        );
    }
}

#[test]
fn f3c5_each_indented_semicolon_line_starts_a_fresh_whole_statement() {
    for width in [129, 200] {
        accepted(
            &format!("def f():\n{}", body(width, "x=leaf;y=other;pass;")),
            ByteParseLimits::default(),
        );
    }
    for source in [
        "def f():pass\n",
        "def f():pass;\n",
        "def f():\n    pass\n",
        "def f():\n    pass;\n",
        "def f():\n    # ordinary\n    pass\n\nx=leaf\n",
    ] {
        accepted(source, ByteParseLimits::default());
    }
}

#[test]
fn f3c5_deepest_simple_statement_first_middle_last_retains_maximum() {
    let deep = format!("x=leaf{}", ".a".repeat(24));
    for inline in [false, true] {
        for position in [0, 16, 32] {
            let separator = if inline { "" } else { "\n" };
            retained(
                &format!(
                    "def f():{separator}{}",
                    positioned(&deep, position, 33, inline)
                ),
                &format!(
                    "def f():{separator}{}",
                    positioned("x=leaf", position, 33, inline)
                ),
            );
        }
    }
}

#[test]
fn f3c5_compound_statement_includes_its_header_branches_and_inner_maximum() {
    let deep = format!("x=leaf{}", ".a".repeat(24));
    for position in [0, 8, 16] {
        for inner_position in [0, 8, 16] {
            let make = |child: &str| {
                let compound = format!(
                    "if ready():\n{}    else:\n        pass",
                    positioned(child, inner_position, 17, false)
                        .lines()
                        .map(|line| format!("    {line}\n"))
                        .collect::<String>()
                );
                format!("def f():\n{}", positioned(&compound, position, 17, false))
            };
            retained(&make(&deep), &make("x=leaf"));
        }
    }
}

#[test]
fn f3c5_enclosing_decorators_parameters_returns_bases_and_loop_prefix_survive() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for inline in [false, true] {
        let suite = if inline {
            format!("{}\n", vec!["child()"; 33].join(";"))
        } else {
            format!("\n{}", body(33, "child()"))
        };
        for (prefix, suffix) in [
            ("@", "\ndef f():"),
            ("def f(a=", "):"),
            ("def f(a:", "):"),
            ("def f()->", ":"),
            ("class C(", "):"),
            ("for item in ", ":"),
            ("while ", ":"),
            ("with ", ":"),
        ] {
            retained(
                &format!("{prefix}{deep}{suffix}{suite}"),
                &format!("{prefix}leaf{suffix}{suite}"),
            );
        }
    }
}

#[test]
fn f3c5_suite_scopes_share_lifo_owner_with_four_existing_families() {
    let deep = format!("leaf{}", ".a".repeat(4));
    for position in [0, 4, 8] {
        let make = |child: &str| {
            format!(
                "@decorate(one(),two())\ndef f(a=seed(),b=tail()):\n{}",
                positioned(
                    &format!("x=outer(lambda a=[one(),{child}],b=tail(): a,last())"),
                    position,
                    9,
                    false
                )
            )
        };
        retained(&make(&deep), &make("leaf"));
    }
    // Modest two-level composition, not a claim that arbitrary family products fit.
    accepted(
        "@decorate(one(),two())\ndef f(a=seed(),b=tail()):\n    if ready:\n        x=outer(lambda a=[one(),two()],b=tail(): a,last());pass\n    else:\n        pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c5_first_branch_maximum_is_joined_before_else_handlers_and_finally() {
    let deep = format!("leaf{}", ".a".repeat(12));
    for (header, branch) in [
        ("if ready:", "else:"),
        ("while ready:", "else:"),
        ("for x in values:", "else:"),
        ("try:", "except Error:"),
        ("try:", "finally:"),
        ("try:", "except Error:\n    pass\nelse:"),
        ("try:", "except Error:\n    pass\nfinally:"),
    ] {
        for inline in [false, true] {
            let make = |first: &str, second: &str| {
                if inline {
                    format!("{header}x={first};pass;pass\n{branch}x={second};pass;pass\n")
                } else {
                    format!("{header}\n    x={first}\n    pass\n    pass\n{branch}\n    x={second}\n    pass\n    pass\n")
                }
            };
            let first = accepted(&make(&deep, "leaf"), ByteParseLimits::default());
            let both = retained(&make(&deep, &deep), &make("leaf", "leaf"));
            // Serial branch prefixes are intentionally conservative, not max-only
            // independence between the branches of one compound statement.
            assert!(both.construction_entries_peak > first.construction_entries_peak);
        }
    }
}

#[test]
fn f3c5_nested_function_body_returns_its_maximum_to_surrounding_statement() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for position in [0, 8, 16] {
        let make = |child: &str| {
            let declaration =
                format!("def inner(a=seed()):\n        x={child}\n        pass\n        pass");
            format!(
                "def outer():\n{}",
                positioned(&declaration, position, 17, false)
            )
        };
        retained(&make(&deep), &make("leaf"));
    }
    retained(
        &format!("def outer():\n    if ready:\n        x={deep}\n        pass\n    else:\n        pass\n    def later():pass\n    pass\n"),
        "def outer():\n    if ready:\n        x=leaf\n        pass\n    else:\n        pass\n    def later():pass\n    pass\n",
    );
}

#[test]
fn f3c5_real_nested_control_and_deep_attributes_are_not_width_exemptions() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    let mut nested = String::new();
    for depth in 0..12 {
        nested.push_str(&format!("{}if ready:\n", "    ".repeat(depth)));
        nested.push_str(&format!("{}pass\n", "    ".repeat(depth + 1)));
    }
    nested.push_str(&format!("{}pass\n", "    ".repeat(12)));
    resource(&nested, limits);
    let deep = format!("x=leaf{}", ".a".repeat(300));
    for inline in [false, true] {
        for position in [0, 16, 32] {
            let separator = if inline { "" } else { "\n" };
            resource(
                &format!(
                    "def f():{separator}{}",
                    positioned(&deep, position, 33, inline)
                ),
                ByteParseLimits::default(),
            );
        }
    }
}

#[test]
fn f3c5_ambiguous_match_and_with_work_stays_inside_one_whole_statement() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for position in [0, 8, 16] {
        for (prefix, suffix) in [
            ("match(", ")"),
            ("with (manager(", ")).attribute:\n        pass"),
        ] {
            let make = |child: &str| {
                format!(
                    "def f():\n{}",
                    positioned(&format!("{prefix}{child}{suffix}"), position, 17, false)
                )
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
}

#[test]
fn f3c5_recovery_after_large_earlier_statement_never_exposes_ast() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for suffix in [
        "    x=one() two()\n",
        "    if ready\n        pass\n",
        "  x=leaf\n",
        "    x=call(one()\ndef next():pass\n",
        "    x=[one(),\ndef next():pass\n",
    ] {
        let source = format!("def f():\n    x={deep}\n    pass\n{suffix}");
        let stats = rejected(&source, ByteParseLimits::default());
        if suffix.contains("def next") {
            assert!(stats.relex_requests > 0);
            assert!(stats.relex_applied > 0);
        }
    }
}

#[test]
fn f3c5_inline_item_errors_and_common_newline_keep_completed_maximum() {
    let deep = format!("leaf{}", ".a".repeat(24));
    for suffix in ["pass pass\n", "pass if ready:pass\n", "pass else:pass\n"] {
        let source = format!("if ready:x={deep};pass;{suffix}");
        let shallow = format!("if ready:x=leaf;pass;{suffix}");
        let stats = rejected(&source, ByteParseLimits::default());
        let limits = ByteParseLimits {
            parser_depth: stats.construction_entries_peak - 1,
            ..ByteParseLimits::default()
        };
        rejected(&shallow, limits);
        resource(&source, limits);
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
fn f3c5_version_only_and_both_diagnostic_channels_gate_after_wide_body() {
    for invalid in [false, true] {
        let source = format!(
            "def f():\n{}    type Alias[T=int]=T\n{}",
            body(129, "x=leaf"),
            if invalid { "    x=one() two()\n" } else { "" }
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
            panic!("PY312 type parameter default must gate the callback");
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
fn f3c7_unaudited_comprehension_type_and_flat_patterns_remain_conservative() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    let types = (0..40)
        .map(|i| format!("T{i}:bound()"))
        .collect::<Vec<_>>()
        .join(",");
    let clauses = " for item in source() if ready()".repeat(40);
    for statement in [
        format!("x=[head(){clauses}]"),
        format!("x={{head(){clauses}}}"),
        format!("x=(head(){clauses})"),
        format!("x={{key():value(){clauses}}}"),
        format!("def inner[{types}]():pass"),
        format!(
            "match x:\n        case [{}]:child()",
            vec!["1"; 300].join(",")
        ),
    ] {
        resource(
            &format!("def f():\n    pass\n    {statement}\n    pass\n"),
            limits,
        );
    }
}

#[test]
fn f3c5_pattern_sequence_and_or_recovery_precharges_are_not_suite_children() {
    for pattern in [
        format!("{}1", "1|".repeat(300)),
        format!("({}1)()", "1|".repeat(300)),
        format!("[{}]", vec!["1"; 300].join(",")),
    ] {
        resource(
            &format!("def f():\n    pass\n    match x:\n        case {pattern}:pass\n    pass\n"),
            ByteParseLimits::default(),
        );
    }
    rejected(
        "def f():\n    match x:\n        case (1|2)():pass\n    pass\n",
        ByteParseLimits::default(),
    );
}

#[test]
fn f3c5_original_bom_crlf_opaque_body_comments_and_late_invalid_text_bytes() {
    let prefix = "\u{feff}def f():\r\n    child()\r\n";
    let suffix = format!("\r\n{}", "    child()\r\n".repeat(129));
    let raw = [
        prefix.as_bytes(),
        b"    # ordinary \xff\xc0\xaf",
        suffix.as_bytes(),
    ]
    .concat();
    // Independently authored equal-length comment control, never repaired input.
    let control = format!("{prefix}    # ordinary abc{suffix}");
    let text = parse_unchecked(&control, options())
        .try_into_module()
        .unwrap();
    assert!(text.errors().is_empty());
    assert!(text.unsupported_syntax_errors().is_empty());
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
            1
        );
    });
    let deep = format!("leaf{}", ".a".repeat(24));
    for prefix in [
        format!("def f():\n    x={deep}\n{}    x=", body(17, "pass")),
        format!("def f():x={deep};{};x=", vec!["pass"; 17].join(";")),
    ] {
        let invalid = [prefix.as_bytes(), b"\xff\n"].concat();
        assert!(matches!(
            failure(&invalid, ByteParseLimits::default()),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
    }
}

#[test]
fn f3c5_one_shot_cancellation_sweeps_six_mixed_statements_and_malformed_tail() {
    let source = "def f():\n    one()\n    x=lambda a=leaf,b=tail: a\n    x=[one,two]\n    with (manager(one,two)).attribute:\n        pass\n    match(value)\n    last()\n";
    let malformed = format!("{source}    x=one() two()\n");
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
    }
    let deep = format!("leaf{}", ".a".repeat(24));
    for inline in [false, true] {
        let source = if inline {
            format!("def f():x={deep};{}\nx=leaf\n", vec!["pass"; 17].join(";"))
        } else {
            format!("def f():\n    x={deep}\n{}x=leaf\n", body(17, "pass"))
        };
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
        drop(module);
        let total = polls.get();
        assert!((5..20000).contains(&total));
        // Last polls include the joined suite's continuation/finalization, after
        // shallow siblings have left the largest completed statement saved.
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
    accepted("def f():pass;pass\n", ByteParseLimits::default());
}

#[test]
fn f3c5_cumulative_work_storage_tokens_checkpoints_and_diagnostics_never_reset() {
    let source = format!(
        "def f():\n{}",
        body(32, "with (manager(one(),two())).attribute:pass")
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
    let invalid = format!("{source}    x=one() two()\n    x=three() four()\n");
    let stats = rejected(&invalid, ByteParseLimits::default());
    assert!(stats.parser_diagnostics > 0);
    resource(
        &invalid,
        ByteParseLimits {
            parser_diagnostics: stats.parser_diagnostics - 1,
            ..ByteParseLimits::default()
        },
    );
    let lexical = format!("{source}    x=0xg\n");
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
    // Terminal failure belongs to that owner, not the next independent parse.
    accepted("def f():\n    pass\n    pass\n", ByteParseLimits::default());
}

#[test]
fn f3c5_width_8_to_32_increases_cumulative_stats_not_retained_path() {
    for inline in [false, true] {
        let mut previous: Option<ParserStats> = None;
        for width in [8, 32] {
            let source = if inline {
                format!("def f(a=seed()):{}\n", vec!["child()"; width].join(";"))
            } else {
                format!(
                    "def f(a=seed()):\n{}",
                    body(width, "with (manager(one(),two())).attribute:pass")
                )
            };
            let stats = accepted(&source, ByteParseLimits::default());
            if let Some(previous) = previous {
                assert!(stats.parser_work > previous.parser_work);
                assert!(stats.parser_working > previous.parser_working);
                assert!(stats.lexer.work > previous.lexer.work);
                assert!(stats.lexer.tokens > previous.lexer.tokens);
                assert!(stats.lexer.allocated > previous.lexer.allocated);
                if inline {
                    // Independent plain calls need no eager operator lookahead.
                    assert_eq!(stats.lexer.checkpoints, previous.lexer.checkpoints);
                } else {
                    // Every additional with-prefix still speculates explicitly.
                    assert!(stats.lexer.checkpoints > previous.lexer.checkpoints);
                }
                assert_eq!(stats.parser_depth_peak, previous.parser_depth_peak);
                assert_eq!(
                    stats.construction_entries_peak,
                    previous.construction_entries_peak
                );
            }
            previous = Some(stats);
        }
    }
}
