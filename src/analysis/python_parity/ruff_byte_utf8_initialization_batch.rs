//! F3e1 independent original-byte tokenizer-initialization oracle.
//!
//! CPython v3.12.11 _PyTokenizer_FromString calls decode_str before Parser_New.
//! An effective, non-tokenizer-canonical cookie selects PyUnicode_Decode over
//! ALL source, strictly, whether the Unicode fast path or registry implements
//! the selected UTF-8 alias. Failure prevents parser creation; pegen wraps it
//! through _PyPegen_raise_tokenizer_init_error as SyntaxError with helper line
//! zero, NOT the UnicodeDecodeError from later TYPE_COMMENT/TYPE_IGNORE payload
//! actions. Initialization therefore dominates every grammar/payload error.
//!
//! These are representative cookie spellings, not registry-normalized keys:
//! utf__8 and utf__8_sig collapse to utf_8 and utf_8_sig. Literal utf_8 is
//! tokenizer-canonical and does NOT require eager whole-source validation.
//! Default/canonical UTF-8 retains opaque ordinary comment bytes. OriginalBytes
//! describes backing coordinates, not a new encoding profile. BOM conflicts,
//! earlier NUL rejection and other codecs retain their separate runtime policy.
#![cfg(unix)]

use super::ruff_facts_batch::{assert_byte_oracle_sources, source};
use super::*;
use serde_json::{json, Value};

const SPELLINGS: [&str; 8] = [
    "cp65001",
    "u8",
    "utf",
    "utf8",
    "utf8_ucs2",
    "utf8_ucs4",
    "utf__8",
    "utf__8_sig",
];

fn certified() -> Vec<Source> {
    assert_eq!(
        SPELLINGS,
        [
            "cp65001",
            "u8",
            "utf",
            "utf8",
            "utf8_ucs2",
            "utf8_ucs4",
            "utf__8",
            "utf__8_sig"
        ]
    );
    let mut cases = Vec::new();
    for (alias_index, alias) in SPELLINGS.into_iter().enumerate() {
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
            for placement in 0..3 {
                let nl =
                    [b"\n".as_slice(), b"\r", b"\r\n"][(alias_index + bad_index + placement) % 3];
                let tail = [b"".as_slice(), b"\n", b"\r", b"\r\n"]
                    [(alias_index + bad_index + placement) % 4];
                let delimiter = [":", "="][bad_index % 2];
                let cookie = if bad_index % 3 == 2 {
                    format!("# type: ignore[coding{delimiter} {alias}]")
                } else {
                    format!("# coding{delimiter} {alias}")
                };
                let bytes = match placement {
                    // Malformed ordinary comment precedes an eligible line-2 cookie.
                    0 => [
                        b"# ordinary ".as_slice(),
                        bad,
                        nl,
                        cookie.as_bytes(),
                        nl,
                        if bad_index % 2 == 0 {
                            b"value=call()".as_slice()
                        } else {
                            b"def broken(: 'INITIALIZATION_REDACTION_83'"
                        },
                        tail,
                    ]
                    .concat(),
                    // A line-1 cookie precedes an opaque malformed comment and grammar.
                    1 => [
                        cookie.as_bytes(),
                        nl,
                        b"# ordinary ",
                        bad,
                        nl,
                        if bad_index % 2 == 0 {
                            b"value = ) # type: ignore[valid]".as_slice()
                        } else {
                            b"value=call() # type: ignore[valid]"
                        },
                        tail,
                    ]
                    .concat(),
                    // Initialization also precedes deferred ignore/literal actions.
                    _ => [
                        cookie.as_bytes(),
                        nl,
                        if bad_index % 2 == 0 {
                            b"def broken(:".as_slice()
                        } else {
                            b"value = '\\xZZ' # INITIALIZATION_REDACTION_83"
                        },
                        nl,
                        b"# type: ignore[",
                        bad,
                        b"]",
                        tail,
                    ]
                    .concat(),
                };
                assert!(!bytes.contains(&0));
                assert!(!bytes.starts_with(b"\xef\xbb\xbf"));
                assert!(std::str::from_utf8(&bytes).is_err());
                cases.push(source(bytes));
            }
        }
    }
    assert_eq!(cases.len(), 168);
    cases
}

