//! F3d7 closed original-byte comment-sequence certificates, not general parity.
//!
//! Source proof: CPython v3.12.11's tokenizer treats every comment-only physical
//! line as blankline before indentation/alternate-column checks. SP/TAB prefixes
//! therefore introduce neither INDENT nor indentation errors. Every comment is
//! checked: ordinary comments are ASCII without ':'/'=' after '#'; ignore tags
//! ban both delimiters everywhere. The ASCII type prefix's colon precedes any
//! possible 'coding'. Thus neither of the first two cookie-eligible lines can
//! select an encoding. Prefix FF is excluded, while tag FF is permitted.
//!
//! Parser/pegen.c _PyPegen_fill_token buffers TYPE_IGNORE in source order and
//! filters it from parser-facing tokens. With no actual TYPE_COMMENT or code,
//! Grammar/python.gram reaches ENDMARKER and the empty-body Module action.
//! Parser/action_helpers.c _PyPegen_make_module strictly decodes stored tags in
//! order through _PyPegen_new_type_comment. At least one malformed tag therefore
//! raises UnicodeDecodeError before Module construction or the helper visitor.
//! The exception has no lineno: the production helper reports zero. LF/CR/CRLF
//! normalization (or the final EOF newline) cannot repair malformed UTF-8.
//!
//! The runtime must validate the WHOLE module before certifying, never return
//! early at the first malformed tag. Domain: OriginalBytes, 2..=64 physical
//! comment-only lines, <=128 recorded tokens, each SP/TAB* Comment followed by a
//! real NonLogicalNewline (only the final line may end at EOF). No blank lines,
//! whitespace-only tail, NUL, BOM, code, joins or actual TYPE_COMMENT. Ordinary
//! comments are ASCII; ignore tags may be empty or valid UTF-8, but a nonempty
//! tag starts with ASCII non-alphanumeric. At least one tag fails strict UTF-8.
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
        for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            for bad_position in [0, 2, 4] {
                let mut lines = vec![
                    b" \t# sequence alpha".to_vec(),
                    b"\t#type:ignore".to_vec(),
                    b"# sequence beta".to_vec(),
                    b" \t#\ttype:\tignore[\xce\xbb\x0c]".to_vec(),
                    b"\t # sequence gamma".to_vec(),
                ];
                // Exercise the actual helper at the inclusive proof ceiling too,
                // keeping the same malformed-byte/tail/position dimensions.
                if bad_index == 6 {
                    lines.resize(64, b" \t# bounded sequence".to_vec());
                }
                let last = lines.len() - 1;
                let bad_slot = match bad_position {
                    0 => 0,
                    2 => lines.len() / 2,
                    _ => last,
                };
                lines[bad_slot] = [b"\t #type:ignore_".as_slice(), bad].concat();
                // Some sequences have two bad tags, with a valid tag between.
                // Keep an ordinary comment as well, and retain first/middle/last
                // placement of the selected malformed tag across the matrix.
                if bad_index % 2 == 0 && bad_position == 0 {
                    lines[last] = [b" # type: ignore[second ".as_slice(), bad, b"]"].concat();
                }
                let mut bytes = Vec::new();
                for (index, line) in lines.iter().enumerate() {
                    bytes.extend_from_slice(line);
                    bytes.extend_from_slice(if index == last {
                        tail
                    } else {
                        [b"\n".as_slice(), b"\r", b"\r\n"][index % 3]
                    });
                }
                cases.push(source(bytes));
            }
        }
    }
    assert_eq!(cases.len(), 84);
    cases
}

fn outside() -> Vec<(&'static str, Source)> {
    let mut cases: Vec<_> = [
        ("blank line", b"#type:ignore_\x80\n\n# end\n".as_slice()),
        ("whitespace-only tail", b"#type:ignore_\x80\n# end\n \t"),
        (
            "actual TYPE_COMMENT before",
            b"# type: int\n#type:ignore_\x80\n",
        ),
        (
            "actual TYPE_COMMENT after",
            b"#type:ignore_\x80\n# type: int\n",
        ),
        (
            "canonical UTF-8 cookie line 1",
            b"# coding: utf-8\n#type:ignore_\x80\n",
        ),
        (
            "canonical UTF-8 cookie line 2",
            b"#type:ignore_\x80\n# coding= utf-8\n",
        ),
        (
            "ASCII decoder failure",
            b"# coding: ascii\n#type:ignore_\x80\n",
        ),
        (
            "non-ASCII ordinary comment",
            b"#type:ignore_\x80\n# ordinary \xce\xbb\n",
        ),
        (
            "NUL after malformed tag",
            b"#type:ignore_\x80\n# ordinary \0\n",
        ),
        ("BOM", b"\xef\xbb\xbf#type:ignore_\x80\n# end\n"),
        ("code before", b"call()\n#type:ignore_\x80\n# end\n"),
        ("code after", b"#type:ignore_\x80\n# end\ncall()\n"),
        (
            "prefix FF after malformed tag",
            b"#type:ignore_\x80\n\x0c# end\n",
        ),
        (
            "ordinary colon after malformed tag",
            b"#type:ignore_\x80\n# end punctuation: here\n",
        ),
        (
            "tag equals after malformed tag",
            b"#type:ignore_\x80\n# type: ignore[tag=value]\n",
        ),
    ]
    .into_iter()
    .map(|(why, bytes)| (why, source(bytes)))
    .collect();
    let mut deep = b"#type:ignore_\x80\n".to_vec();
    for _ in 1..65 {
        deep.extend_from_slice(b" \t# cap control\n");
    }
    cases.push(("65 physical lines exceeds proof cap", source(deep)));
    assert_eq!(cases.len(), 16);
    cases
}

