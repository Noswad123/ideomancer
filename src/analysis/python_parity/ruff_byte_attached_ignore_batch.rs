//! F3d6 closed attached-assignment TYPE_IGNORE original-byte failure oracle.
//!
//! CPython v3.12.11 _PyPegen_fill_token buffers and filters TYPE_IGNORE. An
//! attached nonblank-line tag excludes the newline (a standalone D2 tag may
//! include LF). The ordinary Assign has no TYPE_COMMENT and its tc is absent.
//! Only after ENDMARKER does _PyPegen_make_module strictly decode the buffered
//! tag through _PyPegen_new_type_comment, before TypeIgnore/Module construction.
//! Assign may already exist, but UnicodeDecodeError has no lineno: helper line
//! zero and no visitor callback are the observable contract.
//! An optional single '+'/'-' follows factor's UAdd/USub grammar over the same
//! decimal atom. The ordinary RHS is an AST UnaryOp, not a signed numeric value;
//! it introduces no type-comment decode action before buffered-ignore decoding
//! in make_module. D1 actual TYPE_COMMENT decoding needs its own distinct proof.
//!
//! The separate D3 authority requires OriginalBytes and exact recorded
//! Name Equal [Plus|Minus] Int Comment Newline tokens: unsigned five or signed
//! six (EOF omitted; synthetic NL allowed).
//! Raw coverage is one unindented physical line: ASCII identifier at byte zero,
//! an optional one-byte sign, 1..=64 decimal digits (leading zero only for all-zero
//! values), SP/TAB gaps including sign-to-integer, and EOF/LF/CR/CRLF.
//! No BOM/NUL/joins/other statements or additional operators qualify.
//! Shared raw classification must say IGNORE, with first tag byte ASCII and
//! non-alphanumeric, including underscore; strict UTF-8 must fail. Closing ]
//! is unnecessary. Unlike D2, tag ':'/'=' and coding declarations are allowed:
//! first-line code makes CPython get_coding_spec return a NULL spec before its
//! comment search. A coding target name does not change this. D1 actual comments
//! and D2 standalone ignores retain separate authorities and run before D3.
//! The private accepted-owner proof binds immutable original bytes and recorded
//! tokens inseparably; this oracle neither repairs bytes nor executes targets.
#![cfg(unix)]

