//! F3d1's closed byte failure domain, not a general error-precedence oracle.
use super::*;
use ruff_python_parser::lexer::byte::ByteLexFailure;
use source::ByteSourceDomain::{self, DecodedUtf8, OriginalBytes};

fn source(bytes: &[u8]) -> Source {
    Source {
        path: "unit.py".into(),
        module: "unit".into(),
        bytes: bytes.to_vec(),
        hex: bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
    }
}

fn bytes_with_trace(
    sources: &[Source],
) -> (CandidateReport<'_>, Vec<ByteOutcome>, Vec<Observation>) {
    let mut outcomes = Vec::new();
    let mut trace = Vec::new();
    let report = extract_lane(
        sources,
        |_| false,
        SemanticLimits::default(),
        FactLane::Bytes,
        &mut outcomes,
        Some(&mut trace),
    )
    .unwrap();
    (report, outcomes, trace)
}

fn parsed_once(outcome: &ByteOutcome, expected: ByteSourceDomain) {
    let ByteOutcome::Parsed { stats, domain } = outcome else {
        panic!("expected accepted byte parse, got {outcome:?}");
    };
    assert_eq!(*domain, expected);
    assert_eq!(stats.parse_invocations, 1);
}

fn module_fact(path: &str, module: &str) -> shared::Fact {
    shared::Fact {
        id: format!("module_{:x}", Sha256::digest(path.as_bytes())),
        kind: "module".into(),
        path: path.into(),
        line: 1,
        end_line: 1,
        symbol: module.into(),
        value: module.into(),
    }
}

fn assert_baselines(report: &CandidateReport<'_>, trace: &[Observation]) {
    let mut expected: Vec<_> = report
        .files
        .iter()
        .map(|file| module_fact(file.path, file.module))
        .collect();
    expected.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(report.facts, expected);
    assert!(report.diagnostics.is_empty());
    assert!(trace.is_empty());
}

fn assert_certificate(bytes: &[u8]) {
    use super::super::byte_type_comment_failure::{inspect, SimpleAssignmentComment};

    let mut parser_check = || false;
    let owner = ruff_python_parser::byte::parse_module_checked(
        bytes,
        options(),
        ruff_python_parser::byte::ByteParseLimits::default(),
        &mut parser_check,
    )
    .unwrap();
    assert!(std::ptr::eq(owner.original_bytes(), bytes));
    let mut charges = Vec::new();
    assert!(inspect(
        &owner,
        OriginalBytes,
        &mut |charge| {
            charges.push(charge);
            Ok(())
        },
        &mut || false,
    )
    .unwrap()
    .is_some());
    assert_eq!(
        charges,
        [
            bytes.len() + std::mem::size_of::<SimpleAssignmentComment<'_, '_, '_>>(),
            std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>(),
        ]
    );
    assert_eq!(owner.stats().parse_invocations, 1);
    let sources = [source(bytes)];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    let file = &report.files[0];
    assert_eq!(file.status, FactStatus::ParseFailure, "{report:?}");
    assert_eq!(
        file.failure,
        Some(failures::Failure {
            exception: failures::Exception::UnicodeDecodeError,
            line: 0,
        })
    );
    assert_eq!(file.failure_line, Some(0));
    assert_eq!(
        file.reason,
        Some(super::super::byte_type_comment_failure::MALFORMED_ATTACHED_ASSIGNMENT)
    );
    assert_eq!(file.sha256, format!("{:x}", Sha256::digest(bytes)));
    assert_eq!(file.nodes, 0);
    assert_eq!(file.edges, 0);
    assert_eq!(file.compatibility_nodes, 0);
    assert_eq!(file.type_ignores, 0);
    parsed_once(&outcomes[0], OriginalBytes);
    assert_baselines(&report, &trace);
    let mut outcomes = Vec::new();
    let root = byte_facts::run_context(
        &sources,
        Limits::default(),
        &mut Cancellation {
            expired: false,
            check: |_| false,
        },
        &mut |_, _, _, _, _| panic!("certificate reached AST consumer"),
        &mut outcomes,
    )
    .unwrap();
    assert_eq!(root.files[0].admission, Admission::InvalidSource);
    assert_eq!(root.files[0].failure, file.failure);
    assert_eq!(root.files[0].failure_reason, file.reason);
    parsed_once(&outcomes[0], OriginalBytes);
}

fn assert_uncertified(bytes: &[u8]) {
    let sources = [source(bytes)];
    let (report, _, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].failure, None, "{report:?}");
    assert_ne!(report.files[0].status, FactStatus::ParseFailure);
    assert_eq!(
        report.files[0].sha256,
        format!("{:x}", Sha256::digest(bytes))
    );
    if report.files[0].status != FactStatus::AcceptedFacts {
        assert_baselines(&report, &trace);
    }
}

