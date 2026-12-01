//! F3d3's closed attached TYPE_IGNORE domain, not general failure precedence.
//! Independent helper comparisons live in python_parity/ruff_byte_attached_ignore_batch.rs;
//! retained D1/D2 comparisons live in ruff_byte_type_comment_batch.rs and
//! ruff_byte_type_ignore_batch.rs. Valid-source text controls below are only
//! supplemental comparisons, not independent oracles.
use super::super::byte_type_comment_failure::{self, MALFORMED_ATTACHED_ASSIGNMENT};
use super::super::byte_type_ignore_failure::{
    self, inspect_attached_assignment as inspect, MALFORMED_ATTACHED_ASSIGNMENT_IGNORE,
    MALFORMED_STANDALONE_IGNORE,
};
use super::*;
use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};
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

fn assert_certificate_reason(bytes: &[u8], reason: &'static str) {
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
    assert_eq!(file.reason, Some(reason));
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
    assert_eq!(root.files[0].failure_reason, Some(reason));
    parsed_once(&outcomes[0], OriginalBytes);
}

fn assert_certificate(bytes: &[u8]) {
    use byte_type_comment_failure::SimpleAssignmentComment;

    let mut parser_check = || false;
    let owner = parse_module_checked(
        bytes,
        options(),
        ByteParseLimits::default(),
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
    assert_certificate_reason(bytes, MALFORMED_ATTACHED_ASSIGNMENT_IGNORE);
}

fn direct(bytes: &[u8], domain: ByteSourceDomain) -> Option<failures::Failure> {
    let mut parser_check = || false;
    let owner = parse_module_checked(
        bytes,
        options(),
        ByteParseLimits::default(),
        &mut parser_check,
    )
    .unwrap();
    inspect(&owner, domain, &mut |_| Ok(()), &mut || false).unwrap()
}

// Only use for cases outside every known closed certificate family.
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
    let mut parser_check = || false;
    if let Ok(owner) = parse_module_checked(
        bytes,
        options(),
        ByteParseLimits::default(),
        &mut parser_check,
    ) {
        assert_eq!(
            inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false).unwrap(),
            None
        );
    }
}

#[test]
fn f3d3_minimal_attached_ignore_certifies_without_consuming_allocated_ast() {
    let bytes = b"x=1#type:ignore[\xff]";
    assert_certificate(bytes);
    let sources = [source(bytes)];
    let (candidate, _, _) = bytes_with_trace(&sources);
    assert_eq!(
        candidate.identity.policy,
        "python-ruff-private-byte-facts-21"
    );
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
    assert_eq!(report.files[0].admission, Admission::InvalidSource);
    assert_eq!(report.files[0].syntax, RuffSyntax::AcceptedByRuff);
    assert_eq!(report.files[0].diagnostic, Some(Diagnostic::SourceSyntax));
    assert_eq!(
        report.files[0].failure_reason,
        Some(MALFORMED_ATTACHED_ASSIGNMENT_IGNORE)
    );
    // Stored TypeIgnore lineno 1 is not an exception lineno.
    assert_eq!(report.files[0].failure.unwrap().line, 0);
    parsed_once(&outcomes[0], OriginalBytes);
}

#[test]
fn f3d3_seven_invalid_utf8_sequences_cross_all_four_physical_tails() {
    for tag in [
        b"\x80".as_slice(),
        b"\xff",
        b"\xc0\xaf",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe2\x82",
        b"\xe2(\xa1",
    ] {
        assert!(std::str::from_utf8(tag).is_err());
        for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            assert_certificate(&[b"x=1#type:ignore[".as_slice(), tag, b"]", tail].concat());
        }
    }
}

#[test]
fn f3d3_space_tab_gaps_raw_tag_boundaries_and_unclosed_brackets_are_opaque() {
    for gap in [b"".as_slice(), b" ", b"\t", b" \t "] {
        for tag in [
            b"[\xff".as_slice(),
            b"_\xff",
            b" \xff",
            b"\t\xff",
            b"#\xff",
            b":\xff",
            b"=\xff",
            b"[coding:latin1 \xff",
            b"[coding=ascii \xff]",
        ] {
            let bytes = [
                b"x", gap, b"=", gap, b"1", gap, b"#", gap, b"type:", gap, b"ignore", tag,
            ]
            .concat();
            assert_certificate(&bytes);
            let comment_start = 3 + 3 * gap.len();
            let raw = type_comments::raw_comment_payload(
                &bytes,
                TextRange::new((comment_start as u32).into(), (bytes.len() as u32).into()),
                &mut || Ok::<(), ()>(()),
            )
            .unwrap()
            .unwrap();
            assert!(raw.ignore);
            let start = raw.payload.start().to_usize();
            let tag_start = start.checked_add(6).unwrap();
            assert_eq!(&bytes[start..tag_start], b"ignore");
            assert_eq!(&bytes[tag_start..raw.payload.end().to_usize()], tag);
        }
    }
}

