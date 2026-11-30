//! Bounded prepared-byte admission for the private fact experiment.
use super::*;
use ruff_python_parser::byte::{
    parse_module_checked, ByteParseFailure, ByteParseLimits, ByteSourceError, ParserStats,
};
use ruff_python_parser::lexer::byte::{ByteLexFailure, ByteViewError};
use std::cell::RefCell;

#[derive(Debug)]
pub(in crate::analysis) enum ByteInputFailure {
    Input(ByteLexFailure),
    View {
        range: TextRange,
        error: ByteViewError,
    },
    UnsupportedMode,
    SourceIdExhausted,
}

#[derive(Debug)]
pub(in crate::analysis) enum ByteOutcome {
    NotParsed(&'static str),
    Failed {
        domain: source::ByteSourceDomain,
        error: ByteInputFailure,
    },
    /// Fixed-size counts only: parser-owned diagnostic vectors/strings must not
    /// accumulate across files outside their per-parse allocation ledger.
    Rejected {
        domain: source::ByteSourceDomain,
        syntax_errors: usize,
        unsupported_errors: usize,
        stats: ParserStats,
    },
    Parsed {
        stats: ParserStats,
        domain: source::ByteSourceDomain,
    },
}

pub(super) struct ByteSourceLimits {
    pub(super) file_bytes: usize,
    pub(super) total_bytes: usize,
}

impl Default for ByteSourceLimits {
    fn default() -> Self {
        Self {
            file_bytes: 2 * 1024 * 1024,
            total_bytes: 32 * 1024 * 1024,
        }
    }
}

struct SourceBudget {
    limits: ByteSourceLimits,
    total: usize,
}

impl SourceBudget {
    fn reserve(&mut self, bytes: usize) -> std::result::Result<(), source::Error> {
        let next = self
            .total
            .checked_add(bytes)
            .filter(|&next| bytes <= self.limits.file_bytes && next <= self.limits.total_bytes)
            .ok_or(source::Error::ResourceLimit)?;
        self.total = next;
        Ok(())
    }
}

pub(super) fn run_context<'src, F: FnMut(Checkpoint) -> bool>(
    sources: &'src [Source],
    limits: Limits,
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
    outcomes: &mut Vec<ByteOutcome>,
) -> std::result::Result<BatchReport<'src>, FrontEndError> {
    run_context_with_source_limits(
        sources,
        limits,
        cancel,
        consumer,
        outcomes,
        ByteSourceLimits::default(),
    )
}

pub(super) fn run_context_with_source_limits<'src, F: FnMut(Checkpoint) -> bool>(
    sources: &'src [Source],
    limits: Limits,
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
    outcomes: &mut Vec<ByteOutcome>,
    source_limits: ByteSourceLimits,
) -> std::result::Result<BatchReport<'src>, FrontEndError> {
    // Source validation belongs to the caller, before its transactional sink.
    let mut report = BatchReport {
        identity: identity(cancel),
        capabilities: Capabilities::default(),
        files: Vec::new(),
    };
    let mut reserved = json_size(&report, limits.report)?;
    for (index, source) in sources.iter().enumerate() {
        cancel.at(Checkpoint::Admission);
        let mut worst = file_report(source);
        worst.admission = Admission::UnsupportedCompatibility;
        worst.syntax = RuffSyntax::SyntaxAndUnsupportedVersion;
        worst.diagnostic = Some(Diagnostic::EncodingCookieUnsupported);
        worst.syntax_errors = usize::MAX;
        worst.unsupported_version_errors = usize::MAX;
        worst.tokens_checked = usize::MAX;
        worst.max_lexical_depth = usize::MAX;
        worst.failure = Some(failures::Failure {
            exception: failures::Exception::UnicodeDecodeError,
            line: usize::MAX,
        });
        // Closed static reasons fit this allowance; raw diagnostics never enter
        // the serialized report. Reserve the closed certificate explicitly too.
        reserved = reserved
            .checked_add(json_size(&worst, limits.report)?)
            .and_then(|count| count.checked_add(512 + usize::from(index != 0)))
            .filter(|&count| count <= limits.report)
            .ok_or(FrontEndError::ReportLimit)?;
    }
    report
        .files
        .try_reserve_exact(sources.len())
        .map_err(|_| FrontEndError::ReportLimit)?;
    outcomes.clear();
    outcomes
        .try_reserve_exact(sources.len())
        .map_err(|_| FrontEndError::ReportLimit)?;
    let mut source_budget = SourceBudget {
        limits: source_limits,
        total: 0,
    };
    for (index, source) in sources.iter().enumerate() {
        let mut file = file_report(source);
        // Hash every original byte even after cancellation, including the BOM.
        file.sha256 = digest(&source.bytes, cancel, Checkpoint::Hash);
        let outcome = classify(
            source,
            index,
            &mut file,
            limits,
            cancel,
            consumer,
            &mut source_budget,
        );
        cancel.at(Checkpoint::PostDrop);
        report.files.push(file);
        outcomes.push(outcome);
    }
    cancel.at(Checkpoint::Output);
    json_size(&report, limits.report)?;
    if cancel.at(Checkpoint::Final) {
        for (file, source) in report.files.iter_mut().zip(sources) {
            let sha256 = std::mem::take(&mut file.sha256);
            *file = file_report(source);
            file.sha256 = sha256;
        }
    }
    Ok(report)
}

