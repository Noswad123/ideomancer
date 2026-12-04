//! Private F2 parser/source evidence, not CPython admission or production dispatch.
//! Source-backed debug equality is owner/range identity, not semantic equality.
//! Codec selection, contextual type comments and lazy exception precedence remain open.
use std::cell::Cell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use ruff_python_ast::comparable::ComparableInterpolatedStringElement;
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, DebugSourceRanges, DebugText, PythonVersion};
use ruff_python_parser::byte::{
    parse_module_checked, AcceptedByteModule, ByteLocation, ByteParseFailure, ByteParseLimits,
    ByteSourceError,
};
use ruff_python_parser::lexer::byte::{ByteLexFailure, ByteLexerLimits};
use ruff_python_parser::{parse_unchecked, Mode, ParseOptions, TokenKind};
use ruff_text_size::{Ranged, TextRange};
use sha2::{Digest, Sha256};

const BAD: [&[u8]; 7] = [
    b"\x80",
    b"\xff",
    b"\xc2",
    b"\xc0\xaf",
    b"\xed\xa0\x80",
    b"\xf4\x90\x80\x80",
    b"\xe2(\xa1",
];

fn range(start: usize, end: usize) -> TextRange {
    TextRange::new(start.try_into().unwrap(), end.try_into().unwrap())
}

fn options() -> ParseOptions {
    ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true)
}

fn never_cancel() -> bool {
    false
}

fn accepted<'src, 'check>(
    source: &'src [u8],
    check: &'check mut dyn FnMut() -> bool,
) -> AcceptedByteModule<'src, 'check> {
    assert!(source.len() <= 4096, "bounded synthetic fixture");
    parse_module_checked(source, options(), ByteParseLimits::default(), check).unwrap()
}

#[derive(Default)]
struct Observations {
    debug: Vec<(DebugText, TextRange)>,
    elements: Vec<ast::InterpolatedStringElement>,
    calls: Vec<ast::ExprCall>,
}

impl<'a> Visitor<'a> for Observations {
    fn visit_expr(&mut self, expr: &'a ast::Expr) {
        if let ast::Expr::Call(call) = expr {
            self.calls.push(call.clone());
        }
        visitor::walk_expr(self, expr);
    }

    fn visit_interpolated_string_element(&mut self, element: &'a ast::InterpolatedStringElement) {
        if let ast::InterpolatedStringElement::Interpolation(value) = element {
            if let Some(debug) = &value.debug_text {
                self.debug.push((debug.clone(), value.expression.range()));
                self.elements.push(element.clone());
            }
        }
        visitor::walk_interpolated_string_element(self, element);
    }
}

fn observe(module: &ast::ModModule) -> Observations {
    let mut result = Observations::default();
    result.visit_body(&module.body);
    result
}

fn byte_observations(module: &AcceptedByteModule<'_, '_>) -> Observations {
    let mut result = None;
    module.with_module(|ast, tokens| {
        assert_eq!(tokens, module.tokens());
        result = Some(observe(ast));
    });
    result.unwrap()
}

fn source_ranges(module: &AcceptedByteModule<'_, '_>) -> Vec<DebugSourceRanges> {
    let observations = byte_observations(module);
    assert!(
        !observations.debug.is_empty(),
        "fixture must exercise Some(Source)"
    );
    observations
        .debug
        .into_iter()
        .map(|(debug, expression)| {
            let DebugText::Source(spans) = debug else {
                panic!("byte parser manufactured text gaps");
            };
            assert_eq!(spans.owner(), module.source_id());
            assert_eq!(spans.expression(), expression);
            assert_eq!(spans.leading().end(), expression.start());
            assert_eq!(expression.end(), spans.trailing().start());
            let parts = module.debug_bytes(&spans).unwrap();
            for (span, bytes) in [
                (spans.leading(), parts.leading),
                (expression, parts.expression),
                (spans.trailing(), parts.trailing),
            ] {
                let original =
                    &module.original_bytes()[span.start().to_usize()..span.end().to_usize()];
                assert_eq!(bytes, original);
                assert_eq!(bytes.as_ptr(), original.as_ptr());
            }
            spans
        })
        .collect()
}

fn differential(source: &str) {
    let legacy = parse_unchecked(source, options())
        .try_into_module()
        .unwrap();
    assert!(
        legacy.errors().is_empty(),
        "{source:?}: {:?}",
        legacy.errors()
    );
    assert!(legacy.unsupported_syntax_errors().is_empty());
    let mut check = never_cancel;
    let byte = accepted(source.as_bytes(), &mut check);
    assert!(byte_observations(&byte).debug.is_empty());
    let mut callbacks = 0;
    byte.with_module(|module, tokens| {
        callbacks += 1;
        assert_eq!(module, legacy.syntax(), "{source:?}");
        assert_eq!(tokens, legacy.tokens(), "all token kinds/ranges/flags");
    });
    assert_eq!(callbacks, 1);
    assert_eq!(byte.stats().parse_invocations, 1);
    assert!(byte.stats().parser_work > 0);
    assert!(byte.stats().parser_depth_peak <= ByteParseLimits::default().parser_depth);
}

fn failure(source: &[u8], limits: ByteParseLimits) -> ByteParseFailure {
    let mut check = never_cancel;
    let mut callbacks = 0;
    let error = match parse_module_checked(source, options(), limits, &mut check) {
        Ok(module) => {
            module.with_module(|_, _| callbacks += 1);
            panic!("unexpected acceptance ({callbacks} callback): {source:?}");
        }
        Err(error) => error,
    };
    assert_eq!(callbacks, 0);
    error
}

fn debug_differential(source: &str) {
    let legacy = parse_unchecked(source, options())
        .try_into_module()
        .unwrap();
    assert!(legacy.has_no_syntax_errors(), "{source:?}");
    let old = observe(legacy.syntax());
    let mut check = never_cancel;
    let byte = accepted(source.as_bytes(), &mut check);
    let new = byte_observations(&byte);
    let spans = source_ranges(&byte);
    assert_eq!(
        new.calls, old.calls,
        "call nodes and descendant visitation order"
    );
    assert_eq!(byte.tokens(), legacy.tokens());
    assert_eq!(old.debug.len(), spans.len());
    for ((text, expression), spans) in old.debug.iter().zip(spans) {
        let DebugText::Text { leading, trailing } = text else {
            panic!("legacy debug representation changed");
        };
        assert_eq!(*expression, spans.expression());
        let parts = byte.debug_bytes(&spans).unwrap();
        assert_eq!(leading.as_bytes(), parts.leading);
        assert_eq!(trailing.as_bytes(), parts.trailing);
    }
}

#[test]
fn f2_ascii_modules_match_full_legacy_ast_and_tokens() {
    for source in [
        "", "# comment\n", "value=1\n",
        "from pkg import item as alias\n@decorate\nasync def f(a: T = factory(), /, *, k=other()) -> R:\n    return await alias(a, k=k)\n",
        "n = 0xff_ff + 0o17 + 0b10_01 + 12_345 + .25e-2 + 3.5j\n",
        "if ready:\r\n\tfirst()\r\n\t# comment\r\n\tif nested:\r\n\t\tsecond()\r\nlast()\r",
        "type Alias[T] = list[T]\nmatch subject():\n    case [first, *rest] if guard():\n        use(first)\n",
    ] {
        differential(source);
    }
}

#[test]
fn f2_utf8_modules_match_full_legacy_ast_and_tokens() {
    for source in [
        "\u{212a} = \u{3bb} + caf\u{e9}\n\u{53d8}\u{91cf} = \u{212a}.attr[\u{3bb}]\n",
        "text='\u{e9}\u{4e2d}'\nraw=r'raw\\text'\nvalue='\\N{SPACE}\\ud800'\n",
        "x=f\"{call('key')!r:{width()}.{precision()}f}\"\n",
        "\u{feff}# coding: utf-8\nvalue=(one() # text\n + two()) # eof",
    ] {
        differential(source);
    }
}

#[test]
fn f2_malformed_comments_in_root_suites_eof_and_parentheses() {
    for bad in BAD {
        for (prefix, suffix) in [
            (b"#".as_slice(), b"\nx=1\n".as_slice()),
            (b"if True:\n    #", b"\n    call()\n"),
            (b"x=1 #", b""),
            (b"x=(one() #", b"\n + two())\n"),
            (b"x=f\"{call() #", b"\n}\"\n"),
        ] {
            let source = [prefix, bad, suffix].concat();
            let mut check = never_cancel;
            let module = accepted(&source, &mut check);
            let comments: Vec<_> = module
                .tokens()
                .iter()
                .filter(|token| token.kind() == TokenKind::Comment)
                .collect();
            assert_eq!(comments.len(), 1);
            let start = prefix.len() - 1;
            assert_eq!(comments[0].range(), range(start, prefix.len() + bad.len()));
            assert_eq!(
                module.source_bytes(comments[0].range()).unwrap(),
                [&b"#"[..], bad].concat()
            );
            assert!(std::ptr::eq(module.original_bytes(), source.as_slice()));
            assert_eq!(module.stats().parse_invocations, 1);
        }
    }
}

#[test]
fn f2_type_ignore_and_cookie_comments_are_only_lexically_opaque() {
    // Clean Ruff ASTs do not establish source-codec or type-comment admission.
    for source in [
        b"x=1 # type: \xff\n".as_slice(),
        b"x=1 # type: ignore[\xff]\n",
        b"# coding: utf8\n#\xff\nx=1\n",
    ] {
        let mut check = never_cancel;
        let module = accepted(source, &mut check);
        assert_eq!(module.original_bytes(), source);
    }
}

#[test]
fn f2_debug_simple_leading_parentheses_and_conversion_match_legacy_gaps() {
    for source in [
        "x=f'{call()=}'\n",
        "x=f'{  call() = }'\n",
        "x=f'{ (call()) =!r}'\n",
        "x=rf'{call() =!s}'\n",
    ] {
        debug_differential(source);
    }
}

#[test]
fn f2_debug_nested_and_format_spec_preserve_descendant_calls() {
    for source in [
        "x=f\"{f'{inner()=}'=}\"\n",
        "x=f'{outer(first(), second()) =!r:{width()}.{precision()}f}'\n",
        "x=f'{call()=:{width()=}}'\n",
        "x=f'{(one() # comment\n + two()) =}'\n",
    ] {
        debug_differential(source);
    }
}

#[test]
fn f2_debug_malformed_bytes_stay_in_exact_source_ranges() {
    for bad in BAD {
        for (prefix, suffix) in [
            (b"x=f\"{call() #".as_slice(), b"\n=}\"\n".as_slice()),
            (b"x=f\"{ (call() #", b"\n) =!r}\"\n"),
            (b"x=rf\"{call() #", b"\n=:{width()}}\"\n"),
            (b"x=f\"{f'{inner() #", b"\n=}'=}\"\n"),
        ] {
            let source = [prefix, bad, suffix].concat();
            let mut check = never_cancel;
            let module = accepted(&source, &mut check);
            let spans = source_ranges(&module);
            assert!(spans.iter().any(|spans| {
                let parts = module.debug_bytes(spans).unwrap();
                [parts.leading, parts.expression, parts.trailing]
                    .iter()
                    .any(|part| part.windows(bad.len()).any(|window| window == bad))
            }));
        }
    }
}

#[test]
fn f2_whole_debug_expression_can_contain_malformed_comment() {
    let source = b"x=f'{(one() #\xff\n + two()) =}'\n";
    let mut check = never_cancel;
    let mut module = accepted(source, &mut check);
    let spans = source_ranges(&module);
    assert_eq!(spans.len(), 1);
    let parts = module.debug_bytes(&spans[0]).unwrap();
    assert_eq!(parts.expression, b"one() #\xff\n + two()");
    assert_eq!(
        module.source_text(spans[0].expression()),
        Err(ByteSourceError::InvalidUtf8)
    );
    let calls = byte_observations(&module).calls;
    assert_eq!(calls.len(), 2);
    assert_eq!(module.source_bytes(calls[0].range()).unwrap(), b"one()");
    assert_eq!(module.source_bytes(calls[1].range()).unwrap(), b"two()");
}

#[test]
fn f2_bom_debug_and_tokens_keep_original_offsets() {
    let source = b"\xef\xbb\xbfx=f'{call() #\xff\r\n=}'\r\n";
    let mut check = never_cancel;
    let module = accepted(source, &mut check);
    assert_eq!(module.tokens().iter().next().unwrap().range(), range(3, 4));
    let spans = source_ranges(&module);
    assert_eq!(spans[0].expression(), range(8, 14));
    assert_eq!(
        module.location(3.into()).unwrap(),
        ByteLocation { line: 1, column: 0 }
    );
    assert_eq!(
        module.location(8.into()).unwrap(),
        ByteLocation { line: 1, column: 5 }
    );
    assert_eq!(
        module.location(20.into()).unwrap(),
        ByteLocation { line: 2, column: 1 }
    );
    assert_eq!(
        module.location(0.into()),
        Err(ByteSourceError::InvalidRange)
    );
}

#[test]
fn f2_locations_use_byte_columns_and_cr_lf_crlf_lines() {
    let source = "\u{e9}=call()\rnext()\nlast()\r\ntail()\n";
    let mut check = never_cancel;
    let module = accepted(source.as_bytes(), &mut check);
    for (offset, line, column) in [(3, 1, 3), (10, 2, 0), (17, 3, 0), (25, 4, 0), (32, 5, 0)] {
        assert_eq!(
            module.location(offset.into()).unwrap(),
            ByteLocation { line, column }
        );
    }
    assert_eq!(
        module.location(33.into()),
        Err(ByteSourceError::InvalidRange)
    );
}

#[test]
fn f2_single_bad_comment_byte_has_width_one() {
    let mut check = never_cancel;
    let module = accepted(b"#\xff\nx=1\n", &mut check);
    assert_eq!(module.source_bytes(range(1, 2)).unwrap(), b"\xff");
    assert_eq!(
        module.location(2.into()).unwrap(),
        ByteLocation { line: 1, column: 2 }
    );
    assert_eq!(
        module.location(3.into()).unwrap(),
        ByteLocation { line: 2, column: 0 }
    );
}

#[test]
fn f2_debug_range_constructor_checks_adjacency_and_bounds() {
    let owner = ast::DebugSourceId::fresh().unwrap();
    assert!(
        DebugSourceRanges::new(owner, range(0, 1), range(1, 3), range(3, 4), 4.into()).is_some()
    );
    for (leading, expression, trailing, len) in [
        (range(0, 1), range(2, 3), range(3, 4), 4),
        (range(0, 1), range(1, 2), range(3, 4), 4),
        (range(0, 1), range(1, 3), range(3, 5), 4),
    ] {
        assert!(DebugSourceRanges::new(owner, leading, expression, trailing, len.into()).is_none());
    }
}

#[test]
fn f2_debug_views_reject_foreign_owner_and_forged_buffer_bound() {
    let mut a_check = never_cancel;
    let mut b_check = never_cancel;
    let a = accepted(b"x=f'{call()=}'", &mut a_check);
    let b = accepted(b"x=f'{call()=}'", &mut b_check);
    let spans = source_ranges(&a).remove(0);
    assert_eq!(
        b.debug_bytes(&spans).unwrap_err(),
        ByteSourceError::ForeignOwner
    );
    let forged = DebugSourceRanges::new(
        a.source_id(),
        range(0, 0),
        range(0, 100),
        range(100, 100),
        100.into(),
    )
    .unwrap();
    assert_eq!(
        a.debug_bytes(&forged).unwrap_err(),
        ByteSourceError::InvalidRange
    );
}