#[test]
fn f3d3_ascii_soft_keywords_debug_and_coding_targets_are_allowed() {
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
        assert_certificate(&[name.as_bytes(), b"=1#type:ignore[\xff]"].concat());
    }
}

#[test]
fn f3d3_one_to_sixty_four_decimal_digits_and_all_zero_literals_are_allowed() {
    for length in [1, 2, 63, 64] {
        for digit in ["0", "1", "9"] {
            assert_certificate(
                &[
                    b"x=".as_slice(),
                    digit.repeat(length).as_bytes(),
                    b"#type:ignore[\xff]",
                ]
                .concat(),
            );
        }
    }
}

#[test]
fn f3d3_long_or_non_decimal_integer_forms_do_not_acquire_authority() {
    assert_certificate(b"x=+1#type:ignore[\xff]");
    assert_certificate(b"x=-1#type:ignore[\xff]");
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
        assert_uncertified(&[b"x=".as_slice(), literal.as_bytes(), b"#type:ignore[\xff]"].concat());
    }
}

#[test]
fn f3d3_exact_five_recorded_tokens_include_real_or_synthetic_newline_not_eof() {
    let line = b"x \t=\t 1 \t#type:ignore[\xff]";
    for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        let bytes = [line.as_slice(), tail].concat();
        let mut parser_check = || false;
        let owner = parse_module_checked(
            &bytes,
            options(),
            ByteParseLimits::default(),
            &mut parser_check,
        )
        .unwrap();
        let tokens = owner.tokens();
        assert_eq!(tokens.len(), 5);
        for (token, (kind, start, end)) in tokens.iter().zip([
            (TokenKind::Name, 0, 1),
            (TokenKind::Equal, 3, 4),
            (TokenKind::Int, 6, 7),
            (TokenKind::Comment, 9, line.len()),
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

#[test]
fn f3d3_shared_witness_pairs_owner_and_comment_without_classification_authority() {
    use byte_type_comment_failure::{prove_simple_assignment_comment, SimpleAssignmentComment};

    for comment in [
        b"# ordinary".as_slice(),
        b"# ordinary \xff",
        b"#type: T",
        b"#type:\xff",
        b"#type:ignore[valid]",
        b"#type:ignore[\xff]",
    ] {
        let bytes = [b"x=1".as_slice(), comment, b"\r\n"].concat();
        let mut parser_check = || false;
        let owner = parse_module_checked(
            &bytes,
            options(),
            ByteParseLimits::default(),
            &mut parser_check,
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
        assert_eq!(witness.comment_range(), owner.tokens()[3].range());
        let range = witness.comment_range();
        assert_eq!(range.start().to_usize(), 3);
        assert_eq!(range.end().to_usize(), 3 + comment.len());
        assert_eq!(
            &witness.owner().original_bytes()[range.start().to_usize()..range.end().to_usize()],
            comment
        );
        assert_eq!(
            charges,
            [bytes.len() + std::mem::size_of::<SimpleAssignmentComment<'_, '_, '_>>()]
        );
        assert!(prove_simple_assignment_comment(
            &owner,
            DecodedUtf8,
            &mut |_| panic!("foreign-domain witness charged"),
            &mut || false,
        )
        .unwrap()
        .is_none());
        assert_eq!(owner.stats().parse_invocations, 1);
    }
    // Static review: fields are private; getters take no foreign source argument.
    // This structural witness has no failure converter. Only the consumers own
    // certificate authority, separately from TYPE/IGNORE or UTF-8 classification.
}

#[test]
fn f3d3_hard_keywords_unicode_and_target_punctuation_stay_outside() {
    for bytes in [
        b"True=1#type:ignore[\xff]".as_slice(),
        b"if=1#type:ignore[\xff]",
        b"9x=1#type:ignore[\xff]",
        b"\xc3\xa9=1#type:ignore[\xff]",
        b"x.y=1#type:ignore[\xff]",
        b"x[0]=1#type:ignore[\xff]",
    ] {
        assert_uncertified(bytes);
    }
    let sources = [source(b"\xff=1#type:ignore[\xff]")];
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
fn f3d3_code_before_comment_blocks_cookies_without_d2_colon_equal_ban() {
    for tag in [
        b"[coding:latin1 \xff]".as_slice(),
        b"[coding=ascii \xff]",
        b"[:\xff]",
        b"[=\xff]",
    ] {
        let attached = [b"coding=1#type:ignore".as_slice(), tag].concat();
        assert_certificate(&attached);
        let standalone = [b"#type:ignore".as_slice(), tag].concat();
        let mut parser_check = || false;
        let owner = parse_module_checked(
            &standalone,
            options(),
            ByteParseLimits::default(),
            &mut parser_check,
        )
        .unwrap();
        assert_eq!(
            byte_type_ignore_failure::inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || {
                false
            })
            .unwrap(),
            None
        );
        assert_eq!(
            inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false).unwrap(),
            None
        );
    }
    let sources = [source(b"#type:ignore[coding:latin1 \xff]")];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
    assert_eq!(report.files[0].failure, None);
    assert_eq!(report.files[0].type_ignores, 1);
    parsed_once(&outcomes[0], DecodedUtf8);
    assert_baselines(&report, &trace);
    let sources = [source(b"#type:ignore[coding:utf-8 \xff]")];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].status, FactStatus::UnsupportedSyntax);
    assert_eq!(report.files[0].failure, None);
    parsed_once(&outcomes[0], OriginalBytes);
    assert_baselines(&report, &trace);
}

#[test]
fn f3d3_actual_payload_and_standalone_ignore_keep_separate_failure_authorities() {
    for payload in [b"ignore\xff".as_slice(), b"ignoreA\xff", b"ignore0\xff"] {
        let bytes = [b"x=1#type:".as_slice(), payload].concat();
        assert_eq!(direct(&bytes, OriginalBytes), None);
        assert_certificate_reason(&bytes, MALFORMED_ATTACHED_ASSIGNMENT);
    }
    let bytes = b"#type:ignore[\xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
    assert_certificate_reason(bytes, MALFORMED_STANDALONE_IGNORE);
    let bytes = b"x=1#type:ignore_\xff";
    let mut parser_check = || false;
    let owner = parse_module_checked(
        bytes,
        options(),
        ByteParseLimits::default(),
        &mut parser_check,
    )
    .unwrap();
    assert_eq!(
        byte_type_comment_failure::inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false)
            .unwrap(),
        None
    );
    assert_eq!(
        byte_type_ignore_failure::inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false)
            .unwrap(),
        None
    );
    assert_certificate(bytes);
}

