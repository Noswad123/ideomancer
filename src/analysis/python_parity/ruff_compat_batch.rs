//! Integrated G4 profile: sources are parsed by the oracle, never executed.
use super::ruff_facts_batch::source;
use super::*;

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; bounded combined statement-production direct AST oracle"]
fn statement_productions_try_sections_star_target_contexts_and_spans_match_trusted_ast() {
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_python_ast::{self as ast, PythonVersion};
    use ruff_python_parser::byte::{parse_module_checked, ByteParseFailure, ByteParseLimits};
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};
    use ruff_text_size::Ranged;
    use serde_json::{json, Value};

    fn span(node: &impl Ranged) -> Value {
        json!([node.start().to_usize(), node.end().to_usize()])
    }
    fn suite(body: &[ast::Stmt]) -> Vec<Value> {
        body.iter().map(span).collect()
    }
    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
                if let ast::Stmt::Try(node) = stmt {
                    let handlers: Vec<_> = node
                        .handlers
                        .iter()
                        .map(|handler| {
                            let ast::ExceptHandler::ExceptHandler(handler) = handler;
                            json!([
                                span(handler),
                                handler.type_.as_deref().map(span),
                                handler.name.as_ref().map(|name| name.id.as_str()),
                                suite(&handler.body)
                            ])
                        })
                        .collect();
                    self.0.push(json!([
                        if node.is_star { "TryStar" } else { "Try" },
                        span(node),
                        suite(&node.body),
                        handlers,
                        suite(&node.orelse),
                        suite(&node.finalbody)
                    ]));
                }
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
                    ast::Expr::Starred(n) => Some(json!([
                        "Starred",
                        span(n),
                        format!("{:?}", n.ctx),
                        [span(n.value.as_ref())]
                    ])),
                    ast::Expr::Tuple(n) => Some(json!([
                        "Tuple",
                        span(n),
                        format!("{:?}", n.ctx),
                        n.elts.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Expr::List(n) => Some(json!([
                        "List",
                        span(n),
                        format!("{:?}", n.ctx),
                        n.elts.iter().map(span).collect::<Vec<_>>()
                    ])),
                    ast::Expr::Attribute(n) => Some(json!([
                        "Attribute",
                        span(n),
                        format!("{:?}", n.ctx),
                        [span(n.value.as_ref())],
                        n.attr.id.as_str()
                    ])),
                    ast::Expr::Subscript(n) => Some(json!([
                        "Subscript",
                        span(n),
                        format!("{:?}", n.ctx),
                        [span(n.value.as_ref()), span(n.slice.as_ref())]
                    ])),
                    _ => None,
                };
                if let Some(row) = row {
                    self.0.push(row);
                }
                visitor::walk_expr(self, expr);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        nodes.0.sort_by_key(Value::to_string);
        nodes.0
    }

    // Independent direct grammar inventory, not the fixed complete-facts group.
    let mut cases = Vec::new();
    for target in [
        "*item",
        "* *item",
        "* * *item",
        "*(*item)",
        "*(*item,)",
        "*[*item]",
        "[head,*[inner,*tail]]",
        "[*left,*right]",
        "(*left,*right)",
        "[head,* *item]",
        "[head,(*(*item))]",
        "[*[* *item]]",
        "*obj.attr",
        "*obj[key]",
        "(*items,).attr",
        "[*items][key]",
        "obj[(*items,)]",
        "obj[[*items]]",
        "(* # ordinary\n *item,)",
        "* \\\n *item",
    ] {
        for groups in 0..=3 {
            let target = format!("{}{target}{}", "(".repeat(groups), ")".repeat(groups));
            for template in [
                "for TARGET in items: body()\n",
                "with manager() as TARGET: body()\n",
                "async for TARGET in items: body()\n",
                "async with manager() as TARGET: body()\n",
                "value=[item for TARGET in items]\n",
                "value=[item async for TARGET in items]\n",
                "TARGET = items\n",
                "first = TARGET = items\n",
            ] {
                let text = template.replace("TARGET", &target);
                cases.push(text.clone());
                cases.push(format!(
                    "def outer():\n{}",
                    text.lines()
                        .map(|line| format!(" {line}\n"))
                        .collect::<String>()
                ));
            }
        }
    }
    assert_eq!(cases.len(), 1280);
    for body in [
        "pass",
        "eval(); value=factory()",
        "import package; consume(value)",
    ] {
        for handlers in [
            "",
            "except: handle()\n",
            "except Error as error: handle(error)\n",
            "except* Error as error: handle(error)\n",
            "except: first()\nexcept Error: second()\n",
        ] {
            for with_else in [false, true] {
                for with_finally in [false, true] {
                    let text = format!(
                        "try: # type: ignore[try]\n # ordinary\n {body}\n{handlers}{}{}",
                        if with_else {
                            "else: # ordinary\n other() # type: ignore\n"
                        } else {
                            ""
                        },
                        if with_finally {
                            "finally: finish()\n"
                        } else {
                            ""
                        }
                    );
                    for wrapper in ["BODY", "class Container:\nBODY", "if ready:\nBODY"] {
                        let nested = if wrapper == "BODY" {
                            text.clone()
                        } else {
                            wrapper.replace(
                                "BODY",
                                &text
                                    .lines()
                                    .map(|line| format!(" {line}\n"))
                                    .collect::<String>(),
                            )
                        };
                        for newline in ["\n", "\r\n", "\r"] {
                            cases.push(nested.replace('\n', newline));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases.len(), 1820);
    for text in [
        "try: pass\nelse: pass\nfinally: pass\n",
        "try: eval(); value=factory()\nelse: other()\nfinally: finish()\n",
        "def outer():\n try: pass\n else: pass\n finally: pass\n",
        "try: pass\nfinally: pass\nelse: pass\n",
    ] {
        cases.push(text.to_owned());
    }
    assert_eq!(cases.len(), 1824);
    for body in [
        " def child():\n  return factory()\n",
        " class Child(Base):\n  value=factory()\n",
        " if ready():\n  for item in items:\n   consume(item)\n",
    ] {
        for newline in ["\n", "\r\n", "\r"] {
            cases.push(
                format!("try:\n{body}else: other()\nfinally: finish()\n").replace('\n', newline),
            );
        }
    }
    assert_eq!(cases.len(), 1833);
    let positive_start = cases.len();
    // ONLY_AST controls: do not substitute compiler binding/control-flow legality.
    for text in [
        "try: body()\nexcept: first()\nexcept Error: second()\n",
        "try: body()\nexcept* Error: return\n",
        "try: body()\nexcept* Error: break\n",
        "try: body()\nexcept* Error: continue\n",
        "for *item in items: pass\n",
        "with manager() as *item: pass\n",
        "for *(*item,) in items: pass\n",
        "with manager() as *[*item]: pass\n",
        "for [head,*[inner,*tail]] in items: pass\n",
        "for [*left,*right] in items: pass\n",
        "value=[*left,*right]\n",
        "consume(*left,*right)\n",
    ] {
        cases.push(text.to_owned());
    }
    assert_eq!(cases.len(), 1845);

    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
rows = []
for text, byte_input in json.load(sys.stdin):
    try:
        tree = ast.parse(text.encode('utf-8') if byte_input else text, type_comments=True)
    except SyntaxError as error:
        rows.append({'accepted': False, 'class': type(error).__name__, 'line': error.lineno})
        continue
    original = text.encode('utf-8')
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
    def suite(body):
        return [span(n) for n in body]
    nodes = []
    for n in ast.walk(tree):
        if isinstance(n, (ast.Try, ast.TryStar)):
            handlers = [[span(h), None if h.type is None else span(h.type), h.name,
                         suite(h.body)] for h in n.handlers]
            nodes.append([type(n).__name__, span(n), suite(n.body), handlers,
                          suite(n.orelse), suite(n.finalbody)])
        elif isinstance(n, ast.Name):
            nodes.append(['Name', span(n), type(n.ctx).__name__, n.id])
        elif isinstance(n, (ast.Starred, ast.Tuple, ast.List, ast.Attribute, ast.Subscript)):
            if isinstance(n, (ast.Tuple, ast.List)):
                children = [span(e) for e in n.elts]
            elif isinstance(n, ast.Subscript):
                children = [span(n.value), span(n.slice)]
            else:
                children = [span(n.value)]
            row = [type(n).__name__, span(n), type(n.ctx).__name__, children]
            if isinstance(n, ast.Attribute):
                row.append(n.attr)
            nodes.append(row)
    rows.append({'accepted': True, 'nodes': nodes})
json.dump(rows, sys.stdout, allow_nan=False)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let options = ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true);
    let mut accepted = 0;
    for (batch_index, batch) in cases.chunks(24).enumerate() {
        let inputs: Vec<_> = batch
            .iter()
            .flat_map(|text| [(text, false), (text, true)])
            .collect();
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
        let stdin = serde_json::to_vec(&inputs).unwrap();
        assert!(stdin.len() < 32 * 1024);
        let output =
            crate::analysis::run_bounded(command, stdin, "statement-production direct AST oracle")
                .unwrap();
        let rows: Vec<Value> = serde_json::from_slice(&output).unwrap();
        assert_eq!(rows.len(), inputs.len());
        for (index, (text, pair)) in batch.iter().zip(rows.chunks_exact(2)).enumerate() {
            let case = batch_index * 24 + index;
            assert_eq!(pair[0], pair[1], "independent str/bytes {case}: {text:?}");
            let admitted = pair[0]["accepted"].as_bool().unwrap();
            if case >= positive_start {
                assert!(admitted, "AST-only positive {case}: {text:?}");
            }
            let mut expected = if admitted {
                serde_json::from_value::<Vec<Value>>(pair[0]["nodes"].clone()).unwrap()
            } else {
                // Class/line are reference observations only, never a native
                // diagnostic certificate or a Generic grammar witness.
                assert_eq!(pair[0]["class"], "SyntaxError");
                assert!(pair[0]["line"].is_u64());
                Vec::new()
            };
            expected.sort_by_key(Value::to_string);
            let text_ast = parse_unchecked(text, options.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                text_ast.has_no_syntax_errors(),
                admitted,
                "text admission {case}: {text:?}: {:?}",
                text_ast.errors()
            );
            if admitted {
                assert_eq!(
                    signature(text_ast.syntax()),
                    expected,
                    "text shape {case}: {text:?}"
                );
            }
            let mut check = || false;
            let mut callbacks = 0;
            match parse_module_checked(
                text.as_bytes(),
                options.clone(),
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    assert!(
                        admitted,
                        "byte accepted reference rejection {case}: {text:?}"
                    );
                    byte.with_module(|module, tokens| {
                        callbacks += 1;
                        assert_eq!(tokens, text_ast.tokens());
                        assert_eq!(signature(module), expected, "byte shape {case}: {text:?}");
                    });
                    assert!(std::ptr::eq(byte.original_bytes(), text.as_bytes()));
                    assert_eq!(byte.stats().parse_invocations, 1);
                    accepted += 1;
                }
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(
                        !admitted && !errors.is_empty(),
                        "byte admission {case}: {text:?}: {errors:?}"
                    );
                    assert_eq!(stats.parse_invocations, 1);
                }
                Err(error) => panic!("byte {case}: {text:?}: {error:?}"),
            }
            assert_eq!(callbacks, usize::from(admitted));
        }
    }
    assert!(accepted > 0 && accepted < cases.len());
    eprintln!("statement-production direct AST oracle: {} sources / {} str+bytes rows; {accepted} accepted, {} rejected; rejection class/line oracle-only", cases.len(), cases.len() * 2, cases.len() - accepted);
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; bounded grouping-precedence admission and accepted AST structure"]
fn grouping_precedence_admission_structure_spans_and_contexts_match_trusted_ast() {
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_python_ast::{self as ast, PythonVersion};
    use ruff_python_parser::byte::{parse_module_checked, ByteParseFailure, ByteParseLimits};
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};
    use ruff_text_size::Ranged;
    use serde_json::{json, Value};

    fn span(n: &impl Ranged) -> Value {
        json!([n.start().to_usize(), n.end().to_usize()])
    }
    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                let row = match expr {
                    ast::Expr::Name(n) => {
                        json!(["Name", span(n), format!("{:?}", n.ctx), n.id.as_str()])
                    }
                    ast::Expr::Starred(n) => json!([
                        "Starred",
                        span(n),
                        format!("{:?}", n.ctx),
                        span(n.value.as_ref())
                    ]),
                    ast::Expr::List(n) => json!([
                        "List",
                        span(n),
                        format!("{:?}", n.ctx),
                        n.elts.iter().map(span).collect::<Vec<_>>()
                    ]),
                    ast::Expr::Tuple(n) => json!([
                        "Tuple",
                        span(n),
                        format!("{:?}", n.ctx),
                        n.elts.iter().map(span).collect::<Vec<_>>()
                    ]),
                    ast::Expr::Set(n) => {
                        json!(["Set", span(n), n.elts.iter().map(span).collect::<Vec<_>>()])
                    }
                    ast::Expr::Dict(n) => json!([
                        "Dict",
                        span(n),
                        n.items
                            .iter()
                            .map(|item| json!([item.key.as_ref().map(span), span(&item.value)]))
                            .collect::<Vec<_>>()
                    ]),
                    ast::Expr::Compare(n) => json!([
                        "Compare",
                        span(n),
                        n.ops.iter().map(|op| format!("{op:?}")).collect::<Vec<_>>(),
                        span(n.left.as_ref()),
                        n.comparators.iter().map(span).collect::<Vec<_>>()
                    ]),
                    ast::Expr::BoolOp(n) => json!([
                        "BoolOp",
                        span(n),
                        format!("{:?}", n.op),
                        n.values.iter().map(span).collect::<Vec<_>>()
                    ]),
                    ast::Expr::BinOp(n) => json!([
                        "BinOp",
                        span(n),
                        format!("{:?}", n.op),
                        span(n.left.as_ref()),
                        span(n.right.as_ref())
                    ]),
                    ast::Expr::UnaryOp(n) => json!([
                        "UnaryOp",
                        span(n),
                        format!("{:?}", n.op),
                        span(n.operand.as_ref())
                    ]),
                    ast::Expr::Attribute(n) => json!([
                        "Attribute",
                        span(n),
                        format!("{:?}", n.ctx),
                        span(n.value.as_ref()),
                        n.attr.id.as_str()
                    ]),
                    ast::Expr::Subscript(n) => json!([
                        "Subscript",
                        span(n),
                        format!("{:?}", n.ctx),
                        span(n.value.as_ref()),
                        span(n.slice.as_ref())
                    ]),
                    ast::Expr::Call(n) => json!([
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
                    ]),
                    other => panic!("unexpected synthetic expression: {other:?}"),
                };
                self.0.push(row);
                visitor::walk_expr(self, expr);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        nodes.0.sort_by_key(Value::to_string);
        nodes.0
    }

    let mut cases = Vec::new();
    for template in ["[*EXPR]", "(*EXPR,)", "{*EXPR}", "{**EXPR}"] {
        for tail in [
            "< b", "<= b", "> b", ">= b", "== b", "!= b", "in b", "not in b", "is b", "is not b",
            "< b <= c", "and b", "or b", "+ b < c", "| b < c", "<< b < c", "** b < c",
        ] {
            for expr in [format!("(a) {tail}"), format!("((a) {tail})")] {
                cases.push(format!("value={}\n", template.replace("EXPR", &expr)));
            }
        }
        for head in ["(a).attr", "(a)[key]", "(a)()", "-(a)", "~(a)"] {
            for grouped in [false, true] {
                let expr = format!("{head} < b");
                let expr = if grouped { format!("({expr})") } else { expr };
                cases.push(format!("value={}\n", template.replace("EXPR", &expr)));
            }
        }
        for expr in ["(a)", "(a).attr", "(a)[key]", "(a)()", "(a) + b", "(a) | b"] {
            cases.push(format!("value={}\n", template.replace("EXPR", expr)));
        }
    }
    assert_eq!(cases.len(), 200);
    for newline in ["\n", "\r\n", "\r"] {
        for expr in [
            "[*(a) # ordinary\n < b]",
            "{**(a) # ordinary\n or b}",
            "[*((a) # ordinary\n < b)]",
            "{**((a) # ordinary\n or b)}",
            "[(*((a).attr < b[key]),), {*((a) and b)}]",
        ] {
            cases.push(format!("def outer():\n return {expr}\n").replace('\n', newline));
        }
    }
    for text in [
        "f(*(a) < b)\n",
        "f(**a < b)\n",
        "f(*(a) or b, **(a) and b)\n",
        "return [*((a) < b)]\n",
        "break\ncontinue\n",
    ] {
        cases.push(text.to_owned());
    }
    assert_eq!(cases.len(), 220);
    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
rows = []
for text, byte_input in json.load(sys.stdin):
    try:
        tree = ast.parse(text.encode('utf-8') if byte_input else text, type_comments=True)
    except SyntaxError:
        rows.append({'accepted': False})
        continue
    original = text.encode('utf-8')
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
        return [starts[n.lineno - 1] + n.col_offset, starts[n.end_lineno - 1] + n.end_col_offset]
    nodes = []
    for n in ast.walk(tree):
        if not isinstance(n, ast.expr):
            continue
        row = [type(n).__name__, span(n)]
        if isinstance(n, ast.Name):
            row += [type(n.ctx).__name__, n.id]
        elif isinstance(n, ast.Starred):
            row += [type(n.ctx).__name__, span(n.value)]
        elif isinstance(n, (ast.List, ast.Tuple)):
            row += [type(n.ctx).__name__, [span(e) for e in n.elts]]
        elif isinstance(n, ast.Set):
            row += [[span(e) for e in n.elts]]
        elif isinstance(n, ast.Dict):
            row += [[[None if k is None else span(k), span(v)] for k, v in zip(n.keys, n.values)]]
        elif isinstance(n, ast.Compare):
            row += [[type(op).__name__ for op in n.ops], span(n.left), [span(e) for e in n.comparators]]
        elif isinstance(n, ast.BoolOp):
            row += [type(n.op).__name__, [span(e) for e in n.values]]
        elif isinstance(n, ast.BinOp):
            row += [type(n.op).__name__, span(n.left), span(n.right)]
        elif isinstance(n, ast.UnaryOp):
            row += [type(n.op).__name__, span(n.operand)]
        elif isinstance(n, ast.Attribute):
            row += [type(n.ctx).__name__, span(n.value), n.attr]
        elif isinstance(n, ast.Subscript):
            row += [type(n.ctx).__name__, span(n.value), span(n.slice)]
        elif isinstance(n, ast.Call):
            row += [span(n.func), [span(e) for e in n.args], [[k.arg, span(k.value)] for k in n.keywords]]
        else:
            raise AssertionError(type(n).__name__)
        nodes.append(row)
    rows.append({'accepted': True, 'nodes': nodes})
json.dump(rows, sys.stdout, allow_nan=False)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let options = ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true);
    let mut accepted = 0;
    for batch in cases.chunks(24) {
        let inputs: Vec<_> = batch
            .iter()
            .flat_map(|text| [(text, false), (text, true)])
            .collect();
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
        let stdin = serde_json::to_vec(&inputs).unwrap();
        assert!(stdin.len() < 32 * 1024);
        let output =
            crate::analysis::run_bounded(command, stdin, "grouping-precedence direct AST oracle")
                .unwrap();
        let rows: Vec<Value> = serde_json::from_slice(&output).unwrap();
        assert_eq!(rows.len(), inputs.len());
        for (text, pair) in batch.iter().zip(rows.chunks_exact(2)) {
            assert_eq!(pair[0], pair[1], "independent str/bytes: {text:?}");
            let admitted = pair[0]["accepted"].as_bool().unwrap();
            let mut expected = if admitted {
                serde_json::from_value::<Vec<Value>>(pair[0]["nodes"].clone()).unwrap()
            } else {
                Vec::new()
            };
            expected.sort_by_key(Value::to_string);
            let parsed = parse_unchecked(text, options.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                parsed.has_no_syntax_errors(),
                admitted,
                "text admission: {text:?}: {:?}",
                parsed.errors()
            );
            if admitted {
                assert_eq!(signature(parsed.syntax()), expected, "text shape: {text:?}");
            }
            let mut check = || false;
            let mut callbacks = 0;
            match parse_module_checked(
                text.as_bytes(),
                options.clone(),
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    assert!(admitted, "byte accepted reference rejection: {text:?}");
                    assert!(std::ptr::eq(byte.original_bytes(), text.as_bytes()));
                    assert_eq!(byte.stats().parse_invocations, 1);
                    byte.with_module(|module, tokens| {
                        callbacks += 1;
                        assert_eq!(tokens, parsed.tokens());
                        assert_eq!(signature(module), expected, "byte shape: {text:?}");
                    });
                    accepted += 1;
                }
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(
                        !admitted && !errors.is_empty(),
                        "byte admission: {text:?}: {errors:?}"
                    );
                    assert_eq!(stats.parse_invocations, 1);
                }
                Err(error) => panic!("{text:?}: {error:?}"),
            }
            assert_eq!(callbacks, usize::from(admitted));
        }
    }
    assert!(accepted > 0 && accepted < cases.len());
    eprintln!("grouping-precedence oracle: {} sources / {} str+bytes rows; {accepted} accepted; admission and accepted AST only, no rejection exception certification", cases.len(), cases.len() * 2);
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; direct nested-star admission and accepted AST only"]
fn nested_star_expression_admission_structure_contexts_and_spans_match_trusted_ast() {
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_python_ast::{self as ast, PythonVersion};
    use ruff_python_parser::byte::{parse_module_checked, ByteParseFailure, ByteParseLimits};
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};
    use ruff_text_size::Ranged;
    use serde_json::{json, Value};

    fn span(n: &impl Ranged) -> Value {
        json!([n.start().to_usize(), n.end().to_usize()])
    }
    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Children(Vec<Value>);
        impl<'a> Visitor<'a> for Children {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                self.0.push(span(expr));
            }
        }
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
                if let ast::Stmt::ClassDef(n) = stmt {
                    self.0.push(json!([
                        "ClassDef",
                        span(n),
                        n.name.id.as_str(),
                        n.arguments
                            .as_ref()
                            .map(|args| args.args.iter().map(span).collect::<Vec<_>>())
                            .unwrap_or_default(),
                        n.body.iter().map(span).collect::<Vec<_>>()
                    ]));
                }
                visitor::walk_stmt(self, stmt);
            }
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                let (kind, ctx, detail) = match expr {
                    ast::Expr::Name(n) => ("Name", Some(n.ctx), json!(n.id.as_str())),
                    ast::Expr::Starred(n) => ("Starred", Some(n.ctx), Value::Null),
                    ast::Expr::Tuple(n) => ("Tuple", Some(n.ctx), Value::Null),
                    ast::Expr::List(n) => ("List", Some(n.ctx), Value::Null),
                    ast::Expr::Set(_) => ("Set", None, Value::Null),
                    ast::Expr::Attribute(n) => {
                        ("Attribute", Some(n.ctx), json!(n.attr.id.as_str()))
                    }
                    ast::Expr::Call(n) => (
                        "Call",
                        None,
                        json!([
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
                        ]),
                    ),
                    ast::Expr::Generator(n) => (
                        "GeneratorExp",
                        None,
                        json!([
                            span(n.elt.as_ref()),
                            n.generators
                                .iter()
                                .map(|g| json!([
                                    span(&g.target),
                                    span(&g.iter),
                                    g.ifs.iter().map(span).collect::<Vec<_>>(),
                                    g.is_async
                                ]))
                                .collect::<Vec<_>>()
                        ]),
                    ),
                    ast::Expr::BinOp(n) => (
                        "BinOp",
                        None,
                        json!([
                            format!("{:?}", n.op),
                            span(n.left.as_ref()),
                            span(n.right.as_ref())
                        ]),
                    ),
                    ast::Expr::If(n) => (
                        "IfExp",
                        None,
                        json!([
                            span(n.test.as_ref()),
                            span(n.body.as_ref()),
                            span(n.orelse.as_ref())
                        ]),
                    ),
                    ast::Expr::Compare(n) => (
                        "Compare",
                        None,
                        json!([
                            n.ops.iter().map(|op| format!("{op:?}")).collect::<Vec<_>>(),
                            span(n.left.as_ref()),
                            n.comparators.iter().map(span).collect::<Vec<_>>()
                        ]),
                    ),
                    ast::Expr::BoolOp(n) => (
                        "BoolOp",
                        None,
                        json!([
                            format!("{:?}", n.op),
                            n.values.iter().map(span).collect::<Vec<_>>()
                        ]),
                    ),
                    other => panic!("unexpected synthetic expression: {other:?}"),
                };
                // Compare immediate expression edges independently of the two
                // visitors' evaluation/source traversal order, including generators.
                let mut children = Children::default();
                visitor::walk_expr(&mut children, expr);
                children.0.sort_by_key(Value::to_string);
                self.0.push(json!([
                    kind,
                    span(expr),
                    ctx.map(|ctx| format!("{ctx:?}")),
                    detail,
                    children.0
                ]));
                visitor::walk_expr(self, expr);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        nodes.0.sort_by_key(Value::to_string);
        nodes.0
    }

    // Independent finite grammar inventory, not the complete-facts replay group.
    let mut cases = Vec::new();
    for operand in [
        "* *items",
        "* * *items",
        "* *items + other",
        "* *items if ready else other",
        "*(*items)",
        "*(*(*items))",
        "* # ordinary\n *items",
        "* \\\n *items",
        "*(*items,)",
        "*[*items]",
        "*{*items}",
        "*(*items,).attr",
        "*(item for item in items)",
        "*[*(*items,), *other]",
        "*items + other",
        "*items if ready else other",
        "*(items) < other",
        "*(items) or other",
    ] {
        for template in ["f(OPERAND)\n", "class Container(OPERAND): pass\n"] {
            for newline in ["\n", "\r\n", "\r"] {
                cases.push(template.replace("OPERAND", operand).replace('\n', newline));
            }
        }
    }
    for text in [
        "*items = values\n",
        "[*left, *right] = values\n",
        "f(a=left, a=right)\n",
        "return\n",
        "[* *items]\n",
        "def outer():\n return f(* *items)\n",
        "f([g(* *items)])\n",
    ] {
        cases.push(text.to_owned());
    }
    assert_eq!(cases.len(), 115);
    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