// Supplemental comparison for already valid source, not an independent oracle.
fn assert_text_control(bytes: &[u8], domain: ByteSourceDomain) {
    let sources = [source(bytes)];
    let (byte, outcomes, byte_trace) = bytes_with_trace(&sources);
    let mut text_trace = Vec::new();
    let text = extract_impl(
        &sources,
        |_| false,
        SemanticLimits::default(),
        Some(&mut text_trace),
    )
    .unwrap();
    assert_eq!(byte.files[0].status, FactStatus::AcceptedFacts);
    assert_eq!(text.files[0].status, FactStatus::AcceptedFacts);
    assert_eq!(byte.files[0].failure, None);
    assert_eq!(byte.files[0].failure_line, None);
    assert_eq!(byte.facts, text.facts);
    assert_eq!(byte.diagnostics, text.diagnostics);
    assert_eq!(byte_trace, text_trace);
    assert_eq!(byte.files[0].type_ignores, text.files[0].type_ignores);
    assert_eq!(byte.files[0].sha256, format!("{:x}", Sha256::digest(bytes)));
    assert!(byte
        .facts
        .iter()
        .any(|fact| { fact.kind == "binding_invalidation" && fact.value == r#"{"target":"x"}"# }));
    parsed_once(&outcomes[0], domain);
}

#[test]
fn f3d1_minimal_attached_assignment_certifies_without_ast_consumption() {
    let bytes = b"x=1 # type: \xff";
    assert_certificate(bytes);
    let sources = [source(bytes)];
    let mut outcomes = Vec::new();
    let report = byte_facts::run_context(
        &sources,
        Limits::default(),
        &mut Cancellation {
            expired: false,
            check: |_| false,
        },
        &mut |_, _, _, _, _| panic!("negative certificate reached AST consumer"),
        &mut outcomes,
    )
    .unwrap();
    parsed_once(&outcomes[0], OriginalBytes);
    assert_eq!(report.files[0].admission, Admission::InvalidSource);
    assert_eq!(report.files[0].syntax, RuffSyntax::AcceptedByRuff);
    assert_eq!(report.files[0].failure.unwrap().line, 0);
}

#[test]
fn f3d1_seven_strictly_malformed_utf8_payload_families() {
    for payload in [
        b"\x80".as_slice(),
        b"\xff",
        b"\xc0\xaf",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe2\x82",
        b"\xe2(\xa1",
    ] {
        assert!(std::str::from_utf8(payload).is_err());
        assert_certificate(&[b"x=1 # type: ".as_slice(), payload].concat());
    }
}

#[test]
fn f3d1_space_tab_gaps_and_payload_positions_are_admitted() {
    for bytes in [
        b"x=1#type:\xff".as_slice(),
        b"x \t=\t 1 \t#\t type:\t \xff",
        b"x=1 # type: T[\xff] \t",
        b"x=1 # type: # opaque \xff # still payload",
        b"x=1 # type: \xc3\xa9\xff",
    ] {
        assert_certificate(bytes);
    }
}

#[test]
fn f3d1_exact_eof_and_universal_newline_tails_keep_helper_line_zero() {
    for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        assert_certificate(&[b"x=1 # type: \xff".as_slice(), tail].concat());
    }
    for tail in [b"\n\n".as_slice(), b"\r\r", b"\r\n\n", b"\n ", b"\r\n\t"] {
        assert_uncertified(&[b"x=1 # type: \xff".as_slice(), tail].concat());
    }
}

#[test]
fn f3d1_ascii_names_and_soft_keyword_targets_are_names() {
    for name in [
        "x",
        "_",
        "_a9",
        "A_Z09",
        "__debug__",
        "match",
        "case",
        "type",
    ] {
        assert_certificate(&[name.as_bytes(), b"=1 # type: \xff"].concat());
    }
    for bytes in [
        b"True=1 # type: \xff".as_slice(),
        b"if=1 # type: \xff",
        b"9x=1 # type: \xff",
        b"\xc3\xa9=1 # type: \xff",
        b"x.y=1 # type: \xff",
        b"x[0]=1 # type: \xff",
    ] {
        assert_uncertified(bytes);
    }
}

#[test]
fn f3d1_one_through_sixty_four_decimal_digits_and_all_zero_forms() {
    for digits in [1, 2, 63, 64] {
        for digit in ["0", "1", "9"] {
            let bytes = [
                b"x=".as_slice(),
                digit.repeat(digits).as_bytes(),
                b" # type: \xff",
            ]
            .concat();
            assert_certificate(&bytes);
        }
    }
}

#[test]
fn f3d1_integer_bounds_and_non_decimal_spellings_do_not_expand_domain() {
    assert_certificate(b"x=+1 # type: \xff");
    assert_certificate(b"x=-1 # type: \xff");
    for literal in [
        "1".repeat(65),
        "0".repeat(65),
        "01".into(),
        "0001".into(),
        "1_0".into(),
        "0x1".into(),
        "0o1".into(),
        "0b1".into(),
        "1.0".into(),
        "1e0".into(),
        "1j".into(),
    ] {
        assert_uncertified(&[b"x=".as_slice(), literal.as_bytes(), b" # type: \xff"].concat());
    }
}

#[test]
fn f3d1_valid_utf8_types_and_malformed_ordinary_comments_keep_bindings() {
    for bytes in [
        b"x=1 # type: T".as_slice(),
        b"x=1 # type: \xc3\xa9\n",
        b"x=1 # type: \xef\xbf\xbd\n",
    ] {
        assert_text_control(bytes, OriginalBytes);
    }
    for bytes in [b"x=1 #\xff".as_slice(), b"x=1 #\x0ctype: \xff\n"] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(report.files[0].failure, None);
        parsed_once(&outcomes[0], OriginalBytes);
        assert!(report.facts.iter().any(|fact| {
            fact.kind == "binding_invalidation" && fact.value == r#"{"target":"x"}"#
        }));
        assert!(!trace.is_empty());
    }
}

#[test]
fn f3d1_ignore_boundary_matches_the_existing_raw_classifier() {
    assert_certificate(b"x=1 # type: ignore\xff");
    assert_certificate(b"x=1 # type: ignoreZ\xff");
    for bytes in [
        b"x=1 # type: ignore[\xff]".as_slice(),
        b"x=1 # type: ignore_\xff",
        b"x=1 # type: ignore \xff",
        b"x=1 # type: ignore\t\xff",
    ] {
        let mut parser_check = || false;
        let owner = ruff_python_parser::byte::parse_module_checked(
            bytes,
            options(),
            ruff_python_parser::byte::ByteParseLimits::default(),
            &mut parser_check,
        )
        .unwrap();
        assert_eq!(
            super::super::byte_type_comment_failure::inspect(
                &owner,
                OriginalBytes,
                &mut |_| Ok(()),
                &mut || false,
            )
            .unwrap(),
            None
        );
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        let file = &report.files[0];
        assert_eq!(file.status, FactStatus::ParseFailure);
        assert_eq!(
            file.failure,
            Some(failures::Failure {
                exception: failures::Exception::UnicodeDecodeError,
                line: 0,
            })
        );
        assert_eq!(file.failure_line, Some(0));
        assert_eq!(
            file.reason,
            Some("malformed UTF-8 attached assignment type-ignore tag")
        );
        assert_eq!(file.sha256, format!("{:x}", Sha256::digest(bytes)));
        assert_eq!(
            (
                file.nodes,
                file.edges,
                file.compatibility_nodes,
                file.type_ignores
            ),
            (0, 0, 0, 0)
        );
        parsed_once(&outcomes[0], OriginalBytes);
        assert_baselines(&report, &trace);
        let mut callback_outcomes = Vec::new();
        let root = byte_facts::run_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |_| false,
            },
            &mut |_, _, _, _, _| panic!("D3 certificate reached AST consumer"),
            &mut callback_outcomes,
        )
        .unwrap();
        assert_eq!(root.files[0].admission, Admission::InvalidSource);
        assert_eq!(root.files[0].syntax, RuffSyntax::AcceptedByRuff);
        assert_eq!(root.files[0].failure, file.failure);
        assert_eq!(root.files[0].failure_reason, file.reason);
        assert_eq!(root.files[0].sha256, file.sha256);
        parsed_once(&callback_outcomes[0], OriginalBytes);
    }
    assert_text_control(b"x=1 # type: ignore[unit]\n", OriginalBytes);
}