fn check_statement_production(source: &str, legacy: Option<bool>, ast_only: bool) {
    assert!(source.len() < 4096);
    for constructor in [
        ParseOptions::from(Mode::Module),
        ParseOptions::from(ast::PySourceType::Python),
    ] {
        let baseline = parse_unchecked(
            source,
            constructor
                .clone()
                .with_target_version(PythonVersion::PY312),
        )
        .has_no_syntax_errors();
        if let Some(expected) = legacy {
            assert_eq!(baseline, expected, "legacy {source:?}");
        }
        for explicit in [None, Some(false), Some(true)] {
            let configured = match explicit {
                None => constructor.clone(),
                Some(value) => constructor.clone().with_ast_only(value),
            }
            .with_target_version(PythonVersion::PY312);
            let expected = if explicit == Some(true) {
                ast_only
            } else {
                baseline
            };
            let text = parse_unchecked(source, configured.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                text.has_no_syntax_errors(),
                expected,
                "{source:?} {explicit:?}: {:?}",
                text.errors()
            );
            let mut check = never_cancel;
            let mut callbacks = 0;
            match parse_module_checked(
                source.as_bytes(),
                configured,
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    assert!(expected, "{source:?}");
                    assert!(std::ptr::eq(byte.original_bytes(), source.as_bytes()));
                    assert_eq!(byte.tokens(), text.tokens());
                    assert_eq!(byte.stats().parse_invocations, 1);
                    byte.with_module(|module, tokens| {
                        callbacks += 1;
                        assert_eq!(tokens, text.tokens());
                        assert_eq!(module, text.syntax());
                    });
                    for token in byte.tokens().iter() {
                        let span = token.range();
                        assert_eq!(
                            byte.source_bytes(span).unwrap(),
                            &source.as_bytes()[span.start().to_usize()..span.end().to_usize()]
                        );
                    }
                }
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(!expected && !errors.is_empty(), "{source:?}: {errors:?}");
                    assert_eq!(stats.parse_invocations, 1);
                    assert!(stats.parser_work > 0);
                }
                Err(error) => panic!("{source:?}: {error:?}"),
            }
            assert_eq!(callbacks, usize::from(expected));
        }
    }
}

#[test]
fn statement_try_handlerless_else_options_nested_bodies_and_newlines() {
    let mut count = 0;
    for body in [
        "pass",
        "eval(); value = factory()",
        "import package; consume(value)",
    ] {
        for layout in [
            format!("try: {body}\nelse: other()\nfinally: finish()\n"),
            format!("try: # type: ignore[try]\n # ordinary\n {body}\nelse: # ordinary\n other() # type: ignore\nfinally:\n finish()\n"),
        ] {
            for wrapper in ["BODY", "def outer():\nBODY", "class Container:\nBODY", "if ready:\nBODY", "while ready:\nBODY", "with manager():\nBODY"] {
                let nested = if wrapper == "BODY" { layout.clone() } else {
                    wrapper.replace("BODY", &layout.lines().map(|line| format!(" {line}\n")).collect::<String>())
                };
                for newline in ["\n", "\r\n", "\r"] {
                    check_statement_production(&nested.replace('\n', newline), Some(true), false);
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 108);
    for body in [
        " def child():\n  return factory()\n",
        " class Child(Base):\n  value=factory()\n",
        " if ready():\n  for item in items:\n   consume(item)\n",
    ] {
        for newline in ["\n", "\r\n", "\r"] {
            let source = format!("try:\n{body}else: other()\nfinally: finish()\n");
            check_statement_production(&source.replace('\n', newline), Some(true), false);
        }
    }
    for source in [
        "try: pass\nelse: pass\n",
        "try: pass\n",
        "try: pass\nfinally: pass\nelse: pass\n",
    ] {
        check_statement_production(source, Some(false), false);
    }
}

#[test]
fn statement_try_sections_handler_flags_and_ast_only_compiler_controls() {
    let mut count = 0;
    for handler in [
        "",
        "except: handle()\n",
        "except Error as error: handle(error)\n",
        "except* Error as error: handle(error)\n",
        "except: first()\nexcept Error: second()\n",
    ] {
        for with_else in [false, true] {
            for with_finally in [false, true] {
                if handler.is_empty() && (with_else || !with_finally) {
                    continue;
                }
                let source = format!(
                    "try: body()\n{handler}{}{}",
                    if with_else { "else: otherwise()\n" } else { "" },
                    if with_finally {
                        "finally: finish()\n"
                    } else {
                        ""
                    }
                );
                check_statement_production(&source, Some(true), true);
                let mut check = never_cancel;
                let byte = accepted(source.as_bytes(), &mut check);
                byte.with_module(|module, _| {
                    let ast::Stmt::Try(node) = &module.body[0] else {
                        panic!("expected try");
                    };
                    assert_eq!(node.is_star, handler.starts_with("except*"));
                    assert_eq!(node.handlers.len(), handler.matches("except").count());
                    assert_eq!(node.orelse.len(), usize::from(with_else));
                    assert_eq!(node.finalbody.len(), usize::from(with_finally));
                    assert_eq!(byte.source_bytes(node.body[0].range()).unwrap(), b"body()");
                    if with_else {
                        assert_eq!(
                            byte.source_bytes(node.orelse[0].range()).unwrap(),
                            b"otherwise()"
                        );
                    }
                    if with_finally {
                        assert_eq!(
                            byte.source_bytes(node.finalbody[0].range()).unwrap(),
                            b"finish()"
                        );
                    }
                    let last = node
                        .finalbody
                        .last()
                        .or_else(|| node.orelse.last())
                        .map(Ranged::end)
                        .or_else(|| node.handlers.last().map(Ranged::end))
                        .unwrap();
                    assert_eq!(node.range(), TextRange::new(0.into(), last));
                    for handler in &node.handlers {
                        let ast::ExceptHandler::ExceptHandler(handler) = handler;
                        assert_eq!(handler.end(), handler.body.last().unwrap().end());
                        assert!(node.body[0].end() < handler.start());
                    }
                });
                count += 1;
            }
        }
    }
    assert_eq!(count, 17);
    for control in ["return", "break", "continue"] {
        check_statement_production(
            &format!("try: body()\nexcept* Error: {control}\n"),
            Some(true),
            true,
        );
    }
}

#[test]
fn statement_star_targets_options_shapes_groups_and_primary_boundaries() {
    let mut count = 0;
    for (target, valid) in [
        ("*item", true),
        ("*(*item,)", true),
        ("*[*item]", true),
        ("[head,*[inner,*tail]]", true),
        ("[*left,*right]", true),
        ("(*left,*right)", true),
        ("*obj.attr", true),
        ("*obj[key]", true),
        ("(*items,).attr", true),
        ("[*items][key]", true),
        ("obj[(*items,)]", true),
        ("obj[[*items]]", true),
        ("* *item", false),
        ("*(*item)", false),
        ("* * *item", false),
        ("[head,* *item]", false),
        ("(head,(*(*item)))", false),
        ("[*[* *item]]", false),
        ("[head, (* *item,)]", false),
        ("* \\\n *item", false),
        ("(* # ordinary\n *item,)", false),
    ] {
        for template in [
            "for TARGET in items: pass\n",
            "with manager() as TARGET: pass\n",
            "async for TARGET in items: pass\n",
            "async with manager() as TARGET: pass\n",
            "value=[item for TARGET in items]\n",
            "value=[item async for TARGET in items]\n",
            "TARGET = items\n",
            "first = TARGET = items\n",
        ] {
            // Earlier expression parsing can already reject a double star,
            // notably in assignments and list elements. Preserve that outcome.
            let legacy = if valid { Some(true) } else { None };
            for newline in ["\n", "\r\n", "\r"] {
                check_statement_production(
                    &template.replace("TARGET", target).replace('\n', newline),
                    legacy,
                    valid,
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 504);
    for template in [
        "for * *item in items: pass\n",
        "with manager() as * *item: pass\n",
        "async for * *item in items: pass\n",
        "async with manager() as * *item: pass\n",
    ] {
        check_statement_production(template, Some(true), false);
    }
    for source in [
        "value=[*left,*right]\n",
        "value=(*left,*right)\n",
        "consume(*left, *right)\n",
    ] {
        check_statement_production(source, Some(true), true);
    }
}

#[test]
fn statement_star_target_store_load_contexts_and_original_spans() {
    struct Contexts<'s> {
        source: &'s [u8],
        store: usize,
        load: usize,
        stars: usize,
    }
    impl<'a> Visitor<'a> for Contexts<'_> {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            let (ctx, spelling) = match expr {
                ast::Expr::Name(n) => (Some(n.ctx), Some(n.id.as_str())),
                ast::Expr::Starred(n) => {
                    self.stars += 1;
                    (Some(n.ctx), None)
                }
                ast::Expr::Tuple(n) => (Some(n.ctx), None),
                ast::Expr::List(n) => (Some(n.ctx), None),
                ast::Expr::Attribute(n) => (Some(n.ctx), None),
                ast::Expr::Subscript(n) => (Some(n.ctx), None),
                _ => (None, None),
            };
            let bytes = &self.source[expr.start().to_usize()..expr.end().to_usize()];
            if let Some(spelling) = spelling {
                assert_eq!(bytes, spelling.as_bytes());
            }
            if let Some(ctx) = ctx {
                match ctx {
                    ast::ExprContext::Store => self.store += 1,
                    ast::ExprContext::Load => self.load += 1,
                    _ => panic!("unexpected target context"),
                }
                if bytes == b"obj" || bytes == b"key" || bytes == b"items" {
                    assert_eq!(ctx, ast::ExprContext::Load);
                }
                if bytes == b"head" || bytes == b"inner" || bytes == b"tail" {
                    assert_eq!(ctx, ast::ExprContext::Store);
                }
            }
            visitor::walk_expr(self, expr);
        }
    }
    let source = b"for [head,*[inner,*tail],obj.attr,obj[key]] in items: pass\n";
    let mut check = never_cancel;
    let byte = accepted(source, &mut check);
    byte.with_module(|module, _| {
        let ast::Stmt::For(node) = &module.body[0] else {
            panic!("expected for");
        };
        assert_eq!(
            byte.source_bytes(node.target.range()).unwrap(),
            b"[head,*[inner,*tail],obj.attr,obj[key]]"
        );
        let mut contexts = Contexts {
            source,
            store: 0,
            load: 0,
            stars: 0,
        };
        contexts.visit_body(&module.body);
        assert_eq!((contexts.store, contexts.load, contexts.stars), (9, 4, 2));
    });
}

#[test]
fn statement_productions_observed_quotas_cancel_recovery_and_bounded_recursion() {
    use ruff_python_parser::byte::parse_module_checked_observed;
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter};
    for source in [
        b"try: body()\nelse: other()\nfinally: finish()\n".as_slice(),
        b"with (manager()) as [head,* *item]: pass\n",
        b"for *[*item] in items: pass\n",
        b"try: body()\nexcept* Error: return\n",
        b"for * *item in items:\n value=[call()\ndef next(): pass\n",
    ] {
        for ast_only in [false, true] {
            let configured = options().with_ast_only(ast_only);
            let polls = Cell::new(0);
            let mut check = || {
                polls.set(polls.get() + 1);
                false
            };
            let plain = parse_module_checked(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check,
            );
            let work = match &plain {
                Ok(byte) => byte.stats().parser_work,
                Err(ByteParseFailure::Rejected { stats, .. }) => stats.parser_work,
                Err(error) => panic!("{error:?}"),
            };
            let total = polls.get();
            let origin = Cell::new(None);
            let observe = |failure| origin.set(Some(failure));
            let observed_polls = Cell::new(0);
            let mut check = || {
                observed_polls.set(observed_polls.get() + 1);
                false
            };
            let observed = parse_module_checked_observed(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check,
                &observe,
            );
            match (&plain, &observed) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.tokens(), b.tokens());
                    assert_eq!(a.stats(), b.stats());
                }
                (Err(a), Err(b)) => assert_eq!(a, b),
                _ => panic!("observer changed admission"),
            }
            assert_eq!(origin.get(), None);
            assert_eq!(total, observed_polls.get());
            if source.windows(5).any(|bytes| bytes == b"next(") {
                let Err(ByteParseFailure::Rejected { stats, .. }) = &plain else {
                    panic!("expected recovery rejection");
                };
                assert!(stats.relex_requests > 0 && stats.relex_applied > 0);
                assert!(stats.parser_work > 0);
            }
            drop(plain);
            drop(observed);
            for (counter, limit) in [
                (ResourceCounter::ParserWork, 0),
                (ResourceCounter::ParserWork, work - 1),
                (ResourceCounter::ParserBytes, 0),
                (ResourceCounter::LexerWork, 0),
            ] {
                let mut limits = ByteParseLimits::default();
                match counter {
                    ResourceCounter::ParserWork => limits.parser_work = limit,
                    ResourceCounter::ParserBytes => limits.parser_working = limit,
                    ResourceCounter::LexerWork => limits.lexer.work = limit,
                    _ => unreachable!(),
                }
                let mut check = never_cancel;
                let plain = parse_module_checked(source, configured.clone(), limits, &mut check)
                    .unwrap_err();
                let mut origins = Vec::new();
                for _ in 0..2 {
                    origin.set(None);
                    let mut check = never_cancel;
                    let observed = parse_module_checked_observed(
                        source,
                        configured.clone(),
                        limits,
                        &mut check,
                        &observe,
                    )
                    .unwrap_err();
                    assert_eq!(plain, observed);
                    assert_eq!(
                        observed,
                        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                    );
                    let actual = origin.get().expect("actual typed origin");
                    let ResourceCause::Quota {
                        counter: actual_counter,
                        used,
                        requested,
                        limit: actual_limit,
                    } = actual.cause
                    else {
                        panic!("expected quota");
                    };
                    assert_eq!(actual_counter, counter);
                    assert_eq!(actual_limit, limit);
                    assert!(used + requested > actual_limit);
                    // Late work debits may legitimately originate in Finish.
                    origins.push(actual);
                }
                assert_eq!(origins[0], origins[1]);
            }
            for threshold in 1..=total {
                for observed in [false, true] {
                    origin.set(None);
                    let mut calls = 0;
                    let mut check = || {
                        calls += 1;
                        calls == threshold
                    };
                    let result = if observed {
                        parse_module_checked_observed(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                            &observe,
                        )
                    } else {
                        parse_module_checked(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                        )
                    };
                    assert_eq!(
                        result.unwrap_err(),
                        ByteParseFailure::Input(ByteLexFailure::Cancelled)
                    );
                    assert_eq!(origin.get(), None);
                }
            }
        }
    }
    let source = format!(
        "for {}item{} in items: pass\n",
        "*[".repeat(48),
        "]".repeat(48)
    );
    assert_eq!(
        failure(
            source.as_bytes(),
            ByteParseLimits {
                parser_depth: 16,
                ..ByteParseLimits::default()
            }
        ),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
    );
}