rows = []
for text, byte_input in json.load(sys.stdin):
    try:
        tree = ast.parse(text.encode('utf-8') if byte_input else text, type_comments=True)
    except SyntaxError:
        rows.append({'accepted': False})
        continue
    original = text.encode('utf-8')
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
        return [starts[n.lineno - 1] + n.col_offset, starts[n.end_lineno - 1] + n.end_col_offset]
    def children(n):
        result = []
        for child in ast.iter_child_nodes(n):
            if isinstance(child, ast.expr):
                result.append(span(child))
            else:
                result.extend(children(child))
        return result
    nodes = []
    for n in ast.walk(tree):
        if isinstance(n, ast.ClassDef):
            nodes.append(['ClassDef', span(n), n.name, [span(e) for e in n.bases],
                          [span(s) for s in n.body]])
        if not isinstance(n, ast.expr):
            continue
        ctx = type(n.ctx).__name__ if hasattr(n, 'ctx') else None
        detail = None
        if isinstance(n, ast.Name):
            detail = n.id
        elif isinstance(n, ast.Attribute):
            detail = n.attr
        elif isinstance(n, ast.Call):
            detail = [span(n.func), [span(e) for e in n.args],
                      [[k.arg, span(k.value)] for k in n.keywords]]
        elif isinstance(n, ast.GeneratorExp):
            detail = [span(n.elt), [[span(g.target), span(g.iter), [span(e) for e in g.ifs],
                                   bool(g.is_async)] for g in n.generators]]
        elif isinstance(n, ast.BinOp):
            detail = [type(n.op).__name__, span(n.left), span(n.right)]
        elif isinstance(n, ast.BoolOp):
            detail = [type(n.op).__name__, [span(e) for e in n.values]]
        elif isinstance(n, ast.IfExp):
            detail = [span(n.test), span(n.body), span(n.orelse)]
        elif isinstance(n, ast.Compare):
            detail = [[type(op).__name__ for op in n.ops], span(n.left),
                      [span(e) for e in n.comparators]]
        nodes.append([type(n).__name__, span(n), ctx, detail, children(n)])
    rows.append({'accepted': True, 'nodes': nodes})
json.dump(rows, sys.stdout, allow_nan=False)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let options = ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true);
    let mut accepted = 0;
    for batch in cases.chunks(24) {
        let inputs: Vec<_> = batch
            .iter()
            .flat_map(|text| [(text, false), (text, true)])
            .collect();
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
        let stdin = serde_json::to_vec(&inputs).unwrap();
        assert!(stdin.len() < 32 * 1024);
        let output =
            crate::analysis::run_bounded(command, stdin, "direct nested-star AST oracle").unwrap();
        let rows: Vec<Value> = serde_json::from_slice(&output).unwrap();
        assert_eq!(rows.len(), inputs.len());
        for (text, pair) in batch.iter().zip(rows.chunks_exact(2)) {
            assert_eq!(pair[0], pair[1], "independent str/bytes: {text:?}");
            let admitted = pair[0]["accepted"].as_bool().unwrap();
            let mut expected = if admitted {
                serde_json::from_value::<Vec<Value>>(pair[0]["nodes"].clone()).unwrap()
            } else {
                Vec::new()
            };
            // Child edges are sets of original spans, not visitor-order receipts.
            for row in &mut expected {
                if row[0] != "ClassDef" {
                    row[4].as_array_mut().unwrap().sort_by_key(Value::to_string);
                }
            }
            expected.sort_by_key(Value::to_string);
            let parsed = parse_unchecked(text, options.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                parsed.has_no_syntax_errors(),
                admitted,
                "text admission: {text:?}: {:?}",
                parsed.errors()
            );
            if admitted {
                assert_eq!(signature(parsed.syntax()), expected, "text shape: {text:?}");
            }
            let mut check = || false;
            let mut callbacks = 0;
            match parse_module_checked(
                text.as_bytes(),
                options.clone(),
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    assert!(admitted, "byte accepted reference rejection: {text:?}");
                    assert!(std::ptr::eq(byte.original_bytes(), text.as_bytes()));
                    assert_eq!(byte.stats().parse_invocations, 1);
                    byte.with_module(|module, tokens| {
                        callbacks += 1;
                        assert_eq!(tokens, parsed.tokens());
                        assert_eq!(signature(module), expected, "byte shape: {text:?}");
                    });
                    accepted += 1;
                }
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(!admitted && !errors.is_empty(), "{text:?}: {errors:?}");
                    assert_eq!(stats.parse_invocations, 1);
                }
                Err(error) => panic!("{text:?}: {error:?}"),
            }
            assert_eq!(callbacks, usize::from(admitted));
        }
    }
    assert_eq!(accepted, 64);
    eprintln!("direct nested-star oracle: 115 sources / 230 str+bytes rows; 64 accepted, 51 rejected; accepted expression edges/contexts/spans only, no rejection class/line certification");
}

