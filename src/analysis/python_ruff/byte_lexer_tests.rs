//! F1-only lexer evidence; never production classification or fact dispatch.
use ruff_python_parser::{lexer::byte::legacy_trace, Mode};
use serde::Deserialize;
use sha2::{Digest, Sha256};

fn cases() -> Vec<(&'static str, Mode, &'static str)> {
    vec![
        ("module_basics", Mode::Module, "from pkg import item as alias\n@decorate\nasync def f(a: T = factory(), /, *, k=other()) -> R:\n    return await alias(a, k=k)\n"),
        ("unicode_names", Mode::Module, "K = λ + café\n变量 = K.attr[λ]\n"),
        ("number_forms", Mode::Module, "n = 0xff_ff + 0o17 + 0b10_01 + 12_345 + .25e-2 + 3.5j\n"),
        ("strings", Mode::Module, "a = r'raw\\text' b'bytes\\x41'\nb = '''triple\nline'''\nc = '\\N{SPACE}\\ud800'\n"),
        ("fstring_context", Mode::Module, "x = f\"outer{{literal}}{call(\"key\")!r:{width()}.{precision()}f}{f'{inner()=}'}\"\n"),
        ("debug_comments", Mode::Module, "x=f\"{(call() # quote \\\" brace }\n)=}\"\n"),
        ("indentation_newlines", Mode::Module, "if ready:\r\n\tfirst()\r\n\t# comment\r\n\tif nested:\r\n\t\tsecond()\r\nlast()\r"),
        ("bom_and_comments", Mode::Module, "\u{feff}# coding: utf-8\nvalue=(one() # text\n + two()) # eof"),
        ("operators", Mode::Module, "a := b\na += b ** c // d << e >> f @ g\nx = a != b <= c >= d == e and not f or g\n"),
        ("syntax_lexical_errors", Mode::Module, "x='unterminated\ny=0xg\nz = \\q\n"),
        ("expression", Mode::Expression, "(lambda a=first(), *, k=second(): a[k])({\"x\": 1})"),
        ("parenthesized", Mode::ParenthesizedExpression, "first +\n second[lower:upper:step]"),
        ("ipython", Mode::Ipython, "%time call()\nresult = !echo value\nname?\n"),
    ]
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Baseline {
    id: String,
    mode: String,
    source_sha256: String,
    trace_sha256: String,
    tokens: usize,
}

#[test]
fn f1_legacy_lexer_matches_independent_pre_refactor_traces() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ruff_python_parser::lexer::Lexer<'static>>();
    // Captured before changing the upstream cursor or lexer implementation.
    // Hashes cover complete ordered token kinds/ranges/flags/values and errors.
    let expected: Vec<Baseline> = serde_json::from_str(include_str!(
        "../../../docs/python-byte-lexer-baseline.json"
    ))
    .unwrap();
    let cases = cases();
    assert_eq!(expected.len(), cases.len());
    for (row, (id, mode, source)) in expected.iter().zip(cases) {
        assert_eq!(row.id, id);
        assert_eq!(row.mode, format!("{mode:?}"));
        assert_eq!(
            row.source_sha256,
            format!("{:x}", Sha256::digest(source.as_bytes()))
        );
        let trace = legacy_trace(source, mode);
        assert_eq!(row.tokens, trace.0.len(), "{id}");
        assert_eq!(
            row.trace_sha256,
            format!("{:x}", Sha256::digest(serde_json::to_vec(&trace).unwrap())),
            "{id}"
        );
    }
}

#[test]
fn indentation_same_level_pairs_have_independent_token_expectations() {
    use ruff_python_parser::lexer::byte::{ByteLexer, ByteLexerLimits};
    use ruff_python_parser::TokenKind::*;
    use ruff_text_size::Ranged;

    // Both columns must agree: these pairs have (primary, alternate) = (16, 6).
    // At tab width two they incorrectly compare as columns eight and six.
    for newline in ["\n", "\r\n", "\r"] {
        for (first, second) in [
            ("\t    \t", " \t   \t"),
            (" \t   \t", "\t    \t"),
            ("\t", "\t"),
            ("        ", "        "),
            (" \t\x0c\t    \t", "\t\x0c \t   \t"),
        ] {
            let source = format!("if True:{newline}{first}pass{newline}{second}eval(){newline}");
            let mut legacy = ruff_python_parser::lexer::lex(&source, Mode::Module);
            let mut check = || false;
            let mut lexer = ByteLexer::new(
                source.as_bytes(),
                Mode::Module,
                ByteLexerLimits::default(),
                &mut check,
            )
            .unwrap();
            let mut kinds = Vec::new();
            loop {
                let kind = lexer.next_token().unwrap();
                assert_eq!(legacy.next_token(), kind);
                let token = lexer.current_token().unwrap();
                if kind == Pass {
                    let start = source.find("pass").unwrap();
                    assert_eq!(token.range().start().to_usize(), start);
                    assert_eq!(token.range().end().to_usize(), start + 4);
                }
                if kind == Name {
                    assert_eq!(lexer.source_bytes(token.range()).unwrap(), b"eval");
                }
                kinds.push(kind);
                if kind == EndOfFile {
                    break;
                }
            }
            assert_eq!(
                kinds,
                [
                    If, True, Colon, Newline, Indent, Pass, Newline, Name, Lpar, Rpar, Newline,
                    Dedent, EndOfFile
                ],
                "{source:?}"
            );
            assert!(lexer.finish().unwrap().is_empty(), "{source:?}");
            assert!(legacy.finish().is_empty(), "{source:?}");
        }
    }
}