#[test]
fn grouping_precedence_operator_reductions_do_not_inherit_atom_parentheses() {
    for template in ["[*EXPR]", "(*EXPR,)", "{*EXPR}", "{**EXPR}"] {
        for tail in [
            "< b", "<= b", "> b", ">= b", "== b", "!= b", "in b", "not in b", "is b", "is not b",
            "< b <= c", "and b", "or b", "+ b < c", "| b < c", "<< b < c", "** b < c",
        ] {
            let ungrouped = format!(
                "value={}\n",
                template.replace("EXPR", &format!("(a) {tail}"))
            );
            check_statement_production(&ungrouped, Some(true), false);
            let grouped = format!(
                "value={}\n",
                template.replace("EXPR", &format!("((a) {tail})"))
            );
            check_statement_production(&grouped, Some(true), true);
        }
        // Postfixes and unary prefixes must not grant grouping to a later reduction.
        for head in ["(a).attr", "(a)[key]", "(a)()", "-(a)", "~(a)"] {
            let source = format!(
                "value={}\n",
                template.replace("EXPR", &format!("{head} < b"))
            );
            check_statement_production(&source, None, false);
        }
        for expr in ["(a)", "(a).attr", "(a)[key]", "(a)()", "(a) + b", "(a) | b"] {
            check_statement_production(
                &format!("value={}\n", template.replace("EXPR", expr)),
                Some(true),
                true,
            );
        }
    }
    // Calls deliberately admit full expressions after either unpacking marker.
    for source in [
        "f(*(a) < b)\n",
        "f(**a < b)\n",
        "f(*(a) or b, **(a) and b)\n",
        "return [*((a) < b)]\n",
        "break\ncontinue\n",
    ] {
        check_statement_production(source, Some(true), true);
    }
}

#[test]
fn grouping_precedence_nested_newlines_load_contexts_and_original_spans() {
    struct Loads(usize);
    impl<'a> Visitor<'a> for Loads {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            let ctx = match expr {
                ast::Expr::Name(n) => Some(n.ctx),
                ast::Expr::List(n) => Some(n.ctx),
                ast::Expr::Tuple(n) => Some(n.ctx),
                ast::Expr::Starred(n) => Some(n.ctx),
                ast::Expr::Attribute(n) => Some(n.ctx),
                ast::Expr::Subscript(n) => Some(n.ctx),
                _ => None,
            };
            if let Some(ctx) = ctx {
                assert_eq!(ctx, ast::ExprContext::Load);
                self.0 += 1;
            }
            visitor::walk_expr(self, expr);
        }
    }
    for newline in ["\n", "\r\n", "\r"] {
        for (expr, valid) in [
            ("[*(a) # ordinary\n < b]", false),
            ("{**(a) # ordinary\n or b}", false),
            ("[*((a) # ordinary\n < b)]", true),
            ("{**((a) # ordinary\n or b)}", true),
            ("[(*((a).attr < b[key]),), {*((a) and b)}]", true),
        ] {
            let source = format!("def outer():\n return {expr}\n").replace('\n', newline);
            check_statement_production(&source, None, valid);
            if valid {
                let mut check = never_cancel;
                let byte = accepted(source.as_bytes(), &mut check);
                byte.with_module(|module, _| {
                    let ast::Stmt::FunctionDef(function) = &module.body[0] else {
                        panic!("expected function");
                    };
                    let ast::Stmt::Return(ret) = &function.body[0] else {
                        panic!("expected return");
                    };
                    assert_eq!(
                        byte.source_bytes(ret.value.as_ref().unwrap().range())
                            .unwrap(),
                        expr.replace('\n', newline).as_bytes()
                    );
                    let mut loads = Loads(0);
                    loads.visit_body(&module.body);
                    assert!(loads.0 >= 2);
                });
            }
        }
    }
}

