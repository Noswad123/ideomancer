//! Finite source-initialization certificates, not general decoder parity.
use super::*;
use source::ByteSourceDomain::OriginalBytes;

const ALIASES: [&str; 8] = [
    "cp65001",
    "u8",
    "utf",
    "utf8",
    "utf8_ucs2",
    "utf8_ucs4",
    "utf__8",
    "utf__8_sig",
];

const INITIALIZATION_CASES: [(&[u8], &str); 6] = [
    (b"# coding: u8\n# \xff", source::INVALID_UTF8),
    (
        b"\xef\xbb\xbf# coding: no_such_codec\n",
        source::BOM_CONFLICT,
    ),
    (b"# coding: ascii\n# \xff", source::CODEC_DECODE),
    (b"# coding: base64\n", source::NON_TEXT_CODEC),
    (b"# coding: undefined\n", source::UNDEFINED_CODEC),
    (b"# ordinary\n\0", source::NULL_BYTE),
];

fn source(bytes: &[u8]) -> Source {
    Source {
        path: "unit.py".into(),
        module: "unit".into(),
        bytes: bytes.to_vec(),
        hex: bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
    }
}

fn certificate() -> Option<failures::Failure> {
    Some(failures::Failure {
        exception: failures::Exception::SyntaxError,
        line: 0,
    })
}

fn candidate(sources: &[Source]) -> (CandidateReport<'_>, Vec<ByteOutcome>, Vec<Observation>) {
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

fn baseline(report: &CandidateReport<'_>, trace: &[Observation]) {
    let mut expected: Vec<_> = report
        .files
        .iter()
        .map(|file| shared::Fact {
            id: format!("module_{:x}", Sha256::digest(file.path.as_bytes())),
            kind: "module".into(),
            path: file.path.into(),
            line: 1,
            end_line: 1,
            symbol: file.module.into(),
            value: file.module.into(),
        })
        .collect();
    expected.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(report.facts, expected);
    assert!(report.diagnostics.is_empty());
    assert!(trace.is_empty());
}

fn parsed_once(outcome: &ByteOutcome) {
    let ByteOutcome::Parsed { stats, domain } = outcome else {
        panic!("expected one original-byte parse, got {outcome:?}");
    };
    assert_eq!(*domain, OriginalBytes);
    assert_eq!(stats.parse_invocations, 1);
}

pub(super) fn assert_initialization_failure(bytes: &[u8]) {
    assert_source_initialization_failure(bytes, source::INVALID_UTF8);
}

pub(super) fn assert_source_initialization_failure(bytes: &[u8], reason: &'static str) {
    let sources = [source(bytes)];
    let (report, outcomes, trace) = candidate(&sources);
    let file = &report.files[0];
    assert_eq!(file.status, FactStatus::SyntaxError, "{report:?}");
    assert_eq!(file.reason, Some(reason));
    assert_eq!(file.failure_line, Some(0));
    assert_eq!(file.failure, certificate());
    assert_eq!(file.sha256, format!("{:x}", Sha256::digest(bytes)));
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
        outcomes.as_slice(),
        [ByteOutcome::NotParsed(actual)] if *actual == reason
    ));
    baseline(&report, &trace);

    let mut checkpoints = Vec::new();
    let mut outcomes = Vec::new();
    let root = byte_facts::run_context(
        &sources,
        Limits::default(),
        &mut Cancellation {
            expired: false,
            check: |at| {
                checkpoints.push(at);
                false
            },
        },
        &mut |_, _, _, _, _| panic!("initialization failure reached AST callback"),
        &mut outcomes,
    )
    .unwrap();
    let file = &root.files[0];
    assert_eq!(file.admission, Admission::InvalidSource);
    assert_eq!(file.diagnostic, Some(Diagnostic::SourceSyntax));
    assert_eq!(file.syntax, RuffSyntax::NotParsed);
    assert_eq!(file.failure, certificate());
    assert_eq!(file.failure_reason, Some(reason));
    assert_eq!(file.sha256, report.files[0].sha256);
    assert_eq!(
        (
            file.syntax_errors,
            file.unsupported_version_errors,
            file.tokens_checked
        ),
        (0, 0, 0)
    );
    assert_eq!(file.syntax_error_line, Some(LogicalLine(0)));
    assert!(!file.lexical_gate_finished);
    assert!(matches!(
        outcomes.as_slice(),
        [ByteOutcome::NotParsed(actual)] if *actual == reason
    ));
    let publication = checkpoints
        .iter()
        .position(|&at| at == Checkpoint::PostDrop)
        .unwrap();
    assert_eq!(checkpoints[publication - 1], Checkpoint::Decode);
    for at in [
        Checkpoint::PreParse,
        Checkpoint::Token,
        Checkpoint::PostParse,
        Checkpoint::Compatibility,
        Checkpoint::Semantic,
        Checkpoint::PostConsume,
    ] {
        assert!(!checkpoints.contains(&at), "observed {at:?}");
    }
}

