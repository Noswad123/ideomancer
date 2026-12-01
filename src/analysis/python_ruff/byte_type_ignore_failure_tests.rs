//! Closed standalone and comment-sequence TYPE_IGNORE byte failures, not general parity.
use super::super::byte_type_ignore_failure::{
    inspect, inspect_comment_sequence, MALFORMED_COMMENT_SEQUENCE_IGNORE,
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

fn assert_certificate(bytes: &[u8]) {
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
    assert_eq!(file.reason, Some(MALFORMED_STANDALONE_IGNORE));
    assert_eq!(file.sha256, format!("{:x}", Sha256::digest(bytes)));
    assert_eq!(file.nodes, 0);
    assert_eq!(file.edges, 0);
    assert_eq!(file.compatibility_nodes, 0);
    assert_eq!(file.type_ignores, 0);
    parsed_once(&outcomes[0], OriginalBytes);
    assert_baselines(&report, &trace);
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

#[test]
fn f3d2_minimal_standalone_ignore_certifies_without_semantic_callback() {
    let bytes = b"#type:ignore \xff";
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
    assert_eq!(report.files[0].failure.unwrap().line, 0);
    parsed_once(&outcomes[0], OriginalBytes);
}

#[test]
fn f3d2_seven_strictly_invalid_utf8_tag_families() {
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
        assert_certificate(&[b"#type:ignore[".as_slice(), tag, b"]"].concat());
    }
}

#[test]
fn f3d2_space_tab_prefixes_and_ascii_non_alphanumeric_tag_boundaries() {
    for after_hash in [b"".as_slice(), b" ", b"\t", b" \t "] {
        for after_type in [b"".as_slice(), b" ", b"\t", b"\t  "] {
            for tag in [
                b"[\xff]".as_slice(),
                b"]\xff",
                b"_\xff",
                b" \xff",
                b"\t\xff",
                b"!\xc3\xa9\xff",
            ] {
                let bytes = [b"#", after_hash, b"type:", after_type, b"ignore", tag].concat();
                assert_certificate(&bytes);
                let raw = type_comments::raw_comment_payload(
                    &bytes,
                    TextRange::new(0.into(), (bytes.len() as u32).into()),
                    &mut || Ok::<(), ()>(()),
                )
                .unwrap()
                .unwrap();
                assert!(raw.ignore);
                let start = 1 + after_hash.len() + 5 + after_type.len();
                assert_eq!(raw.payload.start().to_usize(), start);
                assert_eq!(raw.payload.end().to_usize(), bytes.len());
                assert_eq!(&bytes[start..start + 6], b"ignore");
                assert_eq!(&bytes[start + 6..], tag);
            }
        }
    }
}

#[test]
fn f3d2_exact_comment_and_nonlogical_newline_ranges_exclude_synthetic_newline() {
    let comment = b"#type:ignore[\xff]";
    for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        let bytes = [comment.as_slice(), tail].concat();
        assert_certificate(&bytes);
        let mut parser_check = || false;
        let owner = parse_module_checked(
            &bytes,
            options(),
            ByteParseLimits::default(),
            &mut parser_check,
        )
        .unwrap();
        let tokens = owner.tokens();
        assert_eq!(tokens.len(), if tail.is_empty() { 1 } else { 2 });
        assert_eq!(tokens[0].kind(), TokenKind::Comment);
        assert_eq!(tokens[0].start().to_usize(), 0);
        assert_eq!(tokens[0].end().to_usize(), comment.len());
        if !tail.is_empty() {
            assert_eq!(tokens[1].kind(), TokenKind::NonLogicalNewline);
            assert_eq!(tokens[1].start().to_usize(), comment.len());
            assert_eq!(tokens[1].end().to_usize(), bytes.len());
        }
        assert!(tokens
            .iter()
            .all(|token| token.kind() != TokenKind::Newline));
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d2_valid_ignore_only_comments_run_semantics_and_keep_module_baseline() {
    for bytes in [
        b"#type:ignore".as_slice(),
        b"# type: ignore[unit]\n",
        b"#\ttype:\tignore_\xc3\xa9\r\n",
        b"#type:ignore \xef\xbf\xbd\r",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
        let sources = [source(bytes)];
        let (report, mut outcomes, trace) = bytes_with_trace(&sources);
        let file = &report.files[0];
        assert_eq!(file.status, FactStatus::AcceptedFacts, "{report:?}");
        assert_eq!(file.failure, None);
        assert_eq!(file.failure_line, None);
        assert_eq!(file.type_ignores, 1);
        assert!(file.nodes > 0);
        assert_baselines(&report, &trace);
        parsed_once(&outcomes[0], OriginalBytes);
        let mut callbacks = 0;
        byte_facts::run_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |_| false,
            },
            &mut |_, _, _, _, _| callbacks += 1,
            &mut outcomes,
        )
        .unwrap();
        assert_eq!(callbacks, 1);
    }
}

#[test]
fn f3d2_malformed_ordinary_comments_are_accepted_without_type_ignores() {
    for bytes in [
        b"#\xff".as_slice(),
        b"# ordinary \xff\n",
        b"#\x0ctype:ignore[\xff]",
        b"#\xc3\xa9 type:ignore[\xff]",
        b"#\xfftype:ignore[\xff]",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(report.files[0].failure, None);
        assert_eq!(report.files[0].type_ignores, 0);
        assert_baselines(&report, &trace);
        parsed_once(&outcomes[0], OriginalBytes);
    }
}