#[test]
fn grouping_precedence_observed_quotas_cancellation_recovery_and_bounded_depth() {
    use ruff_python_parser::byte::parse_module_checked_observed;
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter};

    for source in [
        b"[*(a) < b]\n".as_slice(),
        b"{**((a) or b)}\n",
        b"[*(a) < b\ndef next(): pass\n",
    ] {
        for ast_only in [false, true] {
            let configured = options().with_ast_only(ast_only);
            let polls = Cell::new(0);
            let mut check = || {
                polls.set(polls.get() + 1);
                false
            };
            let plain = parse_module_checked(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check,
            );
            let work = match &plain {
                Ok(byte) => byte.stats().parser_work,
                Err(ByteParseFailure::Rejected { stats, .. }) => {
                    if source.windows(5).any(|s| s == b"next(") {
                        assert!(stats.relex_requests > 0 && stats.relex_applied > 0);
                    }
                    stats.parser_work
                }
                Err(error) => panic!("{error:?}"),
            };
            let total = polls.get();
            let origin = Cell::new(None);
            let observe = |failure| origin.set(Some(failure));
            let mut check = never_cancel;
            let observed = parse_module_checked_observed(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check,
                &observe,
            );
            match (&plain, &observed) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.tokens(), b.tokens());
                    assert_eq!(a.stats(), b.stats());
                }
                (Err(a), Err(b)) => assert_eq!(a, b),
                _ => panic!("observer changed admission"),
            }
            assert_eq!(origin.get(), None);
            drop(plain);
            drop(observed);
            for (counter, limit) in [
                (ResourceCounter::ParserWork, work - 1),
                (ResourceCounter::ParserBytes, 0),
            ] {
                let mut limits = ByteParseLimits::default();
                match counter {
                    ResourceCounter::ParserWork => limits.parser_work = limit,
                    ResourceCounter::ParserBytes => limits.parser_working = limit,
                    _ => unreachable!(),
                }
                origin.set(None);
                let mut check = never_cancel;
                let plain = parse_module_checked(source, configured.clone(), limits, &mut check)
                    .unwrap_err();
                let mut check = never_cancel;
                let observed = parse_module_checked_observed(
                    source,
                    configured.clone(),
                    limits,
                    &mut check,
                    &observe,
                )
                .unwrap_err();
                assert_eq!(plain, observed);
                assert_eq!(
                    observed,
                    ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                );
                let ResourceCause::Quota {
                    counter: actual,
                    used,
                    requested,
                    limit: actual_limit,
                } = origin.get().unwrap().cause
                else {
                    panic!("expected quota");
                };
                assert_eq!((actual, actual_limit), (counter, limit));
                assert!(used + requested > limit);
            }
            for threshold in 1..=total {
                for observed in [false, true] {
                    origin.set(None);
                    let mut calls = 0;
                    let mut check = || {
                        calls += 1;
                        calls == threshold
                    };
                    let result = if observed {
                        parse_module_checked_observed(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                            &observe,
                        )
                    } else {
                        parse_module_checked(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                        )
                    };
                    assert_eq!(
                        result.unwrap_err(),
                        ByteParseFailure::Input(ByteLexFailure::Cancelled)
                    );
                    assert_eq!(origin.get(), None);
                }
            }
        }
    }
    for source in [
        format!("[*({}a{} < b)]\n", "(".repeat(48), ")".repeat(48)),
        format!("[*((a){} < b)]\n", "+a".repeat(48)),
    ] {
        assert!(source.len() < 1024);
        assert_eq!(
            failure(
                source.as_bytes(),
                ByteParseLimits {
                    parser_depth: 16,
                    ..ByteParseLimits::default()
                }
            ),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
}

#[test]
fn nested_star_expression_options_direct_operands_and_container_boundaries() {
    let mut count = 0;
    for operand in [
        "* *items",
        "* * *items",
        "* *items + other",
        "* *items if ready else other",
        "*(*items)",
        "*(*(*items))",
        "* # ordinary\n *items",
        "* \\\n *items",
    ] {
        for template in ["f(OPERAND)\n", "class Container(OPERAND): pass\n"] {
            for newline in ["\n", "\r\n", "\r"] {
                // Preserve the legacy result without assuming every recovery
                // variant was admitted by the default-false parser.
                check_statement_production(
                    &template.replace("OPERAND", operand).replace('\n', newline),
                    None,
                    false,
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 48);
    for source in ["f(* *items)\n", "class Container(* *items): pass\n"] {
        check_statement_production(source, Some(true), false);
    }
    for source in ["f(*)\n", "class Container(*): pass\n"] {
        check_statement_production(source, Some(false), false);
    }
    for source in [
        "value=[* *items]\n",
        "value=(* *items,)\n",
        "value={* *items}\n",
        "def outer():\n return f(* *items)\n",
        "f([g(* *items)])\n",
    ] {
        check_statement_production(source, None, false);
    }
    for source in [
        "f(*(*items,))\n",
        "f(*[*items])\n",
        "f(*{*items})\n",
        "f(*(*items,).attr)\n",
        "f(*(item for item in items))\n",
        "class Container(*(*items,)): pass\n",
        "f(*left, *right)\n",
        "*items = values\n",
        "[*left, *right] = values\n",
        "f(a=1, a=2)\n",
        "return\n",
        "f(*items + other, *items if ready else other)\n",
        "f(*(items) < other, *(items) or other)\n",
    ] {
        check_statement_production(source, None, true);
    }
}

#[test]
fn nested_star_expression_accepted_load_contexts_tokens_and_original_spans() {
    struct Loads<'s> {
        source: &'s [u8],
        stars: usize,
    }
    impl<'a> Visitor<'a> for Loads<'_> {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            let bytes = &self.source[expr.start().to_usize()..expr.end().to_usize()];
            assert!(!bytes.is_empty());
            let ctx = match expr {
                ast::Expr::Starred(n) => {
                    self.stars += 1;
                    assert_eq!(bytes[0], b'*');
                    assert!(!n.value.is_starred_expr());
                    assert!(n.start() < n.value.start() && n.value.end() <= n.end());
                    Some(n.ctx)
                }
                ast::Expr::Name(n) => {
                    assert_eq!(bytes, n.id.as_str().as_bytes());
                    Some(n.ctx)
                }
                ast::Expr::Tuple(n) => Some(n.ctx),
                ast::Expr::List(n) => Some(n.ctx),
                ast::Expr::Attribute(n) => Some(n.ctx),
                _ => None,
            };
            if let Some(ctx) = ctx {
                assert_eq!(ctx, ast::ExprContext::Load);
            }
            visitor::walk_expr(self, expr);
        }
    }
    for newline in ["\n", "\r\n", "\r"] {
        for operand in [
            "*(*items,)",
            "*[*items]",
            "*{*items}",
            "*(*items,).attr",
            "*( # ordinary\n *items,) ",
            "*[*(*items,), *other]",
        ] {
            for template in [
                "def outer():\n return f(OPERAND)\n",
                "class Container(OPERAND): pass\n",
            ] {
                let source = template.replace("OPERAND", operand).replace('\n', newline);
                check_statement_production(&source, None, true);
                let mut check = never_cancel;
                let byte = accepted(source.as_bytes(), &mut check);
                byte.with_module(|module, _| {
                    let mut loads = Loads {
                        source: source.as_bytes(),
                        stars: 0,
                    };
                    loads.visit_body(&module.body);
                    assert_eq!(loads.stars, if operand.contains("other") { 4 } else { 2 });
                    if let ast::Stmt::ClassDef(node) = &module.body[0] {
                        assert_eq!(
                            byte.source_bytes(node.range()).unwrap(),
                            source.trim_end_matches(['\n', '\r']).as_bytes()
                        );
                    }
                });
            }
        }
    }
}

#[test]
fn nested_star_expression_observed_quotas_cancellation_recovery_and_depth() {
    use ruff_python_parser::byte::parse_module_checked_observed;
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter};

    for source in [
        b"f(* *items)\n".as_slice(),
        b"class Container(* *items): pass\n",
        b"f(*[*(*items,), *other])\n",
        b"f(* *items\ndef next(): pass\n",
    ] {
        for ast_only in [false, true] {
            let configured = options().with_ast_only(ast_only);
            let polls = Cell::new(0);
            let mut check = || {
                polls.set(polls.get() + 1);
                false
            };
            let plain = parse_module_checked(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check,
            );
            let work = match &plain {
                Ok(byte) => byte.stats().parser_work,
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(!errors.is_empty());
                    if source.windows(5).any(|s| s == b"next(") {
                        assert!(stats.relex_requests > 0 && stats.relex_applied > 0);
                    } else if ast_only {
                        let diagnostic = errors
                            .iter()
                            .find(|error| {
                                matches!(
                                    error.error,
                                    ruff_python_parser::ParseErrorType::InvalidStarredExpressionUsage
                                )
                            })
                            .expect("direct nested-star diagnostic");
                        assert_eq!(
                            &source[diagnostic.location.start().to_usize()
                                ..diagnostic.location.end().to_usize()],
                            b"*items"
                        );
                    }
                    stats.parser_work
                }
                Err(error) => panic!("{error:?}"),
            };
            assert!(work > 0);
            let total = polls.get();
            let origin = Cell::new(None);
            let observe = |failure| origin.set(Some(failure));
            let observed_polls = Cell::new(0);
            let mut check = || {
                observed_polls.set(observed_polls.get() + 1);
                false
            };
            let observed = parse_module_checked_observed(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check,
                &observe,
            );
            match (&plain, &observed) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.tokens(), b.tokens());
                    assert_eq!(a.stats(), b.stats());
                    a.with_module(|a, _| b.with_module(|b, _| assert_eq!(a, b)));
                }
                (Err(a), Err(b)) => assert_eq!(a, b),
                _ => panic!("observer changed admission"),
            }
            assert_eq!(origin.get(), None);
            assert_eq!(total, observed_polls.get());
            drop(plain);
            drop(observed);
            let mut counters = vec![
                (ResourceCounter::ParserWork, work - 1),
                (ResourceCounter::ParserBytes, 0),
                (ResourceCounter::ParserDepth, 0),
            ];
            if ast_only && !source.windows(5).any(|s| s == b"other") {
                counters.push((ResourceCounter::ParserDiagnostics, 0));
            }
            for (counter, limit) in counters {
                let mut limits = ByteParseLimits::default();
                match counter {
                    ResourceCounter::ParserWork => limits.parser_work = limit,
                    ResourceCounter::ParserBytes => limits.parser_working = limit,
                    ResourceCounter::ParserDepth => limits.parser_depth = limit,
                    ResourceCounter::ParserDiagnostics => limits.parser_diagnostics = limit,
                    _ => unreachable!(),
                }
                origin.set(None);
                let mut check = never_cancel;
                let plain = parse_module_checked(source, configured.clone(), limits, &mut check)
                    .unwrap_err();
                let mut check = never_cancel;
                let observed = parse_module_checked_observed(
                    source,
                    configured.clone(),
                    limits,
                    &mut check,
                    &observe,
                )
                .unwrap_err();
                assert_eq!(plain, observed);
                assert_eq!(
                    observed,
                    ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                );
                let ResourceCause::Quota {
                    counter: actual,
                    used,
                    requested,
                    limit: actual_limit,
                } = origin.get().expect("typed quota origin").cause
                else {
                    panic!("expected quota");
                };
                assert_eq!((actual, actual_limit), (counter, limit));
                assert!(used + requested > limit);
            }
            for threshold in 1..=total {
                for observed in [false, true] {
                    origin.set(None);
                    let mut calls = 0;
                    let mut check = || {
                        calls += 1;
                        calls == threshold
                    };
                    let result = if observed {
                        parse_module_checked_observed(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                            &observe,
                        )
                    } else {
                        parse_module_checked(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                        )
                    };
                    assert_eq!(
                        result.unwrap_err(),
                        ByteParseFailure::Input(ByteLexFailure::Cancelled)
                    );
                    assert_eq!(origin.get(), None);
                }
            }
        }
    }
    for source in [
        format!("f({}items{})\n", "*([".repeat(32), "])".repeat(32)),
        format!("f({}items)\n", "* ".repeat(48)),
    ] {
        assert_eq!(
            failure(
                source.as_bytes(),
                ByteParseLimits {
                    parser_depth: 16,
                    ..ByteParseLimits::default()
                }
            ),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
}

fn hash(value: &impl Hash) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

#[test]
fn f2_debug_equality_and_comparable_hash_are_identity_only() {
    let source = b"x=f'{call()=}'";
    let copied = source.to_vec();
    let mut a_check = never_cancel;
    let mut b_check = never_cancel;
    let mut c_check = never_cancel;
    let a = accepted(source, &mut a_check);
    let b = accepted(source, &mut b_check);
    let c = accepted(&copied, &mut c_check);
    let a_obs = byte_observations(&a);
    let a_spans = source_ranges(&a).remove(0);
    for other in [&b, &c] {
        let other_obs = byte_observations(other);
        let other_spans = source_ranges(other).remove(0);
        assert_eq!(a_spans.leading(), other_spans.leading());
        assert_eq!(a_spans.expression(), other_spans.expression());
        assert_eq!(a_spans.trailing(), other_spans.trailing());
        assert_ne!(a_spans, other_spans);
        assert_ne!(a.source_id(), other.source_id());
        assert_ne!(a_obs.debug[0].0, other_obs.debug[0].0);
        assert_ne!(
            ComparableInterpolatedStringElement::from(&a_obs.elements[0]),
            ComparableInterpolatedStringElement::from(&other_obs.elements[0])
        );
    }
    let cloned = a_obs.elements[0].clone();
    let left = ComparableInterpolatedStringElement::from(&a_obs.elements[0]);
    let right = ComparableInterpolatedStringElement::from(&cloned);
    assert_eq!(left, right);
    assert_eq!(hash(&left), hash(&right));
    assert_eq!(hash(&a_obs.debug[0].0), hash(&a_obs.debug[0].0.clone()));
    let text = DebugText::Text {
        leading: String::new(),
        trailing: "=".into(),
    };
    assert_eq!(text, text.clone());
    assert_eq!(hash(&text), hash(&text.clone()));
    assert_ne!(a_obs.debug[0].0, text);
    let legacy = parse_unchecked(std::str::from_utf8(source).unwrap(), options())
        .try_into_module()
        .unwrap();
    let old = observe(legacy.syntax());
    assert_ne!(
        left,
        ComparableInterpolatedStringElement::from(&old.elements[0])
    );
    // Unequal values need not have different hashes. No semantic hash claim here.
}

#[test]
fn f2_invalid_utf8_views_are_local_nonpoisoning_and_zero_copy() {
    let source = b"#\xff\nname='\xc3\xa9'\n";
    let mut check = never_cancel;
    let mut module = accepted(source, &mut check);
    assert_eq!(
        module.source_text(range(0, 2)),
        Err(ByteSourceError::InvalidUtf8)
    );
    assert_eq!(
        module.source_text(range(9, 10)),
        Err(ByteSourceError::InvalidUtf8)
    );
    assert_eq!(module.source_text(range(9, 11)).unwrap(), "\u{e9}");
    let name = module.source_text(range(3, 7)).unwrap();
    assert_eq!(name, "name");
    assert_eq!(name.as_ptr(), source[3..].as_ptr());
    assert_eq!(
        module.source_bytes(range(0, source.len() + 1)),
        Err(ByteSourceError::InvalidRange)
    );
    assert_eq!(module.source_text(range(3, 7)).unwrap(), "name");
    module.with_module(|module, _| assert_eq!(module.body.len(), 1));
}

#[test]
fn f2_postparse_cancellation_is_retained_without_reset() {
    let stop = Cell::new(false);
    let mut check = || stop.get();
    let mut module = accepted(b"name=1\n", &mut check);
    let before = module.stats();
    stop.set(true);
    assert_eq!(
        module.source_text(range(0, 4)),
        Err(ByteSourceError::Cancelled)
    );
    stop.set(false);
    assert_eq!(
        module.source_text(range(0, 4)),
        Err(ByteSourceError::Cancelled)
    );
    assert_eq!(
        module.source_bytes(range(0, 4)),
        Err(ByteSourceError::Cancelled)
    );
    assert_eq!(module.location(0.into()), Err(ByteSourceError::Cancelled));
    assert!(module.stats().lexer.work >= before.lexer.work);
    assert_eq!(module.stats().parse_invocations, 1);
}

#[test]
fn f2_postparse_views_exhaust_retained_work_and_keep_monotonic_stats() {
    let source = b"name=1\n";
    let mut check = never_cancel;
    let mut module = parse_module_checked(
        source,
        options(),
        ByteParseLimits {
            lexer: ByteLexerLimits {
                work: 4096,
                ..ByteLexerLimits::default()
            },
            ..ByteParseLimits::default()
        },
        &mut check,
    )
    .unwrap();
    let mut before = module.stats();
    let mut exhausted = false;
    for _ in 0..4096 {
        let view = module.source_text(range(0, source.len()));
        let after = module.stats();
        assert!(after.lexer.work >= before.lexer.work);
        assert!(after.lexer.tokens >= before.lexer.tokens);
        assert!(after.lexer.allocated >= before.lexer.allocated);
        assert!(after.lexer.checkpoints >= before.lexer.checkpoints);
        assert_eq!(after.parser_work, before.parser_work);
        assert_eq!(after.parse_invocations, 1);
        before = after;
        if view == Err(ByteSourceError::ResourceLimit) {
            exhausted = true;
            break;
        }
        assert_eq!(view.unwrap().as_bytes(), source);
    }
    assert!(exhausted);
    assert_eq!(
        module.source_text(range(0, 1)),
        Err(ByteSourceError::ResourceLimit)
    );
    assert_eq!(
        module.source_bytes(range(0, 1)),
        Err(ByteSourceError::ResourceLimit)
    );
}

#[test]
fn f2_raw_hash_and_pointer_include_bom_and_malformed_comments() {
    let source = b"\xef\xbb\xbf#\xff\r\nx=1\r\n";
    let expected = Sha256::digest(source);
    let mut check = never_cancel;
    let module = accepted(source, &mut check);
    assert!(std::ptr::eq(module.original_bytes(), source.as_slice()));
    assert_eq!(Sha256::digest(module.original_bytes()), expected);
    assert_ne!(Sha256::digest(&source[3..]), expected);
}

#[test]
fn f2_typed_source_faults_in_names_strings_outer_and_format_text() {
    for bad in BAD {
        for (prefix, suffix) in [
            (b"name".as_slice(), b"=1\n".as_slice()),
            (b"x='", b"'\n"),
            (b"x=b'", b"'\n"),
            (b"x=f'outer", b"{1}'\n"),
            (b"x=f'{1:#", b"}'\n"),
            (b"x='", b""),
            (b"x='''", b""),
            (b"x=f'outer", b""),
        ] {
            let source = [prefix, bad, suffix].concat();
            let error = failure(&source, ByteParseLimits::default());
            let ByteParseFailure::Input(ByteLexFailure::Source(fault)) = error else {
                panic!("expected typed source failure, got {error:?}");
            };
            assert_eq!(fault.range.start().to_usize(), prefix.len());
            assert!(fault.range.end().to_usize() <= prefix.len() + bad.len());
            assert!(!fault.range.is_empty());
        }
    }
}

#[test]
fn f2_syntax_and_ordinary_lexical_errors_reject_without_ast() {
    for source in [
        b"x=)\n".as_slice(),
        b"x='unterminated\n",
        b"x=0xg\n",
        b"x=\\q\n",
        b"(one()\nnext()\n",
    ] {
        let error = failure(source, ByteParseLimits::default());
        let ByteParseFailure::Rejected { errors, .. } = error else {
            panic!("expected diagnostics-only rejection, got {error:?}");
        };
        assert!(!errors.is_empty());
    }
    // Rejections carry bounded diagnostics and counters, never a recovery AST.
}

#[test]
fn f2_version_only_diagnostics_reject_while_legacy_convenience_stays_ok() {
    let source = "type Alias[T = int] = T\n";
    let legacy = parse_unchecked(source, options());
    assert!(legacy.errors().is_empty());
    assert!(!legacy.unsupported_syntax_errors().is_empty());
    assert!(ruff_python_parser::parse(source, options()).is_ok());
    let ByteParseFailure::Rejected {
        errors,
        unsupported,
        ..
    } = failure(source.as_bytes(), ByteParseLimits::default())
    else {
        panic!("version-only errors must reject byte AST access");
    };
    assert!(errors.is_empty());
    assert!(!unsupported.is_empty());
}

#[test]
fn f2_nonmodule_modes_reject_before_cancellation_poll() {
    for mode in [
        Mode::Expression,
        Mode::ParenthesizedExpression,
        Mode::Ipython,
    ] {
        let polls = Cell::new(0);
        let mut check = || {
            polls.set(polls.get() + 1);
            true
        };
        assert!(matches!(
            parse_module_checked(
                b"1",
                ParseOptions::from(mode),
                ByteParseLimits::default(),
                &mut check
            ),
            Err(ByteParseFailure::UnsupportedMode)
        ));
        assert_eq!(polls.get(), 0);
    }
}

#[test]
fn f2_tiny_parser_work_depth_diagnostics_and_working_limits() {
    for (source, limits) in [
        (
            b"x=1\n".as_slice(),
            ByteParseLimits {
                parser_work: 0,
                ..ByteParseLimits::default()
            },
        ),
        (
            b"x=1\n",
            ByteParseLimits {
                parser_depth: 0,
                ..ByteParseLimits::default()
            },
        ),
        (
            b"x=)\n",
            ByteParseLimits {
                parser_diagnostics: 0,
                ..ByteParseLimits::default()
            },
        ),
        (
            b"x=1\n",
            ByteParseLimits {
                parser_working: 0,
                ..ByteParseLimits::default()
            },
        ),
    ] {
        assert_eq!(
            failure(source, limits),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
}

#[test]
fn f2_tiny_lexer_checkpoint_and_token_limits_propagate() {
    for (source, lexer) in [
        (
            b"with (manager()) as value:\n    pass\n".as_slice(),
            ByteLexerLimits {
                checkpoints: 0,
                ..ByteLexerLimits::default()
            },
        ),
        (
            b"match = value\n",
            ByteLexerLimits {
                tokens: 1,
                ..ByteLexerLimits::default()
            },
        ),
        (
            b"x=1\n",
            ByteLexerLimits {
                work: 0,
                ..ByteLexerLimits::default()
            },
        ),
    ] {
        assert_eq!(
            failure(
                source,
                ByteParseLimits {
                    lexer,
                    ..ByteParseLimits::default()
                }
            ),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
}

#[test]
fn f2_bounded_recursive_and_reduction_chains_hit_depth_guard() {
    // Keep fixtures small even if a missing guard regresses. Exercise recursive
    // grammar and iterative reductions that otherwise construct deep boxed ASTs.
    for source in [
        format!("x={}value\n", "-".repeat(64)),
        format!("x={}value\n", "lambda: ".repeat(48)),
        format!("x=value{}\n", ".attr".repeat(64)),
        format!("x=value{}\n", "+value".repeat(64)),
        format!("x={}value{}\n", "call(".repeat(48), ")".repeat(48)),
        format!("x={}value{}\n", "[".repeat(48), "]".repeat(48)),
    ] {
        assert!(source.len() < 1024);
        assert_eq!(
            failure(
                source.as_bytes(),
                ByteParseLimits {
                    parser_depth: 16,
                    ..ByteParseLimits::default()
                }
            ),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit),
            "{source}"
        );
    }
}

#[test]
fn f2_composed_subtrees_cannot_reset_construction_allowance() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    for source in [
        format!("x=value{}{}\n", ".a".repeat(40), "+value".repeat(32)),
        format!(
            "x=((value{}){}){}\n",
            ".a".repeat(24),
            ".a".repeat(24),
            ".a".repeat(24)
        ),
    ] {
        assert_eq!(
            failure(source.as_bytes(), limits),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
    }
    for source in [
        format!("x=value{}\n", ".a".repeat(10)),
        format!("x=value{}\n", "+value".repeat(2)),
    ] {
        let mut check = never_cancel;
        let module =
            parse_module_checked(source.as_bytes(), options(), limits, &mut check).unwrap();
        assert!(module.stats().construction_entries_peak <= 64);
    }
}

#[test]
fn f3c5_module_and_suite_width_preserve_cumulative_work_and_deep_rejection() {
    let limits = ByteParseLimits {
        parser_depth: 64,
        ..ByteParseLimits::default()
    };
    let siblings = "value=1\n".repeat(24);
    let mut check = never_cancel;
    let module = parse_module_checked(siblings.as_bytes(), options(), limits, &mut check).unwrap();
    module.with_module(|module, _| assert_eq!(module.body.len(), 24));
    assert!(module.stats().parser_work > 64);
    assert!(module.stats().construction_entries_peak <= 64);
    let nested = format!("if ready:\n{}", "    value=1\n".repeat(24));
    let mut nested_check = never_cancel;
    let nested_module =
        parse_module_checked(nested.as_bytes(), options(), limits, &mut nested_check).unwrap();
    nested_module.with_module(|module, _| {
        let ast::Stmt::If(statement) = &module.body[0] else {
            panic!("expected an if suite");
        };
        assert_eq!(statement.body.len(), 24);
    });
    assert!(nested_module.stats().parser_work > 64);
    assert!(nested_module.stats().construction_entries_peak <= 64);
    assert_eq!(
        failure(
            format!("if ready:\n value{}\n", ".attr".repeat(64)).as_bytes(),
            limits
        ),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
    );
    assert!(matches!(
        failure(b"x=value.a.a+value\ny='\xff'\n", limits),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
}

#[test]
fn f2_recovery_pattern_conversion_is_bounded_before_folding_or_patterns() {
    let large = format!("match x:\n case ({}1)():pass\n", "1|".repeat(511));
    assert_eq!(
        failure(large.as_bytes(), ByteParseLimits::default()),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
    );
    assert!(matches!(
        failure(
            b"match x:\n case (1|2)():pass\n",
            ByteParseLimits::default()
        ),
        ByteParseFailure::Rejected { .. }
    ));
}

#[test]
fn f2_recovery_relex_is_exercised_and_rejection_never_exposes_ast() {
    let ByteParseFailure::Rejected { stats, errors, .. } =
        failure(b"x=[one()\ndef next():pass\n", ByteParseLimits::default())
    else {
        panic!("expected bounded diagnostics-only rejection");
    };
    assert!(!errors.is_empty());
    assert_eq!(stats.parse_invocations, 1);
    assert!(stats.relex_requests > 0);
    assert!(stats.relex_applied > 0);
}

#[test]
fn f2_checkpoint_restores_token_prefix_removed_by_recovery_relex() {
    use ruff_python_parser::byte::token_checkpoint_observation;
    // The newline/comment precede `next`, but become removable history when
    // re-lex resets the unfinished parenthesized logical line.
    let source = b"(one()\n#\xff\nnext()\n";
    let mut check = never_cancel;
    let observation =
        token_checkpoint_observation(source, 4, ByteParseLimits::default(), &mut check).unwrap();
    assert!(
        observation.before.len() > observation.relexed.len(),
        "fixture must actually remove pre-checkpoint history"
    );
    assert_eq!(observation.before, observation.restored);
    assert_eq!(observation.before_current, observation.restored_current);
    assert!(observation
        .before
        .iter()
        .any(|token| token.kind() == TokenKind::Comment));
}

#[test]
fn f2_lookahead_and_parenthesized_with_fallback_match_legacy() {
    for source in [
        "match = value\n",
        "match(one(), two())\n",
        "with (manager()) as value:\n    use(value)\n",
        "with (manager()).attribute:\n    pass\n",
        "with (first(), second()):\n    pass\n",
        "with (manager() # opaque\n) as value:\n    pass\n",
    ] {
        differential(source);
    }
    let mut check = never_cancel;
    let module = accepted(b"with (manager()) as value:\n    pass\n", &mut check);
    assert!(module.stats().lexer.checkpoints > 0);
}

#[test]
fn f2_cancellation_threshold_sweep_cannot_be_lost_by_peek_or_rewind() {
    for source in [
        b"match(one(), two())\n".as_slice(),
        b"with (manager()) as value:\n    pass\n",
    ] {
        let polls = Cell::new(0);
        let mut count = || {
            polls.set(polls.get() + 1);
            false
        };
        let module = accepted(source, &mut count);
        assert_eq!(module.stats().parse_invocations, 1);
        let total = polls.get();
        drop(module);
        assert!(total > 1);
        for threshold in 1..=total {
            let calls = Cell::new(0);
            // One-shot cancellation: a rewind must retain it even when later
            // polls would return false. This sweeps the actual peek schedule.
            let mut check = || {
                calls.set(calls.get() + 1);
                calls.get() == threshold
            };
            assert!(
                matches!(
                    parse_module_checked(source, options(), ByteParseLimits::default(), &mut check),
                    Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
                ),
                "threshold {threshold}/{total}"
            );
        }
    }
}

#[test]
fn f2_source_fault_after_ambiguous_prefix_is_not_ok_none() {
    for source in [
        b"match(\xff)\n".as_slice(),
        b"match = '\xff'\n",
        b"with (manager()) as value:\n    use('\xff')\n",
        b"with (manager()).attribute:\n    use('\xff')\n",
    ] {
        assert!(matches!(
            failure(source, ByteParseLimits::default()),
            ByteParseFailure::Input(ByteLexFailure::Source(_))
        ));
    }
}

#[test]
fn f2_later_source_fault_can_win_over_earlier_syntax_unresolved_control() {
    // CPython can stop at line-one syntax instead. This explicitly records the
    // experimental recovery schedule, NOT exception-class/line parity.
    assert!(matches!(
        failure(b"x=)\nx='\xff'\n", ByteParseLimits::default()),
        ByteParseFailure::Input(ByteLexFailure::Source(_))
    ));
}

#[test]
fn f2_all_eight_legacy_text_entry_points_keep_shapes_modes_and_ranges() {
    use ruff_python_parser::{
        parse, parse_expression, parse_expression_range, parse_module,
        parse_parenthesized_expression_range, parse_string_annotation, parse_unchecked_source,
    };
    let module = parse_module("call()\n").unwrap();
    assert!(matches!(&module.syntax().body[0], ast::Stmt::Expr(_)));
    assert_eq!(
        parse_expression("call()").unwrap().syntax().body.range(),
        range(0, 6)
    );
    assert_eq!(
        parse_expression_range("skip call() tail", range(5, 11))
            .unwrap()
            .syntax()
            .body
            .range(),
        range(5, 11)
    );
    assert_eq!(
        parse_parenthesized_expression_range("skip a +\n b tail", range(5, 11))
            .unwrap()
            .syntax()
            .body
            .range(),
        range(5, 11)
    );
    let literal = ast::StringLiteral {
        value: "call()".into(),
        flags: ast::StringLiteralFlags::empty(),
        range: range(0, 8),
        node_index: ast::AtomicNodeIndex::dummy(),
    };
    assert_eq!(
        parse_string_annotation("'call()'", &literal)
            .unwrap()
            .syntax()
            .body
            .range(),
        range(1, 7)
    );
    assert!(parse_unchecked_source("call()\n", ast::PySourceType::Python).has_no_syntax_errors());
    for (mode, source) in [
        (Mode::Module, "call()\n"),
        (Mode::Expression, "call()"),
        (Mode::ParenthesizedExpression, "a +\n b"),
        (Mode::Ipython, "%time call()\n"),
    ] {
        let parsed = parse(source, ParseOptions::from(mode)).unwrap();
        assert_eq!(parsed, parse_unchecked(source, ParseOptions::from(mode)));
        assert_eq!(
            matches!(parsed.syntax(), ast::Mod::Module(_)),
            matches!(mode, Mode::Module | Mode::Ipython)
        );
    }
    assert!(!parse_unchecked("x=)", options()).errors().is_empty());
    assert!(parse("x=)", options()).is_err());
}

fn named_expression_nodes(module: &ast::ModModule) -> Vec<ast::ExprNamed> {
    #[derive(Default)]
    struct Named(Vec<ast::ExprNamed>);
    impl<'a> Visitor<'a> for Named {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if let ast::Expr::Named(node) = expr {
                self.0.push(node.clone());
            }
            visitor::walk_expr(self, expr);
        }
    }
    let mut nodes = Named::default();
    nodes.visit_body(&module.body);
    nodes.0
}

fn check_named_expression_case(source: &str, grouped: bool, spelling: &str, normalized: &str) {
    for constructor in [
        ParseOptions::from(Mode::Module),
        ParseOptions::from(ast::PySourceType::Python),
    ] {
        for explicit in [None, Some(false), Some(true)] {
            let configured = match explicit {
                None => constructor.clone(),
                Some(value) => constructor.clone().with_ast_only(value),
            }
            .with_target_version(PythonVersion::PY312);
            let expected = !(grouped && explicit == Some(true));
            let text = parse_unchecked(source, configured.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                text.has_no_syntax_errors(),
                expected,
                "{source:?}, {explicit:?}"
            );
            if !expected {
                assert!(text.errors().iter().any(|error| matches!(
                    error.error,
                    ruff_python_parser::ParseErrorType::InvalidNamedAssignmentTarget
                )));
            }
            let mut check = never_cancel;
            match parse_module_checked(
                source.as_bytes(),
                configured,
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    assert!(expected, "{source:?}");
                    assert!(std::ptr::eq(byte.original_bytes(), source.as_bytes()));
                    assert_eq!(byte.stats().parse_invocations, 1);
                    assert_eq!(byte.tokens(), text.tokens());
                    let operators: Vec<_> = byte
                        .tokens()
                        .iter()
                        .filter(|token| token.kind() == TokenKind::ColonEqual)
                        .collect();
                    assert_eq!(operators.len(), 1);
                    assert_eq!(byte.source_bytes(operators[0].range()).unwrap(), b":=");
                    let mut callbacks = 0;
                    byte.with_module(|module, tokens| {
                        callbacks += 1;
                        assert_eq!(tokens, byte.tokens());
                        let nodes = named_expression_nodes(module);
                        assert_eq!(nodes, named_expression_nodes(text.syntax()));
                        assert_eq!(nodes.len(), 1, "{source:?}");
                        let node = &nodes[0];
                        let ast::Expr::Name(target) = node.target.as_ref() else {
                            panic!("named target must be Name");
                        };
                        let ast::Expr::Name(value) = node.value.as_ref() else {
                            panic!("fixture value must be Name");
                        };
                        assert_eq!(target.id.as_str(), normalized);
                        assert_eq!(target.ctx, ast::ExprContext::Store);
                        assert_eq!(value.id.as_str(), "rhs");
                        assert_eq!(value.ctx, ast::ExprContext::Load);
                        let target_start = source.find(spelling).unwrap();
                        let value_start = source.rfind("rhs").unwrap();
                        assert_eq!(
                            target.range(),
                            range(target_start, target_start + spelling.len())
                        );
                        assert_eq!(value.range(), range(value_start, value_start + 3));
                        assert_eq!(
                            byte.source_bytes(target.range()).unwrap(),
                            spelling.as_bytes()
                        );
                        assert_eq!(byte.source_bytes(value.range()).unwrap(), b"rhs");
                        assert!(node.start() <= target.start());
                        assert!(target.end() < value.start());
                        assert_eq!(node.end(), value.end());
                    });
                    assert_eq!(callbacks, 1);
                }
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(!expected, "{source:?}: {errors:?}");
                    assert_eq!(stats.parse_invocations, 1);
                    assert!(errors.iter().any(|error| matches!(
                        error.error,
                        ruff_python_parser::ParseErrorType::InvalidNamedAssignmentTarget
                    )));
                }
                Err(error) => panic!("{source:?}: {error:?}"),
            }
        }
    }
}

#[test]
fn named_expression_target_vs_whole_groups_options_contexts_and_spans() {
    let contexts = [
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
    ];
    let mut count = 0;
    for target_groups in 0..=3 {
        for whole_groups in 0..=3 {
            let expression = format!(
                "{}{}probe{} := rhs{}",
                "(".repeat(whole_groups),
                "(".repeat(target_groups),
                ")".repeat(target_groups),
                ")".repeat(whole_groups)
            );
            for context in contexts {
                check_named_expression_case(
                    &context.replace("EXPR", &expression),
                    target_groups != 0,
                    "probe",
                    "probe",
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 192); // Each row uses both constructors and all three settings.
}

#[test]
fn named_expression_nfkc_soft_names_comments_and_continuations() {
    let mut count = 0;
    for (spelling, normalized) in [
        ("\u{ff50}robe", "probe"),
        ("\u{ff49}\u{ff46}", "if"),
        ("match", "match"),
        ("case", "case"),
        ("type", "type"),
    ] {
        for newline in ["\n", "\r\n", "\r"] {
            for (expression, grouped) in [
                (format!("({spelling} := # ordinary\n rhs)"), false),
                (format!("(({spelling} # ordinary\n) := rhs)"), true),
                (format!("({spelling} \\\n := rhs)"), false),
                (format!("(({spelling}\\\n) := rhs)"), true),
            ] {
                let source = format!("if {expression}:\n pass\n").replace('\n', newline);
                check_named_expression_case(&source, grouped, spelling, normalized);
                count += 1;
            }
        }
    }
    assert_eq!(count, 60);
}

#[test]
fn named_expression_non_name_targets_remain_invalid_in_every_option_mode() {
    for target in ["obj.attr", "items[0]", "1", "a+b", "[a]", "(a,b)", "call()"] {
        for constructor in [
            ParseOptions::from(Mode::Module),
            ParseOptions::from(ast::PySourceType::Python),
        ] {
            for explicit in [None, Some(false), Some(true)] {
                let configured = match explicit {
                    None => constructor.clone(),
                    Some(value) => constructor.clone().with_ast_only(value),
                };
                let source = format!("if {target} := rhs:\n pass\n");
                let text = parse_unchecked(&source, configured.clone());
                assert!(
                    text.errors().iter().any(|error| matches!(
                        error.error,
                        ruff_python_parser::ParseErrorType::InvalidNamedAssignmentTarget
                    )),
                    "{source:?}"
                );
                let mut check = never_cancel;
                let ByteParseFailure::Rejected { errors, .. } = parse_module_checked(
                    source.as_bytes(),
                    configured,
                    ByteParseLimits::default(),
                    &mut check,
                )
                .unwrap_err() else {
                    panic!("non-name target must reject");
                };
                assert!(errors.iter().any(|error| matches!(
                    error.error,
                    ruff_python_parser::ParseErrorType::InvalidNamedAssignmentTarget
                )));
            }
        }
    }
}

#[test]
fn named_expression_ast_only_keeps_compiler_invalid_binding_and_scope_controls() {
    // The separate pinned oracle classifies these with ast.parse, not compile.
    for source in [
        "value=[item for item in (probe := rhs)]\n",
        "value=[(probe := rhs) for probe in xs]\n",
        "class C:\n value=[(probe := rhs) for item in xs]\n",
        "value=[item for item in (lambda: (probe := rhs))()]\n",
        "return (probe := rhs)\n",
        "yield (probe := rhs)\n",
        "def f():\n nonlocal missing\n return (probe := rhs)\n",
        "break\nif probe := rhs: pass\n",
    ] {
        check_named_expression_case(source, false, "probe", "probe");
    }
}

#[test]
fn named_expression_fstring_format_spec_debug_and_opaque_comment_preimages() {
    let source = "value=f'{(probe) := 1}'\n";
    differential(source);
    for constructor in [
        ParseOptions::from(Mode::Module),
        ParseOptions::from(ast::PySourceType::Python),
    ] {
        for explicit in [None, Some(false), Some(true)] {
            let configured = match explicit {
                None => constructor.clone(),
                Some(value) => constructor.clone().with_ast_only(value),
            }
            .with_target_version(PythonVersion::PY312);
            let text = parse_unchecked(source, configured.clone())
                .try_into_module()
                .unwrap();
            assert!(text.has_no_syntax_errors());
            let mut check = never_cancel;
            let byte = parse_module_checked(
                source.as_bytes(),
                configured,
                ByteParseLimits::default(),
                &mut check,
            )
            .unwrap();
            byte.with_module(|module, _| {
                assert!(named_expression_nodes(module).is_empty());
                assert_eq!(module, text.syntax());
            });
            assert_eq!(byte.tokens(), text.tokens());
            assert_eq!(byte.stats().parse_invocations, 1);
            assert!(std::ptr::eq(byte.original_bytes(), source.as_bytes()));
        }
    }
    for source in [
        "value=f'{(probe := rhs)=}'\n",
        "value=f'{ ((probe := rhs)) =!r}'\n",
        "value=f'{(probe := # ordinary\n rhs)=}'\n",
    ] {
        debug_differential(source);
        check_named_expression_case(source, false, "probe", "probe");
    }
    check_named_expression_case("value=f'{((probe) := rhs)}'\n", true, "probe", "probe");
    for bad in BAD {
        for (prefix, suffix, valid) in [
            (
                b"value=f'{(probe := #".as_slice(),
                b"\n rhs)=}'\n".as_slice(),
                true,
            ),
            (b"value=f'{((probe #", b"\n) := rhs)}'\n", false),
        ] {
            let bytes = [prefix, bad, suffix].concat();
            let mut check = never_cancel;
            match parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check) {
                Ok(module) => {
                    assert!(valid);
                    assert!(std::ptr::eq(module.original_bytes(), bytes.as_slice()));
                    assert_eq!(module.stats().parse_invocations, 1);
                    module.with_module(|ast, _| assert_eq!(named_expression_nodes(ast).len(), 1));
                    let spans = source_ranges(&module);
                    assert_eq!(spans.len(), 1);
                    assert!(module
                        .debug_bytes(&spans[0])
                        .unwrap()
                        .expression
                        .windows(bad.len())
                        .any(|window| window == bad));
                    let comment = module
                        .tokens()
                        .iter()
                        .find(|token| token.kind() == TokenKind::Comment)
                        .unwrap();
                    assert_eq!(
                        module.source_bytes(comment.range()).unwrap(),
                        [b"#".as_slice(), bad].concat()
                    );
                }
                Err(ByteParseFailure::Rejected { errors, .. }) => {
                    assert!(!valid);
                    assert!(errors.iter().any(|error| matches!(
                        error.error,
                        ruff_python_parser::ParseErrorType::InvalidNamedAssignmentTarget
                    )));
                }
                Err(error) => panic!("opaque comment changed grammar outcome: {error:?}"),
            }
        }
    }
}

#[test]
fn named_expression_observed_quotas_origins_and_one_shot_cancel_match_unobserved() {
    use ruff_python_parser::byte::parse_module_checked_observed;
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter, ResourceStage};
    for source in [
        b"with (probe := rhs).manager:\n pass\nmatch(probe := rhs)\n".as_slice(),
        b"if (probe) := rhs:\n pass\n",
        b"value=f'{(probe) := 1}'\n",
        b"value=f'{((probe) := rhs)}'\n",
        b"if (probe) := f'{x!q}': pass\n",
        b"if (probe) := '\xff': pass\n",
    ] {
        for ast_only in [false, true] {
            let configured = options().with_ast_only(ast_only);
            let origin = Cell::new(None);
            let observe = |failure| origin.set(Some(failure));
            let polls = Cell::new(0);
            let mut check = || {
                polls.set(polls.get() + 1);
                false
            };
            let plain = parse_module_checked(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check,
            );
            let observed_polls = Cell::new(0);
            let mut check_observed = || {
                observed_polls.set(observed_polls.get() + 1);
                false
            };
            let observed = parse_module_checked_observed(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut check_observed,
                &observe,
            );
            match (&plain, &observed) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.tokens(), b.tokens());
                    assert_eq!(a.stats(), b.stats());
                    assert_eq!(a.stats().parse_invocations, 1);
                    if source.starts_with(b"with ") {
                        assert!(a.stats().lexer.checkpoints > 0);
                    }
                }
                (Err(a), Err(b)) => assert_eq!(a, b),
                _ => panic!("observer changed admission: {source:?}"),
            }
            drop(plain);
            drop(observed);
            assert_eq!(polls.get(), observed_polls.get());
            assert_eq!(origin.get(), None);
            for counter in [
                ResourceCounter::LexerWork,
                ResourceCounter::ParserWork,
                ResourceCounter::ParserBytes,
            ] {
                let mut limits = ByteParseLimits::default();
                match counter {
                    ResourceCounter::LexerWork => limits.lexer.work = 0,
                    ResourceCounter::ParserWork => limits.parser_work = 0,
                    ResourceCounter::ParserBytes => limits.parser_working = 0,
                    _ => unreachable!(),
                }
                origin.set(None);
                let mut check = never_cancel;
                let plain = parse_module_checked(source, configured.clone(), limits, &mut check)
                    .unwrap_err();
                let observed = parse_module_checked_observed(
                    source,
                    configured.clone(),
                    limits,
                    &mut check,
                    &observe,
                )
                .unwrap_err();
                assert_eq!(plain, observed);
                assert_eq!(
                    plain,
                    ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                );
                let failure = origin.get().expect("typed quota origin");
                assert_eq!(failure.stage, ResourceStage::Parser);
                let ResourceCause::Quota {
                    counter: actual,
                    used,
                    requested,
                    limit,
                } = failure.cause
                else {
                    panic!("expected quota origin: {failure:?}");
                };
                assert_eq!(actual, counter);
                assert_eq!(limit, 0);
                assert!(used + requested > limit);
            }
            for threshold in 1..=polls.get() {
                let mut failures = Vec::new();
                for observed in [false, true] {
                    origin.set(None);
                    let mut calls = 0;
                    let mut check = || {
                        calls += 1;
                        calls == threshold
                    };
                    let result = if observed {
                        parse_module_checked_observed(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                            &observe,
                        )
                    } else {
                        parse_module_checked(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                        )
                    };
                    failures.push(result.unwrap_err());
                    assert_eq!(origin.get(), None, "cancel is not a quota");
                }
                assert_eq!(
                    failures[0],
                    ByteParseFailure::Input(ByteLexFailure::Cancelled)
                );
                assert_eq!(failures[0], failures[1]);
            }
        }
    }
}

fn check_pattern_production(source: &str, legacy: bool, ast_only: bool) {
    for constructor in [
        ParseOptions::from(Mode::Module),
        ParseOptions::from(ast::PySourceType::Python),
    ] {
        for explicit in [None, Some(false), Some(true)] {
            let configured = match explicit {
                None => constructor.clone(),
                Some(value) => constructor.clone().with_ast_only(value),
            }
            .with_target_version(PythonVersion::PY312);
            let expected = if explicit == Some(true) {
                ast_only
            } else {
                legacy
            };
            let text = parse_unchecked(source, configured.clone())
                .try_into_module()
                .unwrap();
            assert_eq!(
                text.has_no_syntax_errors(),
                expected,
                "{source:?}, {explicit:?}: {:?}",
                text.errors()
            );
            let mut check = never_cancel;
            match parse_module_checked(
                source.as_bytes(),
                configured,
                ByteParseLimits::default(),
                &mut check,
            ) {
                Ok(byte) => {
                    assert!(expected, "{source:?}, {explicit:?}");
                    assert!(std::ptr::eq(byte.original_bytes(), source.as_bytes()));
                    assert_eq!(byte.tokens(), text.tokens());
                    assert_eq!(byte.stats().parse_invocations, 1);
                    byte.with_module(|module, tokens| {
                        assert_eq!(tokens, byte.tokens());
                        // Debug f-string text is source-backed only in the byte AST.
                        assert_eq!(module.body.len(), text.syntax().body.len());
                    });
                }
                Err(ByteParseFailure::Rejected { errors, stats, .. }) => {
                    assert!(!expected && !errors.is_empty(), "{source:?}: {errors:?}");
                    assert_eq!(stats.parse_invocations, 1);
                    assert!(stats.parser_work > 0);
                }
                Err(error) => panic!("{source:?}: {error:?}"),
            }
        }
    }
}

#[test]
fn pattern_productions_options_and_legacy_negative_controls() {
    // Explicit legacy expectations: not every CPython negative was admitted before.
    let rows = [
        ("value as _", true),
        ("{**_}", true),
        ("(Record)()", true),
        ("(pkg.Record)()", true),
        ("Record((field)=value)", true),
        ("(1)+2j", true),
        ("1+(2j)", true),
        ("-1**2", true),
        ("-1()", true),
        ("-1 .real", true),
        ("[(*rest)]", true),
        ("(*rest),", true),
        ("_()", false),
        ("_.KEY", true),
        ("{(1): value}", false),
        ("{(pkg.KEY): value}", false),
        ("{capture: value}", false),
        ("{_: value}", false),
        ("{Record(): value}", false),
        ("{[item]: value}", false),
        ("Record(pkg.field=value)", false),
        ("Record(1=value)", false),
        ("Record(field=x, y)", false),
        ("{**rest, 1: value}", false),
        ("{**first, **second}", false),
        ("+1", false),
        ("1+2", false),
        ("1j+2j", false),
        ("*rest", false),
        ("Record(*rest)", false),
    ];
    let mut count = 0;
    for (pattern, legacy) in rows {
        for slot in ["PAT", "[PAT]", "Record(PAT)", "{'key': PAT}"] {
            let sequence_star = pattern == "*rest" && slot == "[PAT]";
            let pattern = slot.replace("PAT", pattern);
            check_pattern_production(
                &format!("match subject:\n case {pattern}: pass\n"),
                legacy || sequence_star,
                sequence_star,
            );
            count += 1;
        }
    }
    assert_eq!(count, 120);
}

#[test]
fn pattern_productions_invalid_numeric_prefix_recovery_makes_progress() {
    // Exercise diagnosed AST-only recovery without inheriting the ordinary
    // parser's behavior for arbitrary repeated invalid unary prefixes.
    for pattern in [
        "+1",
        "++1",
        "+",
        "1++2j",
        "1+-2j",
        "1+ +",
        "1+ -",
        "-",
        "--1",
        "1--2j",
        "Record(_=)",
    ] {
        for slot in ["[PAT]", "Record([PAT])", "{'key': [PAT]}"] {
            let source = format!(
                "match subject:\n case {}: pass\n",
                slot.replace("PAT", pattern)
            );
            let text = parse_unchecked(&source, options());
            assert!(!text.has_no_syntax_errors(), "{source:?}");
            let mut check = never_cancel;
            assert!(
                matches!(
                    parse_module_checked(
                        source.as_bytes(),
                        options(),
                        ByteParseLimits::default(),
                        &mut check,
                    ),
                    Err(ByteParseFailure::Rejected { .. })
                ),
                "{source:?}"
            );
        }
    }
    // A long malformed chain is bounded by the existing checked-parser guards,
    // not by a new grammar quota or an unguarded recovery recursion.
    use ruff_python_parser::byte::parse_module_checked_observed;
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter};
    let source = format!("match subject:\n case [{}1]: pass\n", "-".repeat(400));
    let origin = Cell::new(None);
    let observe = |failure| origin.set(Some(failure));
    let mut check = never_cancel;
    assert_eq!(
        parse_module_checked_observed(
            source.as_bytes(),
            options(),
            ByteParseLimits::default(),
            &mut check,
            &observe,
        )
        .unwrap_err(),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
    );
    let ResourceCause::Quota {
        counter,
        used,
        requested,
        limit,
    } = origin.get().unwrap().cause
    else {
        panic!("malformed chain must retain its actual guard origin");
    };
    assert!(matches!(
        counter,
        ResourceCounter::ParserDepth | ResourceCounter::ConstructionDepth
    ));
    assert!(used.checked_add(requested).is_none_or(|next| next > limit));
}

