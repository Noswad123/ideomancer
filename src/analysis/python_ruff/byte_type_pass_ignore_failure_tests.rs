//! F3d4's root-only closed pass TYPE_IGNORE certificate, not general precedence.
//! Valid UTF-8 comparisons are supplemental, not independent failure oracles.
use super::super::byte_type_ignore_failure::{
    self, inspect_attached_pass as inspect, MALFORMED_ATTACHED_PASS_IGNORE,
};
use super::*;
use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};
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

fn parsed_once(outcome: &ByteOutcome) {
    let ByteOutcome::Parsed { stats, domain } = outcome else {
        panic!("expected accepted byte parse, got {outcome:?}");
    };
    assert_eq!(*domain, OriginalBytes);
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
    assert_eq!(report.identity.policy, "python-ruff-private-byte-facts-21");
    assert_eq!(file.status, FactStatus::ParseFailure, "{report:?}");
    assert_eq!(
        file.failure,
        Some(failures::Failure {
            exception: failures::Exception::UnicodeDecodeError,
            line: 0,
        })
    );
    assert_eq!(file.failure_line, Some(0));
    assert_eq!(file.reason, Some(MALFORMED_ATTACHED_PASS_IGNORE));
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
    parsed_once(&outcomes[0]);
    assert_baselines(&report, &trace);
}

fn direct(bytes: &[u8], domain: ByteSourceDomain) -> Option<failures::Failure> {
    let mut check = || false;
    let owner =
        parse_module_checked(bytes, options(), ByteParseLimits::default(), &mut check).unwrap();
    inspect(&owner, domain, &mut |_| Ok(()), &mut || false).unwrap()
}

// Only for inputs outside every known closed certificate family.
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
    let mut check = || false;
    if let Ok(owner) =
        parse_module_checked(bytes, options(), ByteParseLimits::default(), &mut check)
    {
        assert_eq!(
            inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false).unwrap(),
            None
        );
    }
}

#[test]
fn f3d4_minimal_certificate_never_consumes_ast() {
    let bytes = b"pass #type:ignore[\xff]";
    assert_eq!(
        MALFORMED_ATTACHED_PASS_IGNORE,
        "malformed UTF-8 attached pass type-ignore tag"
    );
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
        &mut |_, _, _, _, _| panic!("D4 certificate reached AST consumer"),
        &mut outcomes,
    )
    .unwrap();
    let file = &report.files[0];
    assert_eq!(file.admission, Admission::InvalidSource);
    assert_eq!(file.syntax, RuffSyntax::AcceptedByRuff);
    assert_eq!(file.diagnostic, Some(Diagnostic::SourceSyntax));
    assert_eq!(file.failure_reason, Some(MALFORMED_ATTACHED_PASS_IGNORE));
    assert_eq!(file.failure.unwrap().line, 0);
    parsed_once(&outcomes[0]);
}

#[test]
fn f3d4_malformed_utf8_families_cross_all_physical_tails() {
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
            assert_certificate(&[b"pass #type:ignore[".as_slice(), tag, b"]", tail].concat());
        }
    }
}

#[test]
fn f3d4_nonempty_gaps_and_shared_ascii_tag_boundaries() {
    for gap in [b" ".as_slice(), b"\t", b" \t "] {
        for prefix_gap in [b"".as_slice(), b" ", b"\t"] {
            for tag in [
                b"[\xff".as_slice(),
                b"_\xff",
                b" \xff",
                b"\t\xff",
                b"#\xff",
                b"!\xc3\xa9\xff",
            ] {
                let bytes = [
                    b"pass", gap, b"#", prefix_gap, b"type:", prefix_gap, b"ignore", tag,
                ]
                .concat();
                assert_certificate(&bytes);
                let raw = type_comments::raw_comment_payload(
                    &bytes,
                    TextRange::new(((4 + gap.len()) as u32).into(), (bytes.len() as u32).into()),
                    &mut || Ok::<(), ()>(()),
                )
                .unwrap()
                .unwrap();
                assert!(raw.ignore);
                let start = raw.payload.start().to_usize();
                assert_eq!(&bytes[start..start + 6], b"ignore");
                assert_eq!(&bytes[start + 6..raw.payload.end().to_usize()], tag);
            }
        }
    }
}