#[test]
fn f3d2_raw_classifier_actual_type_comments_stay_distinct_from_ignores_and_f3d1() {
    for payload in [b"ignore\xff".as_slice(), b"ignoreA\xff", b"ignore0\xff"] {
        let bytes = [b"#type:".as_slice(), payload].concat();
        let raw = type_comments::raw_comment_payload(
            &bytes,
            TextRange::new(0.into(), (bytes.len() as u32).into()),
            &mut || Ok::<(), ()>(()),
        )
        .unwrap()
        .unwrap();
        assert!(!raw.ignore);
        assert_eq!(direct(&bytes, OriginalBytes), None);
        assert_uncertified(&bytes);
    }
    assert_certificate(b"#type:ignore_\xff");
    let bytes = b"x=1#type:\xff";
    assert_eq!(direct(bytes, OriginalBytes), None);
    let sources = [source(bytes)];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].status, FactStatus::ParseFailure);
    assert_eq!(
        report.files[0].reason,
        Some(super::super::byte_type_comment_failure::MALFORMED_ATTACHED_ASSIGNMENT)
    );
    assert_eq!(
        report.files[0].failure,
        Some(failures::Failure {
            exception: failures::Exception::UnicodeDecodeError,
            line: 0,
        })
    );
    assert_eq!(report.files[0].failure_line, Some(0));
    parsed_once(&outcomes[0], OriginalBytes);
    assert_baselines(&report, &trace);
}

#[test]
fn f3d2_prefix_indentation_and_extra_physical_lines_do_not_expand_domain() {
    for bytes in [b" #type:ignore[\xff]".as_slice(), b"\t#type:ignore[\xff]"] {
        assert_certificate(bytes);
    }
    for bytes in [
        b"\x0c#type:ignore[\xff]".as_slice(),
        b"\n#type:ignore[\xff]",
        b"#type:ignore[\xff]\n\n",
        b"#type:ignore[\xff]\r\r",
        b"#type:ignore[\xff]\r\n\n",
        b"#type:ignore[\xff]\n ",
        b"#type:ignore[\xff]\r\n\t",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
        assert_uncertified(bytes);
    }
    // D7 owns these exact historical controls; singleton D2 still declines them.
    for bytes in [
        b"# ordinary\n#type:ignore[\xff]".as_slice(),
        b"#type:ignore[\xff]\n# ordinary",
        b"#type:ignore[\xff]\n#type:ignore[\xff]",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
        assert_sequence_certificate(bytes);
    }
}

#[test]
fn f3d2_multiple_lines_with_calls_or_syntax_errors_are_uncertified_in_both_orders() {
    let negative = b"#type:ignore[\xff]";
    for other in [b"after()".as_slice(), b"x=)"] {
        for bytes in [
            [negative.as_slice(), b"\n", other].concat(),
            [other, b"\n", negative].concat(),
        ] {
            assert_uncertified(&bytes);
        }
    }
}

#[test]
fn f3d2_attached_ignores_and_other_code_are_outside_standalone_proof() {
    // Known other family: D3 owns this attachment, never standalone D2.
    let bytes = b"x=1#type:ignore[\xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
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
    // Known D4 family, still outside the direct standalone D2 inspector.
    let bytes = b"pass #type:ignore[\xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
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
        Some("malformed UTF-8 attached pass type-ignore tag")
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
    for bytes in [
        b"1 #type:ignore[\xff]".as_slice(),
        b"after() #type:ignore[\xff]",
        b"x=(\n1 #type:ignore[\xff]\n)",
        b"sink(f'{x #type:ignore[\xff]\n}')",
        b"#type: T[\xff]",
        b"# type :ignore[\xff]",
        b"#Type:ignore[\xff]",
    ] {
        assert_uncertified(bytes);
    }
    for bytes in [
        b"x=1#type:ignore[\xff]".as_slice(),
        b"pass #type:ignore[\xff]",
        b"after() #type:ignore[\xff]",
        b"#type: T[\xff]",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
    }
}

#[test]
fn f3d2_bom_is_original_bytes_but_never_a_zero_offset_comment() {
    let bytes = b"\xef\xbb\xbf#type:ignore[\xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
    let sources = [source(bytes)];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].status, FactStatus::UnsupportedSyntax);
    assert_eq!(report.files[0].failure, None);
    assert_eq!(
        report.files[0].sha256,
        format!("{:x}", Sha256::digest(bytes))
    );
    parsed_once(&outcomes[0], OriginalBytes);
    assert_baselines(&report, &trace);
}

#[test]
fn f3d2_cookie_hazard_uses_existing_source_preparation_before_certification() {
    let bytes = b"#type:ignore[coding: latin-1 \xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
    let sources = [source(bytes)];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
    assert_eq!(report.files[0].failure, None);
    assert_eq!(report.files[0].type_ignores, 1);
    assert!(report.files[0].nodes > 0);
    assert_eq!(
        report.files[0].sha256,
        format!("{:x}", Sha256::digest(bytes))
    );
    parsed_once(&outcomes[0], DecodedUtf8);
    assert_baselines(&report, &trace);
    {
        let bytes = b"#type:ignore[coding: utf-8 \xff]";
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::UnsupportedSyntax);
        assert_eq!(report.files[0].failure, None);
        parsed_once(&outcomes[0], OriginalBytes);
        assert_baselines(&report, &trace);
    }
    let bytes = b"#type:ignore[coding: u8 \xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
    super::byte_utf8_initialization_tests::assert_initialization_failure(bytes);
    let bytes = b"#type:ignore[coding: ascii \xff]";
    assert_eq!(direct(bytes, OriginalBytes), None);
    super::byte_utf8_initialization_tests::assert_source_initialization_failure(
        bytes,
        source::CODEC_DECODE,
    );
}

#[test]
fn f3d2_ascii_colon_or_equal_in_tag_is_excluded_even_without_cookie() {
    for bytes in [
        b"#type:ignore[:\xff]".as_slice(),
        b"#type:ignore[=\xff]",
        b"#type:ignore[\xff:]",
        b"#type:ignore[\xff=]",
        b"#type:ignore[notcoding: \xff]",
        b"#type:ignore[coding=latin-1 \xff]",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
        assert_uncertified(bytes);
    }
    // A bare word cannot be a cookie without an ASCII ':' or '=' delimiter.
    assert_certificate(b"#type:ignore[coding latin1 \xff]");
    assert_certificate(b"#type:ignore[\xef\xbc\x9a\xef\xbc\x9d\xff]");
}

