//! F3d5/F3d7 original-byte TYPE_IGNORE certificates, not general parity.
//!
//! CPython v3.12.11 Parser/pegen.c _PyPegen_fill_token buffers raw ignore tags
//! and skips TYPE_IGNORE. Grammar/python.gram reaches ENDMARKER before invoking
//! _PyPegen_make_module (Parser/action_helpers.c), which strictly decodes each
//! tag through _PyPegen_new_type_comment before constructing TypeIgnore. This is
//! deferred module construction, not tokenizer initialization decoding. Newline
//! normalization cannot repair invalid UTF-8; UnicodeDecodeError has no lineno,
//! so the existing production helper reports line 0.
//!
//! The closed predicate requires OriginalBytes, one physical line, an optional
//! SP/TAB-only leading prefix before #,
//! SP/TAB-only gaps around `type:`, then `ignore` and an invalid-UTF-8 tag whose
//! first byte is ASCII non-alphanumeric (underscore allowed). No colon or equals
//! anywhere in that tag: an eligible first-line cookie can occur ANYWHERE after
//! the #, including inside a tag. Without either delimiter, a cookie is impossible.
//! No BOM, prefix FF, NUL, internal newline, other code/comment/line is certified;
//! the only tail is EOF/LF/CR/CRLF. The accepted owner's exact recorded tokens
//! are Comment [NonLogicalNewline]; certification needs no AST access.
//! The comment-only blank line bypasses indentation checks, even for a long
//! SP/TAB prefix; this is not a general source-grammar or indentation proof.
//! FF within the tag remains in the old domain, unlike FF before the comment.
//! `ignore\xff` is actual TYPE_COMMENT, whereas `ignore_\xff` is ignore-eligible.
//! F3d1's attached-assignment authority remains separate and runs first.
//!
//! D7 is a separate full-module comment-sequence authority, after standalone
//! and before D3: 2..=64 comment-only lines with SP/TAB prefixes and recorded
//! Comment/NonLogicalNewline pairs (only the final newline may be EOF).
//! Ordinary comments are ASCII without ':' or '=' after '#'; type comments
//! must be IGNORE, with empty tags allowed, otherwise an ASCII non-alphanumeric
//! first tag byte and no ':' or '='. At least one tag must reject strict UTF-8.
//! Actual TYPE_COMMENT, blank lines, code, NUL and BOM remain outside this proof.
#![cfg(unix)]

use super::ruff_facts_batch::{assert_byte_oracle_sources, source};
use super::*;
use ruff_python_parser::lexer::byte::ByteLexFailure;
use serde_json::{json, Value};

