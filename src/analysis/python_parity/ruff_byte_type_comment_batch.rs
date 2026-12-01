//! F3d1/F3d6 original-byte certificates; finite controls, not general failure parity.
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
            // Soft keywords remain recorded Name tokens in this assignment domain.
            // Include ordinary names, boundary values and space/tab variants.
            for (prefix, payload) in [
                (
                    match bad_index % 3 {
                        0 => "match=0#type:",
                        // AST-only parsing must not inherit compiler-only checks.
                        1 => "__debug__=0#type:",
                        _ => "ordinary_Name09=0#type:",
                    },
                    b"".as_slice(),
                ),
                ("case\t=\t7 #\ttype:\t", b"ignore".as_slice()),
                (
                    "type = 1234567890123456789012345678901234567890123456789012345678901234\t# type: ",
                    b"Value # coding: latin-1 ".as_slice(),
                ),
            ] {
                cases.push(source([prefix.as_bytes(), payload, bad, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 84);
    for sign in ["+", "-"] {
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
                let case_index = cases.len() - 84;
                let name = [
                    "match",
                    "__debug__",
                    "coding",
                    "case",
                    "type",
                    "signed_Name09",
                ][case_index % 6];
                let digits = match case_index % 3 {
                    0 => "0",
                    1 => "7",
                    _ => "1234567890123456789012345678901234567890123456789012345678901234",
                };
                let gap = ["", " ", "\t", " \t"][case_index % 4];
                let marker = ["#type:", " #\ttype:\tValue # coding: latin-1 "][case_index % 2];
                let prefix = format!("{name}={sign}{gap}{digits}{marker}");
                // Never duplicate the retained outside-local 5 legacy control.
                cases.push(source([prefix.as_bytes(), bad, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 140);
    cases
}

fn outside() -> Vec<(&'static str, Source)> {
    let mut cases: Vec<_> = [
        (
            "eligible UTF-8 cookie",
            b"# coding: utf-8\nx=1 # type: \xff\n".as_slice(),
        ),
        ("UTF-8 BOM", b"\xef\xbb\xbfx=1 # type: \xff\n"),
        ("leading blank", b"\nx=1 # type: \xff\n"),
        (
            "multiple statements on physical lines",
            b"x=1 # type: \xff\ny=2\n",
        ),
        (
            "call RHS, including the unchanged F3a baseline",
            b"x=call() # type: \xff\n",
        ),
        ("unary RHS", b"x=-1 # type: \xff\n"),
        ("underscored integer", b"x=1_0 # type: \xff\n"),
        (
            "malformed TypeIgnore, not actual TypeComment",
            b"x=1 # type: ignore[\xff]\n",
        ),
        (
            "actual comment in f-string replacement",
            b"x=f'{value # type: \xff\n}'\n",
        ),
        ("parenthesized RHS", b"x=(1) # type: \xff\n"),
        ("non-ASCII identifier", b"\xc3\xa9=1 # type: \xff\n"),
        (
            "ordinary comment before assignment",
            b"# ordinary\nx=1 # type: \xff\n",
        ),
        (
            "competing literal failure remains a generic guard",
            b"x='\\xzz' # type: \xff\n",
        ),
    ]
    .into_iter()
    .map(|(why, bytes)| (why, source(bytes)))
    .collect();
    cases.push((
        "65-digit integer exceeds the certificate bound",
        source(
            [
                b"x=".as_slice(),
                "1".repeat(65).as_bytes(),
                b" # type: \xff\n",
            ]
            .concat(),
        ),
    ));
    assert_eq!(cases.len(), 14);
    cases
}

fn positives() -> Vec<Source> {
    let mut cases = Vec::new();
    for newline in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        for line in [
            b"ordinary_Name09=1 # type: Value".as_slice(),
            b"match=0 # type: \xce\xbb",
            b"case=7 # ordinary \xff",
            b"type=64 # type: ignore[valid]",
        ] {
            cases.push(source([line, newline].concat()));
        }
    }
    cases.extend([
        source(b"# coding: latin-1\nx=1 # type: \xff\n"),
        source(b"# coding: cp1252\r\nx=1 # type: \x80\r\n"),
    ]);
    assert_eq!(cases.len(), 18);
    for (sign_index, sign) in ["+", "-"].into_iter().enumerate() {
        for (tail_index, newline) in [b"".as_slice(), b"\n", b"\r", b"\r\n"]
            .into_iter()
            .enumerate()
        {
            for (kind_index, comment) in [
                b"# type: Value".as_slice(),
                b"# type: ignore[valid]",
                b"# ordinary \xff",
            ]
            .into_iter()
            .enumerate()
            {
                let case_index = sign_index * 12 + tail_index * 3 + kind_index;
                let gap = ["", " ", "\t", " \t"][case_index % 4];
                let prefix = format!("signed_positive_{case_index}={sign}{gap}7 ");
                cases.push(source([prefix.as_bytes(), comment, newline].concat()));
            }
        }
    }
    assert_eq!(cases.len(), 42);
    cases
}

#[test]
#[ignore = "requires explicitly selected trusted exact CPython 3.12.11 / Unicode 15; F3d1/F3d6 production helper byte certificates"]
fn trusted_helper_byte_type_comment_certificates_and_domain_controls_are_exact() {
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
    if entry['expectedClassLine'] is not None:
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
    capture = io.StringIO()
    sys.stdin = io.StringIO(json.dumps(request))
    with contextlib.redirect_stdout(capture):
        main()
    outputs.append({'classLine': class_line, 'helper': json.loads(capture.getvalue())})
sys.stdin = original_stdin
json.dump(outputs, sys.stdout, ensure_ascii=True)
"#
    );
    // Static expectations cover the D1 matrix, promoted legacy D1 local 5 and
    // the separate historical known-D3 local 7 control, not observed exceptions.
    // Python.gram uses factor -> '+' factor / '-' factor with UAdd / USub,
    // not the pattern-only signed_number rule. The 64-digit operand bound is
    // lexical, not a machine-integer bound. One optional sign adds one token
    // to the old five-token assignment shape; only SP/TAB may precede its operand.
    // The shared premise still requires one physical OriginalBytes line, no
    // NUL/BOM or extra tokens, and the existing 1..=64 decimal operand digits.
    // CPython v3.12.11 Parser/action_helpers.c _PyPegen_new_type_comment uses
    // strict PyUnicode_DecodeUTF8; the helper maps its UnicodeDecodeError to line 0.
    // The RHS factor action finishes before this strict D1 decode; Assign is not
    // constructed before the decode. D3 retains its own separate ignore proof.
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
                "expectedClassLine": if index < certified.len()
                    || index == certified.len() + 5
                    || index == certified.len() + 7
                {
                    json!(["UnicodeDecodeError", 0])
                } else {
                    Value::Null
                },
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
        "Python Ruff byte type-comment production failure records",
    )
    .unwrap();
    let observed: Vec<Value> = serde_json::from_slice(&output).unwrap();
    assert_eq!(observed.len(), inputs.len());
    let mut counts = [0; 4];
    let mut outside_rejected = Vec::new();
    let mut legacy_d1_outside = Vec::new();
    let mut known_d3_outside = Vec::new();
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
        assert_eq!(root.files[0].failure, file.failure);
        assert_eq!(root.files[0].sha256, file.sha256);
        assert_eq!(root.files[0].failure_reason, file.reason);
        let known_d3 = index == certified.len() + 7;
        let legacy_d1 = index == certified.len() + 5;
        if legacy_d1 {
            legacy_d1_outside.push(index - certified.len());
        }
        if known_d3 {
            // D1 must decline this exact historical input even though D3 certifies it.
            let mut parser_check = || false;
            let owner = ruff_python_parser::byte::parse_module_checked(
                &input.bytes,
                options(),
                ruff_python_parser::byte::ByteParseLimits::default(),
                &mut parser_check,
            )
            .unwrap();
            assert_eq!(
                super::super::byte_type_comment_failure::inspect(
                    &owner,
                    source::ByteSourceDomain::OriginalBytes,
                    &mut |_| Ok(()),
                    &mut || false,
                )
                .unwrap(),
                None
            );
            known_d3_outside.push(index - certified.len());
        }
        if index < certified.len() || legacy_d1 || known_d3 {
            counts[if known_d3 {
                2
            } else if legacy_d1 {
                3
            } else {
                0
            }] += 1;
            let ByteOutcome::Parsed { stats, domain } = &outcomes[0] else {
                panic!("certified case {index} requires Parsed: {:?}", outcomes[0]);
            };
            assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
            assert_eq!(stats.parse_invocations, 1);
            assert_eq!(callback_outcomes.len(), 1);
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
                Some(if known_d3 {
                    "malformed UTF-8 attached assignment type-ignore tag"
                } else {
                    "malformed UTF-8 attached assignment type comment"
                })
            );
            assert_eq!(
                actual["diagnostics"],
                json!([{
                    "code": "parse_failure", "path": input.path,
                    "message": "UnicodeDecodeError at line 0; source not analyzed"
                }])
            );
            assert_eq!(
                actual["diagnostics"][0]["message"],
                file.failure.unwrap().message()
            );
        } else {
            counts[1] += 1;
            let why = outside[index - certified.len()].0;
            match &outcomes[0] {
                ByteOutcome::Parsed { stats, domain } => {
                    assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
                    assert_eq!(stats.parse_invocations, 1);
                    assert_eq!(
                        root.files[0].admission,
                        Admission::UnsupportedCompatibility,
                        "outside case {index}: {why}"
                    );
                    assert_eq!(
                        file.status,
                        FactStatus::UnsupportedSyntax,
                        "outside case {index}: {why}"
                    );
                    assert!(file.reason.is_some(), "outside case {index}: {why}");
                    assert_ne!(
                        file.reason,
                        Some("malformed UTF-8 attached assignment type comment"),
                        "outside case {index}: {why}"
                    );
                }
                ByteOutcome::Rejected {
                    stats,
                    domain,
                    syntax_errors,
                    unsupported_errors,
                } if *syntax_errors > 0 => {
                    assert_eq!(*domain, source::ByteSourceDomain::OriginalBytes);
                    assert_eq!(stats.parse_invocations, 1);
                    assert_eq!(*unsupported_errors, 0, "outside case {index}: {why}");
                    assert_eq!(root.files[0].admission, Admission::Admitted);
                    assert_eq!(root.files[0].syntax, RuffSyntax::StructuredSyntax);
                    assert_eq!(file.status, FactStatus::SyntaxError);
                    assert_eq!(file.reason, Some("parser diagnostics"));
                    outside_rejected.push((index - certified.len(), why));
                }
                outcome => panic!(
                    "outside case {index}: {why}: expected parsed unsupported or syntax rejection, got {outcome:?}"
                ),
            }
            assert_eq!(root.files[0].failure, None, "outside case {index}: {why}");
            assert_eq!(file.failure, None, "outside case {index}: {why}");
            assert_eq!(file.failure_line, None, "outside case {index}: {why}");
            // Even the same observed class/line does not certify this larger domain.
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
        }
    }
    assert_eq!(counts, [140, 12, 1, 1]);
    assert_eq!(legacy_d1_outside, [5]);
    assert_eq!(known_d3_outside, [7]);
    assert_eq!(
        outside_rejected,
        [(12, "competing literal failure remains a generic guard")],
        "freeze observed outside-control parser membership, not parity"
    );
    eprintln!("F3d1/F3d6 outside syntax rejections (outside-local zero-based indices/labels, not parity matches): {outside_rejected:?}");
    let positives = positives();
    let positive_count = positives.len();
    assert_byte_oracle_sources(positives);
    eprintln!(
        "F3d1/F3d6: certified matrix={}; historical outside=14 (promoted legacy D1={} at [5]; known-other-family D3={} at [7]; globally uncertified={}: 11 ParsedUnsupported + 1 SyntaxRejected; neither cross-control is an extra matrix case); accepted complete-facts/IDs/diagnostics/RAW-replay={positive_count}",
        counts[0], counts[3], counts[2], counts[1]
    );
}