#[test]
fn f3d2_nul_invalid_code_bytes_and_syntax_keep_existing_uncertified_paths() {
    for bytes in [
        b"#type:ignore[\xff\0]".as_slice(),
        b"\0#type:ignore[\xff]",
        b"#type:ignore[\xff]\n\0",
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
    let sources = [source(b"\xff #type:ignore[\xff]")];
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
    for bytes in [
        b"x=) #type:ignore[\xff]".as_slice(),
        b"# coding: ascii\n#type:ignore[\xff]",
        b"# coding: utf-8\n#type:ignore[\xff]",
    ] {
        if bytes == b"# coding: ascii\n#type:ignore[\xff]" {
            // Source initialization owns this, not the historical D2 certificate.
            assert_eq!(direct(bytes, OriginalBytes), None);
            super::byte_utf8_initialization_tests::assert_source_initialization_failure(
                bytes,
                source::CODEC_DECODE,
            );
        } else {
            assert_uncertified(bytes);
        }
    }
}

#[test]
fn f3d2_both_certificate_families_and_outside_siblings_preserve_good_metadata() {
    for reverse in [false, true] {
        let mut sources = [
            source(b"@api.get('/kept')\ndef good(): body()\n"),
            source(b"#type:ignore[\xff]"),
            source(b"x=1#type:\xff"),
            source(b"#type:ignore[:\xff]"),
            source(b"x=)\n"),
        ];
        for (input, name) in sources
            .iter_mut()
            .zip(["good", "ignore", "attached", "outside", "syntax"])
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
            match file.module {
                "good" => assert_eq!(file.status, FactStatus::AcceptedFacts),
                "ignore" | "attached" => {
                    assert_eq!(file.status, FactStatus::ParseFailure);
                    assert_eq!(
                        file.failure.unwrap().exception,
                        failures::Exception::UnicodeDecodeError
                    );
                    assert_eq!(file.failure_line, Some(0));
                    assert_eq!(
                        file.reason,
                        Some(if file.module == "ignore" {
                            MALFORMED_STANDALONE_IGNORE
                        } else {
                            super::super::byte_type_comment_failure::MALFORMED_ATTACHED_ASSIGNMENT
                        })
                    );
                    parsed_once(&outcomes[index], OriginalBytes);
                }
                "outside" => {
                    assert_eq!(file.status, FactStatus::UnsupportedSyntax);
                    assert_eq!(file.failure, None);
                }
                "syntax" => {
                    assert_eq!(file.status, FactStatus::SyntaxError);
                    assert_eq!(file.failure, None);
                }
                _ => unreachable!(),
            }
            if file.module != "good" {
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
}

#[test]
fn f3d2_static_failure_messages_redact_tags_and_preserve_text_lane_identity() {
    for bytes in [
        b"#type:ignore[SECRET_ONE\xff]".as_slice(),
        b"#type:ignore_\xffSECRET_TWO_LONGER",
    ] {
        let sources = [source(bytes)];
        let (report, _, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::ParseFailure);
        let reason: &'static str = report.files[0].reason.unwrap();
        assert_eq!(reason, MALFORMED_STANDALONE_IGNORE);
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
fn f3d2_each_compatibility_tick_and_postpublication_cancellation_roll_back() {
    let negative = [&[b' '; 600][..], b"\t#type:ignore[", &[b'T'; 600], b"\xff]"].concat();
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
        for (index, (file, input)) in report.files.iter().zip(&sources).enumerate() {
            assert_eq!(file.status, FactStatus::ResourceLimit);
            assert_eq!(file.failure, None);
            assert_eq!(file.failure_line, None);
            if index == 1 {
                // The certificate input never reaches semantic consumption.
                assert_eq!(file.nodes, 0);
                assert_eq!(file.edges, 0);
                assert_eq!(file.compatibility_nodes, 0);
                assert_eq!(file.type_ignores, 0);
            } else {
                // Rollback removes emitted records, not the accounting for an
                // earlier sibling that was already consumed before cancellation.
                assert_eq!(file.nodes, control.files[index].nodes);
                assert_eq!(file.edges, control.files[index].edges);
                assert_eq!(
                    file.compatibility_nodes,
                    control.files[index].compatibility_nodes
                );
                assert_eq!(file.type_ignores, control.files[index].type_ignores);
            }
            assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&input.bytes)));
        }
    }
}

#[test]
fn f3d2_direct_inspection_precharges_and_polls_every_checkpoint_without_retention() {
    for length in [0, 255, 256, 257, 600] {
        let bytes = [
            b"#type:ignore[".as_slice(),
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
        assert_eq!(charges.len(), 1);
        assert!(charges[0] > bytes.len());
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
        let mut denied_charges = 0;
        let mut denied_ticks = 0;
        assert_eq!(
            inspect(
                &owner,
                OriginalBytes,
                &mut |_| {
                    denied_charges += 1;
                    Err(failures::Error::ResourceLimit)
                },
                &mut || {
                    denied_ticks += 1;
                    false
                }
            ),
            Err(failures::Error::ResourceLimit)
        );
        assert_eq!(denied_charges, 1);
        assert!(denied_ticks <= 2, "scan began before precharge");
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
        // A failed invocation cannot retain a proof or poison the accepted owner.
        let mut repeated_charges = Vec::new();
        assert_eq!(
            inspect(
                &owner,
                OriginalBytes,
                &mut |charge| {
                    repeated_charges.push(charge);
                    Ok(())
                },
                &mut || false
            )
            .unwrap(),
            Some(failure)
        );
        assert_eq!(repeated_charges, charges);
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d2_overall_compatibility_limits_cannot_publish_negative_certificates() {
    let bytes = b"#type:ignore[\xff]";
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
            &mut |_, _, _, _, _| panic!("limited file reached AST consumer"),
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
fn f3d2_negative_certificate_does_not_refund_cumulative_source_reservation() {
    let first = b"#type:ignore[\xff]";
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
    assert_eq!(
        report.files[0].failure_reason,
        Some(MALFORMED_STANDALONE_IGNORE)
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
fn f3d5_space_tab_prefix_matrix_keeps_exact_tag_boundaries_and_physical_tails() {
    // CPython 3.12.11 treats comment-only lines as blank before indentation
    // checks. SP/TAB does not, however, make a first-line cookie ineligible.
    for prefix in [
        b"".as_slice(),
        b" ",
        b"\t",
        b" \t \t",
        b"       \t ",
        b"        \t\t ",
        b"\t        \t",
    ] {
        for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            for tag in [
                b"[\xff]".as_slice(),
                b"_\x80",
                b" \xe2\x82",
                b"\t\xed\xa0\x80",
                b"!\xc3\xa9\xff",
            ] {
                let bytes = [prefix, b"#\ttype: \tignore", tag, tail].concat();
                assert_certificate(&bytes);
            }
        }
    }
    for tag in [b"\xff".as_slice(), b"A\xff", b"0\xff", b"\xc3\xa9\xff"] {
        let bytes = [b" \t#type:ignore".as_slice(), tag].concat();
        assert_eq!(direct(&bytes, OriginalBytes), None);
        assert_uncertified(&bytes);
    }
}

#[test]
fn f3d5_prefixed_comment_ranges_have_no_indent_or_synthetic_logical_newline() {
    for prefix in [b" \t".as_slice(), b"        \t ", b"\t \t        "] {
        for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
            let comment = b"#type:ignore[\xff]";
            let bytes = [prefix, comment, tail].concat();
            let mut check = || false;
            let owner =
                parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
                    .unwrap();
            let tokens = owner.tokens();
            let end = prefix.len() + comment.len();
            assert_eq!(tokens.len(), if tail.is_empty() { 1 } else { 2 });
            assert_eq!(tokens[0].kind(), TokenKind::Comment);
            assert_eq!(tokens[0].start().to_usize(), prefix.len());
            assert_eq!(tokens[0].end().to_usize(), end);
            if !tail.is_empty() {
                assert_eq!(tokens[1].kind(), TokenKind::NonLogicalNewline);
                assert_eq!(tokens[1].start().to_usize(), end);
                assert_eq!(tokens[1].end().to_usize(), bytes.len());
            }
            assert_eq!(owner.stats().parse_invocations, 1);
            assert!(
                inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false)
                    .unwrap()
                    .is_some()
            );
        }
    }
}

#[test]
fn f3d5_long_prefix_precharges_exactly_and_cancels_at_every_scan_and_final_poll() {
    for length in [255, 256, 257, 511, 512, 513, 2049] {
        let prefix: Vec<_> = (0..length)
            .map(|index| if index % 3 == 0 { b'\t' } else { b' ' })
            .collect();
        let bytes = [prefix.as_slice(), b"#type:ignore[\xff]\r\n"].concat();
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
            .unwrap();
        let expected_charge = bytes.len()
            + std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>();
        let charged = std::cell::Cell::new(false);
        let mut ticks = 0;
        let mut charges = Vec::new();
        let failure = inspect(
            &owner,
            OriginalBytes,
            &mut |charge| {
                charges.push(charge);
                charged.set(true);
                Ok(())
            },
            &mut || {
                ticks += 1;
                if ticks > 1 {
                    assert!(charged.get(), "scan began before precharge");
                }
                false
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(charges, [expected_charge]);
        assert_eq!(failure.exception, failures::Exception::UnicodeDecodeError);
        assert_eq!(failure.line, 0);
        assert!(ticks >= bytes.len().div_ceil(256) + 2);
        assert!(ticks <= 4096);
        for stop in 1..=ticks {
            let mut seen = 0;
            assert_eq!(
                inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || {
                    seen += 1;
                    seen == stop
                }),
                Err(failures::Error::Cancelled),
                "prefix {length}, poll {stop} of {ticks}"
            );
            assert_eq!(seen, stop);
        }
        // Successful repeat calls charge cumulatively; no proof is cached.
        let mut cumulative = 0;
        for _ in 0..2 {
            assert_eq!(
                inspect(
                    &owner,
                    OriginalBytes,
                    &mut |charge| {
                        cumulative += charge;
                        Ok(())
                    },
                    &mut || false
                )
                .unwrap(),
                Some(failure)
            );
        }
        assert_eq!(cumulative, 2 * expected_charge);
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d5_long_prefix_foreign_domain_and_denied_charge_cannot_acquire_authority() {
    let bytes = [&[b' '; 2049][..], b"\t#type:ignore[\xff]"].concat();
    let mut check = || false;
    let owner =
        parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check).unwrap();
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
    let mut charges = 0;
    let mut ticks = 0;
    assert_eq!(
        inspect(
            &owner,
            OriginalBytes,
            &mut |charge| {
                charges += 1;
                assert_eq!(
                    charge,
                    bytes.len()
                        + std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>(
                        )
                );
                Err(failures::Error::ResourceLimit)
            },
            &mut || {
                ticks += 1;
                false
            }
        ),
        Err(failures::Error::ResourceLimit)
    );
    assert_eq!(charges, 1);
    assert_eq!(ticks, 1, "prefix scan preceded denied precharge");
    assert_certificate(&bytes);
    let sources = [source(&bytes)];
    let mut outcomes = Vec::new();
    let report = byte_facts::run_context(
        &sources,
        Limits {
            compatibility_working: bytes.len(),
            ..Limits::default()
        },
        &mut Cancellation {
            expired: false,
            check: |_| false,
        },
        &mut |_, _, _, _, _| panic!("limited prefix reached AST consumer"),
        &mut outcomes,
    )
    .unwrap();
    assert_eq!(report.files[0].admission, Admission::ResourceLimit);
    assert_eq!(report.files[0].failure, None);
    parsed_once(&outcomes[0], OriginalBytes);
}

#[test]
fn f3d5_prefix_does_not_disable_cookie_hazards_or_anywhere_tag_delimiter_ban() {
    for tag in [
        b"[:\xff]".as_slice(),
        b"[=\xff]",
        b"[\xff:]",
        b"[\xff=]",
        b"[notcoding: \xff]",
    ] {
        let bytes = [b" \t#type:ignore".as_slice(), tag].concat();
        assert_eq!(direct(&bytes, OriginalBytes), None);
        assert_uncertified(&bytes);
    }
    for delimiter in [b":".as_slice(), b"="] {
        for (codec, domain, status) in [
            (
                b"latin-1".as_slice(),
                DecodedUtf8,
                FactStatus::AcceptedFacts,
            ),
            (
                b"utf-8".as_slice(),
                OriginalBytes,
                FactStatus::UnsupportedSyntax,
            ),
        ] {
            let bytes = [
                b" \t#type:ignore[coding".as_slice(),
                delimiter,
                b" ",
                codec,
                b" \xff]\r\n",
            ]
            .concat();
            assert_eq!(direct(&bytes, OriginalBytes), None);
            let sources = [source(&bytes)];
            let (report, outcomes, trace) = bytes_with_trace(&sources);
            let file = &report.files[0];
            assert_eq!(file.status, status);
            assert_eq!(file.failure, None);
            assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&bytes)));
            assert_eq!(file.type_ignores, usize::from(domain == DecodedUtf8));
            parsed_once(&outcomes[0], domain);
            assert_baselines(&report, &trace);
        }
    }
    assert_certificate(b" \t#type:ignore[coding latin1 \xff]");
    assert_certificate(b" \t#type:ignore[\xef\xbc\x9a\xef\xbc\x9d\xff]");
}

#[test]
fn f3d5_formfeed_in_tag_remains_in_the_old_and_prefixed_domains() {
    for prefix in [b"".as_slice(), b" \t"] {
        for tag in [b"\x0c\xff".as_slice(), b"[\x0c\xff]", b"[\xff\x0c]"] {
            assert_certificate(&[prefix, b"#type:ignore", tag].concat());
        }
    }
}

#[test]
fn f3d5_non_space_tab_prefixes_and_hidden_physical_content_have_no_authority() {
    for prefix in [
        b"\x0c".as_slice(),
        b" \t\x0c ",
        b"\x0b",
        b" \t\x0b",
        b"\xc2\xa0",
        b" \t\xc2\xa0",
        b"\xef\xbb\xbf",
        b"\xef\xbb\xbf \t",
    ] {
        let bytes = [prefix, b"#type:ignore[\xff]"].concat();
        assert_uncertified(&bytes);
    }
    for bytes in [
        b" \t#type:ignore[\xff\0]".as_slice(),
        b" \t#type:ignore[\xff]\n\n",
        b" \t#type:ignore[\xff]\r\n\t",
        b" \t#type:ignore[\xff\n]",
        b" \t#type:ignore[\xff\r]",
        b" \t#type:ignore[\xff]\nafter()",
        b"before()\n \t#type:ignore[\xff]",
    ] {
        if bytes == b" \t#type:ignore[\xff\0]" {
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
        } else {
            assert_uncertified(bytes);
        }
    }
}

#[test]
fn f3d5_prefixed_negative_pipeline_skips_callback_and_keeps_original_baseline() {
    for bytes in [
        b" \t#type:ignore[\xff]".as_slice(),
        b"        \t # type: ignore_\xe2\x82\r\n",
    ] {
        assert_certificate(bytes);
        let sources = [source(bytes)];
        let mut outcomes = Vec::new();
        let mut callbacks = 0;
        let report = byte_facts::run_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |_| false,
            },
            &mut |_, _, _, _, _| callbacks += 1,
            &mut outcomes,
        )
        .unwrap();
        assert_eq!(callbacks, 0);
        let file = &report.files[0];
        assert_eq!(file.admission, Admission::InvalidSource);
        assert_eq!(file.syntax, RuffSyntax::AcceptedByRuff);
        assert_eq!(
            file.failure,
            Some(failures::Failure {
                exception: failures::Exception::UnicodeDecodeError,
                line: 0,
            })
        );
        assert_eq!(file.failure_reason, Some(MALFORMED_STANDALONE_IGNORE));
        assert_eq!(file.sha256, format!("{:x}", Sha256::digest(bytes)));
        parsed_once(&outcomes[0], OriginalBytes);
    }
}

#[test]
fn f3d5_supplemental_positive_facts_keep_prefixed_ignores_and_ordinary_bad_comments() {
    for (comment, ignores) in [
        (b" \t#type:ignore[valid]".as_slice(), 1),
        (b"\t # type: ignore_\xc3\xa9".as_slice(), 1),
        (b" \t# ordinary \xff".as_slice(), 0),
        (b" \t#\x0ctype:ignore[\xff]".as_slice(), 0),
    ] {
        let code = b"@api.get('/kept')\ndef good(): body()\n";
        let bytes = [comment, b"\r\n", code].concat();
        assert_eq!(direct(&bytes, OriginalBytes), None);
        let sources = [source(&bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        let baseline_sources = [source(&[b"\r\n".as_slice(), code].concat())];
        let (baseline, _, baseline_trace) = bytes_with_trace(&baseline_sources);
        let file = &report.files[0];
        assert_eq!(file.status, FactStatus::AcceptedFacts);
        assert_eq!(file.failure, None);
        assert_eq!(file.failure_line, None);
        assert_eq!(file.type_ignores, ignores);
        assert!(file.nodes > 0);
        assert_eq!(report.facts, baseline.facts);
        assert_eq!(report.diagnostics, baseline.diagnostics);
        assert_eq!(trace, baseline_trace);
        assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&bytes)));
        parsed_once(&outcomes[0], OriginalBytes);
    }
}