fn classify<F: FnMut(Checkpoint) -> bool>(
    source: &Source,
    index: usize,
    file: &mut FileReport<'_>,
    limits: Limits,
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
    source_budget: &mut SourceBudget,
) -> ByteOutcome {
    let bytes = source.bytes.as_slice();
    if cancel.at(Checkpoint::Decode) {
        return ByteOutcome::NotParsed("deadline");
    }
    for chunk in bytes.chunks(256) {
        if cancel.at(Checkpoint::Decode) {
            return ByteOutcome::NotParsed("deadline");
        }
        if chunk.contains(&0) {
            file.admission = Admission::InvalidSource;
            file.diagnostic = Some(Diagnostic::SourceSyntax);
            file.failure_reason = Some(source::NULL_BYTE);
            return ByteOutcome::NotParsed(source::NULL_BYTE);
        }
    }
    // A committed source reservation is cumulative, even if preparation or any
    // later parser/compatibility check fails. The prepared owner stays here until
    // all parser controls, source views, AST borrows and the consumer have dropped.
    let prepared = match source::prepare_byte_source(
        bytes,
        source_budget.limits.file_bytes,
        &mut |bytes| source_budget.reserve(bytes),
        &mut || cancel.at(Checkpoint::Decode),
    ) {
        Ok(prepared) => prepared,
        Err(source::Error::UnsupportedCodec) => {
            file.admission = Admission::UnsupportedEncoding;
            file.diagnostic = Some(Diagnostic::EncodingCookieUnsupported);
            file.failure_reason = Some("unsupported source codec");
            return ByteOutcome::NotParsed("unsupported source codec");
        }
        Err(source::Error::UnresolvedCodec) => {
            file.admission = Admission::UnsupportedEncoding;
            file.diagnostic = Some(Diagnostic::UnresolvedCodec);
            file.failure_reason = Some("unresolved codec membership");
            return ByteOutcome::NotParsed("unresolved codec membership");
        }
        Err(source::Error::Syntax { reason, .. }) => {
            file.admission = Admission::InvalidSource;
            file.diagnostic = Some(Diagnostic::SourceSyntax);
            file.failure_reason = Some(reason);
            return ByteOutcome::NotParsed(reason);
        }
        Err(source::Error::ResourceLimit) => {
            file.admission = Admission::ResourceLimit;
            file.diagnostic = Some(Diagnostic::DecodedLimit);
            file.failure_reason = Some("source resource limit");
            return ByteOutcome::NotParsed("source resource limit");
        }
        Err(source::Error::Cancelled) => return ByteOutcome::NotParsed("deadline"),
    };
    if cancel.at(Checkpoint::Decode) {
        return ByteOutcome::NotParsed("deadline");
    }
    debug_assert!(prepared.allocation_bytes() <= prepared.bytes().len());
    if prepared.bytes().len() > limits.compatibility_working {
        file.admission = Admission::ResourceLimit;
        file.diagnostic = Some(Diagnostic::CompatibilityLimit);
        file.failure_reason = Some("byte compatibility resource limit");
        return ByteOutcome::NotParsed("byte compatibility resource limit");
    }
    if cancel.at(Checkpoint::PreParse) {
        return ByteOutcome::NotParsed("deadline");
    }
    parse_prepared(&prepared, index, file, limits, cancel, consumer)
}