fn fixtures() -> Vec<Source> {
    let mut cases: Vec<_> = [
        "\u{03bb} = factory()\n\u{03bb}()\n",
        "\u{53d8}\u{91cf} = service\n\u{53d8}\u{91cf}()\n",
        "a\u{301} = factory()\na\u{301}()\n",
        "K = first\n\u{212a} = second\nK()\n\u{212a}()\n",
        "\u{ff49}\u{ff46} = factory()\n\u{ff49}\u{ff46}()\n",
        "import \u{03bb}.child as \u{03b4}\nfrom package import \u{53d8}\u{91cf} as \u{03b2}\n\u{03b4}.call()\n\u{03b2}()\n",
        "def \u{03bb}(\u{03b1}: annotation()=default(), *, \u{03b2}=other()):\n    return \u{03b1}(\u{03b2})\n",
        "class \u{03a9}(Base):\n    \u{03bb}: Type = factory()\n    def \u{03b4}(self): return self.\u{03bb}()\n",
        "def outer():\n    def \u{03bb}(): return child()\n    class \u{03a9}: pass\n    return \u{03bb}()\n",
        "def \u{03bb}[\u{03a4}: bound(), *\u{03a3}, **\u{03a0}](\u{03b1}: \u{03a4}) -> result():\n    body()\n",
        "type \u{0391}[\u{03a4}: bound()] = rhs()\n",
        "match subject():\n    case [\u{03b1}, *\u{03b2}] if guard(): body()\n    case Record(\u{03b3}, key=\u{03b4}): other()\n",
        "target(\u{212a}=first(), K=second())\n",
        "from early import eval as \u{212a}\ndef f(a=K()) -> \u{212a}():\n    from late import exec as K\n    \u{212a}()\n",
        "eval()\nmatch value:\n    case [\u{212a}]: pass\n",
        "eval()\ntype Alias[\u{212a}] = int\n",
        "value = '\\N{LATIN CAPITAL LETTER A}'\nconsume(value)\n",
        "value = '\\N{latin capital letter a}'\nconsume(value)\n",
        "@api.get('/\\N{NULL}/\\N{NUL}/\\N{SPACE}')\ndef f(): pass\n",
        "@api.get('/\\N{CJK UNIFIED IDEOGRAPH-4E00}/\\N{HANGUL SYLLABLE GA}')\ndef f(): pass\n",
        "@api.get('/\\ud800' '\\N{LATIN CAPITAL LETTER A}' '\\udfff')\ndef f(): pass\n",
        "@api.route('/ok', methods=['\\N{LATIN SMALL LETTER G}et', 'po\\N{LATIN SMALL LETTER LONG S}t'])\ndef f(): pass\n",
        "r = APIRouter(prefix='/\\N{LATIN SMALL LETTER A}')\napp.include_router(r, prefix='/\\N{LATIN SMALL LETTER B}')\n",
        "value = f'\\N{LATIN CAPITAL LETTER A}{call()}'\n",
        "value = rf'{\"\\N{LATIN CAPITAL LETTER A}\"}'\n",
        "value = f'{{literal}}\\N{SPACE}{call():{width()}}'\n",
        "target(r'\\N{NOT A NAME}', b'\\N{NOT A NAME}', '\\\\N{NOT A NAME}')\n",
        "target(rf'\\N{{NOT A NAME}}{call()}')\n",
        "value = factory() # type: REDACTION_PAYLOAD_71\n",
        "a = b = factory() # type: Any\na, b = other() # type: Pair\n",
        "value = factory() \\\n # type: Any\n",
        "class C:\n    value = factory() \\\n # type: Any\n",
        "@task\ndef f():\n    value = factory() \\\n # type: Any\n",
        "@task\nasync def f():\n    value = factory() \\\n # type: Any\n",
        "def f(a, # type: A\n b=default(), # type: B\n *args, # type: C\n c=other(), # type: D\n **kw # type: E\n):\n    body()\n",
        "def f(a: (\n Type\n),\n # type: Any\n b=default()): pass\n",
        "def f(): # type: () -> Any\n    body()\n",
        "def f():\n    # ordinary\n    # type: () -> Any\n    body()\n",
        "async def f(): # type: () -> Any\n    await body()\n",
        "for value in iterable(): # type: Any\n    body()\n",
        "async for value in iterable(): # type: Any\n    body()\n",
        "with context() as value: # type: Any\n    body()\n",
        "async with context() as value: # type: Any\n    body()\n",
        "# type: ignore[code]\npass # type: ignore!\ntype Alias = int # type: ignore\n",
        "value = f'{call() # type: ignore\n}'\n",
        "if ready():\n    value = factory() \\\n # type: Any\n",
        "try:\n    value = factory() # type: A\nexcept Error:\n    value = other() # type: B\nfinally:\n    value = final() # type: C\n",
        "# coding: utf-8\n@api.get('/\\N{LATIN SMALL LETTER A}')\ndef \u{03bb}(a, # type: Any\n): # type: (Any) -> Any\n    r = APIRouter(prefix='/v1') # type: Any\n    app.include_router(r)\n",
        "#!/usr/bin/python\r\n# coding: utf_8\r\ndef \u{03bb}(): pass\r\n",
        "\u{feff}# coding: utf-8\r\nvalue = factory() # type: Any\r\n",
        "value = factory()\n# coding: unknown_codec\n",
        "match subject():\n    case {f'{key()}': capture}: body()\n",
        "match subject():\n    case {f'{key1()}': f'{value1()}', f'{key2()}': capture}: body()\n",
        "target(lambda \u{03b1}=default(), **\u{03b2}: \u{03b1}(\u{03b2}))\nvalue = [\u{03b1}() for \u{03b1} in iterable() if guard()]\n",
        "def outer():\n    \u{03b1} = factory()\n    def inner():\n        nonlocal \u{03b1}\n        global \u{03b2}\n        try: \u{03b1}()\n        except Error as \u{03b3}: handler(\u{03b3})\n",
        "async def \u{03bb}(\u{03b1}=default()):\n    await receiver.\u{03b4}(\u{03b1}=\u{03b1})\n",
        "\u{11f02} = factory()\n\u{11f02}()\n",
    ].into_iter().map(source).collect();
    cases.push(source(b"# coding: latin-1\n\xe9 = factory()\n\xe9()\n"));
    cases.push(source(b"# coding: iso-8859-1\r\n@api.get('/caf\xe9')\r\ndef f():\r\n    r = APIRouter(prefix='/a') # type: Any\r\n"));
    cases.push(source(
        b"# coding: latin_1\nclass Caf\xe9:\n    value = factory() \\\n # type: Any\n",
    ));
    // The helper bounds normalized target names in Python characters, not bytes.
    for character in ['\u{03bb}', '\u{10400}'] {
        for count in [64, 65, 128, 129] {
            let name = character.to_string().repeat(count);
            cases.push(source(format!(
                "{name} = FastAPI()\n{name} = APIRouter(prefix='/v1')\n"
            )));
        }
    }
    for count in [42, 43] {
        let name = "\u{fb03}".repeat(count); // NFKC expands to 126 or 129 ASCII points.
        cases.push(source(format!(
            "{name} = FastAPI()\n{name} = APIRouter(prefix='/v1')\n"
        )));
    }
    let mut latin = b"# coding: latin-1\n".to_vec();
    latin.extend(std::iter::repeat_n(0xe9, 65));
    latin.extend_from_slice(b" = FastAPI()\n");
    cases.push(source(latin));
    cases
}

#[test]
fn integrated_g4_candidates_are_admitted_without_payload_leaks() {
    let cases = fixtures();
    assert_eq!(cases.len(), 71);
    for (index, input) in cases.iter().enumerate() {
        let report = extract_fact_candidates(std::slice::from_ref(input)).unwrap();
        assert_eq!(
            report.files[0].status,
            FactStatus::AcceptedFacts,
            "G4 {index}: {:?}",
            report.files[0]
        );
        assert_eq!(report.files[0].failure_line, None);
        assert_eq!(report.files[0].sha256, crate::analysis::hash(&input.bytes));
        assert_eq!(report.identity.policy, "python-ruff-private-facts-7");
        assert_eq!(report.cpython_compatibility, CompatibilityStatus::Pending);
        assert!(!serde_json::to_string(&report)
            .unwrap()
            .contains("REDACTION_PAYLOAD_71"));
    }
}

fn invalid_cases() -> &'static [(&'static str, usize)] {
    &[
        ("eval()\n\u{1c89} = factory()\n", 2),
        ("eval()\ndef \u{1c89}(): pass\n", 2),
        ("eval()\npass # type: Any\n", 2),
        ("eval()\n# type: Any\nvalue=1\n", 2),
        ("eval()\nvalue: Type = rhs() # type: Any\n", 2),
        ("eval()\ntarget(1, # type: Any\n)\n", 2),
        ("eval()\nclass C: # type: Any\n    pass\n", 2),
        (
            "eval()\ndef f(): # type: Any\n    # type: Other\n    pass\n",
            4,
        ),
        ("eval()\nvalue = '\\N{NOT A UNICODE NAME}'\n", 2),
        ("eval()\nvalue = '\\N{CUNEIFORM SIGN KALAM}'\n", 2),
        ("eval()\nvalue = '\\N{cjk unified ideograph-4E00}'\n", 2),
        ("eval()\nvalue = '\\N{HANGUL SYLLABLE ga}'\n", 2),
        ("eval()\nvalue = '\\N{KEYCAP DIGIT ONE}'\n", 2),
        ("eval()\nimport \u{1c89}\n", 2),
        ("eval()\nreceiver.\u{1c89}()\n", 2),
        ("eval()\ntarget(\u{1c89}=factory())\n", 2),
        // Ordinary literals report their own opening token, including adjacent
        // literals and escaped physical newlines. The alias is valid in Ruff's
        // newer Unicode data, so these cases exercise the compatibility guard.
        ("eval()\nvalue = '''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n", 2),
        ("eval()\nvalue = (\n \"first\"\n '''second\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n)\n", 4),
        ("eval()\nvalue = (\n '''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n \"second\"\n)\n", 3),
        ("eval()\nvalue = 'first\\\n\\N{CUNEIFORM SIGN KALAM}'\n", 2),
        // F-string text errors report the matching closing token, not the
        // escape's line or the end of an adjacent literal/outer f-string.
        ("eval()\nvalue = f'''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n", 4),
        ("eval()\nvalue = f'''first\n\\N{CUNEIFORM SIGN KALAM}\n{call()}\nend'''\n", 5),
        ("eval()\nvalue = f'''{call()}\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n", 4),
        ("eval()\nvalue = f'''first\n\\N{CUNEIFORM SIGN KALAM}{{literal}}\nlast'''\n", 4),
        ("eval()\nvalue = (f'''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n \"second\")\n", 4),
        ("eval()\nvalue = (\"first\"\n f'''second\n\\N{CUNEIFORM SIGN KALAM}\nlast''')\n", 5),
        ("eval()\nvalue = f\"\"\"{(\n '''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n)}\"\"\"\n", 3),
        ("eval()\nvalue = f\"\"\"{f'''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''}\nouter\"\"\"\n", 4),
        // Inner reductions fail before an already-invalid outer text part.
        ("eval()\nvalue = f\"\"\"\\N{CUNEIFORM SIGN KALAM}\n{f'''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''}\nouter\"\"\"\n", 5),
        ("eval()\nvalue = (f'''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n f\"\"\"second\n\\N{CUNEIFORM SIGN KALAM}\nend\"\"\")\n", 4),
        ("eval()\nvalue = f\"\"\"\\N{CUNEIFORM SIGN KALAM}\n{(\n '''first\n\\N{CUNEIFORM SIGN KALAM}\nlast'''\n)}\"\"\"\n", 4),
        ("eval()\r\nvalue = '''first\r\n\\N{CUNEIFORM SIGN KALAM}\r\nlast'''\r\n", 2),
    ]
}

#[test]
fn integrated_invalid_compatibility_has_no_semantic_callbacks_or_records() {
    for &(text, line) in invalid_cases() {
        let inputs = [source(text)];
        let mut trace = Vec::new();
        let report = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut trace),
        )
        .unwrap();
        let file = &report.files[0];
        assert_eq!(file.status, FactStatus::SyntaxError, "{text}: {file:?}");
        assert_eq!(file.failure_line, Some(line), "{text}");
        if text.contains("CUNEIFORM SIGN KALAM") {
            assert_eq!(file.reason, Some("invalid Unicode 15 named escape"));
        }
        assert_eq!(file.nodes, 0, "semantic lowering must not begin");
        assert_eq!(report.facts.len(), 1);
        assert!(trace.is_empty() && report.diagnostics.is_empty());
    }
}

// Native physical decoder lines and CPython PEG lines/admission deliberately
// differ here. These are Pending G4 exclusions, never matching-oracle cases.
fn utf8_known_differences() -> &'static [(&'static [u8], usize, Option<usize>)] {
    &[
        (b"eval()\nvalue='''\n\xff\n'''\n", 3, Some(2)),
        (
            b"# coding: utf-8\neval()\nvalue='''\n\xff\n'''\n",
            4,
            Some(3),
        ),
        (b"# invalid comment \xff\neval()\n", 1, None),
        (
            b"# coding: utf-8\n# invalid comment \xff\neval()\n",
            2,
            None,
        ),
    ]
}

#[test]
fn integrated_strict_utf8_physical_failures_do_not_lower() {
    for &(bytes, physical, _) in utf8_known_differences() {
        let inputs = [source(bytes)];
        let mut trace = Vec::new();
        let report = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut trace),
        )
        .unwrap();
        assert_eq!(report.cpython_compatibility, CompatibilityStatus::Pending);
        assert_eq!(report.files[0].status, FactStatus::SyntaxError);
        assert_eq!(report.files[0].reason, Some(source::INVALID_UTF8));
        assert_eq!(report.files[0].failure_line, Some(physical));
        assert_eq!(report.files[0].nodes, 0);
        assert_eq!(report.facts.len(), 1);
        assert!(report.diagnostics.is_empty() && trace.is_empty());

        let mut consumes = 0;
        let parsed = run_consumer(&inputs, Limits::default(), |_| false, &mut |_, _, _, _| {
            consumes += 1;
        })
        .unwrap();
        assert_eq!(consumes, 0);
        assert_eq!(parsed.files[0].syntax, RuffSyntax::NotParsed);
    }
}