#[test]
fn f3d1_attachment_and_expression_near_misses_remain_uncertified() {
    for bytes in [
        b"# type: \xff".as_slice(),
        b"pass # type: \xff",
        b"1 # type: \xff",
        b"x # type: \xff",
        b"x=y=1 # type: \xff",
        b"x: T=1 # type: \xff",
        b"x,y=1 # type: \xff",
        b"x=(1) # type: \xff",
        b"x=call() # type: \xff",
        b"x=1+1 # type: \xff",
        b"x=1; y=2 # type: \xff",
        b"x=1; # type: \xff",
        b"x=(\n1) # type: \xff",
        b"x=\\\n1 # type: \xff",
    ] {
        assert_uncertified(bytes);
    }
}

#[test]
fn f3d1_fstring_type_and_ignore_exclusions_preserve_opaque_debug_comments() {
    for (bytes, status, line) in [
        (
            b"sink(f'{x # type: \xff\n}')".as_slice(),
            FactStatus::UnsupportedSyntax,
            None,
        ),
        (
            b"sink(f'{x # type: ignore[\xff]\n}')".as_slice(),
            FactStatus::UnsupportedSyntax,
            None,
        ),
        (
            b"sink(f'{x # type: T\n}')".as_slice(),
            FactStatus::SyntaxError,
            Some(1),
        ),
    ] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, status);
        assert_eq!(report.files[0].failure_line, line);
        assert_eq!(report.files[0].failure, None);
        parsed_once(&outcomes[0], OriginalBytes);
        assert_baselines(&report, &trace);
    }
    for bytes in [
        b"sink(f'{call() #\xff\n=}')\n".as_slice(),
        b"sink(f'{call() # type: ignore[unit]\n}')\n",
    ] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(report.files[0].failure, None);
        parsed_once(&outcomes[0], OriginalBytes);
        assert!(!trace.is_empty());
    }
}