#[test]
fn pattern_productions_positive_roles_and_compiler_only_controls() {
    let patterns = [
        "_",
        "[_]",
        "[*_]",
        "[*rest]",
        "(*rest,)",
        "[(*rest,)]",
        "(Record())",
        "((pkg.Record(value, field=other)))",
        "pkg.Record()",
        "{_.KEY: value}",
        "{pkg._: value}",
        "{_._.KEY: value}",
        "value as capture",
        "{**rest}",
        "match",
        "case",
        "type",
        "\u{ff49}\u{ff46}",
        "Record(\u{ff49}\u{ff46}=value)",
        "None",
        "True",
        "False",
        "0",
        "-0",
        "-1",
        "1j",
        "-1j",
        "1+2j",
        "-1-2j",
        "0xff+2J",
        "1.25e2-3.5j",
        "1e999",
        "-1e999",
        "1e999+1e999j",
        "-1e999-1e999j",
        "'a' 'b'",
        "b'a' b'b'",
        "[same, same]",
        "{1: first, 1: second}",
        "Record(k=first, k=second)",
        "[*first, *second]",
        "first | second",
        "_ | 1",
        "__debug__",
        "[__debug__, *__debug__]",
        "{**__debug__}",
    ];
    for pattern in patterns {
        check_pattern_production(
            &format!("match subject:\n case {pattern}: pass\n"),
            true,
            true,
        );
    }
    // Raw `_` is a class keyword NAME, not a wildcard pattern or capture target.
    check_pattern_production("match subject:\n case Record(_=value): pass\n", false, true);
    for (pattern, legacy) in [
        ("f'plain'", true),
        ("f'{key}'", true),
        ("f'{key=}'", true),
        ("f\"{f'{key}'}\"", true),
        ("f'{(capture := rhs)}'", true),
        ("f'{await call()}'", true),
        ("f'{(yield value)}'", true),
        ("f'{call(k=1, k=2)}'", false),
        ("'a' f'{key}' 'b'", true),
        ("{f'{key=}': value}", false),
        ("{f'{(capture := rhs)}': value}", false),
    ] {
        check_pattern_production(
            &format!("match subject:\n case {pattern}: pass\n"),
            legacy,
            true,
        );
    }
    check_pattern_production(
        "from __future__ import barry_as_FLUFL\nmatch subject:\n case f'{left <> right}': pass\n",
        false,
        true,
    );
    assert_eq!(patterns.len(), 46);
}