#[test]
fn integrated_decoder_taxonomy_does_not_invent_codec_syntax_errors() {
    for (bytes, status, line, reason) in [
        (
            b"# coding: unknown_codec\ncall()\n".as_slice(),
            FactStatus::UnsupportedEncoding,
            None,
            "unresolved codec membership",
        ),
        (
            b"# coding: shift_jis\ncall()\n".as_slice(),
            FactStatus::UnsupportedEncoding,
            None,
            "unsupported codec",
        ),
        (
            b"\xef\xbb\xbf# coding: latin-1\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            Some(0),
            source::BOM_CONFLICT,
        ),
        (
            b"call()\nvalue='\xff'\n".as_slice(),
            FactStatus::SyntaxError,
            Some(2),
            source::INVALID_UTF8,
        ),
    ] {
        let inputs = [source(bytes)];
        let report = extract_fact_candidates(&inputs).unwrap();
        assert_eq!(report.files[0].status, status);
        assert_eq!(report.files[0].failure_line, line);
        assert_eq!(report.files[0].reason, Some(reason));
        assert_eq!(report.facts.len(), 1);
        assert!(report.diagnostics.is_empty());
    }
}

#[test]
fn integrated_type_comment_fstring_exclusion_is_finite_and_transactional() {
    for text in [
        "eval()\nvalue = f'{call() # type: Any\n}'\n",
        "eval()\nvalue = f'''{(\ncall() # type: Any\n)}'''\n",
        "eval()\nvalue = f'''{[\ncall() # type: Any\n]}'''\n",
    ] {
        let inputs = [source(text)];
        let mut trace = Vec::new();
        let report = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut trace),
        )
        .unwrap();
        assert_eq!(report.files[0].status, FactStatus::SyntaxError);
        assert_eq!(report.files[0].failure, None);
        assert_eq!(report.files[0].failure_line, Some(2));
        assert_eq!(report.files[0].nodes, 0);
        assert_eq!(report.facts.len(), 1);
        assert!(report.diagnostics.is_empty() && trace.is_empty());
    }
}

#[test]
fn integrated_unproven_fstring_fields_remain_transactional_exclusions() {
    for text in [
        "eval()\nvalue=f'{1+2 # type: Any\n}'\n",
        "eval()\nvalue=f'{call(arg) # type: Any\n}'\n",
        "eval()\nvalue=f'{1+2 # type:first\n}{1 # type:second\n}'\n",
        "eval()\ndef f(a=(A) if B\n # type:X\n else C):pass\nvalue=f'{1 # type:X\n}'\n",
    ] {
        let inputs = [source(text)];
        let mut trace = Vec::new();
        let report = extract_impl(
            &inputs,
            |_| false,
            SemanticLimits::default(),
            Some(&mut trace),
        )
        .unwrap();
        let file = &report.files[0];
        assert_eq!(file.status, FactStatus::UnsupportedSyntax, "{text}");
        assert_eq!(file.failure_line, None);
        assert_eq!(file.failure, None);
        assert_eq!((file.nodes, file.edges), (0, 0));
        assert_eq!(report.facts.len(), 1);
        assert_eq!(report.facts[0].kind, "module");
        assert!(report.diagnostics.is_empty() && trace.is_empty());
    }
}

#[test]
fn integrated_compatibility_bounds_and_cancellation_roll_back() {
    let inputs = [source("@api.get('/\\N{SPACE}')\ndef \u{03bb}(a, # type: Any\n):\n    value = factory() # type: Any\n")];
    // A limit below the baseline container's storage cannot admit a report at
    // all. Per-file rollback instead needs enough room for that baseline first.
    assert!(matches!(
        extract_impl(
            &inputs,
            |_| false,
            SemanticLimits {
                working: 64,
                ..SemanticLimits::default()
            },
            None,
        ),
        Err(FrontEndError::ReportLimit)
    ));
    for limits in [
        SemanticLimits {
            nodes: 1,
            ..SemanticLimits::default()
        },
        SemanticLimits {
            depth: 1,
            ..SemanticLimits::default()
        },
        SemanticLimits {
            working: 4 * std::mem::size_of::<shared::Fact>() + 64,
            ..SemanticLimits::default()
        },
    ] {
        let mut trace = Vec::new();
        let report = extract_impl(&inputs, |_| false, limits, Some(&mut trace)).unwrap();
        assert_eq!(report.files[0].status, FactStatus::ResourceLimit);
        assert_eq!(report.facts.len(), 1);
        assert!(trace.is_empty() && report.diagnostics.is_empty());
    }
    for point in [
        Checkpoint::Decode,
        Checkpoint::Semantic,
        Checkpoint::PostConsume,
        Checkpoint::PostDrop,
    ] {
        for after in [0, 1, 8, 32] {
            let mut visits = 0;
            let mut fired = false;
            let mut trace = Vec::new();
            let report = extract_impl(
                &inputs,
                |at| {
                    if at == point {
                        visits += 1;
                        if visits > after {
                            fired = true;
                            return true;
                        }
                    }
                    false
                },
                SemanticLimits::default(),
                Some(&mut trace),
            )
            .unwrap();
            if fired {
                assert_eq!(report.files[0].status, FactStatus::ResourceLimit);
                assert_eq!(report.facts.len(), 1);
                assert!(trace.is_empty() && report.diagnostics.is_empty());
            }
        }
    }
}