#[test]
fn f3d3_extra_statements_expression_shapes_and_fstrings_are_not_closed_assignments() {
    // Known D4 family, never a direct D3 assignment certificate.
    let bytes = b"pass #type:ignore[\xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
    assert_certificate_reason(bytes, "malformed UTF-8 attached pass type-ignore tag");
    for bytes in [
        b"1 #type:ignore[\xff]".as_slice(),
        b"x=y=1#type:ignore[\xff]",
        b"x: T=1#type:ignore[\xff]",
        b"x,y=1#type:ignore[\xff]",
        b"x=(1)#type:ignore[\xff]",
        b"x=call()#type:ignore[\xff]",
        b"x=1+1#type:ignore[\xff]",
        b"x=1; y=2#type:ignore[\xff]",
        b"x=1;#type:ignore[\xff]",
        b"x=(\n1)#type:ignore[\xff]",
        b"x=\\\n1#type:ignore[\xff]",
        b"sink(f'{x #type:ignore[\xff]\n}')",
    ] {
        assert_uncertified(bytes);
    }
    for other in [b"after()".as_slice(), b"x=)"] {
        for bytes in [
            [b"x=1#type:ignore[\xff]\n".as_slice(), other].concat(),
            [other, b"\nx=1#type:ignore[\xff]"].concat(),
        ] {
            assert_uncertified(&bytes);
        }
    }
}