#[test]
fn pattern_productions_comments_joins_newlines_and_opaque_bytes() {
    let rows = [
        ("(Record( # ordinary\n field=value))", true, true),
        ("(pkg. # ordinary\n Record(value))", true, true),
        ("{_. # ordinary\n KEY: value}", true, true),
        ("{** # ordinary\n rest}", true, true),
        (
            "[value as # ordinary\n capture, * # ordinary\n rest]",
            true,
            true,
        ),
        ("Record(_ # ordinary\n =value)", false, true),
        ("Record((field # ordinary\n )=value)", true, false),
        ("[(value as # ordinary\n _)]", true, false),
        ("{** # ordinary\n _}", true, false),
        ("[( *rest # ordinary\n )]", true, false),
        ("[1 \\\n +2j]", true, true),
        ("[value as \\\n capture]", true, true),
        ("f'{(capture := # ordinary\n rhs)=}'", true, true),
    ];
    for newline in ["\n", "\r\n", "\r"] {
        for (pattern, legacy, ast_only) in rows {
            let source = format!("match subject:\n case {pattern}: pass\n").replace('\n', newline);
            check_pattern_production(&source, legacy, ast_only);
            for bad in BAD {
                if !source.contains("# ordinary") {
                    continue;
                }
                let marker = source.find("# ordinary").unwrap();
                let bytes = [
                    &source.as_bytes()[..marker + 1],
                    bad,
                    &source.as_bytes()[marker + 10..],
                ]
                .concat();
                let mut check = never_cancel;
                match parse_module_checked(
                    &bytes,
                    options(),
                    ByteParseLimits::default(),
                    &mut check,
                ) {
                    Ok(byte) => {
                        assert!(ast_only, "{source:?}");
                        assert!(std::ptr::eq(byte.original_bytes(), bytes.as_slice()));
                        let comment = byte
                            .tokens()
                            .iter()
                            .find(|token| token.kind() == TokenKind::Comment)
                            .unwrap();
                        assert_eq!(
                            byte.source_bytes(comment.range()).unwrap(),
                            [b"#".as_slice(), bad].concat()
                        );
                        assert_eq!(byte.stats().parse_invocations, 1);
                        if source.contains("f'") {
                            let spans = source_ranges(&byte);
                            assert_eq!(spans.len(), 1);
                            assert!(byte
                                .debug_bytes(&spans[0])
                                .unwrap()
                                .expression
                                .windows(bad.len())
                                .any(|part| part == bad));
                        }
                    }
                    Err(ByteParseFailure::Rejected { errors, .. }) => {
                        assert!(!ast_only && !errors.is_empty())
                    }
                    Err(error) => panic!("opaque pattern comment: {error:?}"),
                }
            }
        }
    }
}

#[test]
fn pattern_productions_capture_ids_load_store_spans_and_direct_keyword() {
    let source = "match subject:\n case pkg.Record(\u{ff49}\u{ff46}, _=value, field={_.KEY: [*rest]}) as whole if (guard := rhs): pass\n";
    let text = parse_unchecked(source, options())
        .try_into_module()
        .unwrap();
    assert!(text.has_no_syntax_errors(), "{:?}", text.errors());
    let mut check = never_cancel;
    let byte = accepted(source.as_bytes(), &mut check);
    byte.with_module(|module, _| {
        assert_eq!(module, text.syntax());
        let ast::Stmt::Match(statement) = &module.body[0] else {
            panic!("match");
        };
        let ast::Pattern::MatchAs(whole) = &statement.cases[0].pattern else {
            panic!("as");
        };
        assert_eq!(whole.name.as_ref().unwrap().id.as_str(), "whole");
        let ast::Pattern::MatchClass(class) = whole.pattern.as_deref().unwrap() else {
            panic!("class");
        };
        let ast::Pattern::MatchAs(capture) = &class.arguments.patterns[0] else {
            panic!("capture");
        };
        let capture = capture.name.as_ref().unwrap();
        assert_eq!(capture.id.as_str(), "if");
        assert_eq!(
            byte.source_bytes(capture.range()).unwrap(),
            "\u{ff49}\u{ff46}".as_bytes()
        );
        let keyword = &class.arguments.keywords[0];
        assert_eq!(keyword.attr.id.as_str(), "_");
        assert_eq!(byte.source_bytes(keyword.attr.range()).unwrap(), b"_");
        assert_eq!(byte.source_bytes(class.cls.range()).unwrap(), b"pkg.Record");
        let ast::Pattern::MatchMapping(mapping) = &class.arguments.keywords[1].pattern else {
            panic!("mapping");
        };
        assert_eq!(
            byte.source_bytes(mapping.keys[0].range()).unwrap(),
            b"_.KEY"
        );
        let ast::Pattern::MatchSequence(sequence) = &mapping.patterns[0] else {
            panic!("sequence");
        };
        let ast::Pattern::MatchStar(star) = &sequence.patterns[0] else {
            panic!("star");
        };
        assert_eq!(star.name.as_ref().unwrap().id.as_str(), "rest");
        assert_eq!(byte.source_bytes(star.range()).unwrap(), b"*rest");
        struct Loads;
        impl<'a> Visitor<'a> for Loads {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                if let ast::Expr::Name(name) = expr {
                    assert_eq!(
                        name.ctx,
                        if name.id == "guard" {
                            ast::ExprContext::Store
                        } else {
                            ast::ExprContext::Load
                        }
                    );
                }
                if let ast::Expr::Attribute(attr) = expr {
                    assert_eq!(attr.ctx, ast::ExprContext::Load);
                }
                visitor::walk_expr(self, expr);
            }
        }
        Loads.visit_body(&module.body);
        let named = named_expression_nodes(module);
        assert_eq!(named.len(), 1);
        assert_eq!(
            byte.source_bytes(named[0].target.range()).unwrap(),
            b"guard"
        );
        assert_eq!(
            byte.source_bytes(whole.range()).unwrap(),
            &source.as_bytes()[source.find("pkg.Record").unwrap()..source.find(" if (").unwrap()]
        );
    });
}