fn outside() -> Vec<(&'static str, Source)> {
    // Headers plus invalid code avoid the closed D1..D7 payload certificates.
    let cases: Vec<_> = [
        (
            "BOM alias conflict",
            b"\xef\xbb\xbf# coding: utf8\nx = )\n".as_slice(),
        ),
        (
            "BOM collapsed-key alias conflict",
            b"\xef\xbb\xbf# coding: utf__8\nx = )\n",
        ),
        ("NUL alias", b"# coding: u8\nx = )\0\n"),
        (
            "NUL before alias",
            b"# ordinary\0\n# coding: cp65001\nx = )\n",
        ),
        (
            "unknown registry",
            b"# coding: initialization_unknown_83\nx = )\n",
        ),
        ("unadmitted codec", b"# coding: shift_jis\nx = )\n"),
        ("ASCII malformed", b"# coding: ascii\nx = '\xff'\n"),
        ("cp1252 undefined", b"# coding: cp1252\nx = '\x81'\n"),
        ("default malformed code", b"# ordinary header\nx = \xff\n"),
        (
            "canonical utf-8 malformed code",
            b"# coding: utf-8\nx = \x80\n",
        ),
        (
            "canonical utf_8 malformed code",
            b"# coding: utf_8\nx = \xc0\xaf\n",
        ),
        (
            "canonical historical suffix malformed code",
            b"# coding: utf-8-unknownsuffix\nx = \xff\n",
        ),
        (
            "ineffective third-line alias",
            b"# ordinary\n# ordinary\n# coding: utf8\nx = \xff\n",
        ),
        (
            "ineffective line-2 alias after code",
            b"value = 1\n# coding: u8\nx = \xff\n",
        ),
        (
            "valid UTF-8 alias grammar rejection",
            b"# coding: utf8\nx = )\n",
        ),
        (
            "valid UTF-8 second-line alias grammar rejection",
            b"# ordinary\n# coding: utf__8_sig\ndef broken(:\n",
        ),
    ]
    .into_iter()
    .map(|(why, bytes)| (why, source(bytes)))
    .collect();
    assert_eq!(cases.len(), 16);
    cases
}

fn positives() -> Vec<Source> {
    let mut cases = Vec::new();
    for alias in SPELLINGS {
        cases.push(source(format!(
            "# coding: {alias}\n@task\ndef work(a=default()):\n    body('INITIALIZATION_REDACTION_83')\nafter()\n"
        )));
        cases.push(source(format!(
            "# ordinary header\r\n# coding= {alias}\r\n# type: ignore[valid]\r\nfirst()\r\nsecond()\r\n"
        )));
        cases.push(source(format!(
            "# coding: {alias}\r\u{03bb} = factory()\rdef work():\r    consume(\u{03bb}, '\u{00e9}')"
        )));
    }
    assert_eq!(cases.len(), 24);
    for header in [
        b"# ordinary header\n".as_slice(),
        b"# coding: utf-8\n",
        b"# coding: utf_8\n",
        b"# coding: utf-8-unknownsuffix\n",
        b"# coding: UTF-8\n",
        b"# coding: utf_8_unknownsuffix\n",
        b"\xef\xbb\xbf# coding: utf-8\n",
        b"\xef\xbb\xbf# ordinary header\n",
    ] {
        cases.push(source(
            [
                header,
                b"# ordinary opaque \xff\x80\nfirst()\nsecond('INITIALIZATION_REDACTION_83')\n",
            ]
            .concat(),
        ));
    }
    assert_eq!(cases.len(), 32);
    cases
}