#[test]
fn f3d1_bom_and_utf8_cookie_history_are_explicitly_outside_certificate() {
    for bytes in [
        b"\xef\xbb\xbfx=1 # type: \xff".as_slice(),
        b"# coding: utf-8\nx=1 # type: \xff",
    ] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::UnsupportedSyntax);
        assert_eq!(report.files[0].failure, None);
        parsed_once(&outcomes[0], OriginalBytes);
        assert_baselines(&report, &trace);
    }
    super::byte_utf8_initialization_tests::assert_initialization_failure(
        b"# coding: u8\nx=1 # type: \xff",
    );
}

#[test]
fn f3d1_decoded_codecs_keep_normal_facts_and_decode_errors_stay_uncertified() {
    for bytes in [
        b"# coding: latin-1\nx=1 # type: \xff\n".as_slice(),
        b"# coding: cp1252\nx=1 # type: \x80\n",
    ] {
        assert_text_control(bytes, DecodedUtf8);
    }
    for bytes in [
        b"# coding: ascii\nx=1 # type: \xff\n".as_slice(),
        b"# coding: cp1252\nx=1 # type: \x81\n",
    ] {
        let mut check = || false;
        let owner = ruff_python_parser::byte::parse_module_checked(
            bytes,
            options(),
            ruff_python_parser::byte::ByteParseLimits::default(),
            &mut check,
        )
        .unwrap();
        assert_eq!(
            super::super::byte_type_comment_failure::inspect(
                &owner,
                OriginalBytes,
                &mut |_| Ok(()),
                &mut || false,
            )
            .unwrap(),
            None
        );
        super::byte_utf8_initialization_tests::assert_source_initialization_failure(
            bytes,
            source::CODEC_DECODE,
        );
    }
}

#[test]
fn f3d1_nul_and_invalid_code_bytes_keep_preexisting_failure_paths() {
    for bytes in [
        b"x=1 # type: \xff\0".as_slice(),
        b"x\0=1 # type: \xff",
        b"\0x=1 # type: \xff",
    ] {
        let mut check = || false;
        if let Ok(owner) = ruff_python_parser::byte::parse_module_checked(
            bytes,
            options(),
            ruff_python_parser::byte::ByteParseLimits::default(),
            &mut check,
        ) {
            assert_eq!(
                super::super::byte_type_comment_failure::inspect(
                    &owner,
                    OriginalBytes,
                    &mut |_| Ok(()),
                    &mut || false,
                )
                .unwrap(),
                None
            );
        }
        super::byte_utf8_initialization_tests::assert_source_initialization_failure(
            bytes,
            source::NULL_BYTE,
        );
    }
    let sources = [source(b"x=\xff # type: \xff")];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].status, FactStatus::SyntaxError);
    assert_eq!(report.files[0].failure, None);
    assert!(matches!(
        outcomes[0],
        ByteOutcome::Failed {
            domain: OriginalBytes,
            error: byte_facts::ByteInputFailure::Input(ByteLexFailure::Source(_)),
        }
    ));
    assert_baselines(&report, &trace);
}

#[test]
fn f3d1_full_raw_coverage_excludes_prefixes_extra_lines_and_mixed_syntax() {
    for bytes in [
        b"\nx=1 # type: \xff".as_slice(),
        b" x=1 # type: \xff",
        b"\tx=1 # type: \xff",
        b"\x0cx=1 # type: \xff",
        b"x\x0c=1 # type: \xff",
        b"x=1\x0c# type: \xff",
        b"# opaque\nx=1 # type: \xff",
        b"#\xff\nx=1 # type: \xff",
        b"x=1 # type: \xff\n# opaque",
        b"x=1 # type: \xff\n# type: \xff",
        b"x=1 # type: \xff\nafter()",
    ] {
        assert_uncertified(bytes);
    }
    for bytes in [
        b"x=) # type: \xff".as_slice(),
        b"x=)\ny=1 # type: \xff",
        b"x=1 # type: \xff\nx=)",
        b"x=1 # type: ignore[\xff]\nx=)",
    ] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].failure, None);
        assert_eq!(report.files[0].status, FactStatus::SyntaxError);
        assert!(matches!(outcomes[0], ByteOutcome::Rejected { .. }));
        assert_baselines(&report, &trace);
    }
}