#[test]
fn pattern_productions_observed_quotas_cancel_sweep_and_recovery_guards() {
    use ruff_python_parser::byte::parse_module_checked_observed;
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter, ResourceStage};
    for source in [
        b"match subject:\n case Record(_=value, field={_.KEY: [*rest]}): pass\n".as_slice(),
        b"match subject:\n case value as _: pass\n",
        b"match subject:\n case {Record(1|2): value}: pass\n",
        b"match subject:\n case Record((field)=value): pass\n",
        b"match subject:\n case f'{(capture := rhs)=}': pass\n",
        b"match subject:\n case {_.KEY: value}: pass\ntext='\xff'\n",
    ] {
        for ast_only in [false, true] {
            let configured = options().with_ast_only(ast_only);
            let origin = Cell::new(None);
            let observe = |failure| origin.set(Some(failure));
            let mut totals = Vec::new();
            let mut stats = Vec::new();
            let mut failures = Vec::new();
            for observed in [false, true] {
                let polls = Cell::new(0);
                let mut check = || {
                    polls.set(polls.get() + 1);
                    false
                };
                let result = if observed {
                    parse_module_checked_observed(
                        source,
                        configured.clone(),
                        ByteParseLimits::default(),
                        &mut check,
                        &observe,
                    )
                } else {
                    parse_module_checked(
                        source,
                        configured.clone(),
                        ByteParseLimits::default(),
                        &mut check,
                    )
                };
                match result {
                    Ok(byte) => {
                        stats.push(Some(byte.stats()));
                        failures.push(None);
                    }
                    Err(error) => {
                        stats.push(None);
                        failures.push(Some(error));
                    }
                }
                totals.push(polls.get());
            }
            assert_eq!(stats[0], stats[1]);
            assert_eq!(failures[0], failures[1]);
            assert_eq!(totals[0], totals[1]);
            assert!(totals[0] > 0);
            assert_eq!(origin.get(), None);
            // Exhaust quotas at the measured end, not only before the pattern.
            if let Some(baseline) = stats[0] {
                for counter in [ResourceCounter::ParserWork, ResourceCounter::ParserBytes] {
                    let mut limits = ByteParseLimits::default();
                    let limit = match counter {
                        ResourceCounter::ParserWork => {
                            limits.parser_work = baseline.parser_work - 1;
                            limits.parser_work
                        }
                        ResourceCounter::ParserBytes => {
                            limits.parser_working = baseline.parser_working - 1;
                            limits.parser_working
                        }
                        _ => unreachable!(),
                    };
                    let mut check = never_cancel;
                    let plain =
                        parse_module_checked(source, configured.clone(), limits, &mut check)
                            .unwrap_err();
                    origin.set(None);
                    let observed = parse_module_checked_observed(
                        source,
                        configured.clone(),
                        limits,
                        &mut check,
                        &observe,
                    )
                    .unwrap_err();
                    assert_eq!(plain, observed);
                    assert_eq!(
                        plain,
                        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                    );
                    let failure = origin.get().expect("late typed quota origin");
                    // A last-debit limit can reject parser finalization rather
                    // than an active grammar production. Retain the actual stage.
                    assert!(matches!(
                        failure.stage,
                        ResourceStage::Parser | ResourceStage::Finish
                    ));
                    let ResourceCause::Quota {
                        counter: actual,
                        used,
                        requested,
                        limit: actual_limit,
                    } = failure.cause
                    else {
                        panic!("quota");
                    };
                    assert_eq!(actual, counter);
                    assert_eq!(actual_limit, limit);
                    assert!(used + requested > limit);
                }
            }
            if source.ends_with(b"text='\xff'\n") {
                assert!(matches!(
                    failures[0],
                    Some(ByteParseFailure::Input(ByteLexFailure::Source(_)))
                ));
            }
            for counter in [
                ResourceCounter::LexerWork,
                ResourceCounter::ParserWork,
                ResourceCounter::ParserBytes,
            ] {
                let mut limits = ByteParseLimits::default();
                match counter {
                    ResourceCounter::LexerWork => limits.lexer.work = 0,
                    ResourceCounter::ParserWork => limits.parser_work = 0,
                    ResourceCounter::ParserBytes => limits.parser_working = 0,
                    _ => unreachable!(),
                }
                let mut check = never_cancel;
                let plain = parse_module_checked(source, configured.clone(), limits, &mut check)
                    .unwrap_err();
                origin.set(None);
                let observed = parse_module_checked_observed(
                    source,
                    configured.clone(),
                    limits,
                    &mut check,
                    &observe,
                )
                .unwrap_err();
                assert_eq!(plain, observed);
                assert_eq!(
                    plain,
                    ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                );
                let failure = origin.get().expect("typed quota origin");
                assert_eq!(failure.stage, ResourceStage::Parser);
                let ResourceCause::Quota {
                    counter: actual,
                    used,
                    requested,
                    limit,
                } = failure.cause
                else {
                    panic!("quota");
                };
                assert_eq!(actual, counter);
                assert_eq!(limit, 0);
                assert!(used + requested > limit);
            }
            for threshold in 1..=totals[0] {
                for observed in [false, true] {
                    origin.set(None);
                    let mut calls = 0;
                    let mut check = || {
                        calls += 1;
                        calls == threshold
                    };
                    let result = if observed {
                        parse_module_checked_observed(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                            &observe,
                        )
                    } else {
                        parse_module_checked(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                        )
                    };
                    assert_eq!(
                        result.unwrap_err(),
                        ByteParseFailure::Input(ByteLexFailure::Cancelled),
                        "{threshold}/{}",
                        totals[0]
                    );
                    assert_eq!(origin.get(), None, "cancellation is not a quota");
                }
            }
        }
    }
    // The legacy path must still guard conversion of large invalid class keys.
    let large = format!(
        "match subject:\n case {{Record({}1): value}}: pass\n",
        "1|".repeat(511)
    );
    let mut check = never_cancel;
    assert_eq!(
        parse_module_checked(
            large.as_bytes(),
            options().with_ast_only(false),
            ByteParseLimits::default(),
            &mut check
        )
        .unwrap_err(),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
    );
    for source in [
        format!(
            "match subject:\n case {}value{}: pass\n",
            "[".repeat(48),
            "]".repeat(48)
        ),
        format!("match subject:\n case {}KEY: pass\n", "pkg.".repeat(64)),
        "match subject:\n case Record((field)=value): pass\n".to_owned(),
    ] {
        let limits = ByteParseLimits {
            parser_work: 1,
            ..ByteParseLimits::default()
        };
        assert_eq!(
            failure(source.as_bytes(), limits),
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
        );
        if source.len() > 128 {
            let limits = ByteParseLimits {
                parser_depth: 16,
                ..ByteParseLimits::default()
            };
            let origin = Cell::new(None);
            let observe = |failure| origin.set(Some(failure));
            let mut check = never_cancel;
            let plain = failure(source.as_bytes(), limits);
            let observed = parse_module_checked_observed(
                source.as_bytes(),
                options(),
                limits,
                &mut check,
                &observe,
            )
            .unwrap_err();
            assert_eq!(plain, observed);
            assert_eq!(
                plain,
                ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
            );
            let failure = origin.get().expect("typed recursive/construction guard");
            assert_eq!(failure.stage, ResourceStage::Parser);
            assert!(matches!(
                failure.cause,
                ResourceCause::Quota {
                    counter: ResourceCounter::ParserDepth | ResourceCounter::ConstructionDepth,
                    limit: 16,
                    ..
                }
            ));
        }
    }
    assert!(matches!(
        failure(
            b"match subject:\n case value as _: pass\n",
            ByteParseLimits {
                parser_diagnostics: 0,
                ..ByteParseLimits::default()
            }
        ),
        ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
    ));
}

fn barry_comparisons(module: &ast::ModModule) -> Vec<Vec<ast::CmpOp>> {
    #[derive(Default)]
    struct Comparisons(Vec<Vec<ast::CmpOp>>);
    impl<'a> Visitor<'a> for Comparisons {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if let ast::Expr::Compare(node) = expr {
                assert_eq!(node.ops.len(), node.comparators.len());
                self.0.push(node.ops.to_vec());
            }
            visitor::walk_expr(self, expr);
        }
    }
    let mut comparisons = Comparisons::default();
    comparisons.visit_body(&module.body);
    comparisons.0
}

