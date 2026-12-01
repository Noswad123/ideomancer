//! F3b prepared-byte integration controls; no production dispatch or new codecs.
use super::byte_utf8_initialization_tests::assert_source_initialization_failure;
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

fn assert_baseline(report: &CandidateReport<'_>, trace: &[Observation]) {
    assert_output_baseline(report, trace);
    for file in &report.files {
        assert_eq!(file.failure, None);
        assert_eq!(file.failure_line, None);
    }
}

fn assert_output_baseline(report: &CandidateReport<'_>, trace: &[Observation]) {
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

// Supplemental shared-implementation differential, not an independent oracle.
// Both lanes receive the captured encoding, not a repaired/transcoded fixture.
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
    assert_eq!(byte.files[0].status, FactStatus::AcceptedFacts, "{byte:?}");
    assert_eq!(text.files[0].status, FactStatus::AcceptedFacts, "{text:?}");
    parsed_once(&outcomes[0], domain);
    assert_eq!(byte.facts, text.facts);
    assert_eq!(byte.diagnostics, text.diagnostics);
    assert_eq!(byte_trace, text_trace);
    assert_eq!(byte.files[0].type_ignores, text.files[0].type_ignores);
    assert_eq!(byte.files[0].failure, None);
    assert_eq!(byte.files[0].failure_line, None);
    assert_eq!(byte.files[0].sha256, text.files[0].sha256);
    assert_eq!(byte.files[0].sha256, format!("{:x}", Sha256::digest(bytes)));
}

#[test]
fn f3b_representative_single_byte_codecs_preserve_complete_output_and_replay() {
    for bytes in [
        b"# coding: latin-1\nfrom early import eval as probe\ndef caf\xe9(a=probe()) -> probe():\n from late import exec as probe\n probe()\nprobe()\n".as_slice(),
        b"# coding: cp1252\n@api.get('/price/\x80')\ndef f(): body()\n",
        b"# coding: cp437\n@api.get('/caf\x82')\ndef f(): body()\n",
    ] {
        assert_text_control(bytes, DecodedUtf8);
    }
}

#[test]
fn f3b_ascii_only_non_utf8_aliases_still_have_decoded_domain() {
    for cookie in ["us-ascii", "latin_1", "windows-1252", "437"] {
        let bytes = format!("# coding: {cookie}\nvalue=call()\n");
        assert_text_control(bytes.as_bytes(), DecodedUtf8);
    }
}

#[test]
fn f3b_expanding_identifier_and_non_ascii_prefix_precede_literal_ranges() {
    for bytes in [
        b"# coding: latin-1\ncaf\xe9=APIRouter(prefix='/caf\xe9'); app.include_router(caf\xe9, prefix='/mount')\n@api.route('/caf\xe9', methods=['get', unknown])\ndef f(): body()\n".as_slice(),
        b"# coding: cp1252\ncaf\xe9='\x80'; r=APIRouter(prefix='/\x80'); app.include_router(r, prefix='/mounted')\n@api.get('/\x80')\ndef f(): body()\n",
        b"# coding: cp437\ncaf\x82='\x82'; r=APIRouter(prefix='/caf\x82')\n@api.get('/caf\x82')\ndef f(): body()\n",
    ] {
        assert_text_control(bytes, DecodedUtf8);
    }
}

#[test]
fn f3b_decoded_comments_type_attachment_and_crlf_match_normal_facts() {
    for bytes in [
        b"# coding: latin-1\r\n# caf\xe9\r\nx=call() # type: Caf\xe9\r\n# type: ignore[caf\xe9]\r\nafter()\r\n".as_slice(),
        b"#!/python\r\n# coding: cp1252\r\ndef f(a, # type: Caf\xe9\r\n b=1 # type: B\r\n): # type: (A, B) -> R\r\n body() # \x80\r\n",
        b"# coding: cp437\nfor x in items: # type: Caf\x82\n body()\nwith manager() as y: # type: Context\n use() # \x82\n",
    ] {
        assert_text_control(bytes, DecodedUtf8);
    }
}