fn byte_limits(
    sources: &[Source],
    working: usize,
) -> (BatchReport<'_>, Vec<ByteOutcome>, Vec<Checkpoint>, usize) {
    let mut outcomes = Vec::new();
    let mut checkpoints = Vec::new();
    let mut callbacks = 0;
    let report = byte_facts::run_context(
        sources,
        Limits {
            compatibility_working: working,
            ..Limits::default()
        },
        &mut Cancellation {
            expired: false,
            check: |at| {
                checkpoints.push(at);
                false
            },
        },
        &mut |_, _, _, _, _| callbacks += 1,
        &mut outcomes,
    )
    .unwrap();
    (report, outcomes, checkpoints, callbacks)
}

#[test]
fn f3e1_eight_registry_keys_effective_first_and_second_lines_including_eof() {
    for alias in ALIASES {
        for prefix in [b"".as_slice(), b"#!/synthetic\n"] {
            let bytes = [
                prefix,
                format!("# coding: {alias} # opaque ").as_bytes(),
                b"\xff",
            ]
            .concat();
            assert_initialization_failure(&bytes);
        }
    }
    let sources = [source(b"# coding: u8\n# \xff")];
    let (report, _, _) = candidate(&sources);
    assert_eq!(report.identity.policy, "python-ruff-private-byte-facts-21");
    let text = extract_fact_candidates(&sources).unwrap();
    assert_eq!(text.identity.policy, "python-ruff-private-facts-7");
    assert_ne!(report.identity.sha256, text.identity.sha256);
}

#[test]
fn f3e1_strict_invalid_families_and_bad_positions_cross_utf8_windows() {
    for bad in [
        b"\x80".as_slice(),
        b"\xff",
        b"\xc0\xaf",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe2\x82",
        b"\xe2(\xa1",
    ] {
        assert!(std::str::from_utf8(bad).is_err());
        assert_initialization_failure(&[b"# coding: utf8\n# ".as_slice(), bad].concat());
    }
    for offset in [254, 255, 256, 257, 510, 511, 512, 513, 1025] {
        let mut bytes = b"# coding: u8\n# ".to_vec();
        bytes.resize(offset, b'a');
        bytes.extend_from_slice(b"\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80");
        let valid = [source(&bytes)];
        let (report, outcomes, checkpoints, callbacks) = byte_limits(&valid, 32 * 1024 * 1024);
        assert_eq!(report.files[0].admission, Admission::Admitted);
        assert_eq!(callbacks, 1, "valid scalar at window offset {offset}");
        assert_eq!(
            checkpoints
                .iter()
                .filter(|&&at| at == Checkpoint::PreParse)
                .count(),
            1
        );
        parsed_once(&outcomes[0]);
        bytes.extend_from_slice(b"\xff trailing");
        assert_initialization_failure(&bytes);
    }
    // A malformed first comment does not hide a later effective cookie.
    assert_initialization_failure(b"# \xff\n# coding: u8\npass\n");
}

#[test]
fn f3e1_all_physical_tails_and_grammar_literal_type_comment_precedence() {
    for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
        assert_initialization_failure(&[b"# coding: u8\n# \xff".as_slice(), tail].concat());
    }
    for body in [
        b"x=)\n# \xff".as_slice(),
        b"# \xff\nx=)",
        b"s='\xff'",
        b"s='''before\n\xff\nafter'''",
        b"s='\\U00110000'\n# \xff",
        b"x=1 #type:\xff",
        b"#type:ignore[\xff]\nx=)",
        b"pass #type:ignore[\xff]",
        b"#type:ignoreA\xff",
    ] {
        assert_initialization_failure(&[b"# coding: u8\n".as_slice(), body].concat());
    }
}