#[test]
fn f3d4_exact_three_tokens_cover_raw_pass_gap_comment_and_newline() {
    let line = b"pass \t#type:ignore[\xff]";
    for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        let bytes = [line.as_slice(), tail].concat();
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
            .unwrap();
        assert_eq!(owner.tokens().len(), 3);
        for (token, (kind, start, end)) in owner.tokens().iter().zip([
            (TokenKind::Pass, 0, 4),
            (TokenKind::Comment, 6, line.len()),
            (TokenKind::Newline, line.len(), bytes.len()),
        ]) {
            assert_eq!(token.kind(), kind);
            assert_eq!(token.start().to_usize(), start);
            assert_eq!(token.end().to_usize(), end);
        }
        assert_eq!(&owner.original_bytes()[..4], b"pass");
        assert_eq!(owner.stats().parse_invocations, 1);
        assert_certificate(&bytes);
    }
}

#[test]
fn f3d4_code_at_zero_blocks_colon_equal_cookie_lookalikes() {
    for tag in [
        b"[:\xff]".as_slice(),
        b"[=\xff]",
        b"[\xff:]",
        b"[\xff=]",
        b"[coding:latin-1 \xff]",
        b"[coding=ascii \xff]",
        b"[coding:utf-8 \xff]",
        b"[coding=u8 \xff]",
        b"[notcoding: \xff]",
    ] {
        let bytes = [b"pass #type:ignore".as_slice(), tag].concat();
        assert!(direct(&bytes, OriginalBytes).is_some());
        assert_certificate(&bytes);
    }
}

#[test]
fn f3d4_no_gap_actual_type_comments_and_non_ascii_boundaries_stay_uncertified() {
    for bytes in [
        b"pass#type:ignore[\xff]".as_slice(),
        b"pass #type:\xff",
        b"pass #type:ignore\xff",
        b"pass #type:ignoreA\xff",
        b"pass #type:ignore0\xff",
        b"pass #type:ignore\xc3\xa9\xff",
        b"pass #Type:ignore[\xff]",
        b"pass #type :ignore[\xff]",
    ] {
        assert_uncertified(bytes);
    }
    // Valid Python still does not make a zero-width gap part of D4's proof.
    assert_eq!(direct(b"pass#type:ignore[valid]", OriginalBytes), None);
}

#[test]
fn f3d4_raw_coverage_rejects_bom_indent_headers_formfeed_and_extra_lines() {
    for bytes in [
        b"\xef\xbb\xbfpass #type:ignore[\xff]".as_slice(),
        b" pass #type:ignore[\xff]",
        b"\tpass #type:ignore[\xff]",
        b"\x0cpass #type:ignore[\xff]",
        b"pass\x0c#type:ignore[\xff]",
        b"pass \x0c #type:ignore[\xff]",
        b"pass #type:ignore[\x0c\xff]",
        b"pass\xc2\xa0#type:ignore[\xff]",
        b"\npass #type:ignore[\xff]",
        b"# ordinary\npass #type:ignore[\xff]",
        b"#coding:utf-8\npass #type:ignore[\xff]",
        b"pass #type:ignore[\xff]\n# ordinary",
        b"pass #type:ignore[\xff]\n\n",
        b"pass #type:ignore[\xff]\r\r",
        b"pass #type:ignore[\xff]\r\n\n",
        b"pass #type:ignore[\xff]\n ",
        b"pass #type:ignore[\xff]\r\n\t",
    ] {
        assert_uncertified(bytes);
    }
}

#[test]
fn f3d4_extra_statements_tokens_and_semicolons_do_not_gain_authority() {
    for bytes in [
        b"pass; #type:ignore[\xff]".as_slice(),
        b"pass;pass #type:ignore[\xff]",
        b"pass pass #type:ignore[\xff]",
        b"(pass) #type:ignore[\xff]",
        b"pass \\\n #type:ignore[\xff]",
        b"if True:\n pass #type:ignore[\xff]",
        b"Pass #type:ignore[\xff]",
        b"pass_ #type:ignore[\xff]",
    ] {
        assert_uncertified(bytes);
    }
    for other in [b"after()".as_slice(), b"x=)", b"pass"] {
        for bytes in [
            [b"pass #type:ignore[\xff]\n".as_slice(), other].concat(),
            [other, b"\npass #type:ignore[\xff]"].concat(),
        ] {
            assert_uncertified(&bytes);
        }
    }
}