#[test]
fn f3d1_certified_and_invalid_siblings_preserve_good_metadata_in_both_orders() {
    for reverse in [false, true] {
        let mut good = source(b"@api.get('/kept')\ndef good(): body()\n");
        good.path = "good.py".into();
        good.module = "good".into();
        let mut bad = source(b"x=1 # type: \xff");
        bad.path = "bad.py".into();
        bad.module = "bad".into();
        let mut invalid = source(b"x=)\n");
        invalid.path = "invalid.py".into();
        invalid.module = "invalid".into();
        let mut sources = [good, bad, invalid];
        if reverse {
            sources.reverse();
        }
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        let good = sources
            .iter()
            .find(|input| input.path == "good.py")
            .unwrap();
        let (single, _, single_trace) = bytes_with_trace(std::slice::from_ref(good));
        let good_facts: Vec<_> = report
            .facts
            .iter()
            .filter(|fact| fact.path == "good.py")
            .cloned()
            .collect();
        assert_eq!(good_facts, single.facts);
        assert_eq!(report.diagnostics, single.diagnostics);
        assert_eq!(trace, single_trace);
        for (index, file) in report.files.iter().enumerate() {
            assert_eq!(
                file.sha256,
                format!("{:x}", Sha256::digest(&sources[index].bytes))
            );
            match file.path {
                "good.py" => assert_eq!(file.status, FactStatus::AcceptedFacts),
                "bad.py" => {
                    assert_eq!(file.status, FactStatus::ParseFailure);
                    assert_eq!(
                        file.failure.unwrap().exception,
                        failures::Exception::UnicodeDecodeError
                    );
                    assert_eq!(file.failure_line, Some(0));
                    parsed_once(&outcomes[index], OriginalBytes);
                }
                "invalid.py" => {
                    assert_eq!(file.status, FactStatus::SyntaxError);
                    assert_eq!(file.failure, None);
                }
                _ => unreachable!(),
            }
            if file.path != "good.py" {
                let facts: Vec<_> = report
                    .facts
                    .iter()
                    .filter(|fact| fact.path == file.path)
                    .cloned()
                    .collect();
                assert_eq!(facts, [module_fact(file.path, file.module)]);
                assert_eq!(file.nodes, 0);
                assert_eq!(file.edges, 0);
                assert_eq!(file.compatibility_nodes, 0);
            }
        }
    }
}

#[test]
fn f3d1_report_redacts_payload_and_preserves_text_lane_policy() {
    let mut reason = None;
    for bytes in [
        b"x=1 # type: SECRET_ONE\xff".as_slice(),
        b"x=1 # type: \xffSECRET_TWO_LONGER",
    ] {
        let sources = [source(bytes)];
        let (report, _, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::ParseFailure);
        let current = report.files[0].reason.unwrap();
        if let Some(previous) = reason {
            assert_eq!(current, previous);
        }
        reason = Some(current);
        let serialized = serde_json::to_string(&report).unwrap();
        assert!(!serialized.contains("SECRET"));
        assert!(!serialized.contains("position"));
        assert!(!serialized.contains("offset"));
        assert!(!serialized.contains("0xff"));
        assert_baselines(&report, &trace);
        assert_eq!(
            report.files[0].failure.unwrap().message(),
            "UnicodeDecodeError at line 0; source not analyzed"
        );
        let text = extract_fact_candidates(&sources).unwrap();
        assert_eq!(text.identity.policy, "python-ruff-private-facts-7");
        assert_ne!(text.files[0].status, FactStatus::AcceptedFacts);
        assert_ne!(text.identity.sha256, report.identity.sha256);
    }
}

#[test]
fn f3d1_each_compatibility_tick_and_finalization_latch_cancellation() {
    let mut negative = b"x=-\t1 # type: ".to_vec();
    negative.extend_from_slice(&[b'T'; 600]);
    negative.push(0xff);
    let mut sources = [
        source(b"@api.get(unknown)\ndef good(): body()\n"),
        source(&negative),
    ];
    sources[1].path = "second.py".into();
    sources[1].module = "second".into();
    let mut drops = 0;
    let mut ticks = 0;
    let mut outcomes = Vec::new();
    let control = extract_lane(
        &sources,
        |at| {
            if drops == 1 && at == Checkpoint::Compatibility {
                ticks += 1;
            }
            if at == Checkpoint::PostDrop {
                drops += 1;
            }
            false
        },
        SemanticLimits::default(),
        FactLane::Bytes,
        &mut outcomes,
        None,
    )
    .unwrap();
    assert_eq!(control.files[1].status, FactStatus::ParseFailure);
    assert!(!control.diagnostics.is_empty());
    assert!(
        (1..=4096).contains(&ticks),
        "unbounded cancellation sweep: {ticks}"
    );
    for (point, ordinal) in (1..=ticks)
        .map(|ordinal| (Checkpoint::Compatibility, ordinal))
        .chain([(Checkpoint::PostDrop, 1), (Checkpoint::Final, 1)])
    {
        let mut drops = 0;
        let mut seen = 0;
        let mut fired = false;
        let mut outcomes = Vec::new();
        let mut trace = Vec::new();
        let report = extract_lane(
            &sources,
            |at| {
                let eligible = drops >= 1 && at == point;
                if at == Checkpoint::PostDrop {
                    drops += 1;
                }
                if eligible {
                    seen += 1;
                }
                let expire = !fired && eligible && seen == ordinal;
                fired |= expire;
                expire
            },
            SemanticLimits::default(),
            FactLane::Bytes,
            &mut outcomes,
            Some(&mut trace),
        )
        .unwrap();
        assert!(fired, "{point:?} tick {ordinal}");
        assert_baselines(&report, &trace);
        for (file, input) in report.files.iter().zip(&sources) {
            assert_eq!(file.status, FactStatus::ResourceLimit);
            assert_eq!(file.failure, None);
            assert_eq!(file.failure_line, None);
            assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&input.bytes)));
        }
    }
}