fn direct_sequence(bytes: &[u8], domain: ByteSourceDomain) -> Option<failures::Failure> {
    let mut check = || false;
    let owner =
        parse_module_checked(bytes, options(), ByteParseLimits::default(), &mut check).unwrap();
    inspect_comment_sequence(&owner, domain, &mut |_| Ok(()), &mut || false).unwrap()
}

fn assert_sequence_excluded(bytes: &[u8]) {
    let mut check = || false;
    match parse_module_checked(bytes, options(), ByteParseLimits::default(), &mut check) {
        Ok(owner) => {
            assert_eq!(
                inspect_comment_sequence(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false)
                    .unwrap(),
                None
            );
            assert_eq!(owner.stats().parse_invocations, 1);
        }
        Err(ruff_python_parser::byte::ByteParseFailure::Rejected { errors, stats, .. }) => {
            assert!(!errors.is_empty(), "expected syntax rejection diagnostics");
            assert_eq!(stats.parse_invocations, 1);
        }
        Err(error) => panic!("expected accepted owner or syntax rejection, got {error:?}"),
    }
    assert_uncertified(bytes);
}

fn assert_sequence_certificate(bytes: &[u8]) {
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
    assert_eq!(file.reason, Some(MALFORMED_COMMENT_SEQUENCE_IGNORE));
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
    assert_eq!(direct_sequence(bytes, OriginalBytes), file.failure);
}