const MALFORMED_STANDALONE_IGNORE: &str = "malformed UTF-8 standalone type-ignore tag";
const MALFORMED_COMMENT_SEQUENCE_IGNORE: &str = "malformed UTF-8 comment-sequence type-ignore tag";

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
            for (prefix, suffix) in [
                ("#type:ignore[", b"]".as_slice()),
                ("#\ttype:\tignore_", b"".as_slice()),
                (
                    if bad_index % 2 == 0 {
                        "# type: ignore coding latin1 "
                    } else {
                        "# \ttype:\t ignore\tcoding latin1 "
                    },
                    b"".as_slice(),
                ),
            ] {
                cases.push(source([prefix.as_bytes(), bad, suffix, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 84);
    // Append a distinct D5 matrix without duplicating retained outside index 1.
    let long_prefix = " \t".repeat(129);
    for bad in [
        b"\x80".as_slice(),
        b"\xff",
        b"\xc2",
        b"\xc0\xaf",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe2(\xa1",
    ] {
        for newline in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            for (indent, comment, suffix) in [
                (" ", "#type:ignore[", b"]".as_slice()),
                ("\t \t", "#\ttype:\tignore_", b"".as_slice()),
                (
                    long_prefix.as_str(),
                    "# \ttype:\t ignore \x0ccoding latin1 ",
                    b"".as_slice(),
                ),
            ] {
                let bytes = [indent.as_bytes(), comment.as_bytes(), bad, suffix, newline].concat();
                assert_ne!(bytes.as_slice(), b" \t# type: ignore[\xff]\n");
                cases.push(source(bytes));
            }
        }
    }
    assert_eq!(cases.len(), 168);
    cases
}

fn outside() -> Vec<(&'static str, Source)> {
    let cases: Vec<_> = [
        (
            "UTF-8 BOM",
            b"\xef\xbb\xbf# type: ignore[\xff]\n".as_slice(),
        ),
        ("prefix indentation", b" \t# type: ignore[\xff]\n"),
        ("leading blank line", b"\n# type: ignore[\xff]\n"),
        (
            "two ignore lines",
            b"# type: ignore[\xff]\n# type: ignore[\xff]\n",
        ),
        ("attached code", b"call() # type: ignore[\xff]\n"),
        (
            "Unicode before type prefix",
            b"\xc3\xa9 # type: ignore[\xff]\n",
        ),
        ("tag colon without cookie", b"# type: ignore[tag: \xff]\n"),
        ("tag equals without cookie", b"# type: ignore[tag=\xff]\n"),
        (
            "embedded canonical UTF-8 alias cookie",
            b"# type: ignore[coding: utf_8 \xff]\n",
        ),
        (
            "actual TYPE_COMMENT, not TYPE_IGNORE",
            b"# type: ignore\xff\n",
        ),
        // Exact F0 anchors in scripts/check_python_byte_contract.py; these
        // grammar failures precede deferred make_module tag decoding.
        (
            "ignore_bad_then_grammar",
            b"x=1 # type: ignore[\xff]\ny=)\n",
        ),
        (
            "grammar_then_ignore_bad",
            b"x=)\ny=1 # type: ignore[\xff]\n",
        ),
        ("other code on same line", b"pass; # type: ignore[\xff]\n"),
        (
            "additional ordinary comment",
            b"# type: ignore[\xff]\n# ordinary\n",
        ),
    ]
    .into_iter()
    .map(|(why, bytes)| (why, source(bytes)))
    .collect();
    assert_eq!(cases.len(), 14);
    cases
}

fn positives() -> Vec<Source> {
    let mut cases = Vec::new();
    for (index, newline) in [b"".as_slice(), b"\n", b"\r", b"\r\n"]
        .into_iter()
        .enumerate()
    {
        for line in [
            b"# type: ignore".as_slice(),
            if index % 2 == 0 {
                b"# type: ignore_".as_slice()
            } else {
                b"# type: ignore_abc".as_slice()
            },
            b"# ordinary \xff",
            b"# type: ignore[\xce\xbb]",
        ] {
            cases.push(source([line, newline].concat()));
        }
    }
    // Preserve all sixteen standalone controls. These two valid decoded tags
    // also make raw semantic replay nonempty without executing target code.
    cases.extend([
        source(b"# type: ignore[coding: latin-1 \xff]\ncall()\n"),
        source(b"# type: ignore[coding=cp1252 \x80]\r\ncall()\r\n"),
    ]);
    assert_eq!(cases.len(), 18);
    for newline in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        for line in [
            b" \t# type: ignore".as_slice(),
            b"\t # type: ignore[\xce\xbb]",
            b" \t # ordinary \xff",
            b"\t\t# ordinary comment",
        ] {
            cases.push(source([line, newline].concat()));
        }
    }
    assert_eq!(cases.len(), 34);
    cases
}

#[test]
#[ignore = "requires explicitly selected trusted exact CPython 3.12.11 / Unicode 15; F3d5/F3d7 production helper byte certificates"]
fn trusted_helper_byte_type_ignore_certificates_and_domain_controls_are_exact() {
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
    if entry['certified']:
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
    if entry['expectedClassLine'] is not None:
        assert class_line == entry['expectedClassLine'], (class_line, entry)
    if entry['certified']:
        assert class_line == ['UnicodeDecodeError', 0], (class_line, entry)
    capture = io.StringIO()
    sys.stdin = io.StringIO(json.dumps(request))
    with contextlib.redirect_stdout(capture):
        main()
    outputs.append({'classLine': class_line, 'helper': json.loads(capture.getvalue())})
sys.stdin = original_stdin
json.dump(outputs, sys.stdout, ensure_ascii=True)
"#
    );
    // Independent static expectations, not derived from the helper's observation.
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
            let is_certified = index < certified.len()
                || index == certified.len() + 1
                || index == certified.len() + 3
                || index == certified.len() + 13;
            let expected_class_line = if is_certified {
                json!(["UnicodeDecodeError", 0])
            } else {
                match outside[index - certified.len()].0 {
                    "prefix indentation" => json!(["UnicodeDecodeError", 0]),
                    "ignore_bad_then_grammar" => json!(["SyntaxError", 2]),
                    "grammar_then_ignore_bad" => json!(["SyntaxError", 1]),
                    _ => Value::Null,
                }
            };
            json!({
                "certified": is_certified,
                "expectedClassLine": expected_class_line,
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
        "Python Ruff byte type-ignore production failure records",
    )
    .unwrap();
    let observed: Vec<Value> = serde_json::from_slice(&output).unwrap();
    assert_eq!(observed.len(), inputs.len());
    let mut counts = [0; 4];
    let mut known_d7_outside = Vec::new();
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
        assert_eq!((file.compatibility_nodes, file.type_ignores), (0, 0));
        assert!(trace.is_empty(), "no raw semantic replay case {index}");
        assert!(native.diagnostics.is_empty(), "no public parse_failure");
        assert_eq!(outcomes.len(), 1);
        assert_eq!(native.identity.policy, "python-ruff-private-byte-facts-21");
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
        assert_eq!(
            callbacks, 0,
            "independent validated-AST callback case {index}"
        );
        assert_eq!(callback_outcomes.len(), 1);
        assert_eq!(root.files[0].failure, file.failure);
        assert_eq!(root.files[0].sha256, file.sha256);
        assert_eq!(root.files[0].failure_reason, file.reason);
        let known_d7 = index == certified.len() + 3 || index == certified.len() + 13;
        let legacy_d5 = index == certified.len() + 1;
        if known_d7 {
            let (why, bytes) = if index == certified.len() + 3 {
                (
                    "two ignore lines",
                    b"# type: ignore[\xff]\n# type: ignore[\xff]\n".as_slice(),
                )
            } else {
                (
                    "additional ordinary comment",
                    b"# type: ignore[\xff]\n# ordinary\n".as_slice(),
                )
            };
            assert_eq!(outside[index - certified.len()].0, why);
            assert_eq!(input.bytes.as_slice(), bytes);
            // The singleton authority must still decline these unchanged bytes.
            let mut parser_check = || false;
            let owner = ruff_python_parser::byte::parse_module_checked(
                &input.bytes,
                options(),
                ruff_python_parser::byte::ByteParseLimits::default(),
                &mut parser_check,
            )
            .unwrap();
            assert_eq!(
                super::super::byte_type_ignore_failure::inspect(
                    &owner,
                    source::ByteSourceDomain::OriginalBytes,
                    &mut |_| Ok(()),
                    &mut || false,
                )
                .unwrap(),
                None
            );
            known_d7_outside.push(index - certified.len());
        }
        if index < certified.len() || legacy_d5 || known_d7 {
            if index < certified.len() {
                counts[0] += 1;
            } else if legacy_d5 {
                counts[1] += 1;
                assert_eq!(outside[1].0, "prefix indentation");
                assert_eq!(input.bytes.as_slice(), b" \t# type: ignore[\xff]\n");
                outside_categories.push("D5StandaloneCertified");
            } else {
                counts[2] += 1;
                outside_categories.push("D7CommentSequenceCertified");
            }
            let ByteOutcome::Parsed { stats, domain } = &outcomes[0] else {
                panic!("certified case {index} requires Parsed: {:?}", outcomes[0]);
            };
            assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
            assert_eq!(stats.parse_invocations, 1);
            let ByteOutcome::Parsed { stats, domain } = &callback_outcomes[0] else {
                panic!("certified root callback run must also parse case {index}");
            };
            assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
            assert_eq!(stats.parse_invocations, 1);
            assert_eq!(root.files[0].syntax, RuffSyntax::AcceptedByRuff);
            assert_eq!(root.files[0].admission, Admission::InvalidSource);
            assert_eq!(observed["classLine"], json!(["UnicodeDecodeError", 0]));
            assert_eq!(file.status, FactStatus::ParseFailure, "case {index}");
            assert_eq!(file.failure_line, Some(0));
            assert_eq!(file.failure, Some(expected));
            assert_eq!(
                file.reason,
                Some(if known_d7 {
                    MALFORMED_COMMENT_SEQUENCE_IGNORE
                } else {
                    MALFORMED_STANDALONE_IGNORE
                })
            );
            assert_eq!(
                actual["diagnostics"],
                json!([{
                    "code": "parse_failure", "path": input.path,
                    "message": "UnicodeDecodeError at line 0; source not analyzed"
                }])
            );
            assert_eq!(actual["diagnostics"][0]["message"], expected.message());
            assert_eq!(
                actual["diagnostics"][0]["message"],
                file.failure.unwrap().message()
            );
        } else {
            counts[3] += 1;
            let why = outside[index - certified.len()].0;
            assert_ne!(file.status, FactStatus::AcceptedFacts, "outside {why}");
            assert_ne!(file.status, FactStatus::ResourceLimit, "outside {why}");
            let category = match &outcomes[0] {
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
                ByteOutcome::Failed {
                    error: byte_facts::ByteInputFailure::Input(ByteLexFailure::Source(_)),
                    ..
                } => {
                    assert_eq!(root.files[0].admission, Admission::InvalidSource);
                    "SourceFailed"
                }
                ByteOutcome::NotParsed(reason) if *reason == source::CODEC_DECODE => {
                    assert_eq!(root.files[0].admission, Admission::InvalidSource);
                    "NotParsedDecoder"
                }
                outcome => panic!("outside {why}: unexpected parser category {outcome:?}"),
            };
            outside_categories.push(category);
            assert!(file.reason.is_some(), "outside {why}");
            assert_ne!(file.reason, Some(MALFORMED_STANDALONE_IGNORE));
            assert_ne!(file.reason, Some(MALFORMED_COMMENT_SEQUENCE_IGNORE));
            assert_eq!(file.failure, None, "outside {why}");
            assert_eq!(file.failure_line, None, "outside {why}");
            assert_eq!(root.files[0].failure, None, "outside {why}");
            let class = observed["classLine"][0].as_str().unwrap();
            let line = observed["classLine"][1].as_u64().unwrap();
            assert_eq!(
                actual["diagnostics"],
                json!([{
                    "code": "parse_failure", "path": input.path,
                    "message": format!("{class} at line {line}; source not analyzed")
                }]),
                "actual helper rejection outside certificate domain: {why}"
            );
            eprintln!(
                "F3d7 outside/non-parity {} {why}: helper={class}@{line}; native={category}",
                index - certified.len()
            );
        }
    }
    assert_eq!(counts, [168, 1, 2, 11]);
    assert_eq!(known_d7_outside, [3, 13]);
    let mut expected_outside = ["ParsedUnsupported"; 14];
    expected_outside[1] = "D5StandaloneCertified";
    expected_outside[3] = "D7CommentSequenceCertified";
    expected_outside[13] = "D7CommentSequenceCertified";
    expected_outside[10] = "SyntaxRejected";
    expected_outside[11] = "SyntaxRejected";
    assert_eq!(
        outside_categories, expected_outside,
        "freeze observed outside-control parser membership, not parity"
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
        assert_eq!(
            native.files[0].type_ignores,
            usize::from(if index < 18 {
                index >= 16 || index % 4 != 2
            } else {
                (index - 18) % 4 < 2
            })
        );
        if (16..18).contains(&index) {
            assert!(
                !trace.is_empty(),
                "decoded positive must exercise raw replay"
            );
        }
    }
    let positive_count = positives.len();
    assert_byte_oracle_sources(positives);
    eprintln!(
        "F3d7: standalone-matrix-certified={}; D5-legacy-same-authority={} at [1]; D7-legacy-known-other-family={} at [3, 13]; globally-uncertified/non-parity={} (9 ParsedUnsupported + 2 SyntaxRejected at [10, 11]); accepted complete-facts/IDs/diagnostics/RAW-replay={positive_count}",
        counts[0], counts[1], counts[2], counts[3]
    );
}