#[test]
fn f3d1_compatibility_budget_failures_cannot_publish_a_certificate() {
    use super::super::byte_type_comment_failure::inspect;
    use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};

    let bytes = [b"x=+\t1 # type: ".as_slice(), &[b'T'; 600], b"\xff"].concat();
    let bytes = bytes.as_slice();
    let mut parser_check = || false;
    let owner = parse_module_checked(
        bytes,
        options(),
        ByteParseLimits::default(),
        &mut parser_check,
    )
    .unwrap();
    let mut charges = 0;
    let denied = inspect(
        &owner,
        OriginalBytes,
        &mut |_| {
            charges += 1;
            Err(failures::Error::ResourceLimit)
        },
        &mut || false,
    );
    assert_eq!(denied, Err(failures::Error::ResourceLimit));
    assert_eq!(charges, 1);
    let mut accepted_charges = Vec::new();
    assert!(inspect(
        &owner,
        OriginalBytes,
        &mut |charge| {
            accepted_charges.push(charge);
            Ok(())
        },
        &mut || false,
    )
    .unwrap()
    .is_some());
    assert_eq!(
        accepted_charges,
        [
            bytes.len()
                + std::mem::size_of::<
                    super::super::byte_type_comment_failure::SimpleAssignmentComment<'_, '_, '_>,
                >(),
            // The private Proof contains exactly one accepted-owner reference.
            std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>(),
        ]
    );
    for stop in 1..=accepted_charges.len() {
        let mut seen = 0;
        let mut ticks = 0;
        assert_eq!(
            inspect(
                &owner,
                OriginalBytes,
                &mut |_| {
                    seen += 1;
                    if seen == stop {
                        Err(failures::Error::ResourceLimit)
                    } else {
                        Ok(())
                    }
                },
                &mut || {
                    ticks += 1;
                    false
                },
            ),
            Err(failures::Error::ResourceLimit)
        );
        assert_eq!(seen, stop);
        if stop == 1 {
            assert!(ticks <= 2, "source scan began before precharge");
        }
    }
    let transformed = inspect(
        &owner,
        DecodedUtf8,
        &mut |_| panic!("transformed source must not enter certificate scan"),
        &mut || false,
    )
    .unwrap();
    assert_eq!(transformed, None);
    let mut ticks = 0;
    assert!(inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || {
        ticks += 1;
        false
    })
    .unwrap()
    .is_some());
    assert!((1..=4096).contains(&ticks));
    // Includes the final prepublication checkpoint, without requesting an AST.
    for stop in 1..=ticks {
        let mut seen = 0;
        assert_eq!(
            inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || {
                seen += 1;
                seen == stop
            }),
            Err(failures::Error::Cancelled)
        );
    }
    let sources = [source(bytes)];
    for compatibility_working in [0, bytes.len()] {
        let mut outcomes = Vec::new();
        let report = byte_facts::run_context(
            &sources,
            Limits {
                compatibility_working,
                ..Limits::default()
            },
            &mut Cancellation {
                expired: false,
                check: |_| false,
            },
            &mut |_, _, _, _, _| panic!("resource failure reached metadata consumer"),
            &mut outcomes,
        )
        .unwrap();
        assert_eq!(report.files[0].admission, Admission::ResourceLimit);
        assert_eq!(report.files[0].failure, None);
        if compatibility_working == 0 {
            assert!(matches!(outcomes[0], ByteOutcome::NotParsed(_)));
        } else {
            parsed_once(&outcomes[0], OriginalBytes);
        }
    }
}

#[test]
fn f3d1_negative_certificate_source_reservation_is_not_refunded() {
    let first = b"x=1 # type: \xff";
    let mut sources = [source(first), source(b"after()\n")];
    sources[1].path = "second.py".into();
    sources[1].module = "second".into();
    let mut outcomes = Vec::new();
    let report = byte_facts::run_context_with_source_limits(
        &sources,
        Limits::default(),
        &mut Cancellation {
            expired: false,
            check: |_| false,
        },
        &mut |_, _, _, _, _| panic!("certified or source-limited file reached consumer"),
        &mut outcomes,
        byte_facts::ByteSourceLimits {
            file_bytes: 128,
            total_bytes: first.len(),
        },
    )
    .unwrap();
    parsed_once(&outcomes[0], OriginalBytes);
    assert_eq!(report.files[0].failure.unwrap().line, 0);
    assert!(matches!(
        outcomes[1],
        ByteOutcome::NotParsed("source resource limit")
    ));
    assert_eq!(report.files[1].admission, Admission::ResourceLimit);
    assert_eq!(report.files[1].syntax, RuffSyntax::NotParsed);
    assert_eq!(report.files[1].failure, None);
}