#[test]
fn f3d7_bad_tags_first_middle_last_and_multiple_certify() {
    let ordinary = b"# ordinary".as_slice();
    let bad = b"#type:ignore[\xff]".as_slice();
    for lines in [
        [bad, ordinary, ordinary],
        [ordinary, bad, ordinary],
        [ordinary, ordinary, bad],
        [bad, ordinary, bad],
        [bad, bad, bad],
    ] {
        let bytes = lines.join(b"\n".as_slice());
        assert_eq!(direct(&bytes, OriginalBytes), None);
        assert_sequence_certificate(&bytes);
    }
}

#[test]
fn f3d7_interleaved_valid_ignores_and_strict_utf8_tag_families() {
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
        let bytes = [
            b"# ordinary\n#type:ignore\n#type:ignore[valid]\n#type:ignore_\xc3\xa9\n#type:ignore["
                .as_slice(),
            tag,
            b"]\n#type:ignore \xef\xbf\xbd\n# final",
        ]
        .concat();
        assert_sequence_certificate(&bytes);
    }
    for tag in [b"\x0c\xff".as_slice(), b"[\x0c\xff]", b"[\xff\x0c]"] {
        assert_sequence_certificate(&[b"# ordinary\n \t#type:ignore".as_slice(), tag].concat());
    }
}