fn parse_prepared<F: FnMut(Checkpoint) -> bool>(
    prepared: &source::PreparedByteSource<'_>,
    index: usize,
    file: &mut FileReport<'_>,
    limits: Limits,
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
) -> ByteOutcome {
    let bytes = prepared.bytes();
    let domain = prepared.domain();
    // The accepted module retains its parser callback. Interior mutability lets
    // subsequent compatibility/semantic checks share the same cancellation latch.
    let cancel = RefCell::new(cancel);
    let mut parser_check = || cancel.borrow_mut().at(Checkpoint::Token);
    // Preserve every F2 default, including the per-statement construction bound.
    let parsed = parse_module_checked(
        bytes,
        options(),
        ByteParseLimits::default(),
        &mut parser_check,
    );
    cancel.borrow_mut().at(Checkpoint::PostParse);
    let mut accepted = match parsed {
        Ok(accepted) => accepted,
        Err(failure) => {
            file.failure_reason = Some("byte parser compatibility boundary");
            match &failure {
                ByteParseFailure::Rejected {
                    errors,
                    unsupported,
                    stats,
                } => {
                    file.admission = Admission::Admitted;
                    file.diagnostic = None;
                    file.syntax = if errors.is_empty() {
                        RuffSyntax::UnsupportedVersion
                    } else {
                        RuffSyntax::StructuredSyntax
                    };
                    file.failure_reason = Some("parser diagnostics");
                    file.syntax_errors = errors.len().min(MAX_ERRORS);
                    file.unsupported_version_errors = unsupported.len().min(MAX_ERRORS);
                    file.error_counts_capped =
                        errors.len() > MAX_ERRORS || unsupported.len() > MAX_ERRORS;
                    file.tokens_checked = stats.lexer.tokens;
                }
                ByteParseFailure::Input(ByteLexFailure::Source(_)) => {
                    file.admission = Admission::InvalidSource;
                    file.diagnostic = Some(Diagnostic::SourceSyntax);
                    file.failure_reason = Some("byte source fault");
                }
                ByteParseFailure::Input(ByteLexFailure::ResourceLimit)
                | ByteParseFailure::View {
                    error: ByteViewError::ResourceLimit,
                    ..
                } => {
                    file.admission = Admission::ResourceLimit;
                    file.diagnostic = Some(Diagnostic::CompatibilityLimit);
                    file.failure_reason = Some("byte parser resource limit");
                }
                ByteParseFailure::Input(ByteLexFailure::Cancelled)
                | ByteParseFailure::View {
                    error: ByteViewError::Cancelled,
                    ..
                } => {
                    file.admission = Admission::ResourceLimit;
                    file.diagnostic = Some(Diagnostic::Deadline);
                    file.failure_reason = Some("deadline");
                }
                _ => {
                    file.admission = Admission::UnsupportedCompatibility;
                    file.diagnostic = Some(Diagnostic::CompatibilityFailure);
                }
            }
            return match failure {
                ByteParseFailure::Rejected {
                    errors,
                    unsupported,
                    stats,
                } => ByteOutcome::Rejected {
                    domain,
                    syntax_errors: errors.len(),
                    unsupported_errors: unsupported.len(),
                    stats,
                },
                ByteParseFailure::Input(error) => ByteOutcome::Failed {
                    domain,
                    error: ByteInputFailure::Input(error),
                },
                ByteParseFailure::View { range, error } => ByteOutcome::Failed {
                    domain,
                    error: ByteInputFailure::View { range, error },
                },
                ByteParseFailure::UnsupportedMode => ByteOutcome::Failed {
                    domain,
                    error: ByteInputFailure::UnsupportedMode,
                },
                ByteParseFailure::SourceIdExhausted => ByteOutcome::Failed {
                    domain,
                    error: ByteInputFailure::SourceIdExhausted,
                },
            };
        }
    };
    file.admission = Admission::Admitted;
    file.syntax = RuffSyntax::AcceptedByRuff;
    file.diagnostic = None;
    let mut check = || cancel.borrow_mut().at(Checkpoint::Compatibility);
    // Charge borrowed/raw source too, including a UTF-8 BOM. Guard allocations
    // and the staged spelling table share the remainder of this per-file ledger.
    let mut working = bytes.len();
    let mut budget = |bytes: usize| {
        working = working
            .checked_add(bytes)
            .filter(|&total| total <= limits.compatibility_working)
            .ok_or(failures::Error::ResourceLimit)?;
        Ok(())
    };
    let admission = (|| {
        let resource = (
            Admission::ResourceLimit,
            Diagnostic::CompatibilityLimit,
            "byte compatibility resource limit",
        );
        let deadline = (Admission::ResourceLimit, Diagnostic::Deadline, "deadline");
        let invalid = (
            Admission::InvalidSource,
            Diagnostic::SourceSyntax,
            "invalid byte token source view",
        );
        match failures::inspect_accepted_bytes(bytes, accepted.tokens(), &mut budget, &mut check) {
            Ok(Some(detected)) => {
                return Err((
                    Admission::UnsupportedCompatibility,
                    Diagnostic::CompatibilityFailure,
                    detected.reason,
                ));
            }
            Ok(None) => {}
            Err(failures::Error::InvalidSource) => return Err(invalid),
            Err(failures::Error::Cancelled) => return Err(deadline),
            Err(failures::Error::ResourceLimit) => return Err(resource),
        }
        match byte_type_comment_failure::inspect(&accepted, domain, &mut budget, &mut check) {
            Ok(Some(failure)) => {
                if check() {
                    return Err(deadline);
                }
                file.failure = Some(failure);
                return Err((
                    Admission::InvalidSource,
                    Diagnostic::SourceSyntax,
                    byte_type_comment_failure::MALFORMED_ATTACHED_ASSIGNMENT,
                ));
            }
            Ok(None) => {}
            Err(failures::Error::InvalidSource) => return Err(invalid),
            Err(failures::Error::Cancelled) => return Err(deadline),
            Err(failures::Error::ResourceLimit) => return Err(resource),
        }
        match byte_type_ignore_failure::inspect(&accepted, domain, &mut budget, &mut check) {
            Ok(Some(failure)) => {
                if check() {
                    return Err(deadline);
                }
                file.failure = Some(failure);
                return Err((
                    Admission::InvalidSource,
                    Diagnostic::SourceSyntax,
                    byte_type_ignore_failure::MALFORMED_STANDALONE_IGNORE,
                ));
            }
            Ok(None) => {}
            Err(failures::Error::InvalidSource) => return Err(invalid),
            Err(failures::Error::Cancelled) => return Err(deadline),
            Err(failures::Error::ResourceLimit) => return Err(resource),
        }
        match byte_type_ignore_failure::inspect_attached_assignment(
            &accepted,
            domain,
            &mut budget,
            &mut check,
        ) {
            Ok(Some(failure)) => {
                if check() {
                    return Err(deadline);
                }
                file.failure = Some(failure);
                return Err((
                    Admission::InvalidSource,
                    Diagnostic::SourceSyntax,
                    byte_type_ignore_failure::MALFORMED_ATTACHED_ASSIGNMENT_IGNORE,
                ));
            }
            Ok(None) => {}
            Err(failures::Error::InvalidSource) => return Err(invalid),
            Err(failures::Error::Cancelled) => return Err(deadline),
            Err(failures::Error::ResourceLimit) => return Err(resource),
        }
        match byte_type_ignore_failure::inspect_attached_pass(
            &accepted,
            domain,
            &mut budget,
            &mut check,
        ) {
            Ok(Some(failure)) => {
                if check() {
                    return Err(deadline);
                }
                file.failure = Some(failure);
                return Err((
                    Admission::InvalidSource,
                    Diagnostic::SourceSyntax,
                    byte_type_ignore_failure::MALFORMED_ATTACHED_PASS_IGNORE,
                ));
            }
            Ok(None) => {}
            Err(failures::Error::InvalidSource) => return Err(invalid),
            Err(failures::Error::Cancelled) => return Err(deadline),
            Err(failures::Error::ResourceLimit) => return Err(resource),
        }
        match type_comments::check_byte_comment_payloads(bytes, accepted.tokens(), &mut check) {
            Ok(()) => {}
            Err(type_comments::Error::Cancelled) => return Err(deadline),
            Err(type_comments::Error::WorkingLimit) => return Err(resource),
            Err(type_comments::Error::UnsupportedCategory(reason)) => {
                return Err((
                    Admission::UnsupportedCompatibility,
                    Diagnostic::CompatibilityFailure,
                    reason,
                ));
            }
            Err(type_comments::Error::Syntax { .. }) => {
                return Err((
                    Admission::UnsupportedCompatibility,
                    Diagnostic::CompatibilityFailure,
                    "byte type-comment compatibility",
                ));
            }
        }
        let mut count = 0usize;
        for token in accepted.tokens() {
            if check() {
                return Err(deadline);
            }
            if token.kind() == TokenKind::String {
                count = count.checked_add(1).ok_or(resource)?;
            }
        }
        budget(
            count
                .checked_mul(std::mem::size_of::<ValidatedString<'_>>())
                .ok_or(resource)?,
        )
        .map_err(|_| resource)?;
        let mut strings = Vec::new();
        strings.try_reserve_exact(count).map_err(|_| resource)?;
        // Tokens use prepared-source coordinates, including raw UTF-8 BOM offsets.
        // Stage checked borrowed spellings, not payload copies or cloned AST nodes.
        for index in 0..accepted.tokens().len() {
            if check() {
                return Err(deadline);
            }
            let token = &accepted.tokens()[index];
            if token.kind() != TokenKind::String {
                continue;
            }
            let range = token.range();
            let text = accepted.source_text(range).map_err(|error| match error {
                ByteSourceError::Cancelled => deadline,
                ByteSourceError::ResourceLimit => resource,
                _ => invalid,
            })?;
            strings.push(ValidatedString { range, text });
        }
        if cancel.borrow_mut().at(Checkpoint::Semantic) {
            return Err(deadline);
        }
        accepted.with_module(|module, tokens| {
            consumer(
                index,
                FactSource::Bytes {
                    bytes,
                    strings: &strings,
                },
                module,
                tokens,
                &mut || cancel.borrow_mut().at(Checkpoint::Semantic),
            );
        });
        if cancel.borrow_mut().at(Checkpoint::PostConsume) {
            return Err(deadline);
        }
        Ok(())
    })();
    if let Err((admission, diagnostic, reason)) = admission {
        file.admission = admission;
        file.diagnostic = Some(diagnostic);
        file.failure_reason = Some(reason);
    }
    // Include checked-view work, and sample only after the consumer and control
    // checks. Parsed records parser acceptance, not compatibility/fact admission.
    let stats = accepted.stats();
    file.tokens_checked = stats.lexer.tokens;
    ByteOutcome::Parsed { stats, domain }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_reservations_reject_transactionally_including_overflow() {
        let mut budget = SourceBudget {
            limits: ByteSourceLimits {
                file_bytes: 4,
                total_bytes: 8,
            },
            total: 0,
        };
        for (bytes, expected, total) in [
            (5, Err(source::Error::ResourceLimit), 0),
            (4, Ok(()), 4),
            (0, Ok(()), 4),
            (3, Ok(()), 7),
            (2, Err(source::Error::ResourceLimit), 7),
            (1, Ok(()), 8),
            (1, Err(source::Error::ResourceLimit), 8),
            (0, Ok(()), 8),
        ] {
            assert_eq!(budget.reserve(bytes), expected);
            assert_eq!(budget.total, total);
        }
        budget.limits.file_bytes = usize::MAX;
        budget.limits.total_bytes = usize::MAX;
        budget.total = usize::MAX - 1;
        assert_eq!(budget.reserve(2), Err(source::Error::ResourceLimit));
        assert_eq!(budget.total, usize::MAX - 1);
        assert_eq!(budget.reserve(1), Ok(()));
        assert_eq!(budget.total, usize::MAX);
    }

    #[test]
    fn mixed_run_charges_rejected_parses_decoded_expansion_and_raw_bom() {
        let inputs = [
            b"x=(\n".as_slice(),
            b"# coding: cp1252\nx='\x80'\n",
            b"\xef\xbb\xbfx=1\n",
            b"x=2\n",
            b"",
        ];
        let sources: Vec<_> = inputs
            .iter()
            .enumerate()
            .map(|(index, bytes)| Source {
                path: format!("unit{index}.py"),
                module: format!("unit{index}"),
                bytes: bytes.to_vec(),
                hex: bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
            })
            .collect();
        let mut outcomes = Vec::new();
        let mut consumed = Vec::new();
        let report = run_context_with_source_limits(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |_| false,
            },
            &mut |index, source, _, _, _| {
                let FactSource::Bytes { bytes, .. } = source else {
                    panic!("expected prepared bytes");
                };
                let expected = match index {
                    1 => "# coding: cp1252\nx='\u{20ac}'\n".as_bytes(),
                    2 => inputs[2],
                    4 => inputs[4],
                    _ => panic!("unexpected consumer callback"),
                };
                assert_eq!(bytes, expected);
                consumed.push(index);
            },
            &mut outcomes,
            ByteSourceLimits {
                file_bytes: 128,
                total_bytes: inputs[0].len() + inputs[1].len() + 2 + inputs[2].len(),
            },
        )
        .unwrap();
        assert_eq!(consumed, [1, 2, 4]);
        assert!(matches!(outcomes[0], ByteOutcome::Rejected { .. }));
        assert!(matches!(
            outcomes[1],
            ByteOutcome::Parsed {
                domain: source::ByteSourceDomain::DecodedUtf8,
                ..
            }
        ));
        assert!(matches!(
            outcomes[2],
            ByteOutcome::Parsed {
                domain: source::ByteSourceDomain::OriginalBytes,
                ..
            }
        ));
        assert!(matches!(
            outcomes[3],
            ByteOutcome::NotParsed("source resource limit")
        ));
        assert_eq!(report.files[3].admission, Admission::ResourceLimit);
        assert!(report.files.iter().all(|file| file.failure.is_none()));
    }
}