#[test]
fn f3d4_nul_keeps_existing_source_preparation_failure() {
    for bytes in [
        b"pass #type:ignore[\xff\0]".as_slice(),
        b"\0pass #type:ignore[\xff]",
        b"pass\0 #type:ignore[\xff]",
        b"pass #type:ignore[\xff]\n\0",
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
}

#[test]
fn f3d4_foreign_domain_and_old_families_remain_separate() {
    let bytes = b"pass #type:ignore[\xff]";
    let mut check = || false;
    let owner =
        parse_module_checked(bytes, options(), ByteParseLimits::default(), &mut check).unwrap();
    assert_eq!(
        inspect(
            &owner,
            DecodedUtf8,
            &mut |_| panic!("foreign domain charged"),
            &mut || false,
        )
        .unwrap(),
        None
    );
    assert_eq!(
        byte_type_ignore_failure::inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || false)
            .unwrap(),
        None
    );
    assert_eq!(
        byte_type_ignore_failure::inspect_attached_assignment(
            &owner,
            OriginalBytes,
            &mut |_| Ok(()),
            &mut || false,
        )
        .unwrap(),
        None
    );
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
    for bytes in [
        b"#type:ignore[\xff]".as_slice(),
        b"x=1#type:ignore[\xff]",
        b"x=1#type:\xff",
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(report.files[0].status, FactStatus::ParseFailure);
        assert_ne!(report.files[0].reason, Some(MALFORMED_ATTACHED_PASS_IGNORE));
        parsed_once(&outcomes[0]);
        assert_baselines(&report, &trace);
    }
}

#[test]
fn f3d4_valid_controls_preserve_complete_facts_and_replay() {
    for (bytes, ignores) in [
        (b"pass #type:ignore".as_slice(), 1),
        (b"pass #type:ignore_\xc3\xa9\r\n", 1),
        (b"pass # ordinary \xff", 0),
    ] {
        assert_eq!(direct(bytes, OriginalBytes), None);
        let sources = [source(bytes)];
        let (byte, outcomes, trace) = bytes_with_trace(&sources);
        assert_eq!(byte.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(byte.files[0].failure, None);
        assert_eq!(byte.files[0].type_ignores, ignores);
        parsed_once(&outcomes[0]);
        assert_baselines(&byte, &trace);
        if std::str::from_utf8(bytes).is_ok() {
            let mut text_trace = Vec::new();
            let text = extract_impl(
                &sources,
                |_| false,
                SemanticLimits::default(),
                Some(&mut text_trace),
            )
            .unwrap();
            assert_eq!(text.files[0].status, FactStatus::AcceptedFacts);
            assert_eq!(byte.facts, text.facts);
            assert_eq!(byte.diagnostics, text.diagnostics);
            assert_eq!(trace, text_trace);
        }
    }
}

#[test]
fn f3d4_static_reason_redacts_payload_and_retains_text_policy() {
    let sources = [source(b"pass #type:ignore[SECRET\xff]")];
    let (report, _, trace) = bytes_with_trace(&sources);
    assert_eq!(report.files[0].status, FactStatus::ParseFailure);
    let reason: &'static str = report.files[0].reason.unwrap();
    assert_eq!(reason, MALFORMED_ATTACHED_PASS_IGNORE);
    assert_eq!(
        report.files[0].failure.unwrap().message(),
        "UnicodeDecodeError at line 0; source not analyzed"
    );
    let serialized = serde_json::to_string(&report).unwrap();
    for secret in ["SECRET", "offset", "position", "0xff", "parse_failure"] {
        assert!(!serialized.contains(secret));
    }
    assert_baselines(&report, &trace);
    let text = extract_fact_candidates(&sources).unwrap();
    assert_eq!(text.identity.policy, "python-ruff-private-facts-7");
    assert_ne!(text.files[0].status, FactStatus::AcceptedFacts);
    assert_ne!(text.identity.sha256, report.identity.sha256);
}

#[test]
fn f3d4_exact_owner_reference_precharge_and_every_poll_cancel_without_retention() {
    for length in [0, 235, 236, 237, 255, 256, 257, 600] {
        let bytes = [
            b"pass #type:ignore[".as_slice(),
            &[b'T'; 600][..length],
            b"\xff]",
        ]
        .concat();
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), ByteParseLimits::default(), &mut check)
            .unwrap();
        let mut charges = Vec::new();
        let ticks = std::cell::Cell::new(0);
        let mut at_charge = 0;
        let failure = inspect(
            &owner,
            OriginalBytes,
            &mut |charge| {
                at_charge = ticks.get();
                charges.push(charge);
                Ok(())
            },
            &mut || {
                ticks.set(ticks.get() + 1);
                false
            },
        )
        .unwrap()
        .unwrap();
        // The existing Proof is one owner reference, not a copied tag or new witness.
        assert_eq!(
            charges,
            [bytes.len()
                + std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>()]
        );
        assert!(at_charge <= 2, "scan began before precharge");
        assert_eq!(failure.exception, failures::Exception::UnicodeDecodeError);
        assert_eq!(failure.line, 0);
        assert!(ticks.get() >= bytes.len().div_ceil(256) + 2);
        assert!(ticks.get() <= 4096);
        for stop in 1..=ticks.get() {
            let mut seen = 0;
            assert_eq!(
                inspect(&owner, OriginalBytes, &mut |_| Ok(()), &mut || {
                    seen += 1;
                    seen == stop
                }),
                Err(failures::Error::Cancelled)
            );
        }
        let mut denied_ticks = 0;
        let mut denied_charges = 0;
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
                },
            ),
            Err(failures::Error::ResourceLimit)
        );
        assert_eq!(denied_charges, 1);
        assert_eq!(denied_ticks, at_charge);
        let mut repeated = Vec::new();
        assert_eq!(
            inspect(
                &owner,
                OriginalBytes,
                &mut |charge| {
                    repeated.push(charge);
                    Ok(())
                },
                &mut || false,
            )
            .unwrap(),
            Some(failure)
        );
        assert_eq!(repeated, charges);
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d4_two_mib_cap_is_inclusive_and_checked_before_charge() {
    let cap = 2 * 1024 * 1024;
    for length in [cap, cap + 1] {
        let mut bytes = b"pass #type:ignore[".to_vec();
        bytes.resize(length - 2, b'T');
        bytes.extend_from_slice(b"\xff]");
        let mut limits = ByteParseLimits::default();
        // Only the parser fixture admits one extra byte, to exercise D4's own cap.
        limits.lexer.input_bytes = length;
        let mut check = || false;
        let owner = parse_module_checked(&bytes, options(), limits, &mut check).unwrap();
        let mut charges = Vec::new();
        let result = inspect(
            &owner,
            OriginalBytes,
            &mut |charge| {
                charges.push(charge);
                Ok(())
            },
            &mut || false,
        );
        if length == cap {
            assert_eq!(result.unwrap().unwrap().line, 0);
            assert_eq!(
                charges,
                [length
                    + std::mem::size_of::<&ruff_python_parser::byte::AcceptedByteModule<'_, '_>>()]
            );
        } else {
            assert_eq!(result, Err(failures::Error::ResourceLimit));
            assert!(charges.is_empty());
        }
        assert_eq!(owner.stats().parse_invocations, 1);
    }
}