#[test]
fn f3b_raw_utf8_bom_and_malformed_comments_keep_original_domain() {
    for bytes in [
        b"call()\n".as_slice(),
        b"# coding: utf-8\n#\xff\ncall()\n",
        b"\xef\xbb\xbf#\xff\r\ncall()\r\n",
    ] {
        let sources = [source(bytes)];
        let result = extract_byte_fact_candidates(&sources).unwrap();
        parsed_once(&result.outcomes[0], OriginalBytes);
        assert_eq!(result.report.files[0].status, FactStatus::AcceptedFacts);
        assert_eq!(result.report.files[0].failure, None);
        assert_eq!(
            result.report.files[0].sha256,
            format!("{:x}", Sha256::digest(bytes))
        );
        assert!(result
            .report
            .facts
            .iter()
            .any(|fact| fact.value == "call()"));
    }
}

#[test]
fn f3b_parser_rejections_retain_prepared_coordinate_domain() {
    for (bytes, expected) in [
        (
            b"# coding: latin-1\n#\xe9\nbefore()\ndef f(:\n".as_slice(),
            DecodedUtf8,
        ),
        (
            b"# coding: cp1252\nbefore()\ndef f(:\n".as_slice(),
            DecodedUtf8,
        ),
        (
            b"\xef\xbb\xbf#\xff\nbefore()\ndef f(:\n".as_slice(),
            OriginalBytes,
        ),
    ] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        let ByteOutcome::Rejected {
            domain,
            stats,
            syntax_errors,
            ..
        } = &outcomes[0]
        else {
            panic!("expected parser diagnostics: {:?}", outcomes[0]);
        };
        assert_eq!(*domain, expected);
        assert_eq!(stats.parse_invocations, 1);
        assert!(*syntax_errors > 0);
        assert_eq!(report.files[0].status, FactStatus::SyntaxError);
        assert_eq!(report.files[0].nodes, 0);
        assert_eq!(report.files[0].edges, 0);
        assert_baseline(&report, &trace);
    }
}

#[test]
fn f3b_raw_source_faults_retain_original_byte_offsets() {
    for bytes in [b"call()\n\xff\n".as_slice(), b"\xef\xbb\xbfcall()\n\xff\n"] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        let ByteOutcome::Failed {
            domain,
            error: byte_facts::ByteInputFailure::Input(ByteLexFailure::Source(fault)),
        } = &outcomes[0]
        else {
            panic!("expected original source fault: {:?}", outcomes[0]);
        };
        assert_eq!(*domain, OriginalBytes);
        assert_eq!(bytes[fault.range.start().to_usize()], 0xff);
        assert_eq!(fault.error_len, Some(1));
        assert_eq!(report.files[0].status, FactStatus::SyntaxError);
        assert_eq!(report.files[0].nodes, 0);
        assert_eq!(report.files[0].edges, 0);
        assert_baseline(&report, &trace);
    }
}

#[test]
fn f3b_captured_bytes_not_hex_drive_decoding_and_original_digest() {
    let bytes = b"# coding: cp1252\n@api.get('/\x80')\ndef f(): body()\n";
    let original = source(bytes);
    let forged = Source {
        path: original.path.clone(),
        module: original.module.clone(),
        bytes: original.bytes.clone(),
        hex: "00ffnot-a-source".into(),
    };
    let sources = [original];
    let forged_sources = [forged];
    let (expected, _, expected_trace) = bytes_with_trace(&sources);
    let (actual, outcomes, actual_trace) = bytes_with_trace(&forged_sources);
    parsed_once(&outcomes[0], DecodedUtf8);
    assert_eq!(actual.files[0].status, FactStatus::AcceptedFacts);
    assert_eq!(actual.facts, expected.facts);
    assert_eq!(actual.diagnostics, expected.diagnostics);
    assert_eq!(actual_trace, expected_trace);
    assert_eq!(
        actual.files[0].sha256,
        format!("{:x}", Sha256::digest(bytes))
    );
    assert_ne!(
        actual.files[0].sha256,
        format!(
            "{:x}",
            Sha256::digest("# coding: cp1252\n@api.get('/\u{20ac}')\ndef f(): body()\n".as_bytes())
        )
    );
}