fn positives() -> Vec<Source> {
    let mut cases = Vec::new();
    for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        for lines in [
            b" \t#type:ignore\n# ordinary".as_slice(),
            b"# ordinary\r\t# type: ignore[\xce\xbb\x0c]",
            b"# ordinary \xff\r\n#type:ignore_accepted",
            b"# type: ignore[valid]\n# ordinary \x80\ncall()",
        ] {
            cases.push(source([lines, tail].concat()));
        }
    }
    assert_eq!(cases.len(), 16);
    cases
}

#[test]
#[ignore = "requires explicitly selected trusted exact CPython 3.12.11 / Unicode 15; F3d7 production helper byte certificates"]
fn trusted_helper_byte_comment_sequence_certificates_and_domain_controls_are_exact() {
    use super::super::byte_type_ignore_failure::MALFORMED_COMMENT_SEQUENCE_IGNORE;

    assert_eq!(
        MALFORMED_COMMENT_SEQUENCE_IGNORE,
        "malformed UTF-8 comment-sequence type-ignore tag"
    );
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
                "certified": index < certified.len()
                    || index == certified.len() + 6 || index == certified.len() + 8,
                "initialization": index == certified.len() + 6 || index == certified.len() + 8,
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
        "Python Ruff byte comment-sequence production failure records",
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
        assert_eq!(
            callbacks, 0,
            "independent validated-AST callback case {index}"
        );
        assert_eq!(callback_outcomes.len(), 1);
        assert_eq!(root.files[0].failure, file.failure);
        assert_eq!(root.files[0].sha256, file.sha256);
        assert_eq!(root.files[0].failure_reason, file.reason);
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
                    panic!("certified case {index} requires Parsed: {outcome:?}");
                };
                assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
                assert_eq!(stats.parse_invocations, 1);
            }
            assert_eq!(root.files[0].syntax, RuffSyntax::AcceptedByRuff);
            assert_eq!(root.files[0].admission, Admission::InvalidSource);
            assert_eq!(root.files[0].failure, Some(expected));
            assert_eq!(observed["classLine"], json!(["UnicodeDecodeError", 0]));
            assert_eq!(file.status, FactStatus::ParseFailure, "case {index}");
            assert_eq!(file.failure_line, Some(0));
            assert_eq!(file.failure, Some(expected));
            assert_eq!(file.reason, Some(MALFORMED_COMMENT_SEQUENCE_IGNORE));
            assert_eq!(actual["diagnostics"][0]["message"], expected.message());
            assert_eq!(
                actual["diagnostics"][0]["message"],
                file.failure.unwrap().message()
            );
        } else {
            let why = outside[index - certified.len()].0;
            // Freeze observed membership, including the two preparse paths.
            let mut category = None;
            for outcome in [&outcomes[0], &callback_outcomes[0]] {
                let current = match outcome {
                    ByteOutcome::Parsed { stats, domain } => {
                        assert_eq!(stats.parse_invocations, 1);
                        assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
                        assert_eq!(file.status, FactStatus::UnsupportedSyntax);
                        assert_eq!(root.files[0].admission, Admission::UnsupportedCompatibility);
                        "ParsedUnsupported"
                    }
                    ByteOutcome::NotParsed(reason) if *reason == source::CODEC_DECODE => {
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        assert_eq!(root.files[0].admission, Admission::InvalidSource);
                        "NotParsedDecoder"
                    }
                    ByteOutcome::NotParsed(reason) if *reason == source::NULL_BYTE => {
                        assert_eq!(file.status, FactStatus::SyntaxError);
                        assert_eq!(root.files[0].admission, Admission::InvalidSource);
                        "NotParsedNul"
                    }
                    other => panic!("outside {why}: unexpected native category {other:?}"),
                };
                if let Some(previous) = category {
                    assert_eq!(previous, current);
                }
                category = Some(current);
            }
            let category = category.unwrap();
            eprintln!("F3d7 outside/control {why}: helper={class}@{line}; native={category}");
            outside_categories.push(category);
            assert_ne!(file.status, FactStatus::AcceptedFacts, "outside {why}");
            assert_ne!(file.status, FactStatus::ResourceLimit, "outside {why}");
            assert!(file.reason.is_some(), "outside {why}");
            assert_ne!(file.reason, Some(MALFORMED_COMMENT_SEQUENCE_IGNORE));
            if matches!(index - certified.len(), 6 | 8) {
                counts[2] += 1;
                let reason = if index == certified.len() + 6 {
                    source::CODEC_DECODE
                } else {
                    source::NULL_BYTE
                };
                let expected = failures::Failure {
                    exception: failures::Exception::SyntaxError,
                    line: 0,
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
        }
    }
    assert_eq!(counts, [84, 14, 2]);
    let mut expected_outside = ["ParsedUnsupported"; 16];
    expected_outside[6] = "NotParsedDecoder";
    expected_outside[8] = "NotParsedNul";
    assert_eq!(outside_categories, expected_outside);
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
        assert_eq!(native.files[0].type_ignores, 1);
        if index % 4 == 3 {
            assert!(!trace.is_empty(), "code-after-comment positive must replay");
        }
    }
    let positive_count = positives.len();
    assert_byte_oracle_sources(positives);
    eprintln!(
        "F3d7: matrix-certified={}; globally-uncertified/non-parity={}; outside/source-initialization-certified={}; accepted complete-facts/IDs/diagnostics/RAW-replay={positive_count}",
        counts[0], counts[1], counts[2]
    );
}