#[test]
fn barry_import_activation_options_and_legacy_defaults() {
    let imports = [
        ("from __future__ import barry_as_FLUFL", true),
        ("from __future__ import barry_as_FLUFL as other", true),
        ("from __future__ import (barry_as_FLUFL,)", true),
        (
            "from __future__ import (unknown, barry_as_FLUFL as other, annotations)",
            true,
        ),
        ("from __future__ import annotations, barry_as_FLUFL", true),
        ("from __future__ import barry_as_FLUFL, unknown", true),
        ("from __future__ import \u{ff42}arry_as_FLUFL", true),
        ("from __\u{ff46}uture__ import barry_as_FLUFL", true),
        ("from __future__ import unknown as barry_as_FLUFL", false),
        ("from __future__ import annotations", false),
        ("from __future__ import unknown", false),
        ("from .__future__ import barry_as_FLUFL", false),
        ("from ..__future__ import barry_as_FLUFL", false),
        ("from __future__.child import barry_as_FLUFL", false),
        ("from package.__future__ import barry_as_FLUFL", false),
        ("from package import barry_as_FLUFL", false),
        ("import __future__", false),
        ("import __future__ as barry_as_FLUFL", false),
        ("import barry_as_FLUFL", false),
        ("from __future__ import *", false),
    ];
    for (import, activates) in imports {
        for ast_only in [false, true] {
            for constructor in [
                ParseOptions::from(Mode::Module),
                ParseOptions::from(ast::PySourceType::Python),
            ] {
                // None tests the actual constructor default, not just the setter.
                for explicit in [None, Some(ast_only)] {
                    if ast_only && explicit.is_none() {
                        continue;
                    }
                    let configured = match explicit {
                        Some(value) => constructor.clone().with_ast_only(value),
                        None => constructor.clone(),
                    }
                    .with_target_version(PythonVersion::PY312);
                    for operator in ["<>", "!="] {
                        let source = format!("{import}; result = left {operator} right\n");
                        let expected = if operator == "<>" {
                            ast_only && activates
                        } else {
                            !(ast_only && activates)
                        };
                        let text = parse_unchecked(&source, configured.clone())
                            .try_into_module()
                            .unwrap();
                        assert_eq!(
                            text.has_no_syntax_errors(),
                            expected,
                            "{source:?}, ast_only={ast_only}"
                        );
                        let mut check = never_cancel;
                        match parse_module_checked(
                            source.as_bytes(),
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                        ) {
                            Ok(byte) => {
                                assert!(expected, "{source:?}");
                                byte.with_module(|module, _| {
                                    assert_eq!(
                                        barry_comparisons(module),
                                        vec![vec![ast::CmpOp::NotEq]]
                                    );
                                    assert_eq!(
                                        barry_comparisons(module),
                                        barry_comparisons(text.syntax())
                                    );
                                });
                                assert_eq!(byte.tokens(), text.tokens());
                            }
                            Err(ByteParseFailure::Rejected { errors, .. }) => {
                                assert!(!expected && !errors.is_empty(), "{source:?}");
                            }
                            Err(error) => panic!("{source:?}: {error:?}"),
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn barry_source_order_scopes_headers_and_chained_operator_arrays() {
    use ast::CmpOp::{Eq, Gt, GtE, In, Is, IsNot, Lt, LtE, NotEq, NotIn};
    for (source, expected) in [
        ("a != b; from __future__ import barry_as_FLUFL; c <> d\n", vec![vec![NotEq], vec![NotEq]]),
        ("before(); from __future__ import barry_as_FLUFL; a <> b\n", vec![vec![NotEq]]),
        ("def f():\n from __future__ import barry_as_FLUFL\n return a <> b\nc <> d\n", vec![vec![NotEq], vec![NotEq]]),
        ("class C:\n from __future__ import barry_as_FLUFL\n value=a <> b\nc <> d\n", vec![vec![NotEq], vec![NotEq]]),
        ("if False:\n from __future__ import barry_as_FLUFL\na <> b\n", vec![vec![NotEq]]),
        ("def f(x=a != b):\n from __future__ import barry_as_FLUFL\n return c <> d\n", vec![vec![NotEq], vec![NotEq]]),
        ("class C(a != b):\n from __future__ import barry_as_FLUFL\nc <> d\n", vec![vec![NotEq], vec![NotEq]]),
        ("from __future__ import barry_as_FLUFL\na <> b <> c <> d\n", vec![vec![NotEq, NotEq, NotEq]]),
        ("from __future__ import barry_as_FLUFL\na < b <> c == d <> e <= f > g >= h in i not in j is k is not l\n", vec![vec![Lt, NotEq, Eq, NotEq, LtE, Gt, GtE, In, NotIn, Is, IsNot]]),
        ("from __future__ import barry_as_FLUFL\na <> b < c <> d\n", vec![vec![NotEq, Lt, NotEq]]),
        ("from __future__ import barry_as_FLUFL\nvalue=(a <> # ordinary\n b)\n", vec![vec![NotEq]]),
        ("from __future__ import barry_as_FLUFL\nvalue=(a <>\\\n b)\n", vec![vec![NotEq]]),
        ("from __future__ import barry_as_FLUFL\nwith (a <> b).manager:\n pass\nmatch(a <> b)\nmatch value:\n case _ if a <> b: pass\n", vec![vec![NotEq], vec![NotEq], vec![NotEq]]),
    ] {
        let text = parse_unchecked(source, options())
            .try_into_module()
            .unwrap();
        assert!(
            text.has_no_syntax_errors(),
            "{source:?}: {:?}",
            text.errors()
        );
        assert_eq!(barry_comparisons(text.syntax()), expected, "{source:?}");
        let mut check = never_cancel;
        let byte = accepted(source.as_bytes(), &mut check);
        byte.with_module(|module, _| {
            assert_eq!(barry_comparisons(module), expected, "{source:?}");
        });
        assert_eq!(byte.tokens(), text.tokens());
    }
    // Fresh parsers must not inherit a previous module's state.
    differential("a != b\n");
    assert!(matches!(
        failure(b"a <> b\n", ByteParseLimits::default()),
        ByteParseFailure::Rejected { .. }
    ));
}

#[test]
fn barry_invalid_adjacency_order_and_rhs_never_expose_byte_ast_or_panic() {
    for source in [
        "a <> b\nfrom __future__ import barry_as_FLUFL\n",
        "a <> b; from __future__ import barry_as_FLUFL\n",
        "def f(x=a <> b):\n from __future__ import barry_as_FLUFL\n",
        "class C(a <> b):\n from __future__ import barry_as_FLUFL\n",
        "from __future__ import barry_as_FLUFL\na != b\n",
        "from __future__ import barry_as_FLUFL\na < b != c\n",
        "from __future__ import barry_as_FLUFL\na <> b != c\n",
        "from __future__ import (barry_as_FLUFL\na <> b\n",
        "from __future__ import barry_as_FLUFL,\na <> b\n",
        "from __future__ import barry_as_FLUFL as\na <> b\n",
    ] {
        assert!(
            !parse_unchecked(source, options()).has_no_syntax_errors(),
            "{source:?}"
        );
        assert!(
            matches!(
                failure(source.as_bytes(), ByteParseLimits::default()),
                ByteParseFailure::Rejected { .. }
            ),
            "{source:?}"
        );
    }
    for prefix in ["", "from __future__ import barry_as_FLUFL\n"] {
        for operator in [
            "< >",
            "<\\\n>",
            "< # comment\n>",
            "<\n>",
            "<>=",
            "<>>",
            "<<>",
            "<><>",
        ] {
            for rhs in ["b", "f'{x!q}'", "f'{x:{y}'"] {
                let source = format!("{prefix}value=(a {operator} {rhs})\n");
                assert!(
                    !parse_unchecked(&source, options()).has_no_syntax_errors(),
                    "{source:?}"
                );
                assert!(
                    matches!(
                        failure(source.as_bytes(), ByteParseLimits::default()),
                        ByteParseFailure::Rejected { .. }
                    ),
                    "{source:?}"
                );
            }
        }
    }
    // Competing malformed f-string RHS is rejection evidence, not a UDE or
    // generic exception-class/line certificate. Operator errors precede RHS parsing.
    for (prefix, operator) in [
        ("", "<>"),
        ("from __future__ import barry_as_FLUFL\n", "!="),
    ] {
        let source = format!("{prefix}a {operator} f'{{x!q}}'\n");
        let parsed = parse_unchecked(&source, options());
        let start = source.find(&format!("a {operator}")).unwrap() + 2;
        assert_eq!(parsed.errors()[0].location, range(start, start + 2));
        assert!(matches!(
            failure(source.as_bytes(), ByteParseLimits::default()),
            ByteParseFailure::Rejected { .. }
        ));
    }
}

#[test]
fn barry_original_tokens_debug_preimages_and_malformed_comments_are_retained() {
    let source = "from __future__ import barry_as_FLUFL\nvalue=f'{ (left <> right) =!r}'\n";
    debug_differential(source);
    for bad in BAD {
        let ordinary = [
            b"from __future__ import barry_as_FLUFL\na <> b #".as_slice(),
            bad,
            b"\n",
        ]
        .concat();
        let mut ordinary_check = never_cancel;
        let ordinary_module = accepted(&ordinary, &mut ordinary_check);
        ordinary_module.with_module(|module, _| {
            assert_eq!(barry_comparisons(module), vec![vec![ast::CmpOp::NotEq]]);
            let ast::Stmt::Expr(stmt) = &module.body[1] else {
                panic!("expected comparison statement");
            };
            let ast::Expr::Compare(compare) = stmt.value.as_ref() else {
                panic!("expected comparison expression");
            };
            for operand in std::iter::once(compare.left.as_ref()).chain(compare.comparators.iter())
            {
                let ast::Expr::Name(name) = operand else {
                    panic!("expected name operand");
                };
                assert_eq!(name.ctx, ast::ExprContext::Load);
            }
        });
        let bytes = [
            b"from __future__ import barry_as_FLUFL\n#".as_slice(),
            bad,
            b"\nvalue=f'{ (left <> right) #",
            bad,
            b"\n=!r}'\n",
        ]
        .concat();
        let mut check = never_cancel;
        let byte = accepted(&bytes, &mut check);
        assert!(std::ptr::eq(byte.original_bytes(), bytes.as_slice()));
        byte.with_module(|module, _| {
            assert_eq!(barry_comparisons(module), vec![vec![ast::CmpOp::NotEq]])
        });
        let tokens: Vec<_> = byte.tokens().iter().collect();
        let index = tokens
            .iter()
            .position(|token| token.kind() == TokenKind::Less)
            .unwrap();
        assert_eq!(tokens[index + 1].kind(), TokenKind::Greater);
        assert_eq!(
            tokens[index].range().end(),
            tokens[index + 1].range().start()
        );
        assert_eq!(byte.source_bytes(tokens[index].range()).unwrap(), b"<");
        assert_eq!(byte.source_bytes(tokens[index + 1].range()).unwrap(), b">");
        assert!(!tokens
            .iter()
            .any(|token| token.kind() == TokenKind::NotEqual));
        let spans = source_ranges(&byte);
        assert_eq!(spans.len(), 1);
        assert_eq!(
            byte.debug_bytes(&spans[0]).unwrap().expression,
            b"left <> right"
        );
        assert!(byte
            .debug_bytes(&spans[0])
            .unwrap()
            .trailing
            .windows(bad.len())
            .any(|window| window == bad));
    }
}

#[test]
fn barry_observed_quotas_poll_cancellation_and_errors_match_unobserved() {
    use ruff_python_parser::byte::parse_module_checked_observed;
    for source in [
        b"from __future__ import barry_as_FLUFL\nwith (a <> b).manager:\n pass\nmatch(a <> b)\n"
            .as_slice(),
        b"from __future__ import barry_as_FLUFL\na != b\n",
        b"a <> b\n",
        b"from __future__ import barry_as_FLUFL\na <> '\xff'\n",
        b"a <> f'{x!q}'\n",
        b"from __future__ import barry_as_FLUFL\na != f'{x:{y}'\n",
    ] {
        for ast_only in [false, true] {
            let configured = options().with_ast_only(ast_only);
            let mut total = 0;
            let mut count = || {
                total += 1;
                false
            };
            let plain = parse_module_checked(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut count,
            );
            let mut observed_total = 0;
            let mut count_observed = || {
                observed_total += 1;
                false
            };
            let origin = Cell::new(None);
            let observe = |failure| origin.set(Some(failure));
            let observed = parse_module_checked_observed(
                source,
                configured.clone(),
                ByteParseLimits::default(),
                &mut count_observed,
                &observe,
            );
            match (&plain, &observed) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.tokens(), b.tokens());
                    assert_eq!(a.stats(), b.stats());
                    if source.windows(5).any(|window| window == b"with ") {
                        assert!(a.stats().lexer.checkpoints > 0);
                    }
                }
                (Err(a), Err(b)) => assert_eq!(a, b),
                _ => panic!("observation changed admission"),
            }
            drop(plain);
            drop(observed);
            assert_eq!(total, observed_total);
            assert_eq!(origin.get(), None);
            for limits in [
                ByteParseLimits {
                    parser_work: 0,
                    ..ByteParseLimits::default()
                },
                ByteParseLimits {
                    parser_working: 0,
                    ..ByteParseLimits::default()
                },
                ByteParseLimits {
                    lexer: ByteLexerLimits {
                        work: 0,
                        ..ByteLexerLimits::default()
                    },
                    ..ByteParseLimits::default()
                },
            ] {
                origin.set(None);
                let mut check = never_cancel;
                let plain = parse_module_checked(source, configured.clone(), limits, &mut check)
                    .unwrap_err();
                let observed = parse_module_checked_observed(
                    source,
                    configured.clone(),
                    limits,
                    &mut check,
                    &observe,
                )
                .unwrap_err();
                assert_eq!(plain, observed);
                assert_eq!(
                    plain,
                    ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                );
                assert!(origin.get().is_some());
            }
            for threshold in 1..=total {
                let mut errors = Vec::new();
                for observed in [false, true] {
                    origin.set(None);
                    let mut polls = 0;
                    let mut check = || {
                        polls += 1;
                        polls == threshold
                    };
                    let result = if observed {
                        parse_module_checked_observed(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                            &observe,
                        )
                    } else {
                        parse_module_checked(
                            source,
                            configured.clone(),
                            ByteParseLimits::default(),
                            &mut check,
                        )
                    };
                    errors.push(result.unwrap_err());
                    assert_eq!(origin.get(), None);
                }
                assert_eq!(
                    errors[0],
                    ByteParseFailure::Input(ByteLexFailure::Cancelled)
                );
                assert_eq!(errors[0], errors[1]);
            }
        }
    }
}

#[test]
fn indentation_source_structure_and_spans_follow_eight_column_tabs() {
    fn shape(body: &[ast::Stmt], source: &[u8]) -> String {
        body.iter()
            .map(|stmt| {
                let bytes = &source[stmt.range().start().to_usize()..stmt.range().end().to_usize()];
                match stmt {
                    ast::Stmt::If(node) => {
                        assert!(bytes.starts_with(b"if True:"));
                        assert_eq!(node.range.end(), node.body.last().unwrap().range().end());
                        format!("I({})", shape(&node.body, source))
                    }
                    ast::Stmt::Pass(_) => {
                        assert_eq!(bytes, b"pass");
                        "P".into()
                    }
                    ast::Stmt::Expr(_) => {
                        assert!(matches!(
                            bytes,
                            b"eval()"
                                | b"tail()"
                                | b"eval(\n \t1)"
                                | b"eval(\r\n \t1)"
                                | b"eval(\r \t1)"
                                | b"eval(\\\n \t)"
                                | b"eval(\\\r\n \t)"
                                | b"eval(\\\r \t)"
                        ));
                        "E".into()
                    }
                    other => panic!("unexpected statement: {other:?}"),
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    }
    for newline in ["\n", "\r\n", "\r"] {
        for text in [
            "if True:\n\t    \tpass\n \t   \teval()\n",
            "if True:\n \t   \tpass\n\t    \teval()\n",
            "if True:\n \t\x0c\t    \tpass\n\t\x0c \t   \teval()\n",
            "if True:\n\t    \tpass\n \t # ignored\n \t \n \t   \teval()\n",
            "if True:\n\t    \tpass\n \t   \teval(\n \t1)\n",
            "if True:\n\t    \tpass\n \t   \teval(\\\n \t)\n",
        ] {
            let source = text.replace('\n', newline);
            let mut check = never_cancel;
            let module = accepted(source.as_bytes(), &mut check);
            assert_eq!(module.original_bytes(), source.as_bytes());
            module
                .with_module(|node, _| assert_eq!(shape(&node.body, source.as_bytes()), "I(P,E)"));
            let calls = byte_observations(&module).calls;
            assert_eq!(calls.len(), 1);
            assert!(module
                .source_bytes(calls[0].range())
                .unwrap()
                .starts_with(b"eval("));
        }
    }
    for source in [
        b"if True:\n\t    \tif True:\n\t    \t\tpass\n \t   \teval()\ntail()\n".as_slice(),
        b"if True:\n\t    \tif True:\n\t    \t\tpass\n \t #\xff\n \t   \teval()\ntail()\n",
    ] {
        let mut check = never_cancel;
        let module = accepted(source, &mut check);
        module.with_module(|node, _| assert_eq!(shape(&node.body, source), "I(I(P),E),E"));
    }
}

#[test]
fn indentation_invalid_same_level_nested_and_dedent_pairs_never_expose_ast() {
    for newline in ["\n", "\r\n", "\r"] {
        for text in [
            "if True:\n\t  \tpass\n\t\t  eval()\n",
            "if True:\n\tpass\n        eval()\n",
            "if True:\n        if True:\n\t pass\n",
            "if True:\n\t if True:\n\t\tpass\n",
            "if True:\n\t    \tif True:\n\t    \t\tpass\n\t\t  eval()\n",
            "if True:\n\t    \tif True:\n\t    \t\tpass\n                eval()\n",
        ] {
            let source = text.replace('\n', newline);
            let ByteParseFailure::Rejected { errors, stats, .. } =
                failure(source.as_bytes(), ByteParseLimits::default())
            else {
                panic!("expected diagnostics-only indentation rejection: {source:?}");
            };
            assert!(!errors.is_empty());
            assert_eq!(stats.parse_invocations, 1);
        }
    }
}

#[test]
fn indentation_observation_preserves_tokens_stats_polls_resource_origins_and_cancel() {
    use ruff_python_parser::byte::parse_module_checked_observed;
    use ruff_python_parser::lexer::byte::{ResourceCause, ResourceCounter, ResourceStage};
    // The ambiguous with-prefix takes a checkpoint inside a mixed-indent suite.
    let source = b"if True:\n\t    \twith (manager()).attribute:\n\t    \t\tpass\n \t   \teval()\n";
    let plain_polls = Cell::new(0);
    let mut plain_check = || {
        plain_polls.set(plain_polls.get() + 1);
        false
    };
    let plain = accepted(source, &mut plain_check);
    let observed_polls = Cell::new(0);
    let origin = Cell::new(None);
    let observe = |failure| origin.set(Some(failure));
    let mut observed_check = || {
        observed_polls.set(observed_polls.get() + 1);
        false
    };
    let observed = parse_module_checked_observed(
        source,
        options(),
        ByteParseLimits::default(),
        &mut observed_check,
        &observe,
    )
    .unwrap();
    assert_eq!(plain.tokens(), observed.tokens());
    assert_eq!(plain.stats(), observed.stats());
    assert_eq!(plain_polls.get(), observed_polls.get());
    assert!(plain.stats().lexer.checkpoints > 0);
    assert_eq!(origin.get(), None);
    let total = plain_polls.get();
    drop(plain);
    drop(observed);
    for counter in [
        ResourceCounter::LexerWork,
        ResourceCounter::LexerCheckpoints,
    ] {
        let mut limits = ByteParseLimits::default();
        match counter {
            ResourceCounter::LexerWork => limits.lexer.work = 0,
            ResourceCounter::LexerCheckpoints => limits.lexer.checkpoints = 0,
            _ => unreachable!(),
        }
        origin.set(None);
        let plain = failure(source, limits);
        let mut check = never_cancel;
        let observed =
            parse_module_checked_observed(source, options(), limits, &mut check, &observe)
                .unwrap_err();
        assert_eq!(plain, observed);
        let failure = origin.get().unwrap();
        // Preserve the actual active stage, independently of the counter name.
        assert_eq!(
            failure.stage,
            match counter {
                ResourceCounter::LexerWork => ResourceStage::Parser,
                ResourceCounter::LexerCheckpoints => ResourceStage::Lexer,
                _ => unreachable!(),
            }
        );
        let ResourceCause::Quota {
            counter: actual,
            used,
            requested,
            limit,
        } = failure.cause
        else {
            panic!("expected quota origin: {failure:?}");
        };
        assert_eq!(actual, counter);
        assert_eq!(limit, 0);
        assert!(used + requested > limit);
    }
    for threshold in 1..=total {
        origin.set(None);
        let calls = Cell::new(0);
        let mut check = || {
            calls.set(calls.get() + 1);
            calls.get() == threshold
        };
        assert!(matches!(
            parse_module_checked_observed(
                source,
                options(),
                ByteParseLimits::default(),
                &mut check,
                &observe
            ),
            Err(ByteParseFailure::Input(ByteLexFailure::Cancelled))
        ));
        assert_eq!(origin.get(), None);
    }
}