#[test]
fn indentation_nested_stack_checkpoint_replay_is_cumulative_and_sticky() {
    use ruff_python_parser::lexer::byte::{ByteLexFailure, ByteLexer, ByteLexerLimits};
    use ruff_python_parser::TokenKind;
    use std::cell::Cell;

    // Ignore misleading blank/comment prefixes and continuation indentation.
    // Restore before every token, including nested indent and both dedents.
    let source = b"if True:\r\n\t    \tif True:\r\n\t    \t\tpass\r\n \t #\xff\r\n \t \r\n \t   \teval(\r\n \t  1)\r\ntail()\r\n";
    let stop = Cell::new(false);
    let polls = Cell::new(0);
    let mut check = || {
        polls.set(polls.get() + 1);
        stop.get()
    };
    let mut lexer =
        ByteLexer::new(source, Mode::Module, ByteLexerLimits::default(), &mut check).unwrap();
    let mut layout = Vec::new();
    loop {
        let checkpoint = lexer.checkpoint().unwrap();
        let kind = lexer.next_token().unwrap();
        let token = lexer.current_token().unwrap();
        let value = lexer.take_value().unwrap();
        let errors = lexer.lexical_errors().to_vec();
        let before = lexer.stats();
        let before_polls = polls.get();
        lexer.rewind(checkpoint).unwrap();
        assert_eq!(lexer.next_token().unwrap(), kind);
        assert_eq!(lexer.current_token().unwrap(), token);
        assert_eq!(lexer.take_value().unwrap(), value);
        assert_eq!(lexer.lexical_errors(), errors);
        let after = lexer.stats();
        assert!(after.work >= before.work && after.tokens >= before.tokens);
        assert!(after.allocated >= before.allocated);
        assert_eq!(after.checkpoints, before.checkpoints);
        assert!(polls.get() > before_polls);
        if matches!(kind, TokenKind::Indent | TokenKind::Dedent) {
            layout.push(kind);
        }
        if kind.is_eof() {
            break;
        }
    }
    assert!(lexer.lexical_errors().is_empty());
    assert_eq!(
        layout,
        [
            TokenKind::Indent,
            TokenKind::Indent,
            TokenKind::Dedent,
            TokenKind::Dedent
        ]
    );
    let checkpoint = lexer.checkpoint().unwrap();
    stop.set(true);
    assert_eq!(lexer.next_token(), Err(ByteLexFailure::Cancelled));
    stop.set(false);
    assert_eq!(lexer.rewind(checkpoint), Err(ByteLexFailure::Cancelled));
    assert_eq!(lexer.next_token(), Err(ByteLexFailure::Cancelled));
}

#[test]
fn indentation_ambiguous_primary_alternate_pairs_produce_lexical_diagnostics() {
    use ruff_python_parser::lexer::byte::{ByteLexer, ByteLexerLimits};
    // Equal old (column six, alternate four), unequal CPython columns 16/18;
    // then equal primary/unequal alternate and nonmonotonic nested columns.
    for source in [
        "if True:\n\t  \tpass\n\t\t  eval()\n",
        "if True:\n\tpass\n        eval()\n",
        "if True:\n        if True:\n\t pass\n",
        "if True:\n\t if True:\n\t\tpass\n",
        "if True:\n\t    \tif True:\n\t    \t\tpass\n\t\t  eval()\n",
    ] {
        let mut check = || false;
        let mut lexer = ByteLexer::new(
            source.as_bytes(),
            Mode::Module,
            ByteLexerLimits::default(),
            &mut check,
        )
        .unwrap();
        let mut legacy = ruff_python_parser::lexer::lex(source, Mode::Module);
        while !legacy.next_token().is_eof() {}
        while !lexer.next_token().unwrap().is_eof() {}
        // Generic Ruff diagnostics are not an exact CPython exception class.
        assert!(!lexer.finish().unwrap().is_empty(), "{source:?}");
        assert!(!legacy.finish().is_empty(), "{source:?}");
    }
}