#[test]
fn f3d4_pipeline_cancellation_rolls_back_siblings_through_publication() {
    let negative = [b"pass #type:ignore[".as_slice(), &[b'T'; 600], b"\xff]"].concat();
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
    assert!((1..=4096).contains(&ticks));
    let good = &sources[..1];
    let (single, _, single_trace) = bytes_with_trace(good);
    let (combined, _, combined_trace) = bytes_with_trace(&sources);
    assert_eq!(
        combined
            .facts
            .iter()
            .filter(|fact| fact.path == good[0].path)
            .cloned()
            .collect::<Vec<_>>(),
        single.facts
    );
    assert_eq!(combined.diagnostics, single.diagnostics);
    assert_eq!(combined_trace, single_trace);
    for (point, ordinal) in (1..=ticks).map(|n| (Checkpoint::Compatibility, n)).chain([
        (Checkpoint::PostDrop, 1),
        (Checkpoint::Output, 1),
        (Checkpoint::Final, 1),
    ]) {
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
        for (index, file) in report.files.iter().enumerate() {
            assert_eq!(file.status, FactStatus::ResourceLimit);
            assert_eq!(file.failure, None);
            assert_eq!(file.failure_line, None);
            assert_eq!(
                file.sha256,
                format!("{:x}", Sha256::digest(&sources[index].bytes))
            );
            let counters = (
                file.nodes,
                file.edges,
                file.compatibility_nodes,
                file.type_ignores,
            );
            if index == 0 {
                let good = &control.files[0];
                assert_eq!(
                    counters,
                    (
                        good.nodes,
                        good.edges,
                        good.compatibility_nodes,
                        good.type_ignores
                    )
                );
            } else {
                assert_eq!(counters, (0, 0, 0, 0));
            }
        }
    }
}

#[test]
fn f3d4_resource_limits_do_not_publish_or_refund_source_reservations() {
    let first = b"pass #type:ignore[\xff]";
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
            parsed_once(&outcomes[0]);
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
    parsed_once(&outcomes[0]);
    assert_eq!(
        report.files[0].failure_reason,
        Some(MALFORMED_ATTACHED_PASS_IGNORE)
    );
    assert_eq!(report.files[0].failure.unwrap().line, 0);
    assert!(matches!(
        outcomes[1],
        ByteOutcome::NotParsed("source resource limit")
    ));
    assert_eq!(report.files[1].admission, Admission::ResourceLimit);
    assert_eq!(report.files[1].failure, None);
}