#[test]
fn integrated_decoded_budget_precedes_the_only_parse() {
    let input = source(b"# coding: latin-1\nvalue='\xe9'\n");
    let mut file = file_report(&input);
    let mut total = 32 * 1024 * 1024 - input.bytes.len();
    let before = total;
    let mut cancel = Cancellation {
        expired: false,
        check: |_| false,
    };
    let mut consumes = 0;
    classify(
        &input.bytes,
        &mut file,
        Limits::default(),
        &mut total,
        &mut cancel,
        &mut |_, _, _| consumes += 1,
    );
    assert_eq!(file.admission, Admission::ResourceLimit);
    assert_eq!(file.diagnostic, Some(Diagnostic::DecodedLimit));
    assert_eq!(file.syntax, RuffSyntax::NotParsed);
    assert_eq!(total, before, "a rejected reservation does not charge");
    assert_eq!(consumes, 0);

    let mut bytes = b"# coding: latin-1\n# ".to_vec();
    bytes.extend(std::iter::repeat_n(0xe9, 2048));
    bytes.extend_from_slice(b"\nvalue=factory() # type: Any\n");
    let mut inputs = [source("eval()\n"), source(bytes)];
    inputs[1].path = "second.py".into();
    for after in [1, 4, 8, 16] {
        let mut checks = 0;
        let mut trace = Vec::new();
        let report = extract_impl(
            &inputs,
            |at| {
                if at == Checkpoint::Decode {
                    checks += 1;
                }
                at == Checkpoint::Decode && checks == after
            },
            SemanticLimits::default(),
            Some(&mut trace),
        )
        .unwrap();
        assert!(checks >= after);
        assert!(report
            .files
            .iter()
            .all(|file| file.status == FactStatus::ResourceLimit));
        assert_eq!(report.facts.len(), 2);
        assert!(trace.is_empty() && report.diagnostics.is_empty());
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12 / Unicode 15; integrated G4 complete facts and raw order"]
fn integrated_g4_complete_arrays_and_raw_trace_match_trusted_ast_oracle() {
    let mut cases = fixtures();
    // Keep the original 71 records unchanged; add only small complete-replay pins.
    cases.push(source("if True:\n\t    \tpass\n \t   \teval()\n"));
    cases.push(source(
        "if True:\r\n\t    \tif True:\r\n\t    \t\tpass\r\n \t   \teval()\r\ntail()\r\n",
    ));
    // Preserve all preceding records; exercise Barry through complete facts and
    // raw replay as well as the independent operator/span oracle below.
    for text in [
        "from __future__ import barry_as_FLUFL\nconsume(left() <> right())\n",
        "before() != other()\nfrom __future__ import barry_as_FLUFL\nafter() <> last()\n",
        "def outer(x=left() != right()):\n from __future__ import barry_as_FLUFL\n return start() <> end()\ntail() <> finish()\n",
        "from __ｆuture__ import ｂarry_as_FLUFL\nvalue=f'{(left() <> right())=}'\n",
        "from __future__ import barry_as_FLUFL\nwith (left() <> right()).manager:\n pass\n",
        "if False:\n from __future__ import barry_as_FLUFL\nconsume(left() <> right())\n",
    ] {
        cases.push(source(text));
    }
    // Group the complete expression, never just the concrete NAME target.
    for text in [
        "if value := source(): consume(value)\n",
        "if ((value := source())): consume(value)\n",
        "result=[(item := source()) for element in iterable()]\n",
        "text=f'{(value) := 1}'\n",
    ] {
        cases.push(source(text));
    }
    for text in [
        "match subject():\n case Record(_=f'{child()}'): body()\n",
        "match subject():\n case {_.KEY: capture}: body()\n",
        "match subject():\n case ((Record(f'{child()}'))): body()\n",
        "match subject():\n case {-1-2j: capture, b'a' b'b': other, **rest}: body()\n",
        "match subject():\n case [value, value, *left, *right]: body()\n",
        "match subject():\n case {\"prefix\" f\"{key()}\": result} | [other]: body()\n",
    ] {
        cases.push(source(text));
    }
    for text in [
        "try: before()\nfinally: after()\n",
        "try: before()\nexcept Error: handle()\nelse: otherwise()\nfinally: after()\n",
        "try: before()\nexcept* Error: return handle()\nelse: otherwise()\nfinally: after()\n",
        "for *(*item,) in iterable(): body(item)\nwith manager() as *[head, *tail]: use(head)\n",
    ] {
        cases.push(source(text));
    }
    assert_eq!(cases.len(), 93);
    for text in [
        "consume([*((left()) < right())])\n",
        "consume((*((left()) or right()),), {*((first()) and second())})\n",
        "value={**((left()) is not right() not in last())}\n",
        "consume(*(left()) < right(), **(first()) or second())\n",
    ] {
        cases.push(source(text));
    }
    assert_eq!(cases.len(), 97);
    for text in [
        "consume(*(*items(),))\n",
        "consume(*[*items(), *other()])\n",
        "consume(*{*items()}, *(*other(),).attr)\n",
        "class Container(*(*bases(),), *[*others()]): body()\n",
    ] {
        cases.push(source(text));
    }
    assert_eq!(cases.len(), 101);
    super::ruff_facts_batch::assert_oracle_sources(cases);
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12 / Unicode 15; integrated negative classifications and lines"]
fn integrated_g4_negative_lines_match_trusted_ast_oracle() {
    let inputs: Vec<_> = invalid_cases()
        .iter()
        .map(|(text, _)| source(text))
        .collect();
    let lines = oracle_failure_lines(&inputs);
    for ((input, expected), line) in inputs.iter().zip(invalid_cases()).zip(lines) {
        assert_eq!(line, Some(expected.1));
        let native = extract_fact_candidates(std::slice::from_ref(input)).unwrap();
        assert_eq!(native.files[0].status, FactStatus::SyntaxError);
        assert_eq!(native.files[0].failure_line, line);
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12 / Unicode 15; known Pending G4 decoder differences"]
fn integrated_strict_utf8_known_differences_remain_pending_g4() {
    let inputs: Vec<_> = utf8_known_differences()
        .iter()
        .map(|(bytes, _, _)| source(bytes))
        .collect();
    let lines = oracle_failure_lines(&inputs);
    for ((input, &(_, physical, expected)), line) in
        inputs.iter().zip(utf8_known_differences()).zip(lines)
    {
        assert_eq!(line, expected);
        assert_ne!(
            Some(physical),
            line,
            "known difference must remain explicit"
        );
        let native = extract_fact_candidates(std::slice::from_ref(input)).unwrap();
        assert_eq!(native.cpython_compatibility, CompatibilityStatus::Pending);
        assert_eq!(native.files[0].status, FactStatus::SyntaxError);
        assert_eq!(native.files[0].failure_line, Some(physical));
        assert_eq!(native.facts.len(), 1);
        assert!(native.diagnostics.is_empty());
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; bounded pattern-production direct AST oracle"]
fn pattern_productions_roles_names_spans_and_numeric_shapes_match_trusted_ast() {
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_python_ast::{self as ast, PythonVersion};
    use ruff_python_parser::byte::{parse_module_checked, ByteParseFailure, ByteParseLimits};
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};
    use ruff_text_size::Ranged;
    use serde_json::{json, Value};

    fn span(node: &impl Ranged) -> Value {
        json!([node.start().to_usize(), node.end().to_usize()])
    }
    fn expression(node: &ast::Expr) -> Value {
        match node {
            ast::Expr::Name(n) => json!(["Name", span(n), n.id.as_str(), format!("{:?}", n.ctx)]),
            ast::Expr::Attribute(n) => json!([
                "Attribute",
                span(n),
                expression(&n.value),
                n.attr.id.as_str(),
                format!("{:?}", n.ctx)
            ]),
            ast::Expr::UnaryOp(n) => json!([
                "UnaryOp",
                span(n),
                format!("{:?}", n.op),
                expression(&n.operand)
            ]),
            ast::Expr::BinOp(n) => json!([
                "BinOp",
                span(n),
                format!("{:?}", n.op),
                expression(&n.left),
                expression(&n.right)
            ]),
            ast::Expr::NumberLiteral(n) => {
                let kind = match &n.value {
                    ast::Number::Int(_) => "int",
                    ast::Number::Float(_) => "float",
                    ast::Number::Complex { .. } => "complex",
                };
                // No JSON float payload: infinite literals must not emit Infinity.
                json!(["Constant", span(n), kind])
            }
            ast::Expr::BooleanLiteral(n) => json!(["Constant", span(n), "bool", n.value]),
            ast::Expr::NoneLiteral(n) => json!(["Constant", span(n), "NoneType"]),
            ast::Expr::StringLiteral(n) => json!(["Constant", span(n), "str"]),
            ast::Expr::BytesLiteral(n) => json!(["Constant", span(n), "bytes"]),
            ast::Expr::FString(n) => json!(["JoinedStr", span(n)]),
            ast::Expr::Call(n) => json!(["Call", span(n)]),
            ast::Expr::Named(n) => json!([
                "NamedExpr",
                span(n),
                expression(&n.target),
                expression(&n.value)
            ]),
            ast::Expr::Compare(n) => json!([
                "Compare",
                span(n),
                n.ops.iter().map(|op| format!("{op:?}")).collect::<Vec<_>>()
            ]),
            other => panic!("unexpected pattern expression: {other:?}"),
        }
    }
    fn pattern(node: &ast::Pattern) -> Value {
        match node {
            ast::Pattern::MatchValue(n) => json!(["MatchValue", span(n), expression(&n.value)]),
            ast::Pattern::MatchSingleton(n) => {
                json!(["MatchSingleton", span(n), format!("{:?}", n.value)])
            }
            ast::Pattern::MatchAs(n) => json!([
                "MatchAs",
                span(n),
                n.name.as_ref().map(|id| id.id.as_str()),
                n.pattern.as_deref().map(pattern)
            ]),
            ast::Pattern::MatchStar(n) => json!([
                "MatchStar",
                span(n),
                n.name.as_ref().map(|id| id.id.as_str())
            ]),
            ast::Pattern::MatchSequence(n) => json!([
                "MatchSequence",
                span(n),
                n.patterns.iter().map(pattern).collect::<Vec<_>>()
            ]),
            ast::Pattern::MatchOr(n) => json!([
                "MatchOr",
                span(n),
                n.patterns.iter().map(pattern).collect::<Vec<_>>()
            ]),
            ast::Pattern::MatchMapping(n) => json!([
                "MatchMapping",
                span(n),
                n.keys.iter().map(expression).collect::<Vec<_>>(),
                n.patterns.iter().map(pattern).collect::<Vec<_>>(),
                n.rest.as_ref().map(|id| id.id.as_str())
            ]),
            ast::Pattern::MatchClass(n) => json!([
                "MatchClass",
                span(n),
                expression(&n.cls),
                n.arguments.patterns.iter().map(pattern).collect::<Vec<_>>(),
                n.arguments
                    .keywords
                    .iter()
                    .map(|kw| json!([kw.attr.id.as_str(), pattern(&kw.pattern)]))
                    .collect::<Vec<_>>()
            ]),
        }
    }
    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_pattern(&mut self, node: &'a ast::Pattern) {
                self.0.push(pattern(node));
                visitor::walk_pattern(self, node);
            }
            fn visit_expr(&mut self, node: &'a ast::Expr) {
                match node {
                    ast::Expr::Name(_) | ast::Expr::Named(_) => self.0.push(expression(node)),
                    ast::Expr::Compare(n) => self.0.push(json!([
                        "Compare",
                        span(n),
                        n.ops.iter().map(|op| format!("{op:?}")).collect::<Vec<_>>()
                    ])),
                    _ => {}
                }
                visitor::walk_expr(self, node);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        // The reference walks breadth-first; Ruff visits depth-first.
        nodes.0.sort_by_key(Value::to_string);
        nodes.0
    }

    let atoms = [
        "_",
        "value",
        "value as capture",
        "value as _",
        "{**rest}",
        "{**_}",
        "Record()",
        "(Record)()",
        "pkg.Record()",
        "(pkg.Record)()",
        "_()",
        "_.KEY",
        "Record(field=value)",
        "Record((field)=value)",
        "Record(_=value)",
        "{_.KEY: value}",
        "0",
        "-1",
        "1j",
        "-1j",
        "1+2j",
        "-1-2j",
        "(1)+2j",
        "1+(2j)",
        "-1**2",
        "-1()",
        "-1 .real",
        "1e999",
        "-1e999+1e999j",
        "+1",
        "1+2",
        "1j+2j",
        "[*rest]",
        "[*_]",
        "[(*rest)]",
        "(*rest),",
        "(*rest,)",
        "[(*rest,)]",
        "{(1): value}",
        "{(pkg.KEY): value}",
        "{capture: value}",
        "{Record(): value}",
        "{[item]: value}",
        "Record(pkg.field=value)",
        "'a' 'b'",
        "b'a' b'b'",
        "None",
        "True",
    ];
    assert_eq!(atoms.len(), 48);
    let slots = [
        "PAT",
        "[PAT]",
        "Record(PAT)",
        "Record(field=PAT)",
        "{'key': PAT}",
        "(PAT) | None",
    ];
    let mut cases = Vec::new();
    for atom in atoms {
        for groups in 0..=3 {
            let grouped = format!("{}{atom}{}", "(".repeat(groups), ")".repeat(groups));
            for slot in slots {
                cases.push(format!(
                    "match subject:\n case {}: pass\n",
                    slot.replace("PAT", &grouped)
                ));
            }
        }
    }
    assert_eq!(cases.len(), 1152);
    for name in [
        "_",
        "value",
        "match",
        "case",
        "type",
        "__debug__",
        "\u{ff49}\u{ff46}",
        "\u{212a}",
    ] {
        for groups in 0..=3 {
            let target = format!("{}{name}{}", "(".repeat(groups), ")".repeat(groups));
            for role in [
                "PAT",
                "value as PAT",
                "{**PAT}",
                "[*PAT]",
                "Record(PAT=value)",
                "{PAT: value}",
                "{PAT.KEY: value}",
                "PAT()",
            ] {
                cases.push(format!(
                    "match subject:\n case {}: pass\n",
                    role.replace("PAT", &target)
                ));
            }
        }
    }
    assert_eq!(cases.len(), 1408);
    for real in [
        "0", "-0", "0xff", "-0b10", ".5", "-2.5e-1", "1e999", "-1e999",
    ] {
        for suffix in ["", "+2j", "-2J", "+1e999j", "+(2j)", "+-2j"] {
            for role in ["PAT", "{PAT: value}"] {
                cases.push(format!(
                    "match subject:\n case {}: pass\n",
                    role.replace("PAT", &format!("{real}{suffix}"))
                ));
            }
        }
    }
    assert_eq!(cases.len(), 1504);
    for newline in ["\n", "\r\n", "\r"] {
        for pat in [
            "(Record( # ordinary\n field=value))",
            "(pkg. # ordinary\n Record(value))",
            "{_. # ordinary\n KEY: value}",
            "{** # ordinary\n rest}",
            "[value as # ordinary\n capture, * # ordinary\n rest]",
            "Record(_ # ordinary\n =value)",
            "Record((field # ordinary\n )=value)",
            "[(value as # ordinary\n _)]",
            "{** # ordinary\n _}",
            "[(*rest # ordinary\n )]",
            "[1 \\\n +2j]",
            "[value as \\\n capture]",
        ] {
            cases.push(format!("match subject:\n case {pat}: pass\n").replace('\n', newline));
        }
    }
    assert_eq!(cases.len(), 1540);
    // These must be accepted by ONLY_AST even when a later compiler rejects them.
    let compiler_start = cases.len();
    for pat in [
        "[same, same]",
        "{1: first, 1: second}",
        "Record(k=first, k=second)",
        "[*first, *second]",
        "first | second",
        "_ | 1",
        "__debug__",
        "[__debug__, *__debug__]",
        "{**__debug__}",
        "Record(__debug__=value)",
        "f'{await call()}'",
        "f'{(yield value)}'",
    ] {
        for slot in slots {
            cases.push(format!(
                "match subject:\n case {}: pass\n",
                slot.replace("PAT", pat)
            ));
        }
    }
    let compiler_end = cases.len();
    assert_eq!(compiler_end, 1612);
    for pat in [
        "f'plain'",
        "f'{key}'",
        "f'{key=}'",
        "f\"{f'{key}'}\"",
        "f'{(capture := rhs)}'",
        "f'{call(k=1, k=2)}'",
        "'a' f'{key}' 'b'",
        "{f'{key=}': value}",
        "{f'{(capture := rhs)}': value}",
        "f'{key:{width}}'",
    ] {
        for slot in slots {
            cases.push(format!(
                "match subject:\n case {}: pass\n",
                slot.replace("PAT", pat)
            ));
        }
    }
    assert_eq!(cases.len(), 1672);
    let pins_start = cases.len();
    for pat in [
        "_()",
        "_.KEY",
        "{_.KEY: value}",
        "Record(_=value)",
        "(Record())",
        "((pkg.Record()))",
        "[(*rest)]",
        "(*rest),",
    ] {
        cases.push(format!("match subject:\n case {pat}: pass\n"));
    }
    for pat in [
        "f'{left <> right}'",
        "{f'{left <> right}': value}",
        "Record(_=f'{left <> right}')",
        "f'{(capture := left <> right)=}'",
    ] {
        cases.push(format!(
            "from __future__ import barry_as_FLUFL\nmatch subject:\n case {pat}: pass\n"
        ));
    }
    assert_eq!(cases.len(), 1684);
    for newline in ["\n", "\r\n", "\r"] {
        cases.push(
            "match subject:\n case f'{(capture := # ordinary\n rhs)=}': pass\n"
                .replace('\n', newline),
        );
    }
    assert_eq!(cases.len(), 1687);

    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
rows = []
for text, byte_input in json.load(sys.stdin):
    try:
        tree = ast.parse(text.encode('utf-8') if byte_input else text, type_comments=True)
    except SyntaxError:
        rows.append(None)
        continue
    original = text.encode('utf-8')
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
    def expression(n):
        s = span(n)
        if isinstance(n, ast.Name):
            return ['Name', s, n.id, type(n.ctx).__name__]
        if isinstance(n, ast.Attribute):
            return ['Attribute', s, expression(n.value), n.attr, type(n.ctx).__name__]
        if isinstance(n, ast.UnaryOp):
            return ['UnaryOp', s, type(n.op).__name__, expression(n.operand)]
        if isinstance(n, ast.BinOp):
            return ['BinOp', s, type(n.op).__name__, expression(n.left), expression(n.right)]
        if isinstance(n, ast.Constant):
            # Literal type and source/operator shape, never a nonfinite JSON float.
            row = ['Constant', s, type(n.value).__name__]
            return row + [n.value] if type(n.value) is bool else row
        if isinstance(n, (ast.JoinedStr, ast.Call)):
            return [type(n).__name__, s]
        if isinstance(n, ast.Compare):
            return ['Compare', s, [type(op).__name__ for op in n.ops]]
        assert isinstance(n, ast.NamedExpr), type(n).__name__
        return ['NamedExpr', s, expression(n.target), expression(n.value)]
    def pattern(n):
        s = span(n)
        if isinstance(n, ast.MatchValue):
            return ['MatchValue', s, expression(n.value)]
        if isinstance(n, ast.MatchSingleton):
            return ['MatchSingleton', s, str(n.value)]
        if isinstance(n, ast.MatchAs):
            return ['MatchAs', s, n.name, None if n.pattern is None else pattern(n.pattern)]
        if isinstance(n, ast.MatchStar):
            return ['MatchStar', s, n.name]
        if isinstance(n, (ast.MatchSequence, ast.MatchOr)):
            return [type(n).__name__, s, [pattern(p) for p in n.patterns]]
        if isinstance(n, ast.MatchMapping):
            return ['MatchMapping', s, [expression(k) for k in n.keys],
                    [pattern(p) for p in n.patterns], n.rest]
        assert isinstance(n, ast.MatchClass), type(n).__name__
        return ['MatchClass', s, expression(n.cls), [pattern(p) for p in n.patterns],
                [[k, pattern(p)] for k, p in zip(n.kwd_attrs, n.kwd_patterns)]]
    nodes = []
    for n in ast.walk(tree):
        if isinstance(n, ast.pattern):
            nodes.append(pattern(n))
        elif isinstance(n, (ast.Name, ast.NamedExpr)):
            nodes.append(expression(n))
        elif isinstance(n, ast.Compare):
            nodes.append(['Compare', span(n), [type(op).__name__ for op in n.ops]])
    rows.append(nodes)
json.dump(rows, sys.stdout, allow_nan=False)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let options = ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true);
    let mut accepted = 0;
    for (batch_index, batch) in cases.chunks(32).enumerate() {
        let inputs: Vec<_> = batch
            .iter()
            .flat_map(|text| [(text, false), (text, true)])
            .collect();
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
        let stdin = serde_json::to_vec(&inputs).unwrap();
        assert!(stdin.len() < 32 * 1024);
        let output =
            crate::analysis::run_bounded(command, stdin, "pattern-production direct AST oracle")
                .unwrap();
        let rows: Vec<Option<Vec<Value>>> = serde_json::from_slice(&output).unwrap();
        assert_eq!(rows.len(), inputs.len());
        for (index, (text, pair)) in batch.iter().zip(rows.chunks_exact(2)).enumerate() {
            let case = batch_index * 32 + index;
            assert_eq!(pair[0], pair[1], "str/bytes case {case}: {text:?}");
            let mut expected = pair[0].clone();
            if let Some(nodes) = &mut expected {
                nodes.sort_by_key(Value::to_string);
            }
            if (compiler_start..pins_start).contains(&case) || case >= pins_start + 8 {
                assert!(
                    expected.is_some(),
                    "AST-only compiler control {case}: {text:?}"
                );
            }
            if (pins_start..pins_start + 8).contains(&case) {
                let admitted = [false, false, true, true, true, true, false, false];
                assert_eq!(
                    expected.is_some(),
                    admitted[case - pins_start],
                    "fixed reference pin {case}: {text:?}"
                );
            }
            let parsed = parse_unchecked(text, options.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                parsed.has_no_syntax_errors(),
                expected.is_some(),
                "text admission {case}: {text:?}: {:?}",
                parsed.errors()
            );
            if let Some(expected) = &expected {
                assert_eq!(
                    &signature(parsed.syntax()),
                    expected,
                    "text shape {case}: {text:?}"
                );
            }
            let mut check = || false;
            match parse_module_checked(
                text.as_bytes(),
                options.clone(),
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    let expected = expected.expect("byte accepted reference rejection");
                    byte.with_module(|module, _| {
                        assert_eq!(signature(module), expected, "byte shape {case}: {text:?}")
                    });
                    assert_eq!(byte.tokens(), parsed.tokens());
                    assert!(std::ptr::eq(byte.original_bytes(), text.as_bytes()));
                    assert_eq!(byte.stats().parse_invocations, 1);
                    accepted += 1;
                }
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(
                        expected.is_none() && !errors.is_empty(),
                        "byte admission {case}: {text:?}: {errors:?}"
                    );
                    assert_eq!(stats.parse_invocations, 1);
                }
                Err(error) => panic!("byte case {case}: {text:?}: {error:?}"),
            }
        }
    }
    assert!(accepted > 0 && accepted < cases.len());
    eprintln!("pattern-production AST oracle: {} sources / {} str+bytes rows, {accepted} accepted, {} rejected; no exception class/line authority", cases.len(), cases.len() * 2, cases.len() - accepted);
}

#[cfg(unix)]
fn oracle_failure_lines(inputs: &[Source]) -> Vec<Option<usize>> {
    let python = crate::analysis::python_parity::oracle();
    let script = r#"
import ast, json, sys, unicodedata
assert sys.version_info[:2] == (3, 12)
assert unicodedata.unidata_version == '15.0.0'
lines = []
for text in json.load(sys.stdin):
    try:
        ast.parse(bytes.fromhex(text), type_comments=True)
    except SyntaxError as error:
        lines.append(error.lineno)
    else:
        lines.append(None)
json.dump(lines, sys.stdout)
"#;
    let mut command = std::process::Command::new(python);
    command
        .args(["-I", "-S", "-c", script])
        .current_dir("/")
        .env_clear()
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let output = crate::analysis::run_bounded(
        command,
        serde_json::to_vec(&inputs.iter().map(|input| &input.hex).collect::<Vec<_>>()).unwrap(),
        "Python Ruff compatibility negative oracle",
    )
    .unwrap();
    let lines: Vec<Option<usize>> = serde_json::from_slice(&output).unwrap();
    assert_eq!(lines.len(), inputs.len());
    lines
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; bounded named-expression direct AST oracle"]
fn named_expression_targets_contexts_spans_and_fstring_nodes_match_trusted_ast() {
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_python_ast::{self as ast, PythonVersion};
    use ruff_python_parser::byte::{parse_module_checked, ByteParseFailure, ByteParseLimits};
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};
    use ruff_text_size::Ranged;
    use serde_json::{json, Value};

    fn span(node: &impl Ranged) -> Value {
        json!([node.start().to_usize(), node.end().to_usize()])
    }
    fn expression(node: &ast::Expr) -> Value {
        match node {
            ast::Expr::Name(name) => json!([
                "Name",
                span(name),
                name.id.as_str(),
                format!("{:?}", name.ctx)
            ]),
            ast::Expr::Named(node) => json!(["NamedExpr", span(node)]),
            ast::Expr::NumberLiteral(node) => json!(["Constant", span(node)]),
            other => panic!("unexpected fixture expression: {other:?}"),
        }
    }
    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                if let ast::Expr::Named(node) = expr {
                    self.0.push(json!([
                        "NamedExpr",
                        span(node),
                        expression(&node.target),
                        expression(&node.value)
                    ]));
                }
                if let ast::Expr::FString(node) = expr {
                    self.0.push(json!(["JoinedStr", span(node)]));
                }
                visitor::walk_expr(self, expr);
            }
            fn visit_interpolated_string_element(
                &mut self,
                element: &'a ast::InterpolatedStringElement,
            ) {
                if let ast::InterpolatedStringElement::Interpolation(node) = element {
                    let format = node.format_spec.as_ref().map(|spec| {
                        spec.elements
                            .iter()
                            .map(|element| match element {
                                ast::InterpolatedStringElement::Literal(text) => {
                                    json!(["text", text.value.as_ref()])
                                }
                                ast::InterpolatedStringElement::Interpolation(field) => {
                                    json!(["field", expression(&field.expression)])
                                }
                            })
                            .collect::<Vec<_>>()
                    });
                    // Ruff retains implicit debug repr separately from explicit conversion.
                    let conversion = node.conversion.to_byte().map_or_else(
                        || {
                            if node.debug_text.is_some() && node.format_spec.is_none() {
                                114
                            } else {
                                -1
                            }
                        },
                        i32::from,
                    );
                    self.0.push(json!([
                        "FormattedValue",
                        expression(&node.expression),
                        conversion,
                        format
                    ]));
                }
                visitor::walk_interpolated_string_element(self, element);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        nodes.0.sort_by_key(Value::to_string);
        nodes.0
    }

    // Independent syntax inventory, not additions to the fixed full-facts group.
    // Whole-expression parentheses required by a context are in its template;
    // the generated 0..3 groups are additional to those grammar delimiters.
    let mut cases = Vec::new();
    for target_groups in 0..=3 {
        for whole_groups in 0..=3 {
            let expr = format!(
                "{}{}probe{} := rhs{}",
                "(".repeat(whole_groups),
                "(".repeat(target_groups),
                ")".repeat(target_groups),
                ")".repeat(whole_groups)
            );
            for context in [
                "if EXPR:\n pass\n",
                "while EXPR:\n break\n",
                "call(EXPR)\n",
                "value=[EXPR]\n",
                "value={EXPR}\n",
                "value={'key': (EXPR)}\n",
                "value=items[(EXPR)]\n",
                "@(EXPR)\ndef f(): pass\n",
                "match subject:\n case _ if EXPR: pass\n",
                "def f():\n return (EXPR)\n",
                "def f():\n yield (EXPR)\n",
                "assert (EXPR)\n",
            ] {
                cases.push(context.replace("EXPR", &expr));
            }
        }
    }
    assert_eq!(cases.len(), 192);
    for name in ["\u{ff50}robe", "\u{ff49}\u{ff46}", "match", "case", "type"] {
        for target_groups in 0..=3 {
            for whole_groups in 0..=3 {
                cases.push(format!(
                    "if {}{}{name}{} := rhs{}:\n pass\n",
                    "(".repeat(whole_groups),
                    "(".repeat(target_groups),
                    ")".repeat(target_groups),
                    ")".repeat(whole_groups)
                ));
            }
        }
    }
    assert_eq!(cases.len(), 272);
    for newline in ["\n", "\r\n", "\r"] {
        for text in [
            "if (probe := # ordinary\n rhs):\n pass\n",
            "if ((probe # ordinary\n) := rhs):\n pass\n",
            "if (probe \\\n := rhs):\n pass\n",
            "if ((probe\\\n) := rhs):\n pass\n",
            "if (((probe := rhs) # ordinary\n)):\n pass\n",
            "if (((probe) # ordinary\n) := rhs):\n pass\n",
        ] {
            cases.push(text.replace('\n', newline));
        }
    }
    assert_eq!(cases.len(), 290);
    // Do not enforce compiler binding/scope checks. Only the pinned AST-only
    // reference classifies these iterable, rebind, class and lambda contexts.
    for context in [
        "value=[item for item in (EXPR)]\n",
        "value=[(EXPR) for probe in xs]\n",
        "class C:\n value=[(EXPR) for item in xs]\n",
        "value=[(lambda: (EXPR))() for item in xs]\n",
        "value=[item for item in (lambda: (EXPR))()]\n",
        "value={(EXPR) for item in xs}\n",
        "value={item: (EXPR) for item in xs}\n",
        "value=((EXPR) for item in xs)\n",
    ] {
        for target_groups in 0..=3 {
            for whole_groups in 0..=3 {
                let expr = format!(
                    "{}{}probe{} := rhs{}",
                    "(".repeat(whole_groups),
                    "(".repeat(target_groups),
                    ")".repeat(target_groups),
                    ")".repeat(whole_groups)
                );
                cases.push(context.replace("EXPR", &expr));
            }
        }
    }
    assert_eq!(cases.len(), 418);
    for target in ["obj.attr", "items[0]", "1", "a+b", "[a]", "(a,b)", "call()"] {
        for groups in 0..=3 {
            cases.push(format!(
                "if {}{target}{} := rhs:\n pass\n",
                "(".repeat(groups),
                ")".repeat(groups)
            ));
        }
    }
    assert_eq!(cases.len(), 446);
    for text in [
        "value=f'{(probe) := 1}'\n",
        "value=f'{probe := 1}'\n",
        "value=f'{((probe) := 1)}'\n",
        "value=f'{(probe := rhs)}'\n",
        "value=f'{(probe := rhs)=}'\n",
        "value=f'{ ((probe := rhs)) =!r}'\n",
        "value=f'{(probe := # ordinary\n rhs)=}'\n",
        "value=f'{((probe # ordinary\n) := rhs)}'\n",
        "value=f'{(probe) := {rhs}}'\n",
        "value=f'{rhs:{(probe := rhs)}}'\n",
        "value=f'{rhs:{((probe) := rhs)}}'\n",
        "value=f'{(probe := rhs)!s:>10}'\n",
    ] {
        cases.push(text.into());
    }
    assert_eq!(cases.len(), 458);
    for text in [
        "probe := rhs\n",
        "return probe := rhs\n",
        "yield probe := rhs\n",
        "assert probe := rhs\n",
        "value={'key': probe := rhs}\n",
        "call(key=probe := rhs)\n",
        "value=probe := rhs\n",
        "lambda: probe := rhs\n",
    ] {
        cases.push(text.into());
    }
    assert_eq!(cases.len(), 466);
    let allowed_start = cases.len();
    for text in [
        "value=[item for item in (probe := rhs)]\n",
        "value=[(probe := rhs) for probe in xs]\n",
        "class C:\n value=[(probe := rhs) for item in xs]\n",
        "value=[item for item in (lambda: (probe := rhs))()]\n",
        "return (probe := rhs)\n",
        "yield (probe := rhs)\n",
        "def f():\n nonlocal missing\n return (probe := rhs)\n",
        "break\nif probe := rhs: pass\n",
    ] {
        cases.push(text.into());
    }
    assert_eq!(cases.len(), 474);
    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
rows = []
for text, byte_input in json.load(sys.stdin):
    try:
        tree = ast.parse(text.encode('utf-8') if byte_input else text, type_comments=True)
    except SyntaxError:
        rows.append(None)
        continue
    # CPython columns count UTF-8 bytes; physical CR/LF/CRLF each starts a line.
    original = text.encode('utf-8')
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
    def span(node):
        return [starts[node.lineno - 1] + node.col_offset,
                starts[node.end_lineno - 1] + node.end_col_offset]
    def expression(node):
        if isinstance(node, ast.Name):
            return ['Name', span(node), node.id, type(node.ctx).__name__]
        assert isinstance(node, (ast.NamedExpr, ast.Constant)), type(node).__name__
        return [type(node).__name__, span(node)]
    specs = {id(node.format_spec) for node in ast.walk(tree)
             if isinstance(node, ast.FormattedValue) and node.format_spec is not None}
    nodes = []
    for node in ast.walk(tree):
        if isinstance(node, ast.NamedExpr):
            nodes.append(['NamedExpr', span(node), expression(node.target), expression(node.value)])
        elif isinstance(node, ast.JoinedStr) and id(node) not in specs:
            nodes.append(['JoinedStr', span(node)])
        elif isinstance(node, ast.FormattedValue):
            spec = None if node.format_spec is None else [
                ['text', part.value] if isinstance(part, ast.Constant)
                else ['field', expression(part.value)] for part in node.format_spec.values]
            nodes.append(['FormattedValue', expression(node.value), node.conversion, spec])
    rows.append(nodes)
json.dump(rows, sys.stdout)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let options = ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true);
    let mut accepted = 0;
    // Both Python str and bytes inputs, no fixture execution or compiler pass.
    // Each bounded child sees at most 64 input rows (32 distinct sources).
    for (batch_index, batch) in cases.chunks(32).enumerate() {
        let inputs: Vec<_> = batch
            .iter()
            .flat_map(|text| [(text, false), (text, true)])
            .collect();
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
        let stdin = serde_json::to_vec(&inputs).unwrap();
        assert!(stdin.len() < 32 * 1024);
        let output =
            crate::analysis::run_bounded(command, stdin, "named-expression direct AST oracle")
                .unwrap();
        let rows: Vec<Option<Vec<Value>>> = serde_json::from_slice(&output).unwrap();
        assert_eq!(rows.len(), inputs.len());
        for (index, (text, pair)) in batch.iter().zip(rows.chunks_exact(2)).enumerate() {
            let case = batch_index * 32 + index;
            assert_eq!(
                pair[0], pair[1],
                "str/bytes reference case {case}: {text:?}"
            );
            let mut expected = pair[0].clone();
            if let Some(nodes) = &mut expected {
                nodes.sort_by_key(Value::to_string);
            }
            if case >= allowed_start {
                assert!(
                    expected.is_some(),
                    "AST-only compiler-invalid control {case}"
                );
            }
            let parsed = parse_unchecked(text, options.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                parsed.has_no_syntax_errors(),
                expected.is_some(),
                "text case {case}: {text:?}: {:?}",
                parsed.errors()
            );
            let mut check = || false;
            match parse_module_checked(
                text.as_bytes(),
                options.clone(),
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    let expected = expected.expect("byte accepted oracle rejection");
                    assert_eq!(
                        signature(parsed.syntax()),
                        expected,
                        "text shape {case}: {text:?}"
                    );
                    byte.with_module(|module, _| {
                        assert_eq!(signature(module), expected, "byte shape {case}: {text:?}");
                    });
                    assert_eq!(byte.tokens(), parsed.tokens());
                    assert!(std::ptr::eq(byte.original_bytes(), text.as_bytes()));
                    assert_eq!(byte.stats().parse_invocations, 1);
                    accepted += 1;
                }
                Err(ByteParseFailure::Rejected { errors, .. }) => {
                    assert!(
                        expected.is_none() && !errors.is_empty(),
                        "byte case {case}: {text:?}: {errors:?}"
                    );
                }
                Err(error) => panic!("byte case {case}: {text:?}: {error:?}"),
            }
        }
    }
    assert!(accepted > 0 && accepted < cases.len());
    eprintln!("named-expression AST oracle: 474 sources / 948 str+bytes rows, {accepted} accepted, {} rejected; no rejection class/line authority", cases.len() - accepted);
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11; bounded root conditional parameter comments"]
fn root_conditional_parameter_comment_class_and_body_line_match_trusted_ast() {
    // Separate inventory: do not add these negatives to the 71 positive groups
    // or silently rebase the historical deduplicated oracle inventories.
    let mut cases = Vec::new();
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                for (expression, prefix, line) in [
                    ("A if B\n # type:CONDITIONAL_PAYLOAD_SECRET\n else C", "", 1),
                    (
                        "\n A if B\n # type:CONDITIONAL_PAYLOAD_SECRET\n else call()",
                        "",
                        2,
                    ),
                    (
                        "\n A if B\n\n # ordinary\n # type:CONDITIONAL_PAYLOAD_SECRET\n else C + D",
                        "before()\n",
                        3,
                    ),
                ] {
                    let text = format!(
                        "{prefix}{leader}{}):pass\n",
                        slot.replace("EXPR", expression)
                    );
                    cases.push((source(text.replace('\n', newline)), Some(line)));
                }
            }
        }
    }
    assert_eq!(cases.len(), 108);
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        cases.push((
            source(format!(
                "def f({}):pass\n",
                slot.replace("EXPR", "\n A if B\n # type:ignore[conditional]\n else C")
            )),
            None,
        ));
    }
    assert_eq!(cases.len(), 114);

    // ast is the only imported module and the only consumer of fixture source.
    // sys is already owned by stdlib ast; no helper or fixture is imported.
    let script = r#"