use super::ruff_facts_batch::{assert_byte_oracle_sources, source};
use super::*;
use ruff_python_parser::lexer::byte::ByteLexFailure;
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
                let target = [
                    "value0",
                    "match",
                    "case",
                    "type",
                    "__debug__",
                    "coding",
                    "_name0",
                ][(bad_index + variant) % 7];
                let digits = match (bad_index + variant) % 3 {
                    0 => "1".to_owned(),
                    1 => "1234567".to_owned(),
                    _ => "0".repeat(64),
                };
                let prefix = match variant {
                    0 => format!(
                        "{target}={digits} #type:ignore{}",
                        match bad_index % 4 {
                            0 => "[unit ",
                            1 => "_unit ",
                            2 => " unit ",
                            _ => "#unit ",
                        }
                    ),
                    1 => format!("{target}\t= {digits}\t#\ttype:\tignore:coding: latin-1 "),
                    _ => format!("{target} =\t{digits} # type: ignore=coding=ascii "),
                };
                cases.push(source([prefix.as_bytes(), bad, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 84);
    for (sign_index, sign) in ["+", "-"].into_iter().enumerate() {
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
            for (tail_index, newline) in [b"".as_slice(), b"\n", b"\r", b"\r\n"]
                .into_iter()
                .enumerate()
            {
                let target = [
                    "signed0",
                    "match",
                    "case",
                    "type",
                    "__debug__",
                    "coding",
                    "_signed0",
                ][(sign_index + bad_index + tail_index) % 7];
                let digits = match (bad_index + tail_index) % 4 {
                    0 => "1".to_owned(),
                    1 => "1234567".to_owned(),
                    2 => "0".repeat(64),
                    _ => "1".repeat(64),
                };
                let (before_sign, after_sign, before_comment, tag) =
                    match (bad_index + tail_index) % 4 {
                        0 => ("", "", " ", "#type:ignore[unit "),
                        1 => (" ", "\t", "\t", "#\ttype:\tignore_coding: latin-1 "),
                        2 => ("\t", " \t", " ", "# type: ignore:coding=ascii "),
                        _ => (" \t", " ", "\t ", "# type: ignore=coding: latin-1 "),
                    };
                let prefix = format!(
                    "{target}={before_sign}{sign}{after_sign}{digits}{before_comment}{tag}"
                );
                cases.push(source([prefix.as_bytes(), bad, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 140);
    cases
}

fn outside() -> Vec<(&'static str, Source)> {
    let mut cases: Vec<_> = [
        ("RHS call", b"x=call() # type: ignore[\xff]\n".as_slice()),
        ("unary value", b"x=-1 # type: ignore[\xff]\n"),
        ("integer underscore", b"x=1_0 # type: ignore[\xff]\n"),
        ("parenthesized value", b"x=(1) # type: ignore[\xff]\n"),
        ("float value", b"x=1.0 # type: ignore[\xff]\n"),
        ("chained assignment", b"x=y=1 # type: ignore[\xff]\n"),
        ("annotated assignment", b"x: int=1 # type: ignore[\xff]\n"),
        ("semicolon", b"x=1; # type: ignore[\xff]\n"),
        ("multiple lines", b"x=1 # type: ignore[\xff]\ny=2\n"),
        ("leading blank line", b"\nx=1 # type: ignore[\xff]\n"),
        ("leading indentation", b" x=1 # type: ignore[\xff]\n"),
        ("UTF-8 BOM", b"\xef\xbb\xbfx=1 # type: ignore[\xff]\n"),
        (
            "eligible ASCII cookie header",
            b"# coding: ascii\nx=1 # type: ignore[\xff]\n",
        ),
    ]
    .into_iter()
    .map(|(why, bytes)| (why, source(bytes)))
    .collect();
    cases.insert(
        2,
        (
            "65-digit integer",
            source(
                [
                    b"x=".as_slice(),
                    "1".repeat(65).as_bytes(),
                    b" # type: ignore[\xff]\n",
                ]
                .concat(),
            ),
        ),
    );
    assert_eq!(cases.len(), 14);
    cases
}

fn positives() -> Vec<Source> {
    let mut cases = Vec::new();
    for newline in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        for line in [
            b"x=1 # type: ignore".as_slice(),
            b"x=call() # type: ignore[\xce\xbb]",
            b"x=1 # ordinary \xff",
            b"x=1 # type: int",
        ] {
            cases.push(source([line, newline].concat()));
        }
    }
    // Eligible standalone cookies decode these bytes before tag construction;
    // attached lookalikes above cannot select a codec, even with a coding target.
    cases.extend([
        source(b"# type: ignore[coding: latin-1 \xff]\ncall()\n"),
        source(b"# type: ignore[coding=latin-1 \xff]\r\ncall()\r\n"),
    ]);
    assert_eq!(cases.len(), 18);
    for (sign_index, sign) in ["+", "-"].into_iter().enumerate() {
        for (tail_index, newline) in [b"".as_slice(), b"\n", b"\r", b"\r\n"]
            .into_iter()
            .enumerate()
        {
            for (variant, comment) in [
                b"# type: ignore[\xce\xbb]".as_slice(),
                b"# type: int",
                b"# ordinary \xff",
            ]
            .into_iter()
            .enumerate()
            {
                let digits = match tail_index {
                    0 => "1".to_owned(),
                    1 => "1234567".to_owned(),
                    2 => "0".repeat(64),
                    _ => "1".repeat(64),
                };
                let gap = ["", " ", "\t"][variant];
                let prefix =
                    format!("signed_{sign_index}_{tail_index}_{variant}\t= {sign}{gap}{digits}\t");
                cases.push(source([prefix.as_bytes(), comment, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 42);
    cases
}

#[test]
#[ignore = "requires explicitly selected trusted exact CPython 3.12.11 / Unicode 15; F3d6 production helper byte certificates"]
fn trusted_helper_byte_attached_ignore_certificates_and_domain_controls_are_exact() {
    use super::super::byte_type_ignore_failure::MALFORMED_ATTACHED_ASSIGNMENT_IGNORE;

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
                    || index == certified.len() + 1 || index == certified.len() + 13,
                "initialization": index == certified.len() + 13,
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
        "Python Ruff byte attached-ignore production failure records",
    )
    .unwrap();
    let observed: Vec<Value> = serde_json::from_slice(&output).unwrap();
    assert_eq!(observed.len(), inputs.len());
    let mut counts = [0; 4];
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
        if index < certified.len() || index == certified.len() + 1 {
            if index < certified.len() {
                counts[0] += 1;
            } else {
                counts[1] += 1;
                outside_categories.push((outside[1].0, "D3AttachedCertified"));
            }
            for outcome in [&outcomes[0], &callback_outcomes[0]] {
                let ByteOutcome::Parsed { stats, domain } = outcome else {
                    panic!("certified case {index} requires Parsed, not fallback: {outcome:?}");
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
            assert_eq!(file.reason, Some(MALFORMED_ATTACHED_ASSIGNMENT_IGNORE));
            assert_eq!(actual["diagnostics"][0]["message"], expected.message());
            assert_eq!(
                actual["diagnostics"][0]["message"],
                file.failure.unwrap().message()
            );
        } else {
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
            outside_categories.push((why, category));
            assert!(file.reason.is_some(), "outside {why}");
            assert_ne!(file.reason, Some(MALFORMED_ATTACHED_ASSIGNMENT_IGNORE));
            if index == certified.len() + 13 {
                counts[3] += 1;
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
                counts[2] += 1;
                assert_eq!(file.failure, None, "globally uncertified outside {why}");
                assert_eq!(root.files[0].failure, None, "outside {why}");
            }
            eprintln!("F3d6 outside/control {why}: helper={class}@{line}; native={category}");
        }
    }
    assert_eq!(counts, [140, 1, 12, 1]);
    let mut expected_outside = ["ParsedUnsupported"; 14];
    expected_outside[1] = "D3AttachedCertified";
    expected_outside[11] = "SyntaxRejected";
    expected_outside[13] = "NotParsedDecoder";
    assert!(
        outside_categories
            .iter()
            .map(|(_, category)| *category)
            .eq(expected_outside),
        "freeze observed outside-control membership, not parity: {outside_categories:?}"
    );
    eprintln!("F3d6 observed outside categories: {outside_categories:?}");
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
                index >= 16 || index % 4 < 2
            } else {
                (index - 18) % 3 == 0
            })
        );
        if index < 18 && (index >= 16 || index % 4 == 1) {
            assert!(
                !trace.is_empty(),
                "positive {index} must exercise raw replay"
            );
        }
    }
    let positive_count = positives.len();
    assert_byte_oracle_sources(positives);
    eprintln!(
        "F3d6: matrix-certified={}; legacy same-authority certified={}; outside/uncertified non-parity={}; outside/source-initialization-certified={}; accepted complete-facts/IDs/diagnostics/RAW-replay={positive_count}",
        counts[0], counts[1], counts[2], counts[3]
    );
}