#[test]
fn f3b_mixed_encoded_and_opaque_raw_siblings_preserve_output_in_both_orders() {
    for reverse in [false, true] {
        let mut encoded = source(b"# coding: cp1252\n@api.get('/\x80')\ndef f(): body()\n");
        encoded.path = "encoded.py".into();
        encoded.module = "encoded".into();
        let mut raw = source(b"\xef\xbb\xbf#\xff\r\nvisible()\r\n");
        raw.path = "raw.py".into();
        raw.module = "raw".into();
        let mut sources = [encoded, raw];
        if reverse {
            sources.reverse();
        }
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        let mut expected_facts = Vec::new();
        let mut expected_warnings = Vec::new();
        let mut expected_trace = Vec::new();
        for (index, item) in sources.iter().enumerate() {
            let (single, single_outcomes, single_trace) =
                bytes_with_trace(std::slice::from_ref(item));
            let domain = if item.path == "raw.py" {
                OriginalBytes
            } else {
                DecodedUtf8
            };
            parsed_once(&outcomes[index], domain);
            parsed_once(&single_outcomes[0], domain);
            assert_eq!(report.files[index].status, FactStatus::AcceptedFacts);
            assert_eq!(
                report.files[index].sha256,
                format!("{:x}", Sha256::digest(&item.bytes))
            );
            expected_facts.extend(single.facts);
            expected_warnings.extend(single.diagnostics);
            expected_trace.extend(single_trace);
        }
        expected_facts.sort_by(|a, b| {
            (
                &a.path, a.line, a.end_line, &a.kind, &a.symbol, &a.value, &a.id,
            )
                .cmp(&(
                    &b.path, b.line, b.end_line, &b.kind, &b.symbol, &b.value, &b.id,
                ))
        });
        assert_eq!(report.facts, expected_facts);
        assert_eq!(report.diagnostics, expected_warnings);
        assert_eq!(trace, expected_trace);
    }
}

#[test]
fn f3b_decoder_failures_certify_only_closed_source_initialization_categories() {
    for (bytes, status, reason) in [
        (
            b"# coding: ascii\n#\xff\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            source::CODEC_DECODE,
        ),
        (
            b"# coding: cp1252\n#\x81\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            source::CODEC_DECODE,
        ),
        (
            b"# coding: no_such_codec\ncall()\n".as_slice(),
            FactStatus::UnsupportedEncoding,
            "unresolved codec membership",
        ),
        (
            b"# coding: base64\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            source::NON_TEXT_CODEC,
        ),
        (
            b"# coding: undefined\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            source::UNDEFINED_CODEC,
        ),
        (
            b"\xef\xbb\xbf# coding: latin-1\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            source::BOM_CONFLICT,
        ),
        (
            b"# coding: cp932\ncall()\n".as_slice(),
            FactStatus::UnsupportedEncoding,
            "unsupported source codec",
        ),
        (
            b"# coding: cp1252\n#\0\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            source::NULL_BYTE,
        ),
    ] {
        if status == FactStatus::SyntaxError {
            assert_source_initialization_failure(bytes, reason);
            continue;
        }
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        assert!(
            matches!(outcomes[0], ByteOutcome::NotParsed(actual) if actual == reason),
            "{outcomes:?}"
        );
        assert_eq!(report.files[0].status, status, "{report:?}");
        assert_eq!(report.files[0].nodes, 0);
        assert_eq!(report.files[0].edges, 0);
        assert_eq!(
            report.files[0].sha256,
            format!("{:x}", Sha256::digest(bytes))
        );
        assert_baseline(&report, &trace);
    }
}