#[test]
fn f3d3_full_raw_coverage_excludes_bom_indentation_extra_comments_and_lines() {
    for bytes in [
        b"\xef\xbb\xbfx=1#type:ignore[\xff]".as_slice(),
        b" x=1#type:ignore[\xff]",
        b"\tx=1#type:ignore[\xff]",
        b"\x0cx=1#type:ignore[\xff]",
        b"x\x0c=1#type:ignore[\xff]",
        b"x=1\x0c#type:ignore[\xff]",
        b"x\xc2\xa0=1#type:ignore[\xff]",
        b"x=1\xc2\xa0#type:ignore[\xff]",
        b"\nx=1#type:ignore[\xff]",
        b"# ordinary\nx=1#type:ignore[\xff]",
        b"#\xff\nx=1#type:ignore[\xff]",
        b"#coding:utf-8\nx=1#type:ignore[\xff]",
        b"x=1#type:ignore[\xff]\n# ordinary",
        b"x=1#type:ignore[\xff]\n#type:ignore[\xff]",
        b"x=1#type:ignore[\xff]\n\n",
        b"x=1#type:ignore[\xff]\r\r",
        b"x=1#type:ignore[\xff]\r\n\n",
        b"x=1#type:ignore[\xff]\n ",
        b"x=1#type:ignore[\xff]\r\n\t",
    ] {
        assert_uncertified(bytes);
    }
}