#[test]
fn f3d7_mixed_real_newlines_final_eof_and_space_tab_prefix_ranges() {
    for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        let bytes = [
            b" \t# ordinary\r\n\t#type:ignore[valid]\r  #type:ignore[\xff]\n\t # final".as_slice(),
            tail,
        ]
        .concat();
        assert_sequence_certificate(&bytes);
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
            .unwrap();
        assert_eq!(owner.tokens().len(), if tail.is_empty() { 7 } else { 8 });
        for (index, token) in owner.tokens().iter().enumerate() {
            assert_eq!(
                token.kind(),
                if index % 2 == 0 {
                    TokenKind::Comment
                } else {
                    TokenKind::NonLogicalNewline
                }
            );
            let spelling = &bytes[token.start().to_usize()..token.end().to_usize()];
            if token.kind() == TokenKind::Comment {
                assert_eq!(spelling[0], b'#');
            } else {
                assert!([b"\n".as_slice(), b"\r", b"\r\n"].contains(&spelling));
            }
        }
        assert_eq!(owner.tokens().last().unwrap().end().to_usize(), bytes.len());
    }
}

#[test]
fn f3d7_two_and_sixty_four_lines_include_128_tokens_but_not_sixty_five() {
    let singleton = b"#type:ignore[\xff]\n";
    assert_eq!(direct_sequence(singleton, OriginalBytes), None);
    assert_certificate(singleton);
    for (lines, tail, tokens) in [(2, false, 3), (64, false, 127), (64, true, 128)] {
        let mut bytes = b"#type:ignore[\xff]\n".to_vec();
        for index in 1..lines {
            bytes.extend_from_slice(b"# ordinary");
            if index + 1 < lines || tail {
                bytes.push(b'\n');
            }
        }
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
            .unwrap();
        assert_eq!(owner.tokens().len(), tokens);
        assert_sequence_certificate(&bytes);
    }
    for tail in [false, true] {
        let mut bytes = b"#type:ignore[\xff]\n".to_vec();
        for index in 1..65 {
            bytes.extend_from_slice(b"# ordinary");
            if index < 64 || tail {
                bytes.push(b'\n');
            }
        }
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
            .unwrap();
        assert_eq!(owner.tokens().len(), if tail { 130 } else { 129 });
        assert_eq!(direct_sequence(&bytes, OriginalBytes), None);
        assert_uncertified(&bytes);
    }
    // Isolate the proof's source cap from the byte parser's independent limit.
    let cap = 2 * 1024 * 1024;
    for length in [cap, cap + 1] {
        let mut bytes = b"#type:ignore[\xff]\n# ordinary ".to_vec();
        bytes.resize(length, b'x');
        let mut limits = ByteParseLimits::default();
        limits.lexer.input_bytes = cap + 1;
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), limits, &mut check).unwrap();
        let mut charges = Vec::new();
        let result = inspect_comment_sequence(
            &owner,
            OriginalBytes,
            &mut |charge| {
                charges.push(charge);
                Ok(())
            },
            &mut || false,
        );
        if length == cap {
            assert_eq!(
                result.unwrap(),
                Some(failures::Failure {
                    exception: failures::Exception::UnicodeDecodeError,
                    line: 0,
                })
            );
            let expected_charge = length
                + std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>();
            assert_eq!(charges, [expected_charge]);
        } else {
            assert_eq!(result, Err(failures::Error::ResourceLimit));
            assert!(charges.is_empty());
        }
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d7_hidden_physical_content_non_ascii_ordinary_and_nul_are_excluded() {
    let bad = b"#type:ignore[\xff]".as_slice();
    for other in [
        b"\x0c# ordinary".as_slice(),
        b" \t\x0c# ordinary",
        b"\xef\xbb\xbf# ordinary",
        b"# ordinary \xc3\xa9",
        b"# ordinary \xff",
        b" \t",
        b"\\",
    ] {
        for bytes in [[bad, b"\n", other].concat(), [other, b"\n", bad].concat()] {
            if matches!(other, b"\xef\xbb\xbf# ordinary" | b"\\") {
                assert_sequence_excluded(&bytes);
            } else {
                assert_eq!(direct_sequence(&bytes, OriginalBytes), None);
                assert_uncertified(&bytes);
            }
        }
    }
    for bytes in [
        b"\n# ordinary\n#type:ignore[\xff]".as_slice(),
        b"# ordinary\n\n#type:ignore[\xff]",
        b"# ordinary\n#type:ignore[\xff]\n\t",
        b"# ordinary\n#type:ignore[\xff]\r\r",
    ] {
        assert_eq!(direct_sequence(bytes, OriginalBytes), None);
        assert_uncertified(bytes);
    }
    for bytes in [
        b"# ordinary\0\n#type:ignore[\xff]".as_slice(),
        b"# ordinary\n#type:ignore[\xff\0]",
        b"# ordinary\n#type:ignore[\xff]\n\0",
    ] {
        let mut check = || false;
        if let Ok(owner) =
            parse_module_checked(bytes, options(), ByteParseLimits::default(), &mut check)
        {
            assert_eq!(
                inspect_comment_sequence(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false)
                    .unwrap(),
                None
            );
        }
        super::byte_utf8_initialization_tests::assert_source_initialization_failure(
            bytes,
            source::NULL_BYTE,
        );
    }
}