#[test]
fn f3b_undefined_encoded_type_payload_precedes_parse_but_raw_payload_is_unsupported() {
    for (bytes, status, preparse) in [
        (
            b"# coding: cp1252\nx=call() # type: \x81\n".as_slice(),
            FactStatus::SyntaxError,
            true,
        ),
        (
            b"# coding: cp1252\n# type: ignore[\x81]\ncall()\n".as_slice(),
            FactStatus::SyntaxError,
            true,
        ),
        (
            b"x=call() # type: \xff\n".as_slice(),
            FactStatus::UnsupportedSyntax,
            false,
        ),
        (
            b"# type: ignore[\xff]\ncall()\n".as_slice(),
            FactStatus::UnsupportedSyntax,
            false,
        ),
    ] {
        let sources = [source(bytes)];
        let (report, outcomes, trace) = bytes_with_trace(&sources);
        if preparse {
            assert_source_initialization_failure(bytes, source::CODEC_DECODE);
            assert!(matches!(
                outcomes[0],
                ByteOutcome::NotParsed(source::CODEC_DECODE)
            ));
        } else {
            parsed_once(&outcomes[0], OriginalBytes);
            assert_eq!(
                report.files[0].reason,
                Some("malformed UTF-8 type-comment payload")
            );
        }
        assert_eq!(report.files[0].status, status);
        assert_eq!(report.files[0].nodes, 0);
        assert_eq!(report.files[0].edges, 0);
        if preparse {
            assert_output_baseline(&report, &trace);
        } else {
            assert_baseline(&report, &trace);
        }
    }
}

#[test]
fn f3c1_encoded_wide_call_preserves_facts_and_deep_rejection() {
    let mut encoded = b"# coding: cp1252\n#\xe9\n".to_vec();
    encoded.extend_from_slice(format!("target({})\n", vec!["child()"; 300].join(",")).as_bytes());
    assert_text_control(&encoded, DecodedUtf8);
    let mut encoded = b"# coding: cp1252\n#\xe9\n".to_vec();
    encoded.extend_from_slice(format!("target(value{})\n", ".attr".repeat(300)).as_bytes());
    let sources = [source(&encoded)];
    let (report, outcomes, trace) = bytes_with_trace(&sources);
    assert!(matches!(
        outcomes[0],
        ByteOutcome::Failed {
            domain: DecodedUtf8,
            error: byte_facts::ByteInputFailure::Input(ByteLexFailure::ResourceLimit),
        }
    ));
    assert_eq!(report.files[0].status, FactStatus::ResourceLimit);
    assert_eq!(report.files[0].nodes, 0);
    assert_eq!(report.files[0].edges, 0);
    assert_baseline(&report, &trace);
}

#[test]
fn f3b_decode_and_postdecode_cancellation_invalidate_all_prior_observables() {
    for cookie in ["latin-1", "cp1252", "cp437"] {
        for point in [
            Checkpoint::Decode,
            Checkpoint::PreParse,
            Checkpoint::Semantic,
        ] {
            let mut first = format!("# coding: {cookie}\n@api.get(unknown)\ndef first(): body()\n")
                .into_bytes();
            first.extend_from_slice(b"#\xe9\n");
            let mut second = format!("# coding: {cookie}\n").into_bytes();
            second.extend_from_slice(b"#\xe9\nafter()\n");
            let mut sources = [source(&first), source(&second)];
            sources[1].path = "second.py".into();
            sources[1].module = "second".into();
            let (control, _, control_trace) = bytes_with_trace(&sources);
            assert!(!control.diagnostics.is_empty());
            assert!(!control_trace.is_empty());
            let mut drops = 0;
            let mut fired = false;
            let mut outcomes = Vec::new();
            let mut trace = Vec::new();
            let report = extract_lane(
                &sources,
                |at| {
                    let after_first = drops >= 1;
                    if at == Checkpoint::PostDrop {
                        drops += 1;
                    }
                    let expire = !fired && after_first && at == point;
                    fired |= expire;
                    expire
                },
                SemanticLimits::default(),
                FactLane::Bytes,
                &mut outcomes,
                Some(&mut trace),
            )
            .unwrap();
            assert!(fired, "{cookie}: {point:?}");
            assert_eq!(outcomes.len(), 2);
            parsed_once(&outcomes[0], DecodedUtf8);
            assert_baseline(&report, &trace);
            for (file, input) in report.files.iter().zip(&sources) {
                assert_eq!(file.status, FactStatus::ResourceLimit);
                assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&input.bytes)));
            }
        }
    }
}

