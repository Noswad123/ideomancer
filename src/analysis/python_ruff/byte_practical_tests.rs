//! Synthetic practical-profile controls; only the ignored oracle launches Python.
use ruff_python_ast::PythonVersion;
use ruff_python_parser::byte::{
    parse_module_checked, parse_module_checked_observed, token_checkpoint_observation,
    token_stream_observation, ByteParseFailure, ByteParseLimits, ParserStats,
    TokenStreamAction as A, TokenStreamObservation as O,
};
use ruff_python_parser::lexer::byte::{
    ByteLexFailure, ByteLexer, ByteLexerLimits, ByteTokenValue, CheckpointPolicy, ResourceCause,
    ResourceCounter,
};
use ruff_python_parser::{parse_unchecked, Mode, ParseOptions, TokenKind};
use std::cell::Cell;

fn options() -> ParseOptions {
    ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true)
}

fn stats(source: &str, limits: ByteParseLimits) -> ParserStats {
    parse_module_checked(source.as_bytes(), options(), limits, &mut || false)
        .unwrap()
        .stats()
}

#[test]
fn practical_thousands_of_ordinary_statements_are_not_cumulative_checkpoint_limited() {
    for statement in ["value\n", "value=1\n", "value is None\n"] {
        let source = statement.repeat(2048);
        let result = stats(&source, ByteParseLimits::practical());
        assert_eq!(result.parse_invocations, 1);
        if statement.contains(" is ") {
            assert!(result.lexer.checkpoints > 1024);
            assert!(matches!(
                parse_module_checked(
                    source.as_bytes(),
                    options(),
                    ByteParseLimits::default(),
                    &mut || false
                ),
                Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
            ));
        } else {
            assert_eq!(result.lexer.checkpoints, 0, "no unnecessary operator peek");
        }
    }
    assert_eq!(ByteLexerLimits::default().checkpoints, 1024);
    assert!(matches!(
        ByteLexerLimits::default().checkpoint_policy,
        CheckpointPolicy::Cumulative
    ));
    assert_eq!(ByteParseLimits::default().parser_work, 200_000);
}