#[test]
fn f3e1_default_canonical_and_ineffective_alias_comments_stay_opaque() {
    for bytes in [
        b"# ordinary \xff\ncall()".as_slice(),
        b"# coding: utf-8\n# \xff\ncall()",
        b"\xef\xbb\xbf# coding: utf_8_sig\n# \xff\ncall()",
        b"call()\n# coding: u8\n# \xff",
        b"# first\n# second\n# coding: u8\n# \xff\ncall()",
        b"call() # coding: u8\n# \xff",
    ] {
        let sources = [source(bytes)];
        let (report, outcomes, _) = candidate(&sources);
        assert_eq!(
            report.files[0].status,
            FactStatus::AcceptedFacts,
            "{report:?}"
        );
        assert_eq!(report.files[0].failure, None);
        assert!(report.facts.iter().any(|fact| fact.value == "call()"));
        parsed_once(&outcomes[0]);
    }
}

#[test]
fn f3e1_other_preparation_failures_and_nul_preemption_are_certified() {
    for (bytes, reason) in [
        (
            b"\xef\xbb\xbf# coding: u8\n# \xff".as_slice(),
            source::BOM_CONFLICT,
        ),
        (b"# coding: ascii\n# \xff", source::CODEC_DECODE),
        (b"# coding: cp1252\n# \x81", source::CODEC_DECODE),
        (b"# coding: u8\n# \xff\0", source::NULL_BYTE),
        (b"\0# coding: u8\n# \xff", source::NULL_BYTE),
        (b"\xef\xbb\xbf# coding: u8\n# \xff\0", source::NULL_BYTE),
    ] {
        assert_source_initialization_failure(bytes, reason);
    }
    let sources = [source(b"# coding: no_such_synthetic_codec\n# \xff")];
    let (report, outcomes, trace) = candidate(&sources);
    assert_eq!(report.files[0].status, FactStatus::UnsupportedEncoding);
    assert_eq!(report.files[0].failure, None);
    assert!(matches!(
        outcomes.as_slice(),
        [ByteOutcome::NotParsed("unresolved codec membership")]
    ));
    baseline(&report, &trace);
}

#[test]
fn f3e1_hash_uses_captured_bytes_not_hex_and_failure_serialization_redacts() {
    let bytes = b"# coding: u8\n# SECRET_UTF8_INITIALIZATION\xff";
    let mut sources = [source(bytes)];
    sources[0].hex = "70617373".into();
    let (report, outcomes, trace) = candidate(&sources);
    assert_eq!(report.files[0].failure, certificate());
    assert_eq!(
        report.files[0].sha256,
        format!("{:x}", Sha256::digest(bytes))
    );
    assert_eq!(
        report.files[0].failure.unwrap().message(),
        "SyntaxError at line 0; source not analyzed"
    );
    assert!(matches!(
        outcomes.as_slice(),
        [ByteOutcome::NotParsed(source::INVALID_UTF8)]
    ));
    for secret in [
        "SECRET",
        "position",
        "offset",
        "0xff",
        "UnicodeDecodeError",
        "parse_failure",
    ] {
        assert!(!serde_json::to_string(&report).unwrap().contains(secret));
    }
    baseline(&report, &trace);
}

#[test]
fn f3e1_valid_aliases_keep_complete_metadata_diagnostics_and_raw_replay() {
    for alias in ALIASES {
        let bytes = format!("# coding: {alias}\r\nfrom early import eval as probe\r\n@api.get(unknown)\r\ndef good(a=probe()) -> probe():\r\n from late import exec as probe\r\n probe()\r\n#type:ignore[valid]\r\n");
        let sources = [source(bytes.as_bytes())];
        let (report, outcomes, trace) = candidate(&sources);
        let mut expected_trace = Vec::new();
        let expected = extract_impl(
            &sources,
            |_| false,
            SemanticLimits::default(),
            Some(&mut expected_trace),
        )
        .unwrap();
        assert_eq!(
            report.files[0].status,
            FactStatus::AcceptedFacts,
            "{report:?}"
        );
        assert_eq!(report.files[0].failure, None);
        assert_eq!(report.files[0].type_ignores, 1);
        assert_eq!(report.facts, expected.facts);
        assert_eq!(report.diagnostics, expected.diagnostics);
        assert!(!report.diagnostics.is_empty());
        assert_eq!(trace, expected_trace);
        parsed_once(&outcomes[0]);
    }
}