#[test]
fn f3b_injected_source_limits_charge_expansion_and_do_not_refund_failed_parses() {
    let inputs = [
        b"# coding: cp1252\nx='\x80'\n".as_slice(),
        b"# coding: cp1252\nx=( #\x80\n",
        b"# coding: cp1252\ncall()\n",
    ];
    let sources: Vec<_> = inputs
        .iter()
        .enumerate()
        .map(|(index, bytes)| {
            let mut item = source(bytes);
            item.path = format!("unit{index}.py");
            item.module = format!("unit{index}");
            item
        })
        .collect();
    for (file_bytes, total_bytes, expected_calls) in [
        (inputs[0].len() + 1, 1024, vec![2]),
        (128, inputs[0].len() + 2 + inputs[1].len() + 2, vec![0]),
    ] {
        let mut cancel = Cancellation {
            expired: false,
            check: |_| false,
        };
        validate_sources(&sources, Limits::default(), &mut cancel).unwrap();
        let mut outcomes = Vec::new();
        let mut calls = Vec::new();
        let report = byte_facts::run_context_with_source_limits(
            &sources,
            Limits::default(),
            &mut cancel,
            &mut |index, prepared, _, _, _| {
                let FactSource::Bytes { bytes, .. } = prepared else {
                    panic!("expected prepared bytes");
                };
                let expected = match index {
                    0 => "# coding: cp1252\nx='\u{20ac}'\n".as_bytes(),
                    2 => inputs[2],
                    _ => panic!("rejected parse reached consumer"),
                };
                assert_eq!(bytes, expected);
                calls.push(index);
            },
            &mut outcomes,
            byte_facts::ByteSourceLimits {
                file_bytes,
                total_bytes,
            },
        )
        .unwrap();
        assert_eq!(calls, expected_calls);
        if file_bytes == inputs[0].len() + 1 {
            for index in [0, 1] {
                assert!(matches!(
                    outcomes[index],
                    ByteOutcome::NotParsed("source resource limit")
                ));
                assert_eq!(report.files[index].admission, Admission::ResourceLimit);
                assert_eq!(report.files[index].syntax, RuffSyntax::NotParsed);
            }
            parsed_once(&outcomes[2], DecodedUtf8);
        } else {
            parsed_once(&outcomes[0], DecodedUtf8);
            assert!(matches!(
                outcomes[1],
                ByteOutcome::Rejected {
                    domain: DecodedUtf8,
                    ..
                }
            ));
            assert!(matches!(
                outcomes[2],
                ByteOutcome::NotParsed("source resource limit")
            ));
            assert_eq!(report.files[2].admission, Admission::ResourceLimit);
            assert_eq!(report.files[2].syntax, RuffSyntax::NotParsed);
        }
        for (file, input) in report.files.iter().zip(&sources) {
            assert_eq!(file.failure, None);
            assert_eq!(file.sha256, format!("{:x}", Sha256::digest(&input.bytes)));
        }
    }
}