#[test]
fn f3d3_nul_and_invalid_rhs_bytes_keep_existing_source_failures() {
    for bytes in [
        b"x=1#type:ignore[\xff\0]".as_slice(),
        b"\0x=1#type:ignore[\xff]",
        b"x\0=1#type:ignore[\xff]",
        b"x=1#type:ignore[\xff]\n\0",
    ] {
        let mut check = || false;
        if let Ok(owner) =
            parse_module_checked(bytes, options(), ByteParseLimits::default(), &mut check)
        {
            assert_eq!(
                inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false).unwrap(),
                None
            );
        }
        super::byte_utf8_initialization_tests::assert_source_initialization_failure(
            bytes,
            source::NULL_BYTE,
        );
    }
    let sources = [source(b"x=\xff#type:ignore[\xff]")];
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
fn f3d3_valid_types_and_ignore_tags_preserve_complete_facts_and_raw_replay() {
    for bytes in [
        b"x=1#type:T".as_slice(),
        b"x=1#type:\xc3\xa9\n",
        b"x=1#type:ignore",
        b"x=1#type:ignore[unit]\r\n",
        b"x=1#type:ignore_\xc3\xa9\r",
        b"x=1#type:ignore[\xef\xbf\xbd",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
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
        assert!(byte
            .facts
            .iter()
            .any(|fact| fact.kind == "binding_invalidation" && fact.value == r#"{"target":"x"}"#));
        assert!(!byte.facts.iter().any(|fact| fact.kind == "binding_literal"));
        assert_eq!(byte.files[0].sha256, format!("{:x}", Sha256::digest(bytes)));
        parsed_once(&outcomes[0], OriginalBytes);
    }
}

#[test]
fn f3d3_sibling_families_preserve_good_metadata_in_both_orders() {
    for reverse in [false, true] {
        let mut sources = [
            source(b"@api.get('/kept')\ndef good(): body()\n"),
            source(b"x=1#type:ignore[\xff]"),
            source(b"x=1#type:\xff"),
            source(b"#type:ignore[\xff]"),
            source(b"x=)\n"),
        ];
        for (input, name) in
            sources
                .iter_mut()
                .zip(["good", "attached_ignore", "actual", "standalone", "syntax"])
        {
            input.path = format!("{name}.py");
            input.module = name.into();
        }
        if reverse {
            sources.reverse();
        }
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        let good = sources.iter().find(|input| input.module == "good").unwrap();
        let (single, _, single_trace) = bytes_with_trace(std::slice::from_ref(good));
        let good_facts: Vec<_> = report
            .facts
            .iter()
            .filter(|fact| fact.path == good.path)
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
            if file.module == "good" {
                assert_eq!(file.status, FactStatus::AcceptedFacts);
                assert_eq!(file.nodes, single.files[0].nodes);
                assert_eq!(file.edges, single.files[0].edges);
                assert_eq!(
                    file.compatibility_nodes,
                    single.files[0].compatibility_nodes
                );
                continue;
            }
            let expected_reason = match file.module {
                "attached_ignore" => Some(MALFORMED_ATTACHED_ASSIGNMENT_IGNORE),
                "actual" => Some(MALFORMED_ATTACHED_ASSIGNMENT),
                "standalone" => Some(MALFORMED_STANDALONE_IGNORE),
                "syntax" => None,
                _ => unreachable!(),
            };
            if let Some(reason) = expected_reason {
                assert_eq!(file.status, FactStatus::ParseFailure);
                assert_eq!(file.reason, Some(reason));
                assert_eq!(file.failure_line, Some(0));
                assert_eq!(
                    file.failure.unwrap().exception,
                    failures::Exception::UnicodeDecodeError
                );
                parsed_once(&outcomes[index], OriginalBytes);
            } else {
                assert_eq!(file.status, FactStatus::SyntaxError);
                assert_eq!(file.failure, None);
            }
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
            assert_eq!(file.type_ignores, 0);
        }
    }
}

#[test]
fn f3d3_static_reason_redacts_raw_payload_and_keeps_text_policy_separate() {
    for bytes in [
        b"x=1#type:ignore[SECRET_ONE\xff]".as_slice(),
        b"x=1#type:ignore_\xffSECRET_TWO_LONGER",
    ] {
        let sources = [source(bytes)];
        let (report, _, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::ParseFailure);
        let reason: &'static str = report.files[0].reason.unwrap();
        assert_eq!(reason, MALFORMED_ATTACHED_ASSIGNMENT_IGNORE);
        assert_eq!(
            report.files[0].failure.unwrap().message(),
            "UnicodeDecodeError at line 0; source not analyzed"
        );
        let serialized = serde_json::to_string(&report).unwrap();
        for secret in ["SECRET", "position", "offset", "0xff", "parse_failure"] {
            assert!(!serialized.contains(secret));
        }
        assert_baselines(&report, &trace);
        let text = extract_fact_candidates(&sources).unwrap();
        assert_eq!(text.identity.policy, "python-ruff-private-facts-7");
        assert_ne!(text.files[0].status, FactStatus::AcceptedFacts);
        assert_ne!(text.identity.sha256, report.identity.sha256);
    }
}

#[test]
fn f3d3_direct_shape_and_consumer_precharges_precede_scans_and_all_ticks_cancel() {
    for length in [0, 255, 256, 257, 600] {
        let bytes = [
            b"x=-\t1#type:ignore[".as_slice(),
            &[b'T'; 600][..length],
            b"\xff]",
        ]
        .concat();
        let mut parser_check = || false;
        let owner = parse_module_checked(
            &bytes,
            options(),
            ByteParseLimits::default(),
            &mut parser_check,
        )
        .unwrap();
        let mut charges = Vec::new();
        let mut ticks = 0;
        let failure = inspect(
            &owner,
            OriginalBytes,
            &mut |charge| {
                charges.push(charge);
                Ok(())
            },
            &mut || {
                ticks += 1;
                false
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(failure.exception, failures::Exception::UnicodeDecodeError);
        assert_eq!(failure.line, 0);
        assert_eq!(charges.len(), 2);
        assert!(charges[0] > bytes.len());
        assert!(charges[1] > 0);
        assert!(ticks >= bytes.len().div_ceil(256) + 2);
        assert!(ticks <= 4096);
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
        let mut ticks_at_charge = Vec::new();
        let tick_count = std::cell::Cell::new(0);
        inspect(
            &owner,
            OriginalBytes,
            &mut |_| {
                ticks_at_charge.push(tick_count.get());
                Ok(())
            },
            &mut || {
                tick_count.set(tick_count.get() + 1);
                false
            },
        )
        .unwrap();
        assert!(
            ticks_at_charge[0] <= 2,
            "raw scan began before shape charge"
        );
        assert!(ticks_at_charge[1] >= bytes.len().div_ceil(256) + 2);
        for deny in [1, 2] {
            let mut charged = 0;
            let mut denied_ticks = 0;
            let denied = inspect(
                &owner,
                OriginalBytes,
                &mut |_| {
                    charged += 1;
                    if charged == deny {
                        Err(failures::Error::ResourceLimit)
                    } else {
                        Ok(())
                    }
                },
                &mut || {
                    denied_ticks += 1;
                    false
                },
            );
            assert_eq!(denied, Err(failures::Error::ResourceLimit));
            assert_eq!(charged, deny);
            assert_eq!(
                denied_ticks,
                ticks_at_charge[deny - 1],
                "scan continued after denied precharge"
            );
        }
        assert_eq!(
            inspect(
                &owner,
                DecodedUtf8,
                &mut |_| panic!("foreign domain charged"),
                &mut || false
            )
            .unwrap(),
            None
        );
        // D1 may repeat the shared shape scan; successful charges stay cumulative.
        let cap: usize = charges.iter().sum();
        let mut spent = 0;
        let mut budget = |charge| {
            spent += charge;
            if spent > cap {
                Err(failures::Error::ResourceLimit)
            } else {
                Ok(())
            }
        };
        assert_eq!(
            byte_type_comment_failure::inspect(&owner, OriginalBytes, &mut budget, &mut || false)
                .unwrap(),
            None
        );
        assert_eq!(
            inspect(&owner, OriginalBytes, &mut budget, &mut || false),
            Err(failures::Error::ResourceLimit)
        );
        assert!(spent > cap);
        let mut repeated = Vec::new();
        assert_eq!(
            inspect(
                &owner,
                OriginalBytes,
                &mut |charge| {
                    repeated.push(charge);
                    Ok(())
                },
                &mut || false
            )
            .unwrap(),
            Some(failure)
        );
        assert_eq!(repeated, charges);
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d3_pipeline_cancellation_clears_certificates_but_not_prior_good_statistics() {
    // Preserve the older families' accounting too; do not pin refactored tick counts.
    for prefix in [
        b"x=1#type:ignore[".as_slice(),
        b"x=1#type:",
        b"x=+\t1#type:ignore[",
        b"x=- 1#type:",
        b"#type:ignore[",
    ] {
        let negative = [prefix, &[b'T'; 600], b"\xff]"].concat();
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
        assert!((1..=4096).contains(&ticks), "unbounded sweep: {ticks}");
        for (point, ordinal) in (1..=ticks)
            .map(|ordinal| (Checkpoint::Compatibility, ordinal))
            .chain([
                (Checkpoint::PostDrop, 1),
                (Checkpoint::Output, 1),
                (Checkpoint::Final, 1),
            ])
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
            for (index, (file, input)) in report.files.iter().zip(&sources).enumerate() {
                assert_eq!(file.status, FactStatus::ResourceLimit);
                assert_eq!(file.failure, None);
                assert_eq!(file.failure_line, None);
                assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&input.bytes)));
                if index == 0 {
                    assert_eq!(file.nodes, control.files[0].nodes);
                    assert_eq!(file.edges, control.files[0].edges);
                    assert_eq!(
                        file.compatibility_nodes,
                        control.files[0].compatibility_nodes
                    );
                    assert_eq!(file.type_ignores, control.files[0].type_ignores);
                } else {
                    assert_eq!(file.nodes, 0);
                    assert_eq!(file.edges, 0);
                    assert_eq!(file.compatibility_nodes, 0);
                    assert_eq!(file.type_ignores, 0);
                }
            }
        }
    }
}

#[test]
fn f3d3_resource_failures_do_not_publish_or_refund_negative_source_reservations() {
    let first = b"x=1#type:ignore[\xff]";
    let sources = [source(first)];
    for compatibility_working in [0, first.len()] {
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
            &mut |_, _, _, _, _| panic!("limited file reached consumer"),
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
        &mut |_, _, _, _, _| panic!("negative or source-limited file reached consumer"),
        &mut outcomes,
        byte_facts::ByteSourceLimits {
            file_bytes: 128,
            total_bytes: first.len(),
        },
    )
    .unwrap();
    parsed_once(&outcomes[0], OriginalBytes);
    assert_eq!(report.files[0].failure.unwrap().line, 0);
    assert_eq!(
        report.files[0].failure_reason,
        Some(MALFORMED_ATTACHED_ASSIGNMENT_IGNORE)
    );
    assert!(matches!(
        outcomes[1],
        ByteOutcome::NotParsed("source resource limit")
    ));
    assert_eq!(report.files[1].admission, Admission::ResourceLimit);
    assert_eq!(report.files[1].syntax, RuffSyntax::NotParsed);
    assert_eq!(report.files[1].failure, None);
}

#[test]
fn f3d6_signed_attached_ignores_cross_names_gaps_digits_and_physical_tails() {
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
                            b"#type:ignore[\xff]",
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
                            b"#type:ignore[\xff]",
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
fn f3d6_signed_attached_ignores_have_exact_six_token_ranges() {
    for (sign, kind) in [(b"+".as_slice(), TokenKind::Plus), (b"-", TokenKind::Minus)] {
        let line = [b"x \t=\t ".as_slice(), sign, b" \t12 \t#type:ignore[\xff]"].concat();
        for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            let bytes = [line.as_slice(), tail].concat();
            let mut check = || false;
            let owner =
                parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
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
fn f3d6_signed_attached_ignore_witness_is_structural_and_zero_copy() {
    use byte_type_comment_failure::{prove_simple_assignment_comment, SimpleAssignmentComment};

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
            let owner =
                parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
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
fn f3d6_signed_ignore_authority_stays_independent_of_actual_type_comments() {
    for sign in [b"+".as_slice(), b"-"] {
        for payload in [
            b"ignore\xff".as_slice(),
            b"ignoreA\xff",
            b"ignore_\xff",
            b"ignore[\x0c\xff]",
        ] {
            let bytes = [b"x=".as_slice(), sign, b"1#type:", payload].concat();
            let mut check = || false;
            let owner =
                parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
                    .unwrap();
            assert!(std::ptr::eq(owner.original_bytes(), bytes.as_slice()));
            let mut charges = Vec::new();
            let actual = byte_type_comment_failure::inspect(
                &owner,
                OriginalBytes,
                &mut |charge| {
                    charges.push(charge);
                    Ok(())
                },
                &mut || false,
            )
            .unwrap();
            assert_eq!(
                charges,
                [
                    bytes.len()
                        + std::mem::size_of::<
                            byte_type_comment_failure::SimpleAssignmentComment<'_, '_, '_>,
                        >(),
                    std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>(),
                ]
            );
            let ignored = inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false).unwrap();
            if payload == b"ignore\xff" || payload == b"ignoreA\xff" {
                assert_eq!(ignored, None);
                assert_eq!(
                    actual.unwrap().exception,
                    failures::Exception::UnicodeDecodeError
                );
                assert_certificate_reason(&bytes, MALFORMED_ATTACHED_ASSIGNMENT);
            } else {
                assert_eq!(actual, None);
                assert_eq!(
                    ignored.unwrap().exception,
                    failures::Exception::UnicodeDecodeError
                );
                assert_certificate(&bytes);
            }
            assert_eq!(
                byte_type_ignore_failure::inspect(
                    &owner,
                    OriginalBytes,
                    &mut |_| Ok(()),
                    &mut || false,
                )
                .unwrap(),
                None
            );
            assert_eq!(owner.stats().parse_invocations, 1);
        }
        let bytes = [b"x=".as_slice(), sign, b"1#type:ignore[ok]"].concat();
        assert_eq!(direct(&bytes, OriginalBytes), None);
        let sources = [source(&bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(report.files[0].failure, None);
        assert_eq!(report.files[0].type_ignores, 1);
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

#[test]
fn f3d6_signed_attached_ignore_operand_neighbors_stay_uncertified() {
    for sign in ["+", "-"] {
        assert_uncertified(&[b"x=(".as_slice(), sign.as_bytes(), b"1)#type:ignore[\xff]"].concat());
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
                    b"#type:ignore[\xff]",
                ]
                .concat(),
            );
        }
    }
}

#[test]
fn f3d6_signed_attached_ignore_raw_coverage_and_sign_gaps_stay_strict() {
    for sign in [b"+".as_slice(), b"-"] {
        for gap in [b"\x0c".as_slice(), b"\xc2\xa0", b"\0", b"\n", b"\\\n"] {
            for bytes in [
                [b"x=".as_slice(), gap, sign, b"1#type:ignore[\xff]"].concat(),
                [b"x=".as_slice(), sign, gap, b"1#type:ignore[\xff]"].concat(),
                [b"x=".as_slice(), sign, b"1", gap, b"#type:ignore[\xff]"].concat(),
                [b"x".as_slice(), gap, b"=", sign, b"1#type:ignore[\xff]"].concat(),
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
            let bytes = [prefix, b"x=", sign, b"1#type:ignore[\xff]"].concat();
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
            let bytes = [b"x=".as_slice(), sign, b"1#type:ignore[\xff]", tail].concat();
            if tail == b"\0" {
                let mut check = || false;
                if let Ok(owner) =
                    parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
                {
                    assert_eq!(
                        inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false).unwrap(),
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
            assert_uncertified(&[name, b"=", sign, b"1#type:ignore[\xff]"].concat());
        }
    }
}