#[test]
fn f3d6_signed_type_comments_cross_names_gaps_digits_and_physical_tails() {
    for name in [
        "x",
        "_",
        "_a9",
        "A_Z09",
        "match",
        "case",
        "type",
        "__debug__",
        "coding",
    ] {
        for sign in [b"+".as_slice(), b"-"] {
            for gap in [b"".as_slice(), b" ", b"\t", b" \t "] {
                for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
                    assert_certificate(
                        &[
                            name.as_bytes(),
                            gap,
                            b"=",
                            gap,
                            sign,
                            gap,
                            b"1",
                            gap,
                            b"#type:\xff",
                            tail,
                        ]
                        .concat(),
                    );
                }
            }
        }
    }
    for sign in [b"+".as_slice(), b"-"] {
        for length in [1, 2, 63, 64] {
            for digit in ["0", "1", "9"] {
                for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
                    assert_certificate(
                        &[
                            b"x=".as_slice(),
                            sign,
                            digit.repeat(length).as_bytes(),
                            b"#type:\xff",
                            tail,
                        ]
                        .concat(),
                    );
                }
            }
        }
    }
}

#[test]
fn f3d6_signed_type_comments_have_exact_six_token_ranges() {
    for (sign, kind) in [(b"+".as_slice(), TokenKind::Plus), (b"-", TokenKind::Minus)] {
        let line = [b"x \t=\t ".as_slice(), sign, b" \t12 \t#type:\xff"].concat();
        for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            let bytes = [line.as_slice(), tail].concat();
            let mut check = || false;
            let owner = ruff_python_parser::byte::parse_module_checked(
                &bytes,
                options(),
                ruff_python_parser::byte::ByteParseLimits::default(),
                &mut check,
            )
            .unwrap();
            assert_eq!(owner.tokens().len(), 6);
            for (token, (kind, start, end)) in owner.tokens().iter().zip([
                (TokenKind::Name, 0, 1),
                (TokenKind::Equal, 3, 4),
                (kind, 6, 7),
                (TokenKind::Int, 9, 11),
                (TokenKind::Comment, 13, line.len()),
                (TokenKind::Newline, line.len(), bytes.len()),
            ]) {
                assert_eq!(token.kind(), kind);
                assert_eq!(token.start().to_usize(), start);
                assert_eq!(token.end().to_usize(), end);
            }
            assert_eq!(owner.stats().parse_invocations, 1);
            assert_certificate(&bytes);
        }
    }
}