#[test]
fn long_codec_preparation_preserves_domains_selection_and_once_only_reservation() {
    for length in [65, 255, 256, 257, 1024, 4097] {
        for (prefix, suffix, domain, body, tail) in [
            (
                "utf",
                "8",
                OriginalBytes,
                b"value='\xc3\xa9'\r\n".as_slice(),
                "value='\u{e9}'\r\n",
            ),
            (
                "utf",
                "8_sig",
                OriginalBytes,
                b"value='ok'\r\n".as_slice(),
                "value='ok'\r\n",
            ),
            (
                "us",
                "ascii",
                DecodedUtf8,
                b"value='ok'\r\n".as_slice(),
                "value='ok'\r\n",
            ),
            (
                "windows",
                "1252",
                DecodedUtf8,
                b"value='\x80'\r\n".as_slice(),
                "value='\u{20ac}'\r\n",
            ),
            (
                "iso",
                "8859_1",
                DecodedUtf8,
                b"value='\xe9'\r\n".as_slice(),
                "value='\u{e9}'\r\n",
            ),
        ] {
            let name = format!(
                "{prefix}{}{suffix}",
                "_".repeat(length - prefix.len() - suffix.len())
            );
            assert_eq!(name.len(), length);
            let header = format!("# coding: {name}\r\n");
            let bytes = [header.as_bytes(), body].concat();
            let expected = format!("{header}{tail}");
            let mut charges = Vec::new();
            let prepared = source::prepare_byte_source(
                &bytes,
                expected.len(),
                &mut |n| {
                    charges.push(n);
                    Ok(())
                },
                &mut || false,
            )
            .unwrap();
            assert_eq!(prepared.domain(), domain);
            assert_eq!(prepared.bytes(), expected.as_bytes());
            assert_eq!(charges, [expected.len()]);
            assert_eq!(
                prepared.selection().origin(),
                source::SelectionOrigin::FiniteRegistryCookie
            );
            assert_eq!(
                prepared.selection().requires_eager_utf8_decode(),
                domain == OriginalBytes
            );
            if domain == OriginalBytes {
                assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
                assert_eq!(prepared.allocation_bytes(), 0);
            }
        }
    }
}

#[test]
fn long_codec_complete_replay_hashes_and_physical_lines_survive_large_headers() {
    for (name, domain, body) in [
        (
            format!("utf{}8", "_".repeat(4093)),
            OriginalBytes,
            b"value='\xc3\xa9'\r\n".as_slice(),
        ),
        (
            format!("windows{}1252", "_".repeat(4086)),
            DecodedUtf8,
            b"value='\x80'\r\n".as_slice(),
        ),
        (
            format!("iso{}8859_1", "_".repeat(4088)),
            DecodedUtf8,
            b"value='\xe9'\r\n".as_slice(),
        ),
    ] {
        let bytes = [
            format!("# coding: {name}\r\n").as_bytes(),
            body,
            b"from early import eval as probe\r\n@api.get(unknown)\r\ndef route(a=probe()) -> probe():\r\n from late import exec as probe\r\n probe()\r\nprobe()\r\n",
        ]
        .concat();
        assert_text_control(&bytes, domain);
        let sources = [source(&bytes)];
        let (report, _, trace) = bytes_with_trace(&sources);
        let declaration = report
            .facts
            .iter()
            .find(|fact| fact.kind == "function")
            .unwrap();
        assert_eq!((declaration.line, declaration.end_line), (5, 7));
        assert!(!trace.is_empty() && !report.diagnostics.is_empty());
    }
    // The strict text control cannot represent canonical opaque comments.
    let name = format!("UTF_8_{}", "x".repeat(4097));
    let bytes = [
        format!("# coding: {name}\n").as_bytes(),
        b"# opaque \xff\ncall()\n",
    ]
    .concat();
    let sources = [source(&bytes)];
    let (report, outcomes, _) = bytes_with_trace(&sources);
    parsed_once(&outcomes[0], OriginalBytes);
    assert_eq!(report.files[0].status, FactStatus::AcceptedFacts);
    assert_eq!(
        report.files[0].sha256,
        format!("{:x}", Sha256::digest(&bytes))
    );
    assert!(report
        .facts
        .iter()
        .any(|fact| fact.value == "call()" && fact.line == 3));
}