import ast
assert ast.sys.implementation.name == 'cpython'
assert ast.sys.version_info[:3] == (3, 12, 11)
for text in ast.sys.argv[1:]:
    try:
        tree = ast.parse(bytes.fromhex(text), type_comments=True)
    except Exception as error:
        print(type(error).__name__ + ':' + str(getattr(error, 'lineno', None)))
    else:
        arg, = (node for node in ast.walk(tree) if isinstance(node, ast.arg))
        print('Accepted:' + str(arg.lineno) + ':' + str(arg.end_lineno))
"#;
    let output = parameter_comment_ast_oracle(
        &cases,
        script,
        "root conditional parameter comment AST oracle",
    );
    assert_parameter_comment_ast_results(&cases, &output);
}

#[cfg(unix)]
fn parameter_comment_ast_oracle(
    cases: &[(Source, Option<usize>)],
    script: &str,
    label: &'static str,
) -> String {
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let mut command = std::process::Command::new(python);
    command
        .args(["-I", "-S", "-B", "-c", script])
        .args(cases.iter().map(|(input, _)| &input.hex))
        .current_dir("/")
        .env_clear()
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    if let Some(tmpdir) = std::env::var_os("TMPDIR") {
        command.env("TMPDIR", tmpdir);
    }
    let output = crate::analysis::run_bounded(command, Vec::new(), label).unwrap();
    String::from_utf8(output).unwrap()
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; bounded root lambda parameter comments"]
fn root_lambda_parameter_comment_class_lines_and_arg_spans_match_trusted_ast() {
    // Keep this inventory distinct from the 71 positive groups and 114
    // conditional cases. The fixture bodies are parsed, never executed.
    let slots = [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ];
    let mut cases = Vec::new();
    for slot in slots {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                for expression in [
                    "lambda x\n # type:CONDITIONAL_PAYLOAD_SECRET\n : x",
                    "lambda x: A # type:CONDITIONAL_PAYLOAD_SECRET\n + B",
                ] {
                    let text = format!("{leader}{}):pass\n", slot.replace("EXPR", expression));
                    cases.push((source(text.replace('\n', newline)), Some(2)));
                }
            }
        }
    }
    assert_eq!(cases.len(), 72);
    for newline in ["\n", "\r\n", "\r"] {
        for (expression, line) in [
            ("lambda\n # type:X\n : A", 2),
            (
                "lambda first, second, /, *args, keyword, **kwargs\n # type:X\n : first",
                2,
            ),
            (
                "lambda first, second, /, *args, keyword, **kwargs: A # type:X\n .attr",
                2,
            ),
            ("lambda: A # type:X\n [index]", 2),
            ("\n lambda x\n\n # type:X\n : x", 4),
            ("lambda x:\n A\n # type:X\n\n +B", 5),
        ] {
            let text = format!("def f(a={expression}):pass\n");
            cases.push((source(text.replace('\n', newline)), Some(line)));
        }
    }
    assert_eq!(cases.len(), 90);
    for slot in slots {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                let text = format!(
                    "{leader}{}, # type:CONDITIONAL_PAYLOAD_SECRET\n):pass\n",
                    slot.replace(
                        "EXPR",
                        "lambda first, second, /, *args, keyword, **kwargs: first"
                    )
                );
                cases.push((source(text.replace('\n', newline)), None));
            }
        }
    }
    assert_eq!(cases.len(), 126);
    let script = r#"