#[test]
fn practical_checkpoint_history_and_actual_work_scale_linearly() {
    // Each independent with-prefix speculates, including a rewind on this shape.
    let sizes = [64, 128, 256];
    let runs = sizes.map(|count| {
        stats(
            &"with (manager()).field:pass\n".repeat(count),
            ByteParseLimits::practical(),
        )
    });
    for (count, result) in sizes.into_iter().zip(runs) {
        println!(
            "practical n={count} parser_work={} parser_working={} lexer_work={} tokens={} checkpoints={} history_events={} restores={} lookahead_hits={}",
            result.parser_work,
            result.parser_working,
            result.lexer.work,
            result.lexer.tokens,
            result.lexer.checkpoints,
            result.token_history_events,
            result.token_history_restored,
            result.lookahead_hits,
        );
        assert!(result.lexer.checkpoints > 0);
        assert!(result.token_history_events > 0);
        assert!(result.token_history_restored > 0);
    }
    for pair in runs.windows(2) {
        assert!(pair[1].lexer.work <= pair[0].lexer.work * 3);
        assert!(pair[1].parser_work <= pair[0].parser_work * 3);
        assert!(pair[1].parser_working <= pair[0].parser_working * 3);
        assert!(pair[1].lexer.tokens <= pair[0].lexer.tokens * 3);
        assert!(pair[1].token_history_events <= pair[0].token_history_events * 3);
        assert!(pair[1].token_history_restored <= pair[0].token_history_restored * 3);
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; practical-profile admission and selected AST shapes/spans"]
fn practical_profile_admission_and_selected_ast_match_trusted_cpython() {
    use ruff_python_ast as ast;
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_text_size::Ranged;
    use serde_json::{json, Value};

    fn span(node: &impl Ranged) -> Value {
        json!([node.start().to_usize(), node.end().to_usize()])
    }
    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
                let kind = match stmt {
                    ast::Stmt::Assign(_) => "Assign",
                    ast::Stmt::Expr(_) => "Expr",
                    ast::Stmt::With(_) => "With",
                    ast::Stmt::Match(_) => "Match",
                    ast::Stmt::Import(_) => "Import",
                    ast::Stmt::ImportFrom(_) => "ImportFrom",
                    ast::Stmt::FunctionDef(_) => "FunctionDef",
                    ast::Stmt::If(_) => "If",
                    ast::Stmt::Return(_) => "Return",
                    ast::Stmt::Pass(_) => "Pass",
                    other => panic!("unexpected synthetic statement: {other:?}"),
                };
                self.0.push(json!([kind, span(stmt)]));
                visitor::walk_stmt(self, stmt);
            }
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                let row = match expr {
                    ast::Expr::Name(n) => Some(json!([
                        "Name",
                        span(n),
                        format!("{:?}", n.ctx),
                        n.id.as_str()
                    ])),
                    ast::Expr::Compare(n) => Some(json!([
                        "Compare",
                        span(n),
                        n.ops.iter().map(|op| format!("{op:?}")).collect::<Vec<_>>(),
                        span(n.left.as_ref()),
                        n.comparators.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Expr::BinOp(n) => Some(json!([
                        "BinOp",
                        span(n),
                        format!("{:?}", n.op),
                        span(n.left.as_ref()),
                        span(n.right.as_ref())
                    ])),
                    ast::Expr::UnaryOp(n) => Some(json!([
                        "UnaryOp",
                        span(n),
                        format!("{:?}", n.op),
                        span(n.operand.as_ref())
                    ])),
                    ast::Expr::BoolOp(n) => Some(json!([
                        "BoolOp",
                        span(n),
                        format!("{:?}", n.op),
                        n.values.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Expr::Call(n) => Some(json!([
                        "Call",
                        span(n),
                        span(n.func.as_ref()),
                        n.arguments.args.iter().map(span).collect::<Vec<_>>(),
                        n.arguments
                            .keywords
                            .iter()
                            .map(|k| json!([
                                k.arg.as_ref().map(|id| id.id.as_str()),
                                span(&k.value)
                            ]))
                            .collect::<Vec<_>>()
                    ])),
                    ast::Expr::Attribute(n) => Some(json!([
                        "Attribute",
                        span(n),
                        format!("{:?}", n.ctx),
                        span(n.value.as_ref()),
                        n.attr.id.as_str()
                    ])),
                    _ => None,
                };
                if let Some(row) = row {
                    self.0.push(row);
                }
                visitor::walk_expr(self, expr);
            }
            fn visit_alias(&mut self, alias: &'a ast::Alias) {
                self.0.push(json!([
                    "alias",
                    span(alias),
                    alias.name.id.as_str(),
                    alias.asname.as_ref().map(|id| id.id.as_str())
                ]));
                visitor::walk_alias(self, alias);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        nodes.0.sort_by_key(Value::to_string);
        nodes.0
    }

    // Each source is independently parsed from original bytes by CPython, not
    // accepted on the strength of strict/legacy Ruff agreeing with practical.
    let mut cases: Vec<(&str, Vec<u8>, bool)> = vec![
        ("operators", b"value = (left + right * other ** power << shift) | mask\nvalue = -left + ~right\nvalue = left is not right not in items and ready or fallback\n".to_vec(), true),
        ("two-thousand-statements", "value is None\n".repeat(2048).into_bytes(), true),
        ("fstrings-comments-indent", b"def render(name, width):\n    # ordinary comment\n    if ready:\n        text = f'{name!r:>{width}}' # trailing\n        return text\n    return f'{call() # replacement comment\n}'\n".to_vec(), true),
        ("with-rewind", b"with (manager()).field:pass\nwith (manager() as value, other() as second):\n    consume(value, second)\n".to_vec(), true),
        ("match-speculation", b"match = factory()\nmatch(subject)\nmatch subject:\n    case [first, *rest] if guard(first): consume(rest)\n    case _: pass\n".to_vec(), true),
        ("utf8-spans", "\u{03bb} = factory('\u{00e9}')\nif \u{03bb} is not None:\n    consume(\u{03bb})\n".as_bytes().to_vec(), true),
        ("crlf-indent", b"if ready:\r\n\t# comment\r\n\tconsume(value)\r\nfinish() # no final newline".to_vec(), true),
        ("recovery-unclosed", b"value=(one()\n# retained\ntwo()\nthree()\n".to_vec(), false),
        ("with-recovery", b"with (manager()).field as:\n    pass\nafter()\n".to_vec(), false),
        ("match-recovery", b"match subject:\n    case [first, *]: pass\nafter()\n".to_vec(), false),
        ("bad-number", b"value=0xg\nafter()\n".to_vec(), false),
        ("bad-import", b"from package import (first as, second)\nafter()\n".to_vec(), false),
        ("bad-fstring", b"text=f'{name!}'\nafter()\n".to_vec(), false),
        ("bad-indent", b"if ready:\n    first()\n  second()\n".to_vec(), false),
        ("bad-utf8", b"value='\xff'\n".to_vec(), false),
    ];
    let aliases = (0..1024)
        .map(|index| format!("name{index} as alias{index}"))
        .collect::<Vec<_>>()
        .join(",");
    cases.push((
        "wide-import",
        format!("import {aliases}\n").into_bytes(),
        true,
    ));
    cases.push((
        "wide-from-import",
        format!("from package.module import ({aliases})\n").into_bytes(),
        true,
    ));
    cases.push((
        "large-literal-lookahead",
        format!("left is '{}' is tail\n", "x".repeat(70 * 1024)).into_bytes(),
        true,
    ));
    cases.push((
        "large-literal-match",
        format!("match '{}':\n case _:pass\n", "x".repeat(70 * 1024)).into_bytes(),
        true,
    ));

    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
original = bytes(json.load(sys.stdin))
try:
    tree = ast.parse(original, type_comments=True)
except SyntaxError as error:
    json.dump({'accepted': False, 'class': type(error).__name__, 'line': error.lineno}, sys.stdout)
else:
    starts = [0]
    i = 0
    while i < len(original):
        if original[i] == 13:
            i += 1 + (i + 1 < len(original) and original[i + 1] == 10)
            starts.append(i)
        elif original[i] == 10:
            i += 1
            starts.append(i)
        else:
            i += 1
    def span(n):
        return [starts[n.lineno - 1] + n.col_offset,
                starts[n.end_lineno - 1] + n.end_col_offset]
    nodes = []
    for n in ast.walk(tree):
        kind = type(n).__name__
        row = [kind, span(n)] if isinstance(n, (ast.stmt, ast.alias)) else None
        if isinstance(n, ast.alias):
            row += [n.name, n.asname]
        elif isinstance(n, ast.Name):
            row = [kind, span(n), type(n.ctx).__name__, n.id]
        elif isinstance(n, ast.Compare):
            row = [kind, span(n), [type(op).__name__ for op in n.ops],
                   span(n.left), [span(e) for e in n.comparators]]
        elif isinstance(n, ast.BinOp):
            row = [kind, span(n), type(n.op).__name__, span(n.left), span(n.right)]
        elif isinstance(n, ast.UnaryOp):
            row = [kind, span(n), type(n.op).__name__, span(n.operand)]
        elif isinstance(n, ast.BoolOp):
            row = [kind, span(n), type(n.op).__name__, [span(e) for e in n.values]]
        elif isinstance(n, ast.Call):
            row = [kind, span(n), span(n.func), [span(e) for e in n.args],
                   [[k.arg, span(k.value)] for k in n.keywords]]
        elif isinstance(n, ast.Attribute):
            row = [kind, span(n), type(n.ctx).__name__, span(n.value), n.attr]
        if row is not None:
            nodes.append(row)
    json.dump({'accepted': True, 'nodes': nodes}, sys.stdout, allow_nan=False)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let mut accepted = 0;
    for (label, source, positive) in &cases {
        let mut command = std::process::Command::new(&python);
        command
            .args(["-I", "-S", "-B", "-c", script])
            .current_dir("/")
            .env_clear()
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        if let Some(tmpdir) = std::env::var_os("TMPDIR") {
            command.env("TMPDIR", tmpdir);
        }
        // One bounded child per source, including the two 70 KiB literals.
        let input = serde_json::to_vec(source).unwrap();
        assert!(input.len() < 512 * 1024);
        let output = crate::analysis::run_bounded(command, input, "practical-profile AST oracle")
            .unwrap_or_else(|error| panic!("oracle {label}: {error:?}"));
        let reference: Value = serde_json::from_slice(&output).unwrap();
        let admitted = reference["accepted"].as_bool().unwrap();
        assert_eq!(admitted, *positive, "reference fixture {label}");
        let mut check = || false;
        match parse_module_checked(source, options(), ByteParseLimits::practical(), &mut check) {
            Ok(parsed) => {
                assert!(admitted, "practical accepted reference rejection: {label}");
                let mut expected: Vec<Value> =
                    serde_json::from_value(reference["nodes"].clone()).unwrap();
                expected.sort_by_key(Value::to_string);
                parsed.with_module(|module, _| {
                    assert_eq!(signature(module), expected, "practical shape: {label}");
                });
                assert_eq!(parsed.stats().parse_invocations, 1);
                assert!(std::ptr::eq(parsed.original_bytes(), source.as_slice()));
                accepted += 1;
            }
            Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                assert!(
                    !admitted && !errors.is_empty(),
                    "practical rejection: {label}: {errors:?}"
                );
                assert_eq!(stats.parse_invocations, 1);
            }
            Err(ByteParseFailure::Input(ByteLexFailure::Source(_))) if !admitted => {
                assert_eq!(*label, "bad-utf8", "unexpected source fault: {label}");
            }
            Err(error) => panic!("practical {label}: {error:?}"),
        }
    }
    assert_eq!(
        accepted,
        cases.iter().filter(|(_, _, positive)| *positive).count()
    );
    eprintln!("practical-profile CPython oracle: {} sources; {accepted} accepted, {} rejected; selected statement/expression/alias shapes, operators, contexts and byte spans, not full AST/facts, literal values, pattern fields or rejection class/line parity", cases.len(), cases.len() - accepted);
}

#[test]
fn practical_flat_import_aliases_match_legacy_ast() {
    let aliases = (0..1024)
        .map(|index| format!("name{index} as alias{index}"))
        .collect::<Vec<_>>()
        .join(",");
    for source in [
        format!("import {aliases}\n"),
        format!("from package.module import ({aliases})\n"),
    ] {
        let origin = Cell::new(None);
        assert!(matches!(
            parse_module_checked_observed(
                source.as_bytes(),
                options(),
                ByteParseLimits::default(),
                &mut || false,
                &|failure| origin.set(Some(failure)),
            ),
            Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
        ));
        assert!(
            matches!(
                origin.get().unwrap().cause,
                ResourceCause::Quota {
                    counter: ResourceCounter::ConstructionDepth,
                    ..
                }
            ),
            "strict imports retain their old cumulative construction limit"
        );
        let mut check = || false;
        let parsed = parse_module_checked(
            source.as_bytes(),
            options(),
            ByteParseLimits::practical(),
            &mut check,
        )
        .unwrap();
        let legacy = parse_unchecked(&source, options())
            .try_into_module()
            .unwrap();
        assert!(legacy.errors().is_empty());
        parsed.with_module(|module, _| assert_eq!(module, legacy.syntax()));
        assert!(parsed.stats().construction_entries_peak < 64);
    }
    for source in [
        format!("from root{} import first, second\n", ".field".repeat(300)),
        format!("import root{}, second\n", ".field".repeat(300)),
        format!(
            "def outer():\n    from root{} import first, second\n",
            ".field".repeat(300)
        ),
        format!(
            "class Outer:\n    import root{}, second\n",
            ".field".repeat(300)
        ),
    ] {
        assert!(
            matches!(
                parse_module_checked(
                    source.as_bytes(),
                    options(),
                    ByteParseLimits::practical(),
                    &mut || false
                ),
                Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
            ),
            "a whole alias/header must retain its own construction cost"
        );
    }
}

#[test]
fn practical_large_literals_after_is_and_match_are_payload_bounded() {
    for kib in [60, 70, 80] {
        let payload = "x".repeat(kib * 1024);
        for source in [
            format!("left is '{payload}' is tail\n"),
            format!("match '{payload}':\n case _:pass\n"),
        ] {
            let result = stats(&source, ByteParseLimits::practical());
            assert!(result.lexer.checkpoints > 0);
        }
    }
    let source = format!("left is '{}'\n", "x".repeat(70 * 1024));
    let mut limits = ByteParseLimits::practical();
    limits.lexer.checkpoint_policy = CheckpointPolicy::Live {
        count: 64,
        bytes: 64 * 1024,
    };
    let origin = Cell::new(None);
    assert!(matches!(
        parse_module_checked_observed(
            source.as_bytes(),
            options(),
            limits,
            &mut || false,
            &|failure| origin.set(Some(failure)),
        ),
        Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
    ));
    assert!(matches!(origin.get().unwrap().cause, ResourceCause::Quota {
        counter: ResourceCounter::LexerSnapshotBytes, requested, limit: 65536, ..
    } if requested >= 70 * 1024));
}

#[test]
fn practical_snapshots_follow_retained_values_through_punctuation_trivia_and_eof() {
    let payload = "x".repeat(70 * 1024);
    for source in [format!("'{payload}', # trivia\n"), format!("'{payload}'")] {
        let mut check = || false;
        let mut lexer = ByteLexer::new(
            source.as_bytes(),
            Mode::Module,
            ByteParseLimits::practical().lexer,
            &mut check,
        )
        .unwrap();
        loop {
            let kind = lexer.next_token().unwrap();
            let checkpoint = lexer.checkpoint().unwrap();
            let (count, bytes) = lexer.snapshot_usage();
            assert_eq!(count, 1);
            let value = lexer.take_value().unwrap();
            match &value {
                ByteTokenValue::String(value) | ByteTokenValue::InterpolatedStringMiddle(value) => {
                    assert!(bytes >= value.len());
                    assert!(bytes < value.len() * 3 + 4096);
                }
                ByteTokenValue::None => assert!(bytes < 4096),
                _ => {}
            }
            let before = lexer.stats();
            lexer.rewind(checkpoint).unwrap();
            assert_eq!(lexer.snapshot_usage(), (0, 0));
            assert!(lexer.stats().allocated >= before.allocated);
            assert!(lexer.stats().work >= before.work);
            assert_eq!(lexer.take_value().unwrap(), value);
            if kind.is_eof() {
                break;
            }
        }
    }
}

#[test]
fn practical_nonzero_snapshot_budget_releases_on_drop_rewind_and_foreign_rejection() {
    let source = b"'owned payload',";
    let mut check = || false;
    let mut lexer = ByteLexer::new(
        source,
        Mode::Module,
        ByteParseLimits::practical().lexer,
        &mut check,
    )
    .unwrap();
    lexer.next_token().unwrap();
    let checkpoint = lexer.checkpoint().unwrap();
    let (_, bytes) = lexer.snapshot_usage();
    assert!(bytes > 0);
    drop(checkpoint);
    assert_eq!(lexer.snapshot_usage(), (0, 0));
    drop(lexer);

    let limits = ByteLexerLimits {
        checkpoint_policy: CheckpointPolicy::Live { count: 2, bytes },
        ..ByteLexerLimits::default()
    };
    let mut check = || false;
    let mut lexer = ByteLexer::new(source, Mode::Module, limits, &mut check).unwrap();
    lexer.next_token().unwrap();
    let checkpoint = lexer.checkpoint().unwrap();
    assert_eq!(lexer.snapshot_usage(), (1, bytes));
    drop(checkpoint);
    assert_eq!(lexer.snapshot_usage(), (0, 0));
    let checkpoint = lexer.checkpoint().unwrap();
    let value = lexer.take_value().unwrap();
    let allocated = lexer.stats().allocated;
    lexer.rewind(checkpoint).unwrap();
    assert_eq!(lexer.snapshot_usage(), (0, 0));
    assert_eq!(
        lexer.stats().allocated,
        allocated,
        "adopting state does not refund allocation"
    );
    assert_eq!(lexer.take_value().unwrap(), value);
    let foreign = lexer.checkpoint().unwrap();
    let source_allocated = lexer.stats().allocated;
    let mut other_check = || false;
    let mut other = ByteLexer::new(source, Mode::Module, limits, &mut other_check).unwrap();
    other.next_token().unwrap();
    let other_checkpoint = other.checkpoint().unwrap();
    assert_eq!(
        other.rewind(foreign),
        Err(ByteLexFailure::ForeignCheckpoint)
    );
    assert_eq!(lexer.snapshot_usage(), (0, 0));
    assert_eq!(lexer.stats().allocated, source_allocated);
    assert_eq!(other.snapshot_usage(), (1, bytes));
    other.rewind(other_checkpoint).unwrap();
    assert_eq!(other.snapshot_usage(), (0, 0));
}

#[test]
fn practical_failed_snapshot_creation_releases_its_admitted_lease() {
    let source = b"'owned payload',";
    let mut check = || false;
    let mut probe = ByteLexer::new(
        source,
        Mode::Module,
        ByteParseLimits::practical().lexer,
        &mut check,
    )
    .unwrap();
    probe.next_token().unwrap();
    let initial = probe.stats().allocated;
    let checkpoint = probe.checkpoint().unwrap();
    let (_, bytes) = probe.snapshot_usage();
    drop(checkpoint);
    drop(probe);
    let limits = ByteLexerLimits {
        working: initial + 2 * bytes - 1,
        checkpoint_policy: CheckpointPolicy::Live {
            count: 2,
            bytes: 2 * bytes,
        },
        ..ByteLexerLimits::default()
    };
    let mut check = || false;
    let mut lexer = ByteLexer::new(source, Mode::Module, limits, &mut check).unwrap();
    lexer.next_token().unwrap();
    let first = lexer.checkpoint().unwrap();
    assert_eq!(lexer.snapshot_usage(), (1, bytes));
    assert!(matches!(
        lexer.checkpoint(),
        Err(ByteLexFailure::ResourceLimit)
    ));
    assert_eq!(
        lexer.snapshot_usage(),
        (1, bytes),
        "failed second clone must release its lease"
    );
    assert_eq!(lexer.rewind(first), Err(ByteLexFailure::ResourceLimit));
    assert_eq!(lexer.snapshot_usage(), (0, 0));
    assert_eq!(lexer.next_token(), Err(ByteLexFailure::ResourceLimit));
    assert_eq!(lexer.take_value(), Err(ByteLexFailure::ResourceLimit));
    assert!(matches!(
        lexer.checkpoint(),
        Err(ByteLexFailure::ResourceLimit)
    ));
}

#[test]
fn practical_cancelled_snapshot_creation_releases_only_its_own_lease() {
    let source = b"'owned payload',";
    let armed = Cell::new(false);
    let calls = Cell::new(0);
    let mut check = || {
        if armed.get() {
            calls.set(calls.get() + 1);
        }
        false
    };
    let mut baseline = ByteLexer::new(
        source,
        Mode::Module,
        ByteParseLimits::practical().lexer,
        &mut check,
    )
    .unwrap();
    baseline.next_token().unwrap();
    armed.set(true);
    let checkpoint = baseline.checkpoint().unwrap();
    let total = calls.get();
    drop(checkpoint);
    drop(baseline);
    for threshold in 1..=total {
        let armed = Cell::new(false);
        let calls = Cell::new(0);
        let mut check = || {
            if !armed.get() {
                return false;
            }
            calls.set(calls.get() + 1);
            calls.get() == threshold
        };
        let mut lexer = ByteLexer::new(
            source,
            Mode::Module,
            ByteParseLimits::practical().lexer,
            &mut check,
        )
        .unwrap();
        lexer.next_token().unwrap();
        let first = lexer.checkpoint().unwrap();
        let usage = lexer.snapshot_usage();
        armed.set(true);
        assert!(matches!(lexer.checkpoint(), Err(ByteLexFailure::Cancelled)));
        assert_eq!(lexer.snapshot_usage(), usage);
        let allocated = lexer.stats().allocated;
        assert_eq!(lexer.rewind(first), Err(ByteLexFailure::Cancelled));
        assert_eq!(lexer.snapshot_usage(), (0, 0));
        assert_eq!(lexer.next_token(), Err(ByteLexFailure::Cancelled));
        assert_eq!(lexer.take_value(), Err(ByteLexFailure::Cancelled));
        assert!(matches!(lexer.checkpoint(), Err(ByteLexFailure::Cancelled)));
        assert_eq!(lexer.stats().allocated, allocated);
    }
}

#[test]
fn practical_source_fault_checkpoints_restore_fault_and_release_storage() {
    let source = b"'owned payload' \xff";
    let mut check = || false;
    let mut lexer = ByteLexer::new(
        source,
        Mode::Module,
        ByteParseLimits::practical().lexer,
        &mut check,
    )
    .unwrap();
    lexer.next_token().unwrap();
    let good = lexer.checkpoint().unwrap();
    let fault = lexer.next_token().unwrap_err();
    assert!(matches!(&fault, ByteLexFailure::Source(_)));
    let bad = lexer.checkpoint().unwrap();
    assert_eq!(lexer.snapshot_usage().0, 2);
    lexer.rewind(good).unwrap();
    assert!(matches!(
        lexer.take_value().unwrap(),
        ByteTokenValue::String(_)
    ));
    lexer.rewind(bad).unwrap();
    assert_eq!(lexer.snapshot_usage(), (0, 0));
    assert_eq!(lexer.next_token(), Err(fault.clone()));
    assert_eq!(lexer.take_value(), Err(fault));
}

#[test]
fn practical_repeated_peek_preserves_values_and_consumes_future_tokens_once() {
    let source = b"'original' # trivia\n'future' 999999999999999999999999999999\n";
    let observed = token_stream_observation(
        source,
        &[
            A::Peek2,
            A::Stats,
            A::Peek,
            A::Peek2,
            A::Stats,
            A::TakeValue,
            A::Bump,
            A::Stats,
            A::Bump,
            A::Stats,
            A::TakeValue,
        ],
        ByteParseLimits::practical(),
        &mut || false,
    )
    .unwrap();
    let counts = observed
        .iter()
        .filter_map(|item| match item {
            O::Stats(stats) => Some(*stats),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(counts.len(), 4);
    assert_eq!(counts[0].lexer.tokens, counts[1].lexer.tokens);
    assert_eq!(counts[1].lexer.tokens, counts[2].lexer.tokens);
    assert_eq!(counts[2].lexer.tokens, counts[3].lexer.tokens);
    assert_eq!(counts[1].lookahead_hits - counts[0].lookahead_hits, 2);
    let values = observed
        .iter()
        .filter_map(|item| match item {
            O::Value(value) => Some(value),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        [
            &ByteTokenValue::String("original".into()),
            &ByteTokenValue::String("future".into())
        ]
    );
}

#[test]
fn practical_cached_literal_and_eof_values_match_single_pass_lexing() {
    for source in [
        format!(
            "'{}' 0x{} # trivia\n",
            "payload".repeat(512),
            "f".repeat(512)
        ),
        "f'{name = !r:>{width}}'\n".into(),
        "name # comment without final newline".into(),
    ] {
        let mut expected = Vec::new();
        let mut check = || false;
        let mut lexer = ByteLexer::new(
            source.as_bytes(),
            Mode::Module,
            ByteLexerLimits::default(),
            &mut check,
        )
        .unwrap();
        loop {
            let kind = lexer.next_token().unwrap();
            if !kind.is_trivia() {
                expected.push((lexer.current_token().unwrap(), lexer.take_value().unwrap()));
            }
            if kind.is_eof() {
                break;
            }
        }
        drop(lexer);
        let mut actions = Vec::new();
        for index in 0..expected.len() {
            actions.extend([A::Peek2, A::Peek2, A::Current, A::TakeValue]);
            if index + 1 < expected.len() {
                actions.push(A::Bump);
            }
        }
        let observed = token_stream_observation(
            source.as_bytes(),
            &actions,
            ByteParseLimits::practical(),
            &mut || false,
        )
        .unwrap();
        let current = observed
            .iter()
            .filter_map(|item| match item {
                O::Current(token) => Some(token),
                _ => None,
            })
            .collect::<Vec<_>>();
        let values = observed
            .iter()
            .filter_map(|item| match item {
                O::Value(value) => Some(value),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            current,
            expected.iter().map(|(token, _)| token).collect::<Vec<_>>()
        );
        assert_eq!(
            values,
            expected.iter().map(|(_, value)| value).collect::<Vec<_>>()
        );
    }
}

#[test]
fn practical_peek_preserves_taken_values_and_source_faults_without_caching_faults() {
    let observed = token_stream_observation(
        b"'current' \xff",
        &[A::TakeValue, A::Peek, A::Current, A::Peek, A::TakeValue],
        ByteParseLimits::practical(),
        &mut || false,
    )
    .unwrap();
    assert!(
        matches!(&observed[0], O::Value(ByteTokenValue::String(value)) if &**value == "current")
    );
    let O::Fault(first) = &observed[1] else {
        panic!("missing source fault")
    };
    let O::Current(current) = &observed[2] else {
        panic!("missing restored current")
    };
    assert_eq!(current.kind(), TokenKind::String);
    let O::Fault(second) = &observed[3] else {
        panic!("missing repeated fault")
    };
    assert_eq!(first, second);
    assert!(matches!(&observed[4], O::Value(ByteTokenValue::None)));
}

#[test]
fn practical_journal_restores_recovery_prefix_and_non_lifo_branches() {
    let source = b"(one()\n# retained\ntwo()\nthree()\n";
    let recovery =
        token_checkpoint_observation(source, 4, ByteParseLimits::practical(), &mut || false)
            .unwrap();
    assert_ne!(recovery.before, recovery.relexed);
    assert_eq!(recovery.before, recovery.restored);
    assert_eq!(recovery.before_current, recovery.restored_current);

    let observations = token_stream_observation(
        source,
        &[
            A::Bump,
            A::Bump,
            A::Bump,
            A::Bump,
            A::Checkpoint(0),
            A::Relex,
            A::Bump,
            A::Retained,
            A::Current,
            A::Checkpoint(1),
            A::Rewind(0),
            A::Bump,
            A::Bump,
            A::Rewind(1),
            A::Retained,
            A::Current,
        ],
        ByteParseLimits::practical(),
        &mut || false,
    )
    .unwrap();
    let O::Retained(first) = &observations[0] else {
        panic!("missing first branch")
    };
    let O::Retained(restored) = &observations[2] else {
        panic!("missing restored branch")
    };
    assert_eq!(first, restored);
    let O::Current(first) = observations[1] else {
        panic!("missing first current")
    };
    let O::Current(restored) = observations[3] else {
        panic!("missing restored current")
    };
    assert_eq!(first, restored);
}

#[test]
fn practical_journal_stops_recording_after_last_checkpoint_release() {
    let observed = token_stream_observation(
        b"one two three four five",
        &[
            A::Checkpoint(0),
            A::Bump,
            A::Stats,
            A::Release(0),
            A::Bump,
            A::Stats,
            A::Retained,
            A::Checkpoint(0),
            A::Bump,
            A::Rewind(0),
            A::Stats,
            A::Retained,
        ],
        ByteParseLimits::practical(),
        &mut || false,
    )
    .unwrap();
    let O::Stats(first) = observed[0] else {
        panic!("missing first stats")
    };
    let O::Stats(released) = observed[1] else {
        panic!("missing released stats")
    };
    let O::Stats(restored) = observed[3] else {
        panic!("missing restored stats")
    };
    assert_eq!(first.token_history_events, 1);
    assert_eq!(released.token_history_events, first.token_history_events);
    assert_eq!(
        restored.token_history_events,
        first.token_history_events + 1
    );
    assert!(restored.parser_work > released.parser_work);
    assert!(restored.parser_working >= released.parser_working);
    let O::Retained(before) = &observed[2] else {
        panic!("missing saved prefix")
    };
    let O::Retained(after) = &observed[4] else {
        panic!("missing restored prefix")
    };
    assert_eq!(before, after);
}

#[test]
fn practical_journal_non_lifo_branches_survive_many_reclaimed_epochs() {
    let source = "name ".repeat(257);
    let mut actions = Vec::new();
    for _ in 0..128 {
        actions.extend([
            A::Checkpoint(0),
            A::Bump,
            A::Checkpoint(1),
            A::Retained,
            A::Current,
            A::Rewind(0),
            A::Bump,
            A::Bump,
            A::Rewind(1),
            A::Retained,
            A::Current,
            A::Bump,
        ]);
    }
    let observations = token_stream_observation(
        source.as_bytes(),
        &actions,
        ByteParseLimits::practical(),
        &mut || false,
    )
    .unwrap();
    assert_eq!(observations.len(), 128 * 4);
    for epoch in observations.chunks_exact(4) {
        let (O::Retained(before), O::Current(current), O::Retained(after), O::Current(restored)) =
            (&epoch[0], &epoch[1], &epoch[2], &epoch[3])
        else {
            panic!("missing epoch observations")
        };
        assert_eq!(before, after);
        assert_eq!(current, restored);
    }
}

#[test]
fn practical_live_snapshot_leases_release_but_never_refund_work() {
    let limits = ByteLexerLimits {
        checkpoints: 0, // Unused by the explicitly different practical policy.
        checkpoint_policy: CheckpointPolicy::Live {
            count: 1,
            bytes: 4096,
        },
        ..ByteLexerLimits::default()
    };
    let mut check = || false;
    let mut lexer = ByteLexer::new(b"name", Mode::Module, limits, &mut check).unwrap();
    lexer.next_token().unwrap();
    for _ in 0..2048 {
        let checkpoint = lexer.checkpoint().unwrap();
        let before = lexer.stats();
        lexer.rewind(checkpoint).unwrap();
        assert!(lexer.stats().work >= before.work);
        assert!(lexer.stats().allocated >= before.allocated);
    }
    assert_eq!(lexer.stats().checkpoints, 2048);
    let checkpoint = lexer.checkpoint().unwrap();
    assert!(matches!(
        lexer.checkpoint(),
        Err(ByteLexFailure::ResourceLimit)
    ));
    drop(checkpoint);
    assert!(
        matches!(lexer.checkpoint(), Err(ByteLexFailure::ResourceLimit)),
        "failure stays sticky after lease release"
    );
}

#[test]
fn practical_cache_hit_cancellation_is_sticky() {
    for actions in [
        vec![A::Peek2, A::Peek2, A::TakeValue],
        vec![
            A::Checkpoint(0),
            A::Peek2,
            A::Rewind(0),
            A::Checkpoint(0),
            A::Peek2,
            A::Peek2,
        ],
    ] {
        let calls = Cell::new(0);
        token_stream_observation(
            b"one two three",
            &actions,
            ByteParseLimits::practical(),
            &mut || {
                calls.set(calls.get() + 1);
                false
            },
        )
        .unwrap();
        // The observation helper also retries operations and any owned rewind after
        // terminal failure. A cleared/non-sticky failure becomes InvalidState instead.
        // Sweep every actual poll, including cached hits and restoration polls.
        for threshold in 1..=calls.get() {
            let mut count = 0;
            let result = token_stream_observation(
                b"one two three",
                &actions,
                ByteParseLimits::practical(),
                &mut || {
                    count += 1;
                    count == threshold
                },
            );
            assert!(matches!(
                result,
                Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
            ));
        }
    }
}

#[test]
fn practical_tiny_snapshot_and_work_quotas_report_actual_typed_operands() {
    for counter in [
        ResourceCounter::LexerLiveCheckpoints,
        ResourceCounter::LexerSnapshotBytes,
        ResourceCounter::ParserWork,
    ] {
        let mut limits = ByteParseLimits::practical();
        match counter {
            ResourceCounter::LexerLiveCheckpoints => {
                limits.lexer.checkpoint_policy = CheckpointPolicy::Live {
                    count: 0,
                    bytes: 4096,
                }
            }
            ResourceCounter::LexerSnapshotBytes => {
                limits.lexer.checkpoint_policy = CheckpointPolicy::Live {
                    count: 64,
                    bytes: 0,
                }
            }
            ResourceCounter::ParserWork => limits.parser_work = 0,
            _ => unreachable!(),
        }
        let failure = Cell::new(None);
        assert!(matches!(
            parse_module_checked_observed(
                b"left is right\n",
                options(),
                limits,
                &mut || false,
                &|value| failure.set(Some(value))
            ),
            Err(ByteParseFailure::Input(ByteLexFailure::ResourceLimit))
        ));
        let ResourceCause::Quota {
            counter: actual,
            used,
            requested,
            limit,
        } = failure.get().unwrap().cause
        else {
            panic!("untyped failure")
        };
        assert_eq!(actual, counter);
        assert_eq!(limit, 0);
        assert!(used + requested > limit);
    }
}

#[test]
fn practical_literals_trivia_eof_and_diagnostics_match_strict() {
    for source in [
        "value=9999999999999999999999999999999999999999999999999999999\n",
        "value is not other not in collection # trailing\n",
        "type Pair = tuple[int, str]\n",
        "match value:\n case [first, *rest]:pass\n",
        "text=f'{name = !r:>{width}}'\n",
        "'one' 'two'\n# final comment",
        "value=0xg\n",
        "type 0xg\n",
        "match 0xg:\n case _:pass\n",
        "value=(one\n# comment\ntwo\n",
        "import first as, second\n",
        "from package.module import (first as, second)\n",
    ] {
        let mut strict_check = || false;
        let strict = parse_module_checked(
            source.as_bytes(),
            options(),
            ByteParseLimits::default(),
            &mut strict_check,
        );
        let mut practical_check = || false;
        let practical = parse_module_checked(
            source.as_bytes(),
            options(),
            ByteParseLimits::practical(),
            &mut practical_check,
        );
        match (strict, practical) {
            (Ok(strict), Ok(practical)) => {
                assert_eq!(strict.tokens(), practical.tokens());
                let legacy = parse_unchecked(source, options())
                    .try_into_module()
                    .unwrap();
                practical.with_module(|module, _| {
                    // Debug f-string source owners intentionally differ, so compare
                    // literal source/ranges via the existing parser suites instead.
                    if !source.contains("f'") {
                        assert_eq!(module, legacy.syntax());
                    }
                });
            }
            (
                Err(ByteParseFailure::Rejected {
                    errors: a,
                    unsupported: ua,
                    ..
                }),
                Err(ByteParseFailure::Rejected {
                    errors: b,
                    unsupported: ub,
                    ..
                }),
            ) => {
                assert_eq!(a, b);
                assert_eq!(ua, ub);
            }
            (a, b) => panic!("profile mismatch for {source:?}: {a:?} / {b:?}"),
        }
    }
}