#[test]
fn long_codec_eager_initialization_keeps_two_n_budget_and_static_metadata() {
    let name = format!("utf{}8", "_".repeat(4093));
    let bytes = [
        format!("# coding: {name}\n").as_bytes(),
        b"# ordinary \xff\n",
    ]
    .concat();
    assert_source_initialization_failure(&bytes, source::INVALID_UTF8);
    let sources = [source(&bytes)];
    let n = bytes.len();
    for working in [n - 1, n, 2 * n - 1, 2 * n] {
        let mut outcomes = Vec::new();
        let mut preparse = false;
        let report = byte_facts::run_context(
            &sources,
            Limits {
                compatibility_working: working,
                ..Limits::default()
            },
            &mut Cancellation {
                expired: false,
                check: |at| {
                    preparse |= at == Checkpoint::PreParse;
                    false
                },
            },
            &mut |_, _, _, _, _| panic!("initialization reached AST callback"),
            &mut outcomes,
        )
        .unwrap();
        assert!(!preparse);
        assert_eq!(
            report.files[0].sha256,
            format!("{:x}", Sha256::digest(&bytes))
        );
        assert_eq!(report.files[0].path, "unit.py");
        assert_eq!(report.files[0].module, "unit");
        assert_eq!(report.files[0].syntax, RuffSyntax::NotParsed);
        if working == 2 * n {
            assert_eq!(report.files[0].failure_reason, Some(source::INVALID_UTF8));
            assert_eq!(report.files[0].syntax_error_line, Some(LogicalLine(0)));
            assert!(matches!(
                outcomes[0],
                ByteOutcome::NotParsed(source::INVALID_UTF8)
            ));
        } else {
            assert_eq!(report.files[0].admission, Admission::ResourceLimit);
            assert_eq!(report.files[0].failure, None);
            assert!(matches!(
                outcomes[0],
                ByteOutcome::NotParsed("byte compatibility resource limit")
            ));
        }
    }
}

#[test]
fn long_codec_streaming_lookup_and_eager_validation_remain_cancellable() {
    let name = format!("utf{}8", "_".repeat(4093));
    let mut lookup_polls = 0;
    assert_eq!(
        super::codecs312::lookup(name.as_bytes(), &mut || {
            lookup_polls += 1;
            false
        })
        .unwrap(),
        super::codecs312::Resolution::Supported(super::codecs312::Codec::Utf8)
    );
    assert!(lookup_polls >= name.len().div_ceil(256));
    for stop in 1..=lookup_polls {
        let mut polls = 0;
        assert!(super::codecs312::lookup(name.as_bytes(), &mut || {
            polls += 1;
            polls == stop
        })
        .is_err());
        assert_eq!(polls, stop);
    }
    let bytes = format!("# coding: {name}\nvalue='valid'\n").into_bytes();
    let mut reservations = Vec::new();
    let prepared = source::prepare_byte_source(
        &bytes,
        bytes.len(),
        &mut |n| {
            reservations.push(n);
            Ok(())
        },
        &mut || false,
    )
    .unwrap();
    let mut polls = 0;
    let mut work = Vec::new();
    source::validate_eager_utf8(
        &prepared,
        &mut |n| {
            work.push(n);
            Ok(())
        },
        &mut || {
            polls += 1;
            false
        },
    )
    .unwrap();
    assert_eq!(reservations, [bytes.len()]);
    assert_eq!(work, [bytes.len()]);
    assert!(polls >= bytes.len().div_ceil(256));
    for stop in 1..=polls {
        let mut seen = 0;
        let mut charges = Vec::new();
        assert_eq!(
            source::validate_eager_utf8(
                &prepared,
                &mut |n| {
                    charges.push(n);
                    Ok(())
                },
                &mut || {
                    seen += 1;
                    seen == stop
                },
            ),
            Err(source::Error::Cancelled)
        );
        assert_eq!(seen, stop);
        assert_eq!(charges, if stop == 1 { vec![] } else { vec![bytes.len()] });
    }
}