#[test]
fn f3d7_actual_type_comment_anywhere_blocks_early_bad_tag_certificate() {
    let bad = b"#type:ignore[\xff]".as_slice();
    for actual in [
        b"#type: T".as_slice(),
        b"#type: \xff",
        b"#type:ignore\xff",
        b"#type:ignoreA\xff",
        b"#type:ignore0\xff",
        b"#type:ignore\xc3\xa9",
    ] {
        for bytes in [[actual, b"\n", bad].concat(), [bad, b"\n", actual].concat()] {
            assert_eq!(direct_sequence(&bytes, OriginalBytes), None);
            assert_uncertified(&bytes);
        }
    }
}

#[test]
fn f3d7_code_syntax_errors_and_joins_do_not_gain_sequence_authority() {
    let bad = b"# ordinary\n#type:ignore[\xff]".as_slice();
    for other in [
        b"after()".as_slice(),
        b"x=)",
        b"x=1",
        b"pass",
        b"x=1\\",
        b"(",
    ] {
        for bytes in [[other, b"\n", bad].concat(), [bad, b"\n", other].concat()] {
            if matches!(other, b"x=)" | b"x=1\\" | b"(") {
                assert_sequence_excluded(&bytes);
            } else {
                assert_eq!(direct_sequence(&bytes, OriginalBytes), None);
                assert_uncertified(&bytes);
            }
        }
    }
}

#[test]
fn f3d7_cookie_lines_one_two_and_later_delimiters_never_gain_proof() {
    for (cookie, domain, status) in [
        (
            b"# coding: latin-1".as_slice(),
            DecodedUtf8,
            FactStatus::AcceptedFacts,
        ),
        (
            b"#type:ignore[coding=latin1]".as_slice(),
            DecodedUtf8,
            FactStatus::AcceptedFacts,
        ),
        (
            b"# coding: utf-8".as_slice(),
            OriginalBytes,
            FactStatus::UnsupportedSyntax,
        ),
        (
            b"#type:ignore[coding=u8]".as_slice(),
            OriginalBytes,
            FactStatus::SyntaxError,
        ),
    ] {
        for prefix in [b"".as_slice(), b"# ordinary\n"] {
            let bytes = [prefix, cookie, b"\n#type:ignore[\xff]"].concat();
            assert_eq!(direct_sequence(&bytes, OriginalBytes), None);
            let sources = [source(&bytes)];
            let (report, outcomes, trace) = bytes_with_trace(&sources);
            assert_eq!(report.files[0].status, status);
            if cookie == b"#type:ignore[coding=u8]" {
                // F3e1 initialization owns this failure before the D7 inspector.
                assert_eq!(
                    report.files[0].failure,
                    Some(failures::Failure {
                        exception: failures::Exception::SyntaxError,
                        line: 0,
                    })
                );
                assert_eq!(report.files[0].failure_line, Some(0));
                assert_eq!(report.files[0].reason, Some(source::INVALID_UTF8));
                let file = &report.files[0];
                assert_eq!(
                    (
                        file.nodes,
                        file.edges,
                        file.compatibility_nodes,
                        file.compatibility_work,
                        file.compatibility_depth,
                        file.type_ignores
                    ),
                    (0, 0, 0, 0, 0, 0)
                );
                assert!(matches!(
                    outcomes[0],
                    ByteOutcome::NotParsed(source::INVALID_UTF8)
                ));
            } else {
                assert_eq!(report.files[0].failure, None);
                parsed_once(&outcomes[0], domain);
            }
            assert_eq!(
                report.files[0].sha256,
                format!("{:x}", Sha256::digest(&bytes))
            );
            assert_baselines(&report, &trace);
        }
    }
    for comment in [
        b"# coding: latin-1".as_slice(),
        b"# coding=u8",
        b"# ordinary:",
        b"# ordinary=",
        b"#type:ignore[:valid]",
        b"#type:ignore[valid=]",
        b"#type:ignore[\xff:]",
        b"#type:ignore[=\xff]",
    ] {
        let bytes = [b"# ordinary\n#type:ignore[\xff]\n".as_slice(), comment].concat();
        assert_eq!(direct_sequence(&bytes, OriginalBytes), None);
        assert_uncertified(&bytes);
    }
    assert_sequence_certificate(b"# coding latin1\n#type:ignore[coding u8 \xff]");
}