#[test]
fn f3d6_signed_type_comment_witness_is_structural_and_zero_copy() {
    use super::super::byte_type_comment_failure::{
        prove_simple_assignment_comment, SimpleAssignmentComment,
    };

    for sign in [b"+".as_slice(), b"-"] {
        for comment in [
            b"# ordinary".as_slice(),
            b"# ordinary\xff",
            b"#type:T",
            b"#type:\xff",
            b"#type:ignore[ok]",
            b"#type:ignore[\xff]",
        ] {
            let bytes = [b"x=".as_slice(), sign, b"\t1", comment, b"\r\n"].concat();
            let mut check = || false;
            let owner = ruff_python_parser::byte::parse_module_checked(
                &bytes,
                options(),
                ruff_python_parser::byte::ByteParseLimits::default(),
                &mut check,
            )
            .unwrap();
            let mut charges = Vec::new();
            let witness = prove_simple_assignment_comment(
                &owner,
                OriginalBytes,
                &mut |charge| {
                    charges.push(charge);
                    Ok(())
                },
                &mut || false,
            )
            .unwrap()
            .unwrap();
            assert!(std::ptr::eq(witness.owner(), &owner));
            assert!(std::ptr::eq(
                witness.owner().original_bytes(),
                bytes.as_slice()
            ));
            assert_eq!(witness.comment_range(), owner.tokens()[4].range());
            assert_eq!(witness.comment_range().start().to_usize(), 5);
            assert_eq!(witness.comment_range().end().to_usize(), 5 + comment.len());
            assert_eq!(
                charges,
                [bytes.len() + std::mem::size_of::<SimpleAssignmentComment<'_, '_, '_>>()]
            );
            assert!(prove_simple_assignment_comment(
                &owner,
                DecodedUtf8,
                &mut |_| panic!("foreign domain charged"),
                &mut || false,
            )
            .unwrap()
            .is_none());
            assert_eq!(owner.stats().parse_invocations, 1);
            if comment.starts_with(b"# ordinary") {
                let sources = [source(&bytes)];
                let (report, outcomes, trace) = bytes_with_trace(&sources);
                assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
                assert_eq!(report.files[0].failure, None);
                assert_eq!(report.files[0].type_ignores, 0);
                assert_eq!(
                    report.files[0].sha256,
                    format!("{:x}", Sha256::digest(&bytes))
                );
                assert!(report.facts.iter().any(|fact| {
                    fact.kind == "binding_invalidation" && fact.value == r#"{"target":"x"}"#
                }));
                assert!(!trace.is_empty());
                parsed_once(&outcomes[0], OriginalBytes);
            }
        }
    }
}

#[test]
fn f3d6_signed_actual_type_authority_does_not_merge_with_ignore() {
    for sign in [b"+".as_slice(), b"-"] {
        for payload in [b"ignore\xff".as_slice(), b"ignoreA\xff", b"\x0cT\xff"] {
            let bytes = [b"x=".as_slice(), sign, b"1#type:", payload].concat();
            assert_certificate(&bytes);
            let mut check = || false;
            let owner = ruff_python_parser::byte::parse_module_checked(
                &bytes,
                options(),
                ruff_python_parser::byte::ByteParseLimits::default(),
                &mut check,
            )
            .unwrap();
            assert_eq!(
                super::super::byte_type_ignore_failure::inspect_attached_assignment(
                    &owner,
                    OriginalBytes,
                    &mut |_| Ok(()),
                    &mut || false,
                )
                .unwrap(),
                None
            );
        }
        assert_text_control(
            &[b"x=".as_slice(), sign, b"1#type:T"].concat(),
            OriginalBytes,
        );
    }
}

#[test]
fn f3d6_signed_type_comment_operand_neighbors_stay_uncertified() {
    for sign in ["+", "-"] {
        assert_uncertified(&[b"x=(".as_slice(), sign.as_bytes(), b"1)#type:\xff"].concat());
        for operand in [
            "0".repeat(65),
            "1".repeat(65),
            "9".repeat(65),
            "01".into(),
            "0001".into(),
            "1_0".into(),
            "0x1".into(),
            "0o1".into(),
            "0b1".into(),
            "1.0".into(),
            "1e0".into(),
            "1j".into(),
            "+1".into(),
            "-1".into(),
            "(1)".into(),
            "1**2".into(),
            "1+2".into(),
        ] {
            assert_uncertified(
                &[
                    b"x=".as_slice(),
                    sign.as_bytes(),
                    operand.as_bytes(),
                    b"#type:\xff",
                ]
                .concat(),
            );
        }
    }
}

#[test]
fn f3d6_signed_type_comment_raw_coverage_and_sign_gaps_stay_strict() {
    for sign in [b"+".as_slice(), b"-"] {
        for gap in [b"\x0c".as_slice(), b"\xc2\xa0", b"\0", b"\n", b"\\\n"] {
            for bytes in [
                [b"x=".as_slice(), gap, sign, b"1#type:\xff"].concat(),
                [b"x=".as_slice(), sign, gap, b"1#type:\xff"].concat(),
                [b"x=".as_slice(), sign, b"1", gap, b"#type:\xff"].concat(),
                [b"x".as_slice(), gap, b"=", sign, b"1#type:\xff"].concat(),
            ] {
                if gap == b"\0" {
                    super::byte_utf8_initialization_tests::assert_source_initialization_failure(
                        &bytes,
                        source::NULL_BYTE,
                    );
                } else {
                    assert_uncertified(&bytes);
                }
            }
        }
        for prefix in [
            b" ".as_slice(),
            b"\t",
            b"\x0c",
            b"\xef\xbb\xbf",
            b"\0",
            b"\n",
            b"# ordinary\n",
        ] {
            let bytes = [prefix, b"x=", sign, b"1#type:\xff"].concat();
            if prefix == b"\0" {
                super::byte_utf8_initialization_tests::assert_source_initialization_failure(
                    &bytes,
                    source::NULL_BYTE,
                );
            } else {
                assert_uncertified(&bytes);
            }
        }
        for tail in [
            b"\0".as_slice(),
            b"\n\n",
            b"\r\r",
            b"\r\n\n",
            b"\n ",
            b"\r\n\t",
            b"\nafter()",
            b"\n# ordinary",
        ] {
            let bytes = [b"x=".as_slice(), sign, b"1#type:\xff", tail].concat();
            if tail == b"\0" {
                let mut check = || false;
                if let Ok(owner) = ruff_python_parser::byte::parse_module_checked(
                    &bytes,
                    options(),
                    ruff_python_parser::byte::ByteParseLimits::default(),
                    &mut check,
                ) {
                    assert_eq!(
                        super::super::byte_type_comment_failure::inspect(
                            &owner,
                            OriginalBytes,
                            &mut |_| Ok(()),
                            &mut || false,
                        )
                        .unwrap(),
                        None
                    );
                }
                super::byte_utf8_initialization_tests::assert_source_initialization_failure(
                    &bytes,
                    source::NULL_BYTE,
                );
            } else {
                assert_uncertified(&bytes);
            }
        }
        for name in [
            b"True".as_slice(),
            b"if",
            b"9x",
            b"\xc3\xa9",
            b"x.y",
            b"x[0]",
        ] {
            assert_uncertified(&[name, b"=", sign, b"1#type:\xff"].concat());
        }
    }
}