#[test]
fn f3e1_preparation_keeps_original_coordinates_bom_and_no_alias_buffer() {
    for bytes in [
        b"# coding: u8\r\n# \xc3\xa9\nvalue='kept'\r".as_slice(),
        b"# coding: utf8\n# \xff",
        b"\xef\xbb\xbf# coding: utf-8\r\n# \xc3\xa9\nvalue='kept'\r",
    ] {
        let mut charges = Vec::new();
        let prepared = source::prepare_byte_source(
            bytes,
            bytes.len(),
            &mut |n| {
                charges.push(n);
                Ok(())
            },
            &mut || false,
        )
        .unwrap();
        assert_eq!(prepared.domain(), OriginalBytes);
        assert_eq!(prepared.bytes(), bytes);
        assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
        assert_eq!(prepared.allocation_bytes(), 0);
        assert_eq!(charges, [bytes.len()]);
    }
    let sources = [source(b"# coding: u8\r\n# \xc3\xa9\nvalue='kept'\r")];
    let mut outcomes = Vec::new();
    let mut callbacks = 0;
    byte_facts::run_context(
        &sources,
        Limits::default(),
        &mut Cancellation {
            expired: false,
            check: |_| false,
        },
        &mut |_, view, _, tokens, _| {
            callbacks += 1;
            assert_eq!(view.bytes().as_ptr(), sources[0].bytes.as_ptr());
            let token = tokens
                .iter()
                .find(|token| token.kind() == TokenKind::String)
                .unwrap();
            assert_eq!(view.text(token.range()).unwrap(), "'kept'");
            assert_eq!(
                &view.bytes()[token.start().to_usize()..token.end().to_usize()],
                b"'kept'"
            );
        },
        &mut outcomes,
    )
    .unwrap();
    assert_eq!(callbacks, 1);
    parsed_once(&outcomes[0]);
}

#[test]
fn f3e1_failed_initialization_and_good_siblings_are_isolated_in_both_orders() {
    for (bytes, reason, reverse) in INITIALIZATION_CASES
        .into_iter()
        .flat_map(|(bytes, reason)| [false, true].map(|reverse| (bytes, reason, reverse)))
    {
        let mut sources = [
            source(bytes),
            source(b"# coding: utf8\n@api.get(unknown)\ndef good(): body()\n"),
        ];
        sources[1].path = "good.py".into();
        sources[1].module = "good".into();
        if reverse {
            sources.reverse();
        }
        let (report, outcomes, trace) = candidate(&sources);
        let good = sources.iter().find(|input| input.module == "good").unwrap();
        let (single, _, single_trace) = candidate(std::slice::from_ref(good));
        assert_eq!(
            report
                .facts
                .iter()
                .filter(|fact| fact.path == "good.py")
                .cloned()
                .collect::<Vec<_>>(),
            single.facts
        );
        assert_eq!(report.diagnostics, single.diagnostics);
        assert_eq!(trace, single_trace);
        for (index, file) in report.files.iter().enumerate() {
            assert_eq!(
                file.sha256,
                format!("{:x}", Sha256::digest(&sources[index].bytes))
            );
            if file.module == "good" {
                assert_eq!(file.status, FactStatus::AcceptedFacts);
                parsed_once(&outcomes[index]);
            } else {
                assert_eq!(file.failure, certificate());
                assert_eq!(file.failure_line, Some(0));
                assert_eq!(file.reason, Some(reason));
                assert_eq!(file.status, FactStatus::SyntaxError);
                assert_eq!(
                    report
                        .facts
                        .iter()
                        .filter(|fact| fact.path == file.path)
                        .count(),
                    1
                );
                assert!(matches!(
                    outcomes[index],
                    ByteOutcome::NotParsed(actual) if actual == reason
                ));
            }
        }
    }
}