#[test]
fn f3d7_valid_sequences_decline_and_preserve_semantics_and_supplemental_facts() {
    for (bytes, ignores) in [
        (b"# ordinary\n# final".as_slice(), 0),
        (
            b"#type:ignore\n#type:ignore[valid]\n#type:ignore_\xc3\xa9".as_slice(),
            3,
        ),
        (
            b" \t# ordinary\r\n\t#type:ignore\x0cvalid\n#type:ignore \xef\xbf\xbd".as_slice(),
            2,
        ),
    ] {
        assert_eq!(direct_sequence(bytes, OriginalBytes), None);
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(report.files[0].failure, None);
        assert_eq!(report.files[0].type_ignores, ignores);
        assert!(report.files[0].nodes > 0);
        assert_baselines(&report, &trace);
        parsed_once(&outcomes[0], OriginalBytes);
        let code = b"\n@api.get('/kept')\ndef good(): body()\n";
        let supplemented = [source(&[bytes, code].concat())];
        let (facts, _, fact_trace) = bytes_with_trace(&supplemented);
        let blank_lines = bytes.iter().filter(|&&byte| byte == b'\n').count()
            + bytes.iter().filter(|&&byte| byte == b'\r').count()
            - bytes.windows(2).filter(|pair| *pair == b"\r\n").count()
            + 1;
        let baseline = [source(
            &[vec![b'\n'; blank_lines], code[1..].to_vec()].concat(),
        )];
        let (expected, _, expected_trace) = bytes_with_trace(&baseline);
        assert_eq!(facts.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(facts.files[0].type_ignores, ignores);
        assert_eq!(facts.facts, expected.facts);
        assert_eq!(facts.diagnostics, expected.diagnostics);
        assert_eq!(fact_trace, expected_trace);
    }
}

#[test]
fn f3d7_direct_owner_precharge_every_chunk_poll_foreign_domain_and_replay() {
    for length in [255, 256, 257, 2049] {
        let bytes = [
            vec![b' '; length],
            b"# ordinary\n#type:ignore[".to_vec(),
            vec![b'T'; length],
            b"\xff]\n# final".to_vec(),
        ]
        .concat();
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
            .unwrap();
        assert_eq!(
            inspect_comment_sequence(
                &owner,
                DecodedUtf8,
                &mut |_| panic!("foreign domain charged"),
                &mut || false
            )
            .unwrap(),
            None
        );
        let expected = bytes.len()
            + std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>();
        let mut denied_ticks = 0;
        let mut denied_charges = 0;
        assert_eq!(
            inspect_comment_sequence(
                &owner,
                OriginalBytes,
                &mut |charge| {
                    denied_charges += 1;
                    assert_eq!(charge, expected);
                    Err(failures::Error::ResourceLimit)
                },
                &mut || {
                    denied_ticks += 1;
                    false
                }
            ),
            Err(failures::Error::ResourceLimit)
        );
        assert_eq!(denied_charges, 1);
        assert_eq!(denied_ticks, 1);
        let charged = std::cell::Cell::new(false);
        let mut charges = Vec::new();
        let mut ticks = 0;
        let failure = inspect_comment_sequence(
            &owner,
            OriginalBytes,
            &mut |charge| {
                charges.push(charge);
                charged.set(true);
                Ok(())
            },
            &mut || {
                ticks += 1;
                if ticks > 1 {
                    assert!(charged.get(), "linear scan preceded precharge");
                }
                false
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(failure.exception, failures::Exception::UnicodeDecodeError);
        assert_eq!(failure.line, 0);
        assert_eq!(charges, [expected]);
        assert!(ticks >= bytes.len().div_ceil(256) + 2);
        assert!(ticks <= 4096);
        for stop in 1..=ticks {
            let mut seen = 0;
            assert_eq!(
                inspect_comment_sequence(&owner, OriginalBytes, &mut |_| Ok(()), &mut || {
                    seen += 1;
                    seen == stop
                }),
                Err(failures::Error::Cancelled)
            );
            assert_eq!(seen, stop);
        }
        let mut cumulative = 0;
        for _ in 0..2 {
            assert_eq!(
                inspect_comment_sequence(
                    &owner,
                    OriginalBytes,
                    &mut |charge| {
                        cumulative += charge;
                        Ok(())
                    },
                    &mut || false
                )
                .unwrap(),
                Some(failure)
            );
        }
        assert_eq!(cumulative, 2 * expected);
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d7_pipeline_skips_ast_callback_and_keeps_reason_hash_and_policy() {
    let bytes = b"# ordinary\n \t#type:ignore[SECRET\xff]\r\n# final";
    assert_sequence_certificate(bytes);
    let sources = [source(bytes)];
    let (candidate, _, _) = bytes_with_trace(&sources);
    assert_eq!(
        candidate.identity.policy,
        "python-ruff-private-byte-facts-21"
    );
    assert_eq!(
        MALFORMED_COMMENT_SEQUENCE_IGNORE,
        "malformed UTF-8 comment-sequence type-ignore tag"
    );
    let serialized = serde_json::to_string(&candidate).unwrap();
    assert!(!serialized.contains("SECRET"));
    for compatibility_working in [Limits::default().compatibility_working, bytes.len()] {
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
            &mut |_, _, _, _, _| {
                panic!("D7 negative or resource-limited file reached AST consumer")
            },
            &mut outcomes,
        )
        .unwrap();
        let file = &report.files[0];
        if compatibility_working == bytes.len() {
            assert_eq!(file.admission, Admission::ResourceLimit);
            assert_eq!(file.failure, None);
        } else {
            assert_eq!(file.admission, Admission::InvalidSource);
            assert_eq!(file.syntax, RuffSyntax::AcceptedByRuff);
            assert_eq!(file.failure, candidate.files[0].failure);
            assert_eq!(file.failure_reason, Some(MALFORMED_COMMENT_SEQUENCE_IGNORE));
        }
        assert_eq!(file.sha256, format!("{:x}", Sha256::digest(bytes)));
        parsed_once(&outcomes[0], OriginalBytes);
    }
}

#[test]
fn f3d7_every_pipeline_poll_publication_and_finalization_roll_back_siblings() {
    let negative = [
        b"# ordinary\n".as_slice(),
        &[b' '; 600],
        b"#type:ignore[",
        &[b'T'; 600],
        b"\xff]\r\n# final",
    ]
    .concat();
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
    assert_eq!(
        control.files[1].reason,
        Some(MALFORMED_COMMENT_SEQUENCE_IGNORE)
    );
    assert!(!control.diagnostics.is_empty());
    parsed_once(&outcomes[1], OriginalBytes);
    assert!((1..=4096).contains(&ticks));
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
        for (index, (file, input)) in report.files.iter().zip(&sources).enumerate() {
            assert_eq!(file.status, FactStatus::ResourceLimit);
            assert_eq!(file.failure, None);
            assert_eq!(file.failure_line, None);
            assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&input.bytes)));
            let counts = (
                file.nodes,
                file.edges,
                file.compatibility_nodes,
                file.type_ignores,
            );
            if index == 1 {
                assert_eq!(counts, (0, 0, 0, 0));
            } else {
                let good = &control.files[0];
                assert_eq!(
                    counts,
                    (
                        good.nodes,
                        good.edges,
                        good.compatibility_nodes,
                        good.type_ignores
                    )
                );
            }
        }
    }
}
