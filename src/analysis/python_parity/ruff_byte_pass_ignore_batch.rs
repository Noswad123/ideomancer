//! F3d4 closed attached-pass TYPE_IGNORE original-byte failure oracle.
//!
//! CPython v3.12.11 Grammar/python.gram has 'pass' as a simple_stmt alternative,
//! not a separate pass_stmt rule. _PyPegen_fill_token buffers/skips TYPE_IGNORE;
//! the parser-facing stream is 'pass' NEWLINE ENDMARKER. The Pass can exist before
//! deferred _PyPegen_make_module calls _PyPegen_new_type_comment to strictly decode
//! the complete buffered tag, before TypeIgnore/Module construction. Its attached
//! nonblank-line tag excludes the newline. UnicodeDecodeError has no lineno, so
//! the production helper reports zero and never visits the partial AST.
//!
//! The separate authority requires OriginalBytes, literal pass at raw 0..4,
//! a nonempty SP/TAB gap, and the sole comment classified as TYPE_IGNORE. The
//! complete TAG must be malformed UTF-8 with an ASCII non-alphanumeric first
//! byte (underscore allowed). Only EOF/LF/CR/CRLF may follow. No NUL/BOM/indent,
//! formfeed anywhere, extra lines, tokens or semicolons qualify. ':'/'=' and coding
//! lookalikes inside TAG are admitted: code at byte zero makes get_coding_spec
//! return before searching the comment. This is a closed source proof, not a
//! claim about arbitrary malformed comments or competing failure precedence.
#![cfg(unix)]

use super::ruff_facts_batch::{assert_byte_oracle_sources, source};
use super::*;
use serde_json::{json, Value};