import ast, unicodedata
assert ast.sys.implementation.name == 'cpython'
assert ast.sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
for text in ast.sys.argv[1:]:
    try:
        tree = ast.parse(bytes.fromhex(text), type_comments=True)
    except Exception as error:
        print(type(error).__name__ + ':' + str(getattr(error, 'lineno', None)))
    else:
        args = tree.body[-1].args
        outer = args.posonlyargs + args.args + args.kwonlyargs
        outer += [arg for arg in (args.vararg, args.kwarg) if arg is not None]
        arg, = outer
        print('Accepted:' + str(arg.lineno) + ':' + str(arg.end_lineno))
"#;
    let output =
        parameter_comment_ast_oracle(&cases, script, "root lambda parameter comment AST oracle");
    assert_parameter_comment_ast_results(&cases, &output);
}

#[cfg(unix)]
fn assert_parameter_comment_ast_results(cases: &[(Source, Option<usize>)], output: &str) {
    let results: Vec<_> = output.lines().collect();
    assert_eq!(results.len(), cases.len());
    for (index, ((input, expected), actual)) in cases.iter().zip(results).enumerate() {
        let report = extract_fact_candidates(std::slice::from_ref(input)).unwrap();
        let file = &report.files[0];
        assert_eq!(file.sha256, crate::analysis::hash(&input.bytes));
        assert_eq!(file.failure, None);
        assert_eq!(file.failure_line, *expected);
        if let Some(line) = expected {
            assert_eq!(actual, format!("SyntaxError:{line}"), "case {index}");
            assert_eq!(file.status, FactStatus::SyntaxError);
            assert_eq!((file.nodes, file.edges), (0, 0));
            assert_eq!(report.facts.len(), 1);
            assert_eq!(report.facts[0].kind, "module");
            assert!(report.diagnostics.is_empty());
        } else {
            assert_eq!(file.status, FactStatus::AcceptedFacts);
            let parameter = report
                .facts
                .iter()
                .find(|fact| fact.kind == "parameter")
                .unwrap();
            assert_eq!(
                actual,
                format!("Accepted:{}:{}", parameter.line, parameter.end_line),
                "case {index}"
            );
            for annotation in report
                .facts
                .iter()
                .filter(|fact| fact.kind == "parameter_annotation")
            {
                assert_eq!(
                    (annotation.line, annotation.end_line),
                    (parameter.line, parameter.end_line)
                );
            }
        }
        assert!(!serde_json::to_string(&report)
            .unwrap()
            .contains("CONDITIONAL_PAYLOAD_SECRET"));
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; root comprehension/generator/yield parameter AST oracle"]
fn root_comprehension_generator_yield_comment_classes_lines_and_spans_match_trusted_ast() {
    // AST-only cross-product: Native integration is intentionally a small,
    // separate sample. Do not multiply full candidate extraction here or rebase
    // the historical 71/114/126 inventories (or the lambda extras).
    let roots = [
        (
            "\n [\n x\n for\n x # type:CONDITIONAL_PAYLOAD_SECRET\n in xs]",
            5,
            6,
            "ListComp",
        ),
        (
            "\n (\n x\n for\n x\n in\n xs # type:CONDITIONAL_PAYLOAD_SECRET\n if x)",
            7,
            8,
            "GeneratorExp",
        ),
        (
            "\n [x\n async\n # type:CONDITIONAL_PAYLOAD_SECRET\n for x in xs]",
            4,
            5,
            "ListComp",
        ),
        (
            "\n (yield\n A\n # type:CONDITIONAL_PAYLOAD_SECRET\n)",
            4,
            5,
            "Yield",
        ),
    ];
    let mut cases = Vec::new();
    let mut expected = Vec::new();
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                for (expression, line, _, _) in roots {
                    let text = format!("{leader}{}):pass\n", slot.replace("EXPR", expression));
                    cases.push((source(text.replace('\n', newline)), Some(line)));
                    expected.push(format!("SyntaxError:{line}"));
                }
            }
        }
    }
    assert_eq!(cases.len(), 144);
    for (expression, _, end, kind) in roots {
        for marker in ["# ordinary", "# type:ignore[control]"] {
            let expression = expression.replace("# type:CONDITIONAL_PAYLOAD_SECRET", marker);
            cases.push((source(format!("def f(a: {expression}):pass\n")), None));
            // Arg spans retain the physical grouping even though Yield's
            // expression range ends before the comment on line four.
            let root_end = if kind == "Yield" { 3 } else { end };
            expected.push(format!("Accepted:1:{end}:{kind}:{root_end}"));
        }
    }
    for (expression, kind) in [
        ("[x for x in xs]", "ListComp"),
        ("(x for x in xs)", "GeneratorExp"),
        ("[x async for x in xs]", "ListComp"),
        ("(yield A)", "Yield"),
    ] {
        cases.push((
            source(format!(
                "def f(a: {expression}, # type:CONDITIONAL_PAYLOAD_SECRET\n):pass\n"
            )),
            None,
        ));
        expected.push(format!("Accepted:1:1:{kind}:1"));
    }
    assert_eq!(cases.len(), 156);
    // Only the owned stdlib AST consumes fixture bytes. Even the yield and
    // async-comprehension controls are not compiled or executed.
    let script = r#"
import ast, unicodedata
assert ast.sys.implementation.name == 'cpython'
assert ast.sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
for text in ast.sys.argv[1:]:
    try:
        tree = ast.parse(bytes.fromhex(text), type_comments=True)
    except Exception as error:
        print(type(error).__name__ + ':' + str(getattr(error, 'lineno', None)))
    else:
        args = tree.body[-1].args
        outer = args.posonlyargs + args.args + args.kwonlyargs
        outer += [arg for arg in (args.vararg, args.kwarg) if arg is not None]
        arg, = outer
        root = arg.annotation if arg.annotation is not None else args.defaults[-1]
        print('Accepted:' + str(arg.lineno) + ':' + str(arg.end_lineno) + ':' + type(root).__name__ + ':' + str(root.end_lineno))