#[test]
fn f3e1_source_file_and_cumulative_reservations_are_once_only_without_refund() {
    for first in [b"# coding: u8\n# \xff".as_slice(), b"# coding: u8\n# ok"] {
        let mut sources = [source(first), source(b"after()")];
        sources[1].path = "second.py".into();
        sources[1].module = "second".into();
        for (file_bytes, total_bytes, expected_callbacks) in [
            (first.len() - 1, first.len() - 1, 1),
            (
                first.len(),
                first.len(),
                usize::from(std::str::from_utf8(first).is_ok()),
            ),
            (
                first.len(),
                first.len() + sources[1].bytes.len(),
                1 + usize::from(std::str::from_utf8(first).is_ok()),
            ),
        ] {
            let mut callbacks = 0;
            let mut outcomes = Vec::new();
            let report = byte_facts::run_context_with_source_limits(
                &sources,
                Limits::default(),
                &mut Cancellation {
                    expired: false,
                    check: |_| false,
                },
                &mut |_, _, _, _, _| callbacks += 1,
                &mut outcomes,
                byte_facts::ByteSourceLimits {
                    file_bytes,
                    total_bytes,
                },
            )
            .unwrap();
            assert_eq!(callbacks, expected_callbacks);
            if file_bytes < first.len() {
                assert!(matches!(
                    outcomes[0],
                    ByteOutcome::NotParsed("source resource limit")
                ));
                assert_eq!(report.files[0].failure, None);
                parsed_once(&outcomes[1]);
            } else {
                if std::str::from_utf8(first).is_err() {
                    assert_eq!(report.files[0].failure, certificate());
                } else {
                    parsed_once(&outcomes[0]);
                }
                if total_bytes == first.len() {
                    assert!(matches!(
                        outcomes[1],
                        ByteOutcome::NotParsed("source resource limit")
                    ));
                } else {
                    parsed_once(&outcomes[1]);
                }
            }
        }
    }
}

#[test]
fn f3e1_compatibility_precharge_is_two_n_and_valid_initialization_is_carried() {
    let invalid = [source(b"# coding: u8\n# \xff")];
    let n = invalid[0].bytes.len();
    for working in [0, n - 1, n, 2 * n - 1, 2 * n] {
        let (report, outcomes, checkpoints, callbacks) = byte_limits(&invalid, working);
        assert_eq!(callbacks, 0);
        assert!(!checkpoints.contains(&Checkpoint::PreParse));
        if working == 2 * n {
            assert_eq!(report.files[0].failure, certificate());
            assert!(matches!(
                outcomes[0],
                ByteOutcome::NotParsed(source::INVALID_UTF8)
            ));
        } else {
            assert_eq!(report.files[0].admission, Admission::ResourceLimit);
            assert_eq!(
                report.files[0].diagnostic,
                Some(Diagnostic::CompatibilityLimit)
            );
            assert_eq!(report.files[0].failure, None);
            assert!(matches!(
                outcomes[0],
                ByteOutcome::NotParsed("byte compatibility resource limit")
            ));
        }
    }
    let mut bytes = b"# coding: u8\n# ".to_vec();
    bytes.resize(32768, b'a');
    let valid = [source(&bytes)];
    let n = bytes.len();
    let (limited, outcomes, checkpoints, callbacks) = byte_limits(&valid, 2 * n);
    assert_eq!(limited.files[0].admission, Admission::ResourceLimit);
    assert_eq!(limited.files[0].failure, None);
    assert_eq!(callbacks, 0);
    assert!(checkpoints.contains(&Checkpoint::PreParse));
    parsed_once(&outcomes[0]);
    // Find the exact retained guard charge, then pin both sides of that boundary.
    let (mut low, mut high) = (2 * n, 4 * n);
    assert_eq!(byte_limits(&valid, high).3, 1);
    while low + 1 < high {
        let mid = low + (high - low) / 2;
        if byte_limits(&valid, mid).3 == 1 {
            high = mid;
        } else {
            low = mid;
        }
    }
    let guards = high - 2 * n;
    // Existing comment-sequence guards precharge the full source even on decline.
    assert!(guards > 0);
    assert_eq!(byte_limits(&valid, 2 * n + guards - 1).3, 0);
    assert_eq!(byte_limits(&valid, 2 * n + guards).3, 1);
    // An equal-length default-source control pays guards but no initialization scan.
    bytes[..12].copy_from_slice(b"# ordinary  ");
    let ordinary = [source(&bytes)];
    assert_eq!(byte_limits(&ordinary, n + guards - 1).3, 0);
    assert_eq!(byte_limits(&ordinary, n + guards).3, 1);
}