fn certified() -> Vec<Source> {
    let mut cases = Vec::new();
    for (bad_index, bad) in [
        b"\x80".as_slice(),
        b"\xff",
        b"\xc2",
        b"\xc0\xaf",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe2(\xa1",
    ]
    .into_iter()
    .enumerate()
    {
        for newline in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            for variant in 0..3 {
                let prefix = match variant {
                    0 => format!(
                        "pass #type:ignore{}",
                        match bad_index % 4 {
                            0 => "[unit ",
                            1 => "_unit ",
                            2 => " unit ",
                            _ => "#unit ",
                        }
                    ),
                    1 => "pass\t#\ttype:\tignore:coding: latin-1 ".to_owned(),
                    _ => "pass \t # type: ignore=coding=ascii ".to_owned(),
                };
                cases.push(source([prefix.as_bytes(), bad, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 84);
    cases
}

fn outside() -> Vec<(&'static str, Source)> {
    let cases: Vec<_> = [
        ("no gap", b"pass#type:ignore[\xff]\n".as_slice()),
        ("actual TYPE_COMMENT", b"pass # type: \xff\n"),
        ("trailing semicolon", b"pass; # type: ignore[\xff]\n"),
        ("expression before pass", b"0; pass # type: ignore[\xff]\n"),
        ("multiple lines", b"pass # type: ignore[\xff]\npass\n"),
        ("leading blank line", b"\npass # type: ignore[\xff]\n"),
        ("leading indentation", b" pass # type: ignore[\xff]\n"),
        ("UTF-8 BOM", b"\xef\xbb\xbfpass # type: ignore[\xff]\n"),
        (
            "eligible ASCII cookie header",
            b"# coding: ascii\npass # type: ignore[\xff]\n",
        ),
        ("formfeed gap", b"pass\x0c# type: ignore[\xff]\n"),
        ("trailing blank line", b"pass # type: ignore[\xff]\n\n"),
        ("second statement", b"pass; pass # type: ignore[\xff]\n"),
        ("extra token", b"pass extra # type: ignore[\xff]\n"),
        ("explicit join", b"pass \\\n # type: ignore[\xff]\n"),
    ]
    .into_iter()
    .map(|(why, bytes)| (why, source(bytes)))
    .collect();
    assert_eq!(cases.len(), 14);
    cases
}

fn positives() -> Vec<Source> {
    let mut cases = Vec::new();
    for newline in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        for line in [
            b"pass#type:ignore[unit]".as_slice(),
            b"pass \t # type: ignore[\xce\xbb]",
            b"pass # ordinary \xff",
            b"pass",
        ] {
            cases.push(source([line, newline].concat()));
        }
    }
    assert_eq!(cases.len(), 16);
    cases
}

#[test]
#[ignore = "requires explicitly selected trusted exact CPython 3.12.11 / Unicode 15; F3d4 production helper byte certificates"]
fn trusted_helper_byte_pass_ignore_certificates_and_domain_controls_are_exact() {
    use super::super::byte_type_ignore_failure::MALFORMED_ATTACHED_PASS_IGNORE;

    let certified = certified();
    let outside = outside();
    let helper = include_str!("../../python_extract.py");
    let (helper, autocall) = helper
        .rsplit_once("\nif __name__ == \"__main__\":")
        .unwrap();
    assert_eq!(autocall.trim(), "main()");
    let script = format!(
        "{helper}\n{}",
        r#"
import contextlib, io, unicodedata, warnings
assert sys.version_info[:3] == (3, 12, 11)
assert unicodedata.unidata_version == '15.0.0'
sys.set_int_max_str_digits(4300)
warnings.simplefilter('ignore')
requests = json.load(sys.stdin)
original_stdin = sys.stdin
outputs = []
for entry in requests:
    request = entry['request']
    item = request['sources'][0]
    raw = bytes.fromhex(item['hex'])
    if entry['certified'] and not entry['initialization']:
        try:
            raw.decode('utf-8', errors='strict')
        except UnicodeDecodeError:
            pass
        else:
            raise AssertionError('certificate requires strict UTF-8 rejection')
    try:
        ast.parse(raw, filename=item['path'], type_comments=True)
    except Exception as error:
        class_line = [type(error).__name__, getattr(error, 'lineno', 0) or 0]
    else:
        raise AssertionError('rejection control unexpectedly parsed')
    if entry['certified']:
        expected_class = 'SyntaxError' if entry['initialization'] else 'UnicodeDecodeError'
        assert class_line == [expected_class, 0], (class_line, entry)
    capture = io.StringIO()
    sys.stdin = io.StringIO(json.dumps(request))
    with contextlib.redirect_stdout(capture):
        main()
    outputs.append({'classLine': class_line, 'helper': json.loads(capture.getvalue())})
sys.stdin = original_stdin
json.dump(outputs, sys.stdout, ensure_ascii=True)
"#
    );
    let expected = failures::Failure {
        exception: failures::Exception::UnicodeDecodeError,
        line: 0,
    };
    let inputs: Vec<_> = certified
        .iter()
        .chain(outside.iter().map(|(_, input)| input))
        .collect();
    let requests: Vec<_> = inputs
        .iter()
        .enumerate()
        .map(|(index, input)| {
            json!({
                "certified": index < certified.len() || index == certified.len() + 8,
                "initialization": index == certified.len() + 8,
                "request": {"sources": [{
                    "path": input.path, "module": input.module, "hex": input.hex
                }]}
            })
        })
        .collect();
    let mut command = std::process::Command::new(crate::analysis::python_parity::oracle());
    command
        .args(["-I", "-S", "-B", "-c", &script])
        .env_clear()
        .current_dir("/")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let output = crate::analysis::run_bounded(
        command,
        serde_json::to_vec(&requests).unwrap(),
        "Python Ruff byte pass-ignore production failure records",
    )
    .unwrap();
    let observed: Vec<Value> = serde_json::from_slice(&output).unwrap();
    assert_eq!(observed.len(), inputs.len());
    let mut counts = [0; 3];
    let mut outside_categories = Vec::new();
    for (index, (input, observed)) in inputs.iter().zip(observed).enumerate() {
        let captured = std::slice::from_ref(*input);
        let mut outcomes = Vec::new();
        let mut trace = Vec::new();
        let native = extract_lane(
            captured,
            |_| false,
            SemanticLimits::default(),
            FactLane::Bytes,
            &mut outcomes,
            Some(&mut trace),
        )
        .unwrap();
        assert_eq!(native.files.len(), 1);
        let file = &native.files[0];
        let actual = &observed["helper"];
        let baseline = json!([{
            "id": format!("module_{:x}", Sha256::digest(input.path.as_bytes())),
            "kind": "module", "path": input.path, "line": 1, "endLine": 1,
            "symbol": input.module, "value": input.module
        }]);
        assert_eq!(actual["complete"], false, "case {index}");
        assert_eq!(actual["facts"], baseline, "helper module/ID case {index}");
        assert_eq!(serde_json::to_value(&native.facts).unwrap(), baseline);
        assert_eq!(file.sha256, crate::analysis::hash(&input.bytes));
        assert_eq!((file.nodes, file.edges), (0, 0), "no semantic callback");
        assert_eq!(
            (
                file.compatibility_nodes,
                file.compatibility_work,
                file.compatibility_depth,
                file.type_ignores
            ),
            (0, 0, 0, 0)
        );
        assert!(trace.is_empty(), "no raw semantic replay case {index}");
        assert!(native.diagnostics.is_empty(), "no public parse_failure");
        assert_eq!(outcomes.len(), 1);
        assert_eq!(native.identity.policy, "python-ruff-private-byte-facts-22");
        let mut callbacks = 0;
        let mut callback_outcomes = Vec::new();
        let root = byte_facts::run_context(
            captured,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |_| false,
            },
            &mut |_, _, _, _, _| callbacks += 1,
            &mut callback_outcomes,
        )
        .unwrap();
        assert_eq!(callbacks, 0, "validated-AST callback case {index}");
        assert_eq!(root.files.len(), 1);
        assert_eq!(callback_outcomes.len(), 1);
        assert_eq!(root.files[0].failure, file.failure);
        assert_eq!(root.files[0].sha256, file.sha256);
        let class = observed["classLine"][0].as_str().unwrap();
        let line = observed["classLine"][1].as_u64().unwrap();
        assert_eq!(
            actual["diagnostics"],
            json!([{
                "code": "parse_failure", "path": input.path,
                "message": format!("{class} at line {line}; source not analyzed")
            }]),
            "actual production helper record case {index}"
        );
        if index < certified.len() {
            counts[0] += 1;
            for outcome in [&outcomes[0], &callback_outcomes[0]] {
                let ByteOutcome::Parsed { stats, domain } = outcome else {
                    panic!("certified case {index} requires Parsed, not fallback: {outcome:?}");
                };
                assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
                assert_eq!(stats.parse_invocations, 1);
            }
            assert_eq!(root.files[0].syntax, RuffSyntax::AcceptedByRuff);
            assert_eq!(root.files[0].admission, Admission::InvalidSource);
            assert_eq!(observed["classLine"], json!(["UnicodeDecodeError", 0]));
            assert_eq!(file.status, FactStatus::ParseFailure, "case {index}");
            assert_eq!(file.failure_line, Some(0));
            assert_eq!(file.failure, Some(expected));
            assert_eq!(file.reason, Some(MALFORMED_ATTACHED_PASS_IGNORE));
            assert_eq!(actual["diagnostics"][0]["message"], expected.message());
            assert_eq!(
                actual["diagnostics"][0]["message"],
                file.failure.unwrap().message()
            );
        } else {
            let why = outside[index - certified.len()].0;
            let mut categories = Vec::new();
            for outcome in [&outcomes[0], &callback_outcomes[0]] {
                let category = match outcome {
                    ByteOutcome::Parsed { stats, .. } => {
                        assert_eq!(stats.parse_invocations, 1);
                        assert_eq!(root.files[0].admission, Admission::UnsupportedCompatibility);
                        assert_eq!(file.status, FactStatus::UnsupportedSyntax);
                        "ParsedUnsupported"
                    }
                    ByteOutcome::Rejected {
                        stats,
                        syntax_errors,
                        unsupported_errors,
                        ..
                    } => {
                        assert_eq!(stats.parse_invocations, 1);
                        assert!(*syntax_errors > 0);
                        assert_eq!(*unsupported_errors, 0);
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        "SyntaxRejected"
                    }
                    ByteOutcome::NotParsed(reason) if *reason == source::CODEC_DECODE => {
                        assert_eq!(root.files[0].admission, Admission::InvalidSource);
                        "NotParsedDecoder"
                    }
                    outcome => panic!("outside {why}: unexpected parser category {outcome:?}"),
                };
                categories.push(category);
            }
            assert_eq!(categories[0], categories[1], "outside {why}");
            outside_categories.push((why, categories[0]));
            assert_ne!(file.status, FactStatus::AcceptedFacts, "outside {why}");
            assert_ne!(file.status, FactStatus::ResourceLimit, "outside {why}");
            assert!(file.reason.is_some(), "outside {why}");
            assert_ne!(file.reason, Some(MALFORMED_ATTACHED_PASS_IGNORE));
            if index == certified.len() + 8 {
                counts[2] += 1;
                let expected = failures::Failure {
                    exception: failures::Exception::SyntaxError,
                    line: 0,
                };
                for outcome in [&outcomes[0], &callback_outcomes[0]] {
                    assert!(matches!(outcome, ByteOutcome::NotParsed(reason)
                        if *reason == source::CODEC_DECODE));
                }
                assert_eq!(observed["classLine"], json!(["SyntaxError", 0]));
                assert_eq!(actual["diagnostics"][0]["message"], expected.message());
                assert_eq!(file.status, FactStatus::SyntaxError);
                assert_eq!(file.failure, Some(expected));
                assert_eq!(file.failure_line, Some(0));
                assert_eq!(file.reason, Some(source::CODEC_DECODE));
                assert_eq!(root.files[0].failure, Some(expected));
                assert_eq!(root.files[0].failure_reason, file.reason);
                assert_eq!(root.files[0].syntax, RuffSyntax::NotParsed);
                assert_eq!(root.files[0].admission, Admission::InvalidSource);
                assert_eq!(root.files[0].diagnostic, Some(Diagnostic::SourceSyntax));
                assert_eq!(root.files[0].syntax_error_line, Some(LogicalLine(0)));
                assert_eq!(root.files[0].tokens_checked, 0);
                assert_eq!(root.files[0].syntax_errors, 0);
                assert_eq!(root.files[0].unsupported_version_errors, 0);
            } else {
                counts[1] += 1;
                assert_eq!(file.failure, None, "globally uncertified outside {why}");
                assert_eq!(root.files[0].failure, None, "outside {why}");
            }
            eprintln!(
                "F3d4 outside/control {why}: helper={class}@{line}; native={}",
                categories[0]
            );
        }
    }
    assert_eq!(counts, [84, 13, 1]);
    // Freeze the observed membership; no silent resource/domain shrink is allowed.
    assert_eq!(
        outside_categories
            .iter()
            .map(|(_, category)| *category)
            .collect::<Vec<_>>(),
        [
            "ParsedUnsupported",
            "ParsedUnsupported",
            "ParsedUnsupported",
            "ParsedUnsupported",
            "ParsedUnsupported",
            "ParsedUnsupported",
            "SyntaxRejected",
            "ParsedUnsupported",
            "NotParsedDecoder",
            "ParsedUnsupported",
            "ParsedUnsupported",
            "ParsedUnsupported",
            "SyntaxRejected",
            "ParsedUnsupported",
        ]
    );
    let positives = positives();
    for (index, input) in positives.iter().enumerate() {
        let mut outcomes = Vec::new();
        let native = extract_lane(
            std::slice::from_ref(input),
            |_| false,
            SemanticLimits::default(),
            FactLane::Bytes,
            &mut outcomes,
            None,
        )
        .unwrap();
        assert_eq!(
            native.files[0].status,
            FactStatus::AcceptedFacts,
            "positive {index}"
        );
        assert_eq!(native.files[0].failure, None);
        assert_eq!(native.files[0].sha256, crate::analysis::hash(&input.bytes));
        assert_eq!(native.files[0].type_ignores, usize::from(index % 4 < 2));
    }
    let positive_count = positives.len();
    assert_byte_oracle_sources(positives);
    eprintln!(
        "F3d4: matrix-certified={}; outside/uncertified non-parity={}; outside/source-initialization-certified={}; accepted complete-facts/IDs/diagnostics/RAW-replay={positive_count}",
        counts[0], counts[1], counts[2]
    );
}