#[test]
#[ignore = "requires explicitly selected trusted exact CPython 3.12.11 / Unicode 15; F3e1 tokenizer initialization"]
fn trusted_helper_byte_utf8_initialization_certificates_and_domain_controls_are_exact() {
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
        assert b'\0' not in raw and not raw.startswith(b'\xef\xbb\xbf')
        try:
            raw.decode('utf-8', errors='strict')
        except UnicodeDecodeError:
            pass
        else:
            raise AssertionError('initialization requires strict UTF-8 rejection')
    try:
        ast.parse(raw, filename=item['path'], type_comments=True)
    except Exception as error:
        class_line = [type(error).__name__, getattr(error, 'lineno', 0) or 0]
    else:
        raise AssertionError('rejection control unexpectedly parsed')
    if entry['certified']:
        assert class_line == ['SyntaxError', 0], (class_line, entry)
    capture = io.StringIO()
    sys.stdin = io.StringIO(json.dumps(request))
    with contextlib.redirect_stdout(capture):
        main()
    outputs.append({'classLine': class_line, 'helper': json.loads(capture.getvalue())})
sys.stdin = original_stdin
json.dump(outputs, sys.stdout, ensure_ascii=True)
"#
    );
    let inputs: Vec<_> = certified
        .iter()
        .chain(outside.iter().map(|(_, input)| input))
        .collect();
    let requests: Vec<_> = inputs
        .iter()
        .enumerate()
        .map(|(index, input)| {
            json!({
                "certified": index < certified.len()
                    || (index >= certified.len()
                        && matches!(index - certified.len(), 0..=3 | 6 | 7)),
                "initialization": index >= certified.len()
                    && matches!(index - certified.len(), 0..=3 | 6 | 7),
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
        "Python Ruff byte UTF-8 initialization production failure records",
    )
    .unwrap();
    let observed: Vec<Value> = serde_json::from_slice(&output).unwrap();
    assert_eq!(observed.len(), inputs.len());
    let expected = failures::Failure {
        exception: failures::Exception::SyntaxError,
        line: 0,
    };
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
        assert_eq!(actual["facts"], baseline);
        assert_eq!(serde_json::to_value(&native.facts).unwrap(), baseline);
        assert_eq!(file.sha256, crate::analysis::hash(&input.bytes));
        assert_eq!((file.nodes, file.edges), (0, 0));
        assert_eq!(
            (
                file.compatibility_nodes,
                file.compatibility_work,
                file.compatibility_depth,
                file.type_ignores
            ),
            (0, 0, 0, 0)
        );
        assert!(trace.is_empty(), "no raw replay case {index}");
        assert!(native.diagnostics.is_empty());
        assert_eq!(native.identity.policy, "python-ruff-private-byte-facts-21");
        assert!(!serde_json::to_string(&native)
            .unwrap()
            .contains("INITIALIZATION_REDACTION_83"));
        assert!(!actual.to_string().contains("INITIALIZATION_REDACTION_83"));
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
        assert_eq!(callbacks, 0, "no validated-AST callback case {index}");
        assert_eq!(outcomes.len(), 1);
        assert_eq!(callback_outcomes.len(), 1);
        assert_eq!(root.files[0].failure, file.failure);
        // Existing candidate lowering abbreviates this unsupported-codec reason;
        // initialization certificates retain their exact static reason unchanged.
        if root.files[0].failure_reason == Some("unsupported source codec") {
            assert_eq!(file.reason, Some("unsupported codec"));
        } else {
            assert_eq!(root.files[0].failure_reason, file.reason);
        }
        assert_eq!(root.files[0].sha256, file.sha256);
        let class = observed["classLine"][0].as_str().unwrap();
        let line = observed["classLine"][1].as_u64().unwrap();
        assert_eq!(
            actual["diagnostics"],
            json!([{
                "code": "parse_failure", "path": input.path,
                "message": format!("{class} at line {line}; source not analyzed")
            }])
        );
        if index < certified.len() {
            counts[0] += 1;
            for outcome in [&outcomes[0], &callback_outcomes[0]] {
                assert!(
                    matches!(outcome, ByteOutcome::NotParsed(reason) if *reason == source::INVALID_UTF8),
                    "initialization must precede byte parse, case {index}: {outcome:?}"
                );
            }
            assert_eq!(observed["classLine"], json!(["SyntaxError", 0]));
            assert_eq!(actual["diagnostics"][0]["message"], expected.message());
            assert_eq!(root.files[0].syntax, RuffSyntax::NotParsed);
            assert_eq!(root.files[0].admission, Admission::InvalidSource);
            assert_eq!(root.files[0].diagnostic, Some(Diagnostic::SourceSyntax));
            assert_eq!(root.files[0].syntax_error_line, Some(LogicalLine(0)));
            assert_eq!(root.files[0].tokens_checked, 0);
            assert_eq!(root.files[0].syntax_errors, 0);
            assert_eq!(root.files[0].unsupported_version_errors, 0);
            assert_eq!(file.status, FactStatus::SyntaxError);
            assert_eq!(file.failure, Some(expected));
            assert_eq!(file.failure_line, Some(0));
            assert_eq!(file.reason, Some(source::INVALID_UTF8));
        } else {
            let why = outside[index - certified.len()].0;
            assert_ne!(file.status, FactStatus::AcceptedFacts, "outside {why}");
            assert_ne!(file.status, FactStatus::ResourceLimit, "outside {why}");
            assert!(file.reason.is_some(), "outside {why}");
            if matches!(index - certified.len(), 0..=3 | 6 | 7) {
                counts[2] += 1;
                let reason = match index - certified.len() {
                    0 | 1 => source::BOM_CONFLICT,
                    2 | 3 => source::NULL_BYTE,
                    6 | 7 => source::CODEC_DECODE,
                    _ => unreachable!(),
                };
                for outcome in [&outcomes[0], &callback_outcomes[0]] {
                    assert!(matches!(outcome, ByteOutcome::NotParsed(actual) if *actual == reason));
                }
                assert_eq!(observed["classLine"], json!(["SyntaxError", 0]));
                assert_eq!(actual["diagnostics"][0]["message"], expected.message());
                assert_eq!(file.status, FactStatus::SyntaxError);
                assert_eq!(file.failure, Some(expected));
                assert_eq!(file.failure_line, Some(0));
                assert_eq!(file.reason, Some(reason));
                assert_eq!(root.files[0].failure, Some(expected));
                assert_eq!(root.files[0].failure_reason, Some(reason));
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
            let mut category = None;
            for outcome in [&outcomes[0], &callback_outcomes[0]] {
                let current = match outcome {
                    ByteOutcome::NotParsed(reason) if *reason == source::BOM_CONFLICT => {
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        assert_eq!(root.files[0].admission, Admission::InvalidSource);
                        "NotParsedBomConflict"
                    }
                    ByteOutcome::NotParsed(reason) if *reason == source::NULL_BYTE => {
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        assert_eq!(root.files[0].admission, Admission::InvalidSource);
                        "NotParsedNul"
                    }
                    ByteOutcome::NotParsed("unresolved codec membership") => {
                        assert_eq!(file.status, FactStatus::UnsupportedEncoding);
                        assert_eq!(root.files[0].admission, Admission::UnsupportedEncoding);
                        "NotParsedUnresolvedCodec"
                    }
                    ByteOutcome::NotParsed("unsupported source codec") => {
                        assert_eq!(file.status, FactStatus::UnsupportedEncoding);
                        assert_eq!(root.files[0].admission, Admission::UnsupportedEncoding);
                        "NotParsedUnsupportedCodec"
                    }
                    ByteOutcome::NotParsed(reason) if *reason == source::CODEC_DECODE => {
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        assert_eq!(root.files[0].admission, Admission::InvalidSource);
                        "NotParsedDecoder"
                    }
                    ByteOutcome::Failed {
                        domain,
                        error:
                            byte_facts::ByteInputFailure::Input(
                                ruff_python_parser::lexer::byte::ByteLexFailure::Source(_),
                            ),
                    } => {
                        assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        assert_eq!(root.files[0].admission, Admission::InvalidSource);
                        "SourceFailed"
                    }
                    ByteOutcome::Rejected {
                        domain,
                        stats,
                        syntax_errors,
                        unsupported_errors,
                    } => {
                        assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
                        assert_eq!(stats.parse_invocations, 1);
                        assert!(*syntax_errors > 0);
                        assert_eq!(*unsupported_errors, 0);
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        assert_eq!(root.files[0].admission, Admission::Admitted);
                        assert_eq!(root.files[0].syntax, RuffSyntax::StructuredSyntax);
                        "SyntaxRejected"
                    }
                    other => panic!("outside {why}: unexpected category {other:?}"),
                };
                if let Some(previous) = category {
                    assert_eq!(previous, current);
                }
                category = Some(current);
            }
            let category = category.unwrap();
            outside_categories.push(category);
            eprintln!("F3e1 outside/control {why}: helper={class}@{line}; native={category}");
        }
    }
    assert_eq!(counts, [168, 10, 6]);
    assert_eq!(
        outside_categories,
        [
            "NotParsedBomConflict",
            "NotParsedBomConflict",
            "NotParsedNul",
            "NotParsedNul",
            "NotParsedUnresolvedCodec",
            "NotParsedUnsupportedCodec",
            "NotParsedDecoder",
            "NotParsedDecoder",
            "SourceFailed",
            "SourceFailed",
            "SourceFailed",
            "SourceFailed",
            "SourceFailed",
            "SourceFailed",
            "SyntaxRejected",
            "SyntaxRejected",
        ]
    );
    let positives = positives();
    for (index, input) in positives.iter().enumerate() {
        let mut outcomes = Vec::new();
        let mut trace = Vec::new();
        let native = extract_lane(
            std::slice::from_ref(input),
            |_| false,
            SemanticLimits::default(),
            FactLane::Bytes,
            &mut outcomes,
            Some(&mut trace),
        )
        .unwrap();
        assert_eq!(
            native.files[0].status,
            FactStatus::AcceptedFacts,
            "positive {index}"
        );
        assert_eq!(native.files[0].failure, None);
        assert_eq!(native.files[0].sha256, crate::analysis::hash(&input.bytes));
        assert_eq!(outcomes.len(), 1);
        let ByteOutcome::Parsed { stats, domain } = &outcomes[0] else {
            panic!(
                "positive {index} requires actual byte parse: {:?}",
                outcomes[0]
            );
        };
        assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
        assert_eq!(stats.parse_invocations, 1);
        assert!(!trace.is_empty(), "positive {index} must replay calls");
        assert!(!serde_json::to_string(&native)
            .unwrap()
            .contains("INITIALIZATION_REDACTION_83"));
    }
    assert_byte_oracle_sources(positives);
    eprintln!(
        "F3e1: matrix initialization-certified=168; outside/globally-uncertified=10; outside/source-initialization-certified=6; complete-facts/IDs/diagnostics/RAW-replay=32 (24 aliases + 8 canonical/default); exact outside pins verified"
    );
}