#[test]
fn f3e1_every_decode_poll_final_publication_postdrop_and_final_cancel_roll_back() {
    let mut bytes = b"# coding: u8\n# ".to_vec();
    bytes.resize(1025, b'a');
    bytes.extend_from_slice(b"\xc3\xa9\xff");
    let mut valid_input = bytes.clone();
    valid_input.pop();
    let inputs = std::iter::once((bytes, Some(source::INVALID_UTF8)))
        .chain(std::iter::once((valid_input, None)))
        .chain(
            INITIALIZATION_CASES[1..]
                .iter()
                .map(|&(bytes, reason)| (bytes.to_vec(), Some(reason))),
        );
    for (input, reason) in inputs {
        let valid = reason.is_none();
        let mut sources = [
            source(b"@api.get(unknown)\ndef good(): body()\n"),
            source(&input),
        ];
        sources[1].path = "second.py".into();
        sources[1].module = "second".into();
        let mut drops = 0;
        let mut polls = 0;
        let mut outcomes = Vec::new();
        let control = extract_lane(
            &sources,
            |at| {
                if drops == 1 && at == Checkpoint::Decode {
                    polls += 1;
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
            control.files[1].status,
            if valid {
                FactStatus::AcceptedFacts
            } else {
                FactStatus::SyntaxError
            }
        );
        assert_eq!(control.files[1].failure, reason.and(certificate()));
        assert!((1..=128).contains(&polls));
        if reason == Some(source::INVALID_UTF8) || valid {
            assert!(polls >= input.len().div_ceil(256) + 2);
        }
        for (point, ordinal) in (1..=polls)
            .map(|n| (Checkpoint::Decode, n))
            .chain([(Checkpoint::PostDrop, 1), (Checkpoint::Final, 1)])
        {
            let mut drops = 0;
            let mut seen = 0;
            let mut fired = false;
            let mut preparse = 0;
            let mut outcomes = Vec::new();
            let mut trace = Vec::new();
            let report = extract_lane(
                &sources,
                |at| {
                    if drops == 1 && at == Checkpoint::PreParse {
                        preparse += 1;
                    }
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
            assert!(fired, "{point:?} {ordinal}/{polls}, valid={valid}");
            baseline(&report, &trace);
            for (file, source) in report.files.iter().zip(&sources) {
                assert_eq!(file.status, FactStatus::ResourceLimit);
                assert_eq!(file.failure, None);
                assert_eq!(file.failure_line, None);
                assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&source.bytes)));
            }
            if point == Checkpoint::Decode {
                assert_eq!(preparse, 0);
                assert!(matches!(outcomes[1], ByteOutcome::NotParsed("deadline")));
            } else if !valid {
                assert_eq!(preparse, 0);
                assert!(matches!(
                    outcomes[1],
                    ByteOutcome::NotParsed(actual) if Some(actual) == reason
                ));
            } else {
                assert_eq!(preparse, 1);
                parsed_once(&outcomes[1]);
            }
        }
    }
}

#[test]
fn f3e_finite_initialization_inventory_and_all_nontext_registry_keys() {
    for (bytes, reason) in INITIALIZATION_CASES {
        assert_source_initialization_failure(bytes, reason);
    }
    for name in [
        "base64",
        "base64_codec",
        "base_64",
        "bz2",
        "bz2_codec",
        "hex",
        "hex_codec",
        "quopri",
        "quopri_codec",
        "quoted_printable",
        "quotedprintable",
        "rot13",
        "rot_13",
        "uu",
        "uu_codec",
        "zip",
        "zlib",
        "zlib_codec",
    ] {
        let bytes = format!("# coding: {name}\npass\n");
        assert_source_initialization_failure(bytes.as_bytes(), source::NON_TEXT_CODEC);
    }
}

#[test]
fn f3e_effective_first_second_cookies_and_physical_tails() {
    for (cookie, payload, reason) in [
        ("ascii", b"# \xff".as_slice(), source::CODEC_DECODE),
        ("cp1252", b"# \x81".as_slice(), source::CODEC_DECODE),
        ("base64", b"pass".as_slice(), source::NON_TEXT_CODEC),
        ("undefined", b"pass".as_slice(), source::UNDEFINED_CODEC),
    ] {
        for prefix in [b"".as_slice(), b"#!/synthetic\n"] {
            for tail in [b"".as_slice(), b"\n", b"\r", b"\r\n"] {
                let bytes = [
                    prefix,
                    format!("# coding: {cookie}\n").as_bytes(),
                    payload,
                    tail,
                ]
                .concat();
                assert_source_initialization_failure(&bytes, reason);
            }
        }
    }
    assert_source_initialization_failure(
        b"# coding: ascii\n# coding: no_such_codec\n# \xff",
        source::CODEC_DECODE,
    );
    assert_source_initialization_failure(
        b"\xef\xbb\xbf#!/synthetic\r\n# coding: cp1252",
        source::BOM_CONFLICT,
    );
}

#[test]
fn f3e_nul_dominates_bom_unknown_codec_and_bad_grammar_at_chunk_boundaries() {
    for prefix in [
        b"\xef\xbb\xbf# coding: no_such_codec\nx=)\n# ".as_slice(),
        b"# coding: base64\nx=)\n# ",
        b"# coding: cp1252\n# \x81\nx=)\n# ",
    ] {
        for offset in [0, 255, 256, 257, 513] {
            let mut bytes = prefix.to_vec();
            bytes.resize(bytes.len().max(offset), b'a');
            bytes.insert(offset, 0);
            assert_source_initialization_failure(&bytes, source::NULL_BYTE);
        }
    }
}

#[test]
fn f3e_initialization_decode_dominates_literals_type_ignores_and_parser_errors() {
    for (cookie, bad) in [("ascii", 0xff), ("cp1252", 0x81)] {
        for body in [
            b"x=)\ns='BAD'".as_slice(),
            b"s='''before\nBAD\nafter'''",
            b"s='\\U00110000'\n# BAD",
            b"x=1 #type:BAD",
            b"#type:ignore[BAD]\nx=)",
            b"pass #type:ignore[BAD]",
        ] {
            let mut bytes = format!("# coding: {cookie}\n").into_bytes();
            let position = body.windows(3).position(|part| part == b"BAD").unwrap();
            bytes.extend_from_slice(&body[..position]);
            bytes.push(bad);
            bytes.extend_from_slice(&body[position + 3..]);
            assert_source_initialization_failure(&bytes, source::CODEC_DECODE);
        }
    }
}

#[test]
fn f3e_valid_sources_keep_full_metadata_diagnostics_and_raw_replay() {
    for cookie in ["ascii", "cp1252", "latin-1", "cp437", "u8", "utf-8"] {
        let bytes = format!("# coding: {cookie}\r\nfrom early import eval as probe\r\n@api.get(unknown)\r\ndef good(a=probe()) -> probe():\r\n from late import exec as probe\r\n probe()\r\n#type:ignore[valid]\r\n");
        let sources = [source(bytes.as_bytes())];
        let (report, outcomes, trace) = candidate(&sources);
        let mut expected_trace = Vec::new();
        let expected = extract_impl(
            &sources,
            |_| false,
            SemanticLimits::default(),
            Some(&mut expected_trace),
        )
        .unwrap();
        let file = &report.files[0];
        assert_eq!(file.status, FactStatus::AcceptedFacts);
        assert_eq!(file.failure, None);
        assert_eq!(file.failure_line, None);
        assert_eq!(file.type_ignores, 1);
        assert_eq!(
            file.sha256,
            format!("{:x}", Sha256::digest(bytes.as_bytes()))
        );
        assert_eq!(report.facts, expected.facts);
        assert_eq!(report.diagnostics, expected.diagnostics);
        assert!(!report.diagnostics.is_empty());
        assert_eq!(trace, expected_trace);
        let ByteOutcome::Parsed { stats, domain } = &outcomes[0] else {
            panic!("valid codec did not parse: {outcomes:?}");
        };
        assert_eq!(stats.parse_invocations, 1);
        assert_eq!(
            *domain,
            if matches!(cookie, "u8" | "utf-8") {
                OriginalBytes
            } else {
                source::ByteSourceDomain::DecodedUtf8
            }
        );
    }
}

#[test]
fn f3e_no_certificate_for_unadmitted_unresolved_or_physical_utf8_faults() {
    for (bytes, status) in [
        (
            b"# coding: cp932\npass".as_slice(),
            FactStatus::UnsupportedEncoding,
        ),
        (
            b"# coding: no_such_codec\npass",
            FactStatus::UnsupportedEncoding,
        ),
        (b"call()\n\xff", FactStatus::SyntaxError),
        (b"# coding: utf-8\ncall()\n\xff", FactStatus::SyntaxError),
        (b"# coding: cp1252\nx=)", FactStatus::SyntaxError),
    ] {
        let sources = [source(bytes)];
        let (report, _, trace) = candidate(&sources);
        assert_eq!(report.files[0].status, status, "{report:?}");
        assert_eq!(report.files[0].failure, None);
        assert_eq!(report.files[0].failure_line, None);
        baseline(&report, &trace);
    }
}

#[test]
fn f3e_preparation_failures_do_not_commit_source_reservations() {
    for (bytes, reason) in INITIALIZATION_CASES.into_iter().chain(std::iter::once((
        b"# coding: cp1252\n# \x81".as_slice(),
        source::CODEC_DECODE,
    ))) {
        if reason == source::INVALID_UTF8 {
            continue; // E1 reserves once before eager validation; its no-refund test stays above.
        }
        let mut sources = [source(bytes), source(b"after()")];
        sources[1].path = "after.py".into();
        sources[1].module = "after".into();
        for total_bytes in [0, sources[1].bytes.len()] {
            let mut outcomes = Vec::new();
            let mut calls = Vec::new();
            let report = byte_facts::run_context_with_source_limits(
                &sources,
                Limits::default(),
                &mut Cancellation {
                    expired: false,
                    check: |_| false,
                },
                &mut |index, _, _, _, _| calls.push(index),
                &mut outcomes,
                byte_facts::ByteSourceLimits {
                    file_bytes: bytes.len().max(sources[1].bytes.len()),
                    total_bytes,
                },
            )
            .unwrap();
            assert_eq!(report.files[0].failure, certificate());
            assert_eq!(report.files[1].failure, None);
            assert!(matches!(outcomes[0], ByteOutcome::NotParsed(actual) if actual == reason));
            if total_bytes == 0 {
                assert!(calls.is_empty());
                assert_eq!(report.files[1].admission, Admission::ResourceLimit);
                assert!(matches!(
                    outcomes[1],
                    ByteOutcome::NotParsed("source resource limit")
                ));
            } else {
                assert_eq!(calls, [1], "{reason}");
                parsed_once(&outcomes[1]);
            }
        }
    }
}

#[test]
fn f3e_one_undefined_byte_per_admitted_partial_single_byte_table() {
    let mut covered = 0;
    for index in 0..codecs312::TABLE_COUNT {
        let name = codecs312::name(index).unwrap();
        if codecs312::lookup(name.as_bytes(), &mut || false).unwrap()
            != codecs312::Resolution::Supported(codecs312::Codec::SingleByte(index))
        {
            continue;
        }
        let Some(bad) = (128..=255).find(|&byte| codecs312::decode_point(index, byte).is_none())
        else {
            continue;
        };
        let bytes = [format!("# coding: {name}\n# ").as_bytes(), &[bad]].concat();
        assert_source_initialization_failure(&bytes, source::CODEC_DECODE);
        covered += 1;
    }
    assert_eq!(covered, 21);
}