"#;
    let output = parameter_comment_ast_oracle(
        &cases,
        script,
        "root comprehension/generator/yield parameter AST oracle",
    );
    let results: Vec<_> = output.lines().collect();
    assert_eq!(results.len(), cases.len());
    for (index, (actual, expected)) in results.iter().zip(&expected).enumerate() {
        assert_eq!(*actual, expected.as_str(), "AST case {index}");
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; bounded f-string comment AST oracle"]
fn fstring_comment_classes_reported_lines_and_positive_arg_root_spans_match_trusted_ast() {
    // Direct classifier agreement for proved negatives avoids full candidate
    // extraction per row. Historical 71/114/126/156 inventories stay unchanged;
    // unknown prefixes and lexical-depth guards are not parity rows. G4 is open.
    let roots = [
        ("f'''{\nread() MARK\n}'''", 2),
        ("f'''{\n(\nread() MARK\n)}'''", 2),
        ("f'''{\n[\nread() MARK\n]}'''", 2),
        ("f'''{\nbase\n(\ninner\nMARK\n)}'''", 3),
        ("f'''{\nbase\n[\ninner\nMARK\n]}'''", 3),
    ];
    let mut cases = Vec::new();
    let mut expected = Vec::new();
    for slot in [
        "a: EXPR",
        "a=EXPR",
        "*, a=EXPR",
        "*args: EXPR",
        "**kw: EXPR",
        "a: T=EXPR",
    ] {
        for leader in ["def f(", "async def f("] {
            for newline in ["\n", "\r\n", "\r"] {
                for (expression, line) in roots {
                    for marker in [
                        "# type:CONDITIONAL_PAYLOAD_SECRET",
                        "# ordinary",
                        "# type:ignore[control]",
                    ] {
                        let text = format!(
                            "{leader}{}):pass\n",
                            slot.replace("EXPR", &expression.replace("MARK", marker))
                        );
                        let rejected = marker == "# type:CONDITIONAL_PAYLOAD_SECRET";
                        cases.push((
                            source(text.replace('\n', newline)),
                            rejected.then_some(line),
                        ));
                        if rejected {
                            expected.push(format!("SyntaxError:{line}"));
                        } else {
                            let root_end = expression.matches('\n').count() + 1;
                            let arg_end = if slot.ends_with(": EXPR") {
                                root_end
                            } else {
                                1
                            };
                            expected.push(format!("Accepted:1:{arg_end}:JoinedStr:1:{root_end}"));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases.len(), 540);
    // Preserve all three original spellings, both with and without the eval
    // prefix. Their delimiter is on line one, not the later comment line.
    for text in [
        "value = f'{call() # type: Any\n}'\n",
        "value = f'''{(\ncall() # type: Any\n)}'''\n",
        "value = f'''{[\ncall() # type: Any\n]}'''\n",
    ] {
        for (prefix, line) in [("", 1), ("eval()\n", 2)] {
            cases.push((source(format!("{prefix}{text}")), Some(line)));
            expected.push(format!("SyntaxError:{line}"));
        }
    }
    assert_eq!(cases.len(), 546);
    for (text, line) in [
        ("value=f'{x # type:X\n!r}'\n", 1),
        ("value=f'{x # type:X\n=}'\n", 1),
        (
            "value=f'''{\nx # type:FIRST\n!r}{y # type:SECOND\n}'''\n",
            2,
        ),
    ] {
        cases.push((source(text), Some(line)));
        expected.push(format!("SyntaxError:{line}"));
    }
    assert_eq!(cases.len(), 549);
    let script = r#"
import ast, unicodedata
assert ast.sys.implementation.name == 'cpython'
assert ast.sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
for text in ast.sys.argv[1:]:
    try:
        tree = ast.parse(bytes.fromhex(text), type_comments=True)
    except Exception as error:
        print(type(error).__name__ + ':' + str(getattr(error, 'lineno', None)))
    else:
        args = tree.body[-1].args
        outer = args.posonlyargs + args.args + args.kwonlyargs
        outer += [arg for arg in (args.vararg, args.kwarg) if arg is not None]
        arg, = outer
        defaults = args.defaults + [value for value in args.kw_defaults if value is not None]
        root = defaults[-1] if defaults else arg.annotation
        print('Accepted:' + str(arg.lineno) + ':' + str(arg.end_lineno) + ':' + type(root).__name__ + ':' + str(root.lineno) + ':' + str(root.end_lineno))
"#;
    let output =
        parameter_comment_ast_oracle(&cases, script, "bounded f-string type comment AST oracle");
    let results: Vec<_> = output.lines().collect();
    assert_eq!(results.len(), cases.len());
    for (index, ((actual, expected), (input, line))) in
        results.iter().zip(&expected).zip(&cases).enumerate()
    {
        assert_eq!(*actual, expected.as_str(), "AST case {index}");
        if let Some(line) = line {
            let text = std::str::from_utf8(&input.bytes).unwrap();
            let parsed = ruff_python_parser::parse_unchecked(text, options());
            assert!(parsed.has_no_syntax_errors(), "Ruff case {index}: {text:?}");
            let actual =
                super::super::type_comments::analyze(text, &parsed, &mut |_| Ok(()), &mut || false);
            assert_eq!(
                actual.err(),
                Some(super::super::type_comments::Error::Syntax { line: *line }),
                "classifier case {index}: {text:?}"
            );
        }
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; systematic indentation acceptance and statement nesting"]
fn indentation_prefix_pairs_acceptance_and_nesting_match_trusted_ast() {
    use ruff_python_ast::{self as ast, PythonVersion};
    use ruff_python_parser::byte::{parse_module_checked, ByteParseFailure, ByteParseLimits};
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};

    fn signature(body: &[ast::Stmt]) -> String {
        body.iter()
            .map(|stmt| match stmt {
                ast::Stmt::If(node) => {
                    assert!(node.elif_else_clauses.is_empty());
                    format!("I({})", signature(&node.body))
                }
                ast::Stmt::Pass(_) => "P".into(),
                ast::Stmt::Expr(node) => {
                    let ast::Expr::Call(call) = node.value.as_ref() else {
                        panic!("non-call fixture");
                    };
                    let ast::Expr::Name(name) = call.func.as_ref() else {
                        panic!("non-name fixture");
                    };
                    assert!(call.arguments.args.is_empty() && call.arguments.keywords.is_empty());
                    format!("E:{}", name.id)
                }
                other => panic!("unexpected fixture statement: {other:?}"),
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    let mut prefixes = Vec::new();
    for length in 1..=5 {
        for bits in 0..(1 << length) {
            prefixes.push(
                (0..length)
                    .map(|bit| if bits & (1 << bit) == 0 { ' ' } else { '\t' })
                    .collect::<String>(),
            );
        }
    }
    assert_eq!(prefixes.len(), 62);
    let mut cases = Vec::new();
    for a in &prefixes {
        for b in &prefixes {
            cases.push(format!("if True:\n{a}pass\n{b}probe()\n"));
            cases.push(format!(
                "if True:\n{a}if True:\n{b}pass\n{a}probe()\ntail()\n"
            ));
            cases.push(format!(
                "if True:\n{a}if True:\n{a}\tpass\n{b}probe()\ntail()\n"
            ));
        }
    }
    assert_eq!(cases.len(), 3 * 3844);
    for newline in ["\n", "\r\n", "\r"] {
        for text in [
            "if True:\n\t    \tpass\n \t   \tprobe()\n",
            "if True:\n\t  \tpass\n\t\t  probe()\n",
            "if True:\n \t   \tpass\n\t    \tprobe()\n",
            "if True:\n \t\x0c\t    \tpass\n\t\x0c \t   \tprobe()\n",
            "if True:\n\t    \tpass\n \t # ignored\n \t \n \t   \tprobe()\n",
            "if True:\n\t    \tpass\n \t   \tprobe(\n \t)\n",
            "if True:\n\t    \tpass\n \t   \tprobe(\\\n \t)\n",
            "if True:\n\t    \tif True:\n\t    \t\tpass\n                probe()\n",
        ] {
            cases.push(text.replace('\n', newline));
        }
    }
    assert_eq!(cases.len(), 11556);
    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
def signature(body):
    result = []
    for node in body:
        if isinstance(node, ast.If):
            assert not node.orelse
            result.append('I(' + signature(node.body) + ')')
        elif isinstance(node, ast.Pass):
            result.append('P')
        else:
            assert isinstance(node, ast.Expr) and isinstance(node.value, ast.Call)
            assert isinstance(node.value.func, ast.Name)
            assert not node.value.args and not node.value.keywords
            result.append('E:' + node.value.func.id)
    return ','.join(result)
rows = []
for text in json.load(sys.stdin):
    try:
        tree = ast.parse(text, type_comments=True)
    except SyntaxError as error:
        rows.append([None, type(error).__name__, error.lineno])
    else:
        rows.append([signature(tree.body), None, None])
json.dump(rows, sys.stdout)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let options = ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true);
    let mut accepted_count = 0;
    let mut rejected_count = 0;
    // At most 256 short sources / 256 signatures per bounded child; no fixture
    // files, application execution, facts identity work or new quotas/counters.
    for (batch_index, batch) in cases.chunks(256).enumerate() {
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
        let stdin = serde_json::to_vec(batch).unwrap();
        assert!(stdin.len() < 128 * 1024);
        let output =
            crate::analysis::run_bounded(command, stdin, "indentation AST nesting oracle").unwrap();
        let rows: Vec<(Option<String>, Option<String>, Option<usize>)> =
            serde_json::from_slice(&output).unwrap();
        assert_eq!(rows.len(), batch.len());
        for (index, (text, (expected, class, line))) in batch.iter().zip(rows).enumerate() {
            let case = batch_index * 256 + index;
            let legacy = parse_unchecked(text, options.clone())
                .try_into_module()
                .unwrap();
            let legacy_ok = legacy.has_no_syntax_errors();
            assert_eq!(
                legacy_ok,
                expected.is_some(),
                "text case {case}: {text:?}; {class:?}@{line:?}"
            );
            let mut check = || false;
            match parse_module_checked(
                text.as_bytes(),
                options.clone(),
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(module) => {
                    let expected = expected.expect("byte parser accepted oracle rejection");
                    assert_eq!(
                        signature(&legacy.syntax().body),
                        expected,
                        "text shape case {case}: {text:?}"
                    );
                    module.with_module(|node, _| {
                        assert_eq!(
                            signature(&node.body),
                            expected,
                            "byte shape case {case}: {text:?}"
                        )
                    });
                    assert_eq!(class, None);
                    assert_eq!(line, None);
                    accepted_count += 1;
                }
                Err(ByteParseFailure::Rejected { errors, .. }) => {
                    assert!(expected.is_none(), "byte case {case}: {text:?}; {errors:?}");
                    assert!(!errors.is_empty());
                    assert!(matches!(
                        class.as_deref(),
                        Some("TabError" | "IndentationError" | "SyntaxError")
                    ));
                    assert!(line.is_some());
                    // Oracle exception class/line is not a Ruff diagnostic certificate.
                    rejected_count += 1;
                }
                Err(error) => panic!("unexpected byte failure case {case}: {text:?}: {error:?}"),
            }
        }
    }
    assert!(accepted_count > 0 && rejected_count > 0);
    assert_eq!(accepted_count + rejected_count, cases.len());
    eprintln!("indentation oracle: {} cases, {accepted_count} accepted with nesting, {rejected_count} rejected", cases.len());
}

#[cfg(unix)]
#[test]
#[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15; bounded Barry admission and direct AST operator arrays"]
fn barry_activation_comparison_operators_spans_and_import_ids_match_trusted_ast() {
    use ruff_python_ast::visitor::{self, Visitor};
    use ruff_python_ast::{self as ast, PythonVersion};
    use ruff_python_parser::byte::{parse_module_checked, ByteParseFailure, ByteParseLimits};
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};
    use ruff_text_size::Ranged;
    use serde_json::{json, Value};

    fn signature(module: &ast::ModModule) -> Vec<Value> {
        #[derive(Default)]
        struct Nodes(Vec<Value>);
        impl<'a> Visitor<'a> for Nodes {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                if let ast::Expr::Compare(node) = expr {
                    assert_eq!(node.ops.len(), node.comparators.len());
                    let operands: Vec<_> = std::iter::once(node.left.as_ref())
                        .chain(node.comparators.iter())
                        .map(|expr| json!([expr.start().to_usize(), expr.end().to_usize()]))
                        .collect();
                    let operators: Vec<_> = node.ops.iter().map(|op| format!("{op:?}")).collect();
                    self.0.push(json!([
                        "Compare",
                        node.start().to_usize(),
                        node.end().to_usize(),
                        operators,
                        operands
                    ]));
                }
                visitor::walk_expr(self, expr);
            }
            fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
                if let ast::Stmt::ImportFrom(node) = stmt {
                    self.0.push(json!([
                        "ImportFrom",
                        node.start().to_usize(),
                        node.end().to_usize(),
                        node.module.as_ref().map(|id| id.id.as_str()),
                        node.level
                    ]));
                }
                visitor::walk_stmt(self, stmt);
            }
            fn visit_alias(&mut self, alias: &'a ast::Alias) {
                self.0.push(json!([
                    "alias",
                    alias.start().to_usize(),
                    alias.end().to_usize(),
                    alias.name.id.as_str(),
                    alias.asname.as_ref().map(|id| id.id.as_str())
                ]));
                visitor::walk_alias(self, alias);
            }
        }
        let mut nodes = Nodes::default();
        nodes.visit_body(&module.body);
        // Match by source position, not CPython breadth-first vs Ruff traversal.
        nodes.0.sort_by_key(|row| {
            (
                row[1].as_u64().unwrap(),
                row[0].as_str().unwrap().to_owned(),
                row[2].as_u64().unwrap(),
            )
        });
        nodes.0
    }

    // Independent inventory: preserve the original 73 complete-facts inputs and
    // indentation cases. Barry's six replay pins are separate from this direct
    // AST oracle; there is no full facts replay per case here.
    let mut cases = Vec::new();
    for import in [
        "from __future__ import barry_as_FLUFL",
        "from __future__ import barry_as_FLUFL as alias",
        "from __future__ import (barry_as_FLUFL,)",
        "from __future__ import (unknown, barry_as_FLUFL as alias, annotations)",
        "from __future__ import annotations, barry_as_FLUFL",
        "from __future__ import barry_as_FLUFL, unknown",
        "from __future__ import \u{ff42}arry_as_FLUFL",
        "from __\u{ff46}uture__ import barry_as_FLUFL",
        "from __future__ import unknown as barry_as_FLUFL",
        "from __future__ import annotations",
        "from __future__ import unknown",
        "from .__future__ import barry_as_FLUFL",
        "from ..__future__ import barry_as_FLUFL",
        "from __future__.child import barry_as_FLUFL",
        "from package.__future__ import barry_as_FLUFL",
        "from package import barry_as_FLUFL",
        "import __future__",
        "import __future__ as barry_as_FLUFL",
        "import barry_as_FLUFL",
        "from __future__ import *",
    ] {
        for operator in ["<>", "!="] {
            for context in [
                "a OP b\n",
                "result=(a OP b)\n",
                "a OP b OP c OP d\n",
                "a < b OP c == d OP e\n",
                "result=lambda: a OP b\n",
                "def f(x=a OP b):\n return x\n",
                "class C(a OP b):\n pass\n",
                "if a OP b:\n pass\n",
                "with (a OP b).manager:\n pass\n",
                "match(a OP b)\n",
                "match value:\n case _ if a OP b: pass\n",
                "value=f'{(a OP b)=!r}'\n",
            ] {
                cases.push(format!("{import}\n{}", context.replace("OP", operator)));
            }
        }
    }
    assert_eq!(cases.len(), 480);
    for operator in ["<>", "!="] {
        for context in [
            "a OP b; from __future__ import barry_as_FLUFL\n",
            "a OP b\nfrom __future__ import barry_as_FLUFL\n",
            "from __future__ import barry_as_FLUFL; a OP b\n",
            "before(); from __future__ import barry_as_FLUFL; a OP b\n",
            "def f():\n from __future__ import barry_as_FLUFL\n return a OP b\nc OP d\n",
            "class C:\n from __future__ import barry_as_FLUFL\n value=a OP b\nc OP d\n",
            "if False:\n from __future__ import barry_as_FLUFL\na OP b\n",
            "def f(x=a OP b):\n from __future__ import barry_as_FLUFL\n return c <> d\n",
            "class C(a OP b):\n from __future__ import barry_as_FLUFL\nc <> d\n",
            "a != b; from __future__ import barry_as_FLUFL; c OP d\n",
            "from __future__ import barry_as_FLUFL\na <> b OP c\n",
            "from __future__ import barry_as_FLUFL\na < b OP c\n",
        ] {
            cases.push(context.replace("OP", operator));
        }
    }
    assert_eq!(cases.len(), 504);
    for prefix in ["", "from __future__ import barry_as_FLUFL\n"] {
        for operator in [
            "< >",
            "<\\\n>",
            "< # ordinary\n>",
            "<\n>",
            "<>=",
            "<>>",
            "<<>",
            "<><>",
        ] {
            for rhs in ["b", "f'{x!q}'", "f'{x:{y}'"] {
                cases.push(format!("{prefix}value=(a {operator} {rhs})\n"));
            }
        }
    }
    assert_eq!(cases.len(), 552);
    for newline in ["\n", "\r\n", "\r"] {
        for text in [
            "from __future__ import barry_as_FLUFL\na <> b\n",
            "from __future__ import barry_as_FLUFL\nvalue=(a <> # ordinary\n b)\n",
            "from __future__ import barry_as_FLUFL\nvalue=(a <>\\\n b)\n",
            "from __future__ import barry_as_FLUFL\na <> b < c <> d <= e > f >= g == h in i not in j is k is not l\n",
        ] {
            cases.push(text.replace('\n', newline));
        }
    }
    assert_eq!(cases.len(), 564);
    for text in [
        "a <> b\n",
        "a != b\n",
        "from __future__ import (barry_as_FLUFL\na <> b\n",
        "from __future__ import barry_as_FLUFL,\na <> b\n",
        "from __future__ import barry_as_FLUFL as\na <> b\n",
        "a <> f'{x!q}'\n",
        "from __future__ import barry_as_FLUFL\na != f'{x!q}'\n",
        "a <> f'{x:{y}'\n",
        "from __future__ import barry_as_FLUFL\na != f'{x:{y}'\n",
    ] {
        cases.push(text.to_owned());
    }
    assert_eq!(cases.len(), 573);
    let script = r#"
import ast, json, sys, unicodedata
assert sys.implementation.name == 'cpython'
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
rows = []
for text in json.load(sys.stdin):
    try:
        tree = ast.parse(text, type_comments=True)
    except SyntaxError:
        rows.append(None)
        continue
    lines = text.encode('utf-8').splitlines(keepends=True)
    starts = [0]
    for line in lines:
        starts.append(starts[-1] + len(line))
    def span(node):
        return [starts[node.lineno - 1] + node.col_offset,
                starts[node.end_lineno - 1] + node.end_col_offset]
    nodes = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Compare):
            nodes.append(['Compare', *span(node), [type(op).__name__ for op in node.ops],
                          [span(expr) for expr in [node.left, *node.comparators]]])
        elif isinstance(node, ast.ImportFrom):
            nodes.append(['ImportFrom', *span(node), node.module, node.level])
        elif isinstance(node, ast.alias):
            nodes.append(['alias', *span(node), node.name, node.asname])
    nodes.sort(key=lambda row: (row[1], row[0], row[2]))
    rows.append(nodes)
json.dump(rows, sys.stdout)
"#;
    let python = std::env::var_os("IDEOMANCER_TEST_PYTHON")
        .map(std::path::PathBuf::from)
        .expect("explicit trusted CPython 3.12.11 is required");
    assert!(python.is_absolute() && python.is_file());
    let options = ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true);
    let mut accepted_count = 0;
    let mut rejected_count = 0;
    // Source strings are only parsed, never executed or imported. Bound each
    // child independently, rather than flooding a whole-facts subprocess.
    for (batch_index, batch) in cases.chunks(64).enumerate() {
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
        let stdin = serde_json::to_vec(batch).unwrap();
        assert!(stdin.len() < 32 * 1024);
        let output =
            crate::analysis::run_bounded(command, stdin, "Barry direct AST oracle").unwrap();
        let rows: Vec<Option<Vec<Value>>> = serde_json::from_slice(&output).unwrap();
        assert_eq!(rows.len(), batch.len());
        for (index, (text, expected)) in batch.iter().zip(rows).enumerate() {
            let case = batch_index * 64 + index;
            let parsed = parse_unchecked(text, options.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                parsed.has_no_syntax_errors(),
                expected.is_some(),
                "text case {case}: {text:?}; {:?}",
                parsed.errors()
            );
            let mut check = || false;
            match parse_module_checked(
                text.as_bytes(),
                options.clone(),
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    let expected = expected.expect("byte AST accepted oracle rejection");
                    assert_eq!(
                        signature(parsed.syntax()),
                        expected,
                        "text AST case {case}: {text:?}"
                    );
                    byte.with_module(|module, _| {
                        assert_eq!(
                            signature(module),
                            expected,
                            "byte AST case {case}: {text:?}"
                        );
                    });
                    assert_eq!(byte.tokens(), parsed.tokens());
                    assert_eq!(byte.original_bytes(), text.as_bytes());
                    accepted_count += 1;
                }
                Err(ByteParseFailure::Rejected { errors, .. }) => {
                    assert!(
                        expected.is_none() && !errors.is_empty(),
                        "byte case {case}: {text:?}; {errors:?}"
                    );
                    rejected_count += 1;
                }
                Err(error) => panic!("byte case {case}: {text:?}: {error:?}"),
            }
            // No rejected-line/class or UnicodeDecodeError certificate is
            // inferred: CPython's error pass can retain future-feature state.
        }
    }
    assert!(accepted_count > 0 && rejected_count > 0);
    assert_eq!(accepted_count + rejected_count, 573);
    eprintln!("Barry AST oracle: 573 cases, {accepted_count} accepted with operators/spans/import IDs, {rejected_count} rejected");
}
