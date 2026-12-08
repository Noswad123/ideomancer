//! Bounded prepared-byte admission for the private fact experiment.
use super::native_target::{
    AllocationSite, BoundOrigin, CheckedDebit, InvariantSite, NativeCause, NativeControl,
    NativeCounter, NativeFailure, NativePhase,
};
use super::*;
use ruff_python_parser::byte::{
    parse_module_checked, parse_module_checked_observed, ByteParseFailure, ByteParseLimits,
    ByteSourceError, ParserStats,
};
use ruff_python_parser::lexer::byte::{
    ByteLexFailure, ByteViewError, ResourceCause, ResourceCounter, ResourceFailure, ResourceStage,
};
use std::cell::{Cell, RefCell};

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
    detail: Option<SourceBudgetFailure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceBudgetFailure {
    File(CheckedDebit),
    Invocation(CheckedDebit),
}

impl SourceBudget {
    fn reserve(&mut self, bytes: usize) -> std::result::Result<(), source::Error> {
        // Keep the old checked-add/file/aggregate guard order and return value.
        let Some(next) = self.total.checked_add(bytes) else {
            self.detail = Some(SourceBudgetFailure::Invocation(CheckedDebit {
                used: self.total,
                requested: bytes,
                limit: self.limits.total_bytes,
            }));
            return Err(source::Error::ResourceLimit);
        };
        if bytes > self.limits.file_bytes {
            self.detail = Some(SourceBudgetFailure::File(CheckedDebit {
                used: 0,
                requested: bytes,
                limit: self.limits.file_bytes,
            }));
            return Err(source::Error::ResourceLimit);
        }
        if next > self.limits.total_bytes {
            self.detail = Some(SourceBudgetFailure::Invocation(CheckedDebit {
                used: self.total,
                requested: bytes,
                limit: self.limits.total_bytes,
            }));
            return Err(source::Error::ResourceLimit);
        }
        self.total = next;
        Ok(())
    }
}

pub(super) struct NativeByteLimits {
    pub(super) source_limits: ByteSourceLimits,
    pub(super) parse_limits: ByteParseLimits,
}

struct Execution<'a> {
    source_budget: SourceBudget,
    parse_limits: ByteParseLimits,
    control: Option<&'a NativeControl>,
    limits: Limits,
}

fn native_parser_failure(index: usize, failure: ResourceFailure) -> NativeFailure {
    let (phase, site, origin) = match failure.stage {
        ResourceStage::Lexer => (
            NativePhase::LexParse,
            AllocationSite::LexerStorage,
            BoundOrigin::LexParse,
        ),
        ResourceStage::Parser => (
            NativePhase::LexParse,
            AllocationSite::ParserStorage,
            BoundOrigin::LexParse,
        ),
        ResourceStage::SourceView => (
            NativePhase::SourceView,
            AllocationSite::SourceView,
            BoundOrigin::SourceView,
        ),
        ResourceStage::Finish => (
            NativePhase::ParserFinish,
            AllocationSite::ParserFinish,
            BoundOrigin::ParserFinish,
        ),
    };
    let cause = match failure.cause {
        ResourceCause::Quota {
            counter,
            used,
            requested,
            limit,
        } => {
            let counter = match counter {
                ResourceCounter::InputBytes => NativeCounter::LexerInputBytes,
                ResourceCounter::LexerWork => NativeCounter::LexerWork,
                ResourceCounter::LexerTokens => NativeCounter::LexerTokens,
                ResourceCounter::LexerDepth => NativeCounter::LexerDepth,
                ResourceCounter::LexerCheckpoints => NativeCounter::LexerCheckpoints,
                ResourceCounter::LexerLiveCheckpoints => NativeCounter::LexerLiveCheckpoints,
                ResourceCounter::LexerSnapshotBytes => NativeCounter::LexerSnapshotBytes,
                ResourceCounter::LexerDiagnostics => NativeCounter::LexerDiagnostics,
                ResourceCounter::LexerBytes => NativeCounter::LexerBytes,
                ResourceCounter::ParserWork => NativeCounter::ParserWork,
                ResourceCounter::ParserDepth => NativeCounter::ParserDepth,
                ResourceCounter::ConstructionDepth => NativeCounter::ConstructionDepth,
                ResourceCounter::ParserDiagnostics => NativeCounter::ParserDiagnostics,
                ResourceCounter::ParserBytes => NativeCounter::ParserBytes,
            };
            return NativeFailure::file_quota(index, phase, counter, used, requested, limit);
        }
        ResourceCause::Allocation => NativeCause::Allocation { site },
        ResourceCause::ArithmeticOverflow => NativeCause::InternalInvariant {
            site: InvariantSite::AccountingOverflow,
        },
        ResourceCause::RepresentationLimit => NativeCause::InternalInvariant {
            site: InvariantSite::ParserRepresentation,
        },
        ResourceCause::IdentityExhausted => NativeCause::InternalInvariant {
            site: InvariantSite::ParserIdentity,
        },
        ResourceCause::Invariant => NativeCause::InternalInvariant {
            site: InvariantSite::InvalidScope,
        },
        ResourceCause::Unclassified => NativeCause::UnclassifiedNativeBound { origin },
    };
    NativeFailure::invocation(cause, phase, Some(index))
}

impl Execution<'_> {
    fn record(&self, failure: NativeFailure) {
        if let Some(control) = self.control {
            control.record(failure);
        }
    }

    fn terminal(&self) -> bool {
        self.control
            .is_some_and(|control| control.terminal().is_some())
    }

    fn unknown(&self, origin: BoundOrigin, phase: NativePhase, file: Option<usize>) {
        self.record(NativeFailure::invocation(
            NativeCause::UnclassifiedNativeBound { origin },
            phase,
            file,
        ));
    }

    fn poll<F: FnMut(Checkpoint) -> bool>(
        &self,
        cancel: &mut Cancellation<F>,
        checkpoint: Checkpoint,
        file: Option<usize>,
    ) -> bool {
        if self.terminal() {
            return true;
        }
        let expired = cancel.at(checkpoint);
        if expired {
            self.record(NativeFailure::cancelled(
                NativePhase::from_checkpoint(checkpoint),
                file,
            ));
        }
        expired || self.terminal()
    }

    fn compatibility_debit(&self, index: usize, used: usize, requested: usize) {
        self.record(NativeFailure::file_quota(
            index,
            NativePhase::Compatibility,
            NativeCounter::CompatibilityBytes,
            used,
            requested,
            self.limits.compatibility_working,
        ));
    }

    fn compatibility_error(
        &self,
        index: usize,
        error: failures::Error,
    ) -> (Admission, Diagnostic, &'static str) {
        match error {
            failures::Error::Detailed(failure) => {
                self.record(NativeFailure::invocation(
                    NativeCause::from(failure),
                    NativePhase::Compatibility,
                    Some(index),
                ));
                (
                    Admission::ResourceLimit,
                    Diagnostic::CompatibilityLimit,
                    "byte compatibility resource limit",
                )
            }
            failures::Error::ResourceLimit => (
                Admission::ResourceLimit,
                Diagnostic::CompatibilityLimit,
                "byte compatibility resource limit",
            ),
            failures::Error::Cancelled => {
                (Admission::ResourceLimit, Diagnostic::Deadline, "deadline")
            }
            failures::Error::InvalidSource => (
                Admission::InvalidSource,
                Diagnostic::SourceSyntax,
                "invalid byte token source view",
            ),
        }
    }

    fn report_error(&self, cause: NativeCause) -> FrontEndError {
        self.record(NativeFailure::invocation(
            cause,
            NativePhase::Serialize,
            None,
        ));
        FrontEndError::ReportLimit
    }

    fn report_size_error(&self, failure: ReportSizeFailure) -> FrontEndError {
        self.report_error(match failure {
            ReportSizeFailure::Capacity {
                used,
                requested,
                limit,
            } => NativeCause::Capacity {
                counter: NativeCounter::ReportBytes,
                debit: Some(CheckedDebit {
                    used,
                    requested,
                    limit,
                }),
            },
            ReportSizeFailure::AccountingOverflow => NativeCause::InternalInvariant {
                site: InvariantSite::AccountingOverflow,
            },
            ReportSizeFailure::Serialization => NativeCause::InternalInvariant {
                site: InvariantSite::Serialization,
            },
        })
    }
}

fn reserve_report_bytes(
    used: usize,
    bytes: usize,
    allowance: usize,
    limit: usize,
) -> std::result::Result<usize, ReportSizeFailure> {
    let count = used
        .checked_add(bytes)
        .ok_or(ReportSizeFailure::AccountingOverflow)?;
    let next = count
        .checked_add(allowance)
        .ok_or(ReportSizeFailure::AccountingOverflow)?;
    // Preserve the legacy final-only limit check after both checked additions.
    if next > limit {
        return Err(ReportSizeFailure::Capacity {
            used: count,
            requested: allowance,
            limit,
        });
    }
    Ok(next)
}

pub(super) fn run_native_context<'src, F: FnMut(Checkpoint) -> bool>(
    sources: &'src [Source],
    limits: Limits,
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
    outcomes: &mut Vec<ByteOutcome>,
    control: &NativeControl,
    native_limits: NativeByteLimits,
) -> std::result::Result<BatchReport<'src>, FrontEndError> {
    run_execution(
        sources,
        cancel,
        consumer,
        outcomes,
        Execution {
            source_budget: SourceBudget {
                limits: native_limits.source_limits,
                total: 0,
                detail: None,
            },
            parse_limits: native_limits.parse_limits,
            control: Some(control),
            limits,
        },
    )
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
    run_execution(
        sources,
        cancel,
        consumer,
        outcomes,
        Execution {
            source_budget: SourceBudget {
                limits: source_limits,
                total: 0,
                detail: None,
            },
            parse_limits: ByteParseLimits::default(),
            control: None,
            limits,
        },
    )
}

fn run_execution<'src, F: FnMut(Checkpoint) -> bool>(
    sources: &'src [Source],
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
    outcomes: &mut Vec<ByteOutcome>,
    mut execution: Execution<'_>,
) -> std::result::Result<BatchReport<'src>, FrontEndError> {
    let limits = execution.limits;
    if execution.terminal() {
        return Err(FrontEndError::ReportLimit);
    }
    // Source validation belongs to the caller, before its transactional sink.
    let mut report = BatchReport {
        identity: identity(cancel),
        capabilities: Capabilities::default(),
        files: Vec::new(),
    };
    if cancel.expired && execution.control.is_some() {
        execution.record(NativeFailure::cancelled(NativePhase::Identity, None));
    }
    if execution.terminal() {
        return Err(FrontEndError::ReportLimit);
    }
    let mut reserved = json_size_detailed(&report, limits.report)
        .map_err(|failure| execution.report_size_error(failure))?;
    for (index, source) in sources.iter().enumerate() {
        execution.poll(cancel, Checkpoint::Admission, Some(index));
        if execution.terminal() {
            return Err(FrontEndError::ReportLimit);
        }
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
        let bytes = json_size_detailed(&worst, limits.report)
            .map_err(|failure| execution.report_size_error(failure))?;
        reserved = reserve_report_bytes(
            reserved,
            bytes,
            512 + usize::from(index != 0),
            limits.report,
        )
        .map_err(|failure| execution.report_size_error(failure))?;
    }
    report.files.try_reserve_exact(sources.len()).map_err(|_| {
        execution.report_error(NativeCause::Allocation {
            site: AllocationSite::ReportFiles,
        })
    })?;
    outcomes.clear();
    outcomes.try_reserve_exact(sources.len()).map_err(|_| {
        execution.report_error(NativeCause::Allocation {
            site: AllocationSite::Outcomes,
        })
    })?;
    for (index, source) in sources.iter().enumerate() {
        let mut file = file_report(source);
        // Preserve exact original-byte hashing; Native never publishes after a terminal.
        file.sha256 = digest(&source.bytes, cancel, Checkpoint::Hash);
        if cancel.expired {
            execution.record(NativeFailure::cancelled(NativePhase::Hash, Some(index)));
        }
        if execution.terminal() {
            return Err(FrontEndError::ReportLimit);
        }
        let outcome = classify(source, index, &mut file, cancel, consumer, &mut execution);
        if cancel.expired {
            execution.record(NativeFailure::cancelled(
                NativePhase::Preparation,
                Some(index),
            ));
        }
        if execution.terminal() {
            return Err(FrontEndError::ReportLimit);
        }
        execution.poll(cancel, Checkpoint::PostDrop, Some(index));
        if execution.terminal() {
            return Err(FrontEndError::ReportLimit);
        }
        report.files.push(file);
        outcomes.push(outcome);
    }
    execution.poll(cancel, Checkpoint::Output, None);
    if execution.terminal() {
        return Err(FrontEndError::ReportLimit);
    }
    json_size_detailed(&report, limits.report)
        .map_err(|failure| execution.report_size_error(failure))?;
    if execution.poll(cancel, Checkpoint::Final, None) {
        if execution.terminal() {
            return Err(FrontEndError::ReportLimit);
        }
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
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
    execution: &mut Execution<'_>,
) -> ByteOutcome {
    let limits = execution.limits;
    let bytes = source.bytes.as_slice();
    if execution.poll(cancel, Checkpoint::Decode, Some(index)) {
        return ByteOutcome::NotParsed("deadline");
    }
    for chunk in bytes.chunks(256) {
        if execution.poll(cancel, Checkpoint::Decode, Some(index)) {
            return ByteOutcome::NotParsed("deadline");
        }
        if chunk.contains(&0) {
            return publish_source_failure(
                source::Error::Syntax {
                    line: 0,
                    reason: source::NULL_BYTE,
                },
                file,
                cancel,
            );
        }
    }
    // A committed source reservation is cumulative, even if preparation or any
    // later parser/compatibility check fails. The prepared owner stays here until
    // all parser controls, source views, AST borrows and the consumer have dropped.
    execution.source_budget.detail = None;
    let mut observed = None;
    let source_budget = &mut execution.source_budget;
    let preparation = source::prepare_byte_source_observed(
        bytes,
        source_budget.limits.file_bytes,
        &mut |bytes| source_budget.reserve(bytes),
        &mut || cancel.at(Checkpoint::Decode),
        &mut |event| {
            observed.get_or_insert(event);
        },
    );
    let prepared = match preparation {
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
        Err(error @ source::Error::Syntax { .. }) => {
            return publish_source_failure(error, file, cancel);
        }
        Err(source::Error::ResourceLimit) => {
            let failure = match execution.source_budget.detail {
                Some(SourceBudgetFailure::File(debit)) => NativeFailure::file_quota(
                    index,
                    NativePhase::Preparation,
                    NativeCounter::PreparedFileBytes,
                    debit.used,
                    debit.requested,
                    debit.limit,
                ),
                Some(SourceBudgetFailure::Invocation(debit)) => NativeFailure::invocation(
                    NativeCause::Quota {
                        counter: NativeCounter::PreparedTotalBytes,
                        debit,
                    },
                    NativePhase::Preparation,
                    Some(index),
                ),
                None => match observed {
                    Some(source::SourceResource::FileBytes {
                        used,
                        requested,
                        limit,
                    }) => NativeFailure::file_quota(
                        index,
                        NativePhase::Preparation,
                        NativeCounter::PreparedFileBytes,
                        used,
                        requested,
                        limit,
                    ),
                    Some(source::SourceResource::Allocation { .. }) => NativeFailure::invocation(
                        NativeCause::Allocation {
                            site: AllocationSite::PreparedSource,
                        },
                        NativePhase::Preparation,
                        Some(index),
                    ),
                    Some(source::SourceResource::ArithmeticOverflow { .. }) => {
                        NativeFailure::invocation(
                            NativeCause::InternalInvariant {
                                site: InvariantSite::AccountingOverflow,
                            },
                            NativePhase::Preparation,
                            Some(index),
                        )
                    }
                    Some(source::SourceResource::CapacityOvershoot { .. }) | None => {
                        NativeFailure::invocation(
                            NativeCause::UnclassifiedNativeBound {
                                origin: BoundOrigin::Preparation,
                            },
                            NativePhase::Preparation,
                            Some(index),
                        )
                    }
                },
            };
            execution.record(failure);
            if execution.terminal() {
                return ByteOutcome::NotParsed("source resource limit");
            }
            file.admission = Admission::ResourceLimit;
            file.diagnostic = Some(Diagnostic::DecodedLimit);
            file.failure_reason = Some("source resource limit");
            return ByteOutcome::NotParsed("source resource limit");
        }
        Err(source::Error::Cancelled) => {
            execution.record(NativeFailure::cancelled(
                NativePhase::Preparation,
                Some(index),
            ));
            return ByteOutcome::NotParsed("deadline");
        }
    };
    if execution.poll(cancel, Checkpoint::Decode, Some(index)) {
        return ByteOutcome::NotParsed("deadline");
    }
    debug_assert!(prepared.allocation_bytes() <= prepared.bytes().len());
    if prepared.bytes().len() > limits.compatibility_working {
        execution.compatibility_debit(index, 0, prepared.bytes().len());
        file.admission = Admission::ResourceLimit;
        file.diagnostic = Some(Diagnostic::CompatibilityLimit);
        file.failure_reason = Some("byte compatibility resource limit");
        return ByteOutcome::NotParsed("byte compatibility resource limit");
    }
    // Raw/borrowed backing is charged too. Initialization and later guards share
    // one cumulative ledger; neither a decline nor a source failure refunds it.
    let mut working = prepared.bytes().len();
    if prepared.selection().requires_eager_utf8_decode() {
        let budget_failed = Cell::new(false);
        match source::validate_eager_utf8(
            &prepared,
            &mut |bytes| {
                let next = working
                    .checked_add(bytes)
                    .filter(|&total| total <= limits.compatibility_working)
                    .ok_or_else(|| {
                        budget_failed.set(true);
                        execution.compatibility_debit(index, working, bytes);
                        source::Error::ResourceLimit
                    })?;
                working = next;
                Ok(())
            },
            &mut || cancel.at(Checkpoint::Decode),
        ) {
            Ok(()) => {}
            Err(error @ source::Error::Syntax { .. }) => {
                return publish_source_failure(error, file, cancel);
            }
            Err(source::Error::ResourceLimit) => {
                if !budget_failed.get() {
                    execution.unknown(
                        BoundOrigin::Compatibility,
                        NativePhase::Compatibility,
                        Some(index),
                    );
                }
                if execution.terminal() {
                    return ByteOutcome::NotParsed("byte compatibility resource limit");
                }
                file.admission = Admission::ResourceLimit;
                file.diagnostic = Some(Diagnostic::CompatibilityLimit);
                file.failure_reason = Some("byte compatibility resource limit");
                return ByteOutcome::NotParsed("byte compatibility resource limit");
            }
            Err(source::Error::Cancelled) => {
                execution.record(NativeFailure::cancelled(
                    NativePhase::Preparation,
                    Some(index),
                ));
                return ByteOutcome::NotParsed("deadline");
            }
            Err(_) => unreachable!("eager UTF-8 validation has closed error categories"),
        }
    }
    if execution.poll(cancel, Checkpoint::PreParse, Some(index)) {
        return ByteOutcome::NotParsed("deadline");
    }
    parse_prepared(&prepared, index, file, execution, cancel, consumer, working)
}

fn publish_source_failure<F: FnMut(Checkpoint) -> bool>(
    error: source::Error,
    file: &mut FileReport<'_>,
    cancel: &mut Cancellation<F>,
) -> ByteOutcome {
    if cancel.at(Checkpoint::Decode) {
        return ByteOutcome::NotParsed("deadline");
    }
    let source::Error::Syntax { line, reason } = error else {
        unreachable!("source failure publication requires a typed syntax error");
    };
    file.admission = Admission::InvalidSource;
    file.diagnostic = Some(Diagnostic::SourceSyntax);
    file.failure_reason = Some(reason);
    file.syntax_error_line = Some(LogicalLine(line));
    file.failure = source::certified_syntax(error).then_some(failures::Failure {
        exception: failures::Exception::SyntaxError,
        line,
    });
    ByteOutcome::NotParsed(reason)
}

fn parse_prepared<F: FnMut(Checkpoint) -> bool>(
    prepared: &source::PreparedByteSource<'_>,
    index: usize,
    file: &mut FileReport<'_>,
    execution: &Execution<'_>,
    cancel: &mut Cancellation<F>,
    consumer: &mut ByteFactConsumer<'_>,
    mut working: usize,
) -> ByteOutcome {
    let limits = execution.limits;
    let bytes = prepared.bytes();
    let domain = prepared.domain();
    // The accepted module retains its parser callback. Interior mutability lets
    // subsequent compatibility/semantic checks share the same cancellation latch.
    let cancel = RefCell::new(cancel);
    let mut parser_check =
        || execution.poll(&mut cancel.borrow_mut(), Checkpoint::Token, Some(index));
    let control = execution.control;
    let observed = Cell::new(None);
    let observe = |failure| {
        if observed.get().is_none() {
            observed.set(Some(failure));
            if let Some(control) = control {
                control.record(native_parser_failure(index, failure));
            }
        }
    };
    // Legacy always uses F2 defaults; only the controlled Native path injects limits.
    let parsed = if control.is_some() {
        parse_module_checked_observed(
            bytes,
            options(),
            execution.parse_limits,
            &mut parser_check,
            &observe,
        )
    } else {
        parse_module_checked(bytes, options(), execution.parse_limits, &mut parser_check)
    };
    if let Err(failure) = &parsed {
        match failure {
            ByteParseFailure::Input(ByteLexFailure::ResourceLimit) if observed.get().is_none() => {
                execution.unknown(BoundOrigin::LexParse, NativePhase::LexParse, Some(index))
            }
            ByteParseFailure::View {
                error: ByteViewError::ResourceLimit,
                ..
            } if observed.get().is_none() => execution.unknown(
                BoundOrigin::SourceView,
                NativePhase::SourceView,
                Some(index),
            ),
            ByteParseFailure::Input(ByteLexFailure::Cancelled) => {
                execution.record(NativeFailure::cancelled(NativePhase::LexParse, Some(index)));
            }
            ByteParseFailure::View {
                error: ByteViewError::Cancelled,
                ..
            } => {
                execution.record(NativeFailure::cancelled(
                    NativePhase::SourceView,
                    Some(index),
                ));
            }
            ByteParseFailure::UnsupportedMode
            | ByteParseFailure::SourceIdExhausted
            | ByteParseFailure::Input(ByteLexFailure::ForeignCheckpoint) => {
                execution.record(NativeFailure::invocation(
                    NativeCause::InternalInvariant {
                        site: InvariantSite::ParserIdentity,
                    },
                    NativePhase::LexParse,
                    Some(index),
                ));
            }
            ByteParseFailure::Input(ByteLexFailure::InvalidState | ByteLexFailure::Incomplete) => {
                execution.record(NativeFailure::invocation(
                    NativeCause::InternalInvariant {
                        site: InvariantSite::InvalidScope,
                    },
                    NativePhase::LexParse,
                    Some(index),
                ));
            }
            _ => {}
        }
    }
    if execution.terminal() {
        return ByteOutcome::NotParsed("deadline");
    }
    execution.poll(&mut cancel.borrow_mut(), Checkpoint::PostParse, Some(index));
    if execution.terminal() {
        return ByteOutcome::NotParsed("deadline");
    }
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
    let mut check = || {
        execution.poll(
            &mut cancel.borrow_mut(),
            Checkpoint::Compatibility,
            Some(index),
        )
    };
    // Continue the source/initialization ledger through guard allocations and
    // the staged spelling table, without resetting cumulative charges.
    let budget_failed = Cell::new(false);
    let mut budget = |bytes: usize| {
        let next = working
            .checked_add(bytes)
            .filter(|&total| total <= limits.compatibility_working)
            .ok_or_else(|| {
                budget_failed.set(true);
                execution.compatibility_debit(index, working, bytes);
                failures::Error::ResourceLimit
            })?;
        working = next;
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
        match failures::inspect_accepted_bytes_detailed(
            bytes,
            accepted.tokens(),
            &mut budget,
            &mut check,
        ) {
            Ok(Some(detected)) => {
                return Err((
                    Admission::UnsupportedCompatibility,
                    Diagnostic::CompatibilityFailure,
                    detected.reason,
                ));
            }
            Ok(None) => {}
            Err(error) => return Err(execution.compatibility_error(index, error)),
        }
        match byte_type_comment_failure::inspect_detailed(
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
                    byte_type_comment_failure::MALFORMED_ATTACHED_ASSIGNMENT,
                ));
            }
            Ok(None) => {}
            Err(error) => return Err(execution.compatibility_error(index, error)),
        }
        match byte_type_ignore_failure::inspect_detailed(&accepted, domain, &mut budget, &mut check)
        {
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
            Err(error) => return Err(execution.compatibility_error(index, error)),
        }
        match byte_type_ignore_failure::inspect_comment_sequence_detailed(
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
                    byte_type_ignore_failure::MALFORMED_COMMENT_SEQUENCE_IGNORE,
                ));
            }
            Ok(None) => {}
            Err(error) => return Err(execution.compatibility_error(index, error)),
        }
        match byte_type_ignore_failure::inspect_attached_assignment_detailed(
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
            Err(error) => return Err(execution.compatibility_error(index, error)),
        }
        match byte_type_ignore_failure::inspect_attached_pass_detailed(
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
            Err(error) => return Err(execution.compatibility_error(index, error)),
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
                count = count.checked_add(1).ok_or_else(|| {
                    execution.record(NativeFailure::invocation(
                        NativeCause::InternalInvariant {
                            site: InvariantSite::AccountingOverflow,
                        },
                        NativePhase::Compatibility,
                        Some(index),
                    ));
                    resource
                })?;
            }
        }
        budget(
            count
                .checked_mul(std::mem::size_of::<ValidatedString<'_>>())
                .ok_or_else(|| {
                    execution.record(NativeFailure::invocation(
                        NativeCause::InternalInvariant {
                            site: InvariantSite::AccountingOverflow,
                        },
                        NativePhase::Compatibility,
                        Some(index),
                    ));
                    resource
                })?,
        )
        .map_err(|_| resource)?;
        let mut strings = Vec::new();
        strings.try_reserve_exact(count).map_err(|_| {
            execution.record(NativeFailure::invocation(
                NativeCause::Allocation {
                    site: AllocationSite::SpellingTable,
                },
                NativePhase::Compatibility,
                Some(index),
            ));
            resource
        })?;
        // Tokens use prepared-source coordinates, including raw UTF-8 BOM offsets.
        // Stage checked borrowed spellings, not payload copies or cloned AST nodes.
        for token_index in 0..accepted.tokens().len() {
            if check() {
                return Err(deadline);
            }
            let token = &accepted.tokens()[token_index];
            if token.kind() != TokenKind::String {
                continue;
            }
            let range = token.range();
            let text = accepted.source_text(range).map_err(|error| match error {
                ByteSourceError::Cancelled => {
                    execution.record(NativeFailure::cancelled(
                        NativePhase::SourceView,
                        Some(index),
                    ));
                    deadline
                }
                ByteSourceError::ResourceLimit => {
                    if observed.get().is_none() {
                        execution.unknown(
                            BoundOrigin::SourceView,
                            NativePhase::SourceView,
                            Some(index),
                        );
                    }
                    resource
                }
                ByteSourceError::ForeignOwner => {
                    execution.record(NativeFailure::invocation(
                        NativeCause::InternalInvariant {
                            site: InvariantSite::ParserIdentity,
                        },
                        NativePhase::SourceView,
                        Some(index),
                    ));
                    invalid
                }
                _ => invalid,
            })?;
            strings.push(ValidatedString { range, text });
        }
        if execution.poll(&mut cancel.borrow_mut(), Checkpoint::Semantic, Some(index)) {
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
                &mut || execution.poll(&mut cancel.borrow_mut(), Checkpoint::Semantic, Some(index)),
            );
        });
        if execution.terminal() {
            return Err(deadline);
        }
        if execution.poll(
            &mut cancel.borrow_mut(),
            Checkpoint::PostConsume,
            Some(index),
        ) {
            return Err(deadline);
        }
        Ok(())
    })();
    if let Err((admission, diagnostic, reason)) = admission {
        if diagnostic == Diagnostic::Deadline {
            execution.record(NativeFailure::cancelled(
                NativePhase::Compatibility,
                Some(index),
            ));
        } else if diagnostic == Diagnostic::CompatibilityLimit
            && !budget_failed.get()
            && !execution.terminal()
            && observed.get().is_none()
        {
            execution.unknown(
                BoundOrigin::Compatibility,
                NativePhase::Compatibility,
                Some(index),
            );
        }
        if execution.terminal() {
            return ByteOutcome::NotParsed("deadline");
        }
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

    fn compatibility_execution(control: Option<&NativeControl>) -> Execution<'_> {
        Execution {
            source_budget: SourceBudget {
                limits: ByteSourceLimits::default(),
                total: 0,
                detail: None,
            },
            parse_limits: ByteParseLimits::default(),
            control,
            limits: Limits::default(),
        }
    }

    #[test]
    fn detailed_compatibility_mapping_preserves_sites_operands_and_terminal_priority() {
        use failures::{ResourceCause as Cause, ResourceSite as Site};

        let resource = (
            Admission::ResourceLimit,
            Diagnostic::CompatibilityLimit,
            "byte compatibility resource limit",
        );
        for site in [
            Site::InspectorTokens,
            Site::InspectorSource,
            Site::InspectorFrames,
            Site::InspectorFrameStorage,
            Site::InspectorMalformedStorage,
            Site::InspectorMalformedCharge,
            Site::AssignmentSource,
            Site::AssignmentCharge,
            Site::AssignmentCoordinate,
            Site::StandaloneIgnoreSource,
            Site::StandaloneIgnoreCharge,
            Site::CommentSequenceSource,
            Site::CommentSequenceCharge,
            Site::PassIgnoreSource,
            Site::PassIgnoreCharge,
        ] {
            for debit in [
                CheckedDebit {
                    used: 256,
                    requested: 1,
                    limit: 256,
                },
                CheckedDebit {
                    used: usize::MAX,
                    requested: 1,
                    limit: usize::MAX,
                },
            ] {
                // Allocation is a synthetic carrier only, never an OOM injection.
                for (cause, expected) in [
                    (
                        Cause::Bound {
                            used: debit.used,
                            requested: debit.requested,
                            limit: debit.limit,
                        },
                        NativeCause::CompatibilityBound { site, debit },
                    ),
                    (
                        Cause::Allocation,
                        NativeCause::CompatibilityAllocation { site },
                    ),
                    (
                        Cause::ArithmeticOverflow,
                        NativeCause::CompatibilityArithmeticOverflow { site },
                    ),
                ] {
                    let detail = failures::ResourceFailure { site, cause };
                    assert_eq!(NativeCause::from(detail), expected);
                    assert_eq!(site.error(cause).erase(), failures::Error::ResourceLimit);
                    let legacy = compatibility_execution(None);
                    assert_eq!(legacy.compatibility_error(1, site.error(cause)), resource);
                    assert!(!legacy.terminal());
                    let failure =
                        NativeFailure::invocation(expected, NativePhase::Compatibility, Some(1));
                    assert!(!failure.is_file_local_quota());
                    let cleanup = NativeFailure::invocation(
                        NativeCause::InternalInvariant {
                            site: InvariantSite::AccountingUnderflow,
                        },
                        NativePhase::PostDrop,
                        Some(1),
                    );
                    for cancelled_first in [false, true] {
                        let control = NativeControl::new(2).unwrap();
                        let execution = compatibility_execution(Some(&control));
                        let cancelled =
                            NativeFailure::cancelled(NativePhase::Compatibility, Some(1));
                        if cancelled_first {
                            control.record(cancelled);
                        }
                        assert_eq!(
                            execution.compatibility_error(1, site.error(cause)),
                            resource
                        );
                        control.record(cancelled);
                        control.record_cleanup(cleanup);
                        control.record_cleanup(cancelled);
                        execution.compatibility_error(1, site.error(cause));
                        assert_eq!(
                            control.terminal(),
                            Some(native_target::NativeTerminal {
                                primary: if cancelled_first { cancelled } else { failure },
                                cleanup: Some(cleanup),
                            })
                        );
                        assert_eq!(control.local_failure(0), None);
                        assert_eq!(control.local_failure(1), None);
                    }
                }
            }
        }
    }

    #[test]
    fn compatibility_error_classification_does_not_attribute_bare_caller_errors() {
        for (error, expected) in [
            (
                failures::Error::ResourceLimit,
                (
                    Admission::ResourceLimit,
                    Diagnostic::CompatibilityLimit,
                    "byte compatibility resource limit",
                ),
            ),
            (
                failures::Error::Cancelled,
                (Admission::ResourceLimit, Diagnostic::Deadline, "deadline"),
            ),
            (
                failures::Error::InvalidSource,
                (
                    Admission::InvalidSource,
                    Diagnostic::SourceSyntax,
                    "invalid byte token source view",
                ),
            ),
        ] {
            let control = NativeControl::new(1).unwrap();
            let execution = compatibility_execution(Some(&control));
            assert_eq!(execution.compatibility_error(0, error), expected);
            assert_eq!(control.terminal(), None);
            assert_eq!(control.local_failure(0), None);
            execution.compatibility_debit(0, execution.limits.compatibility_working, 1);
            execution.compatibility_error(0, failures::Error::ResourceLimit);
            assert_eq!(control.terminal(), None);
            assert_eq!(
                control.local_failure(0),
                Some(NativeFailure::file_quota(
                    0,
                    NativePhase::Compatibility,
                    NativeCounter::CompatibilityBytes,
                    execution.limits.compatibility_working,
                    1,
                    execution.limits.compatibility_working,
                ))
            );
        }
    }

    #[test]
    fn real_inspector_frame_bound_maps_before_legacy_erasure() {
        let text = format!("{}1{}", "(".repeat(257), ")".repeat(257));
        let parsed = ruff_python_parser::parse_unchecked(&text, options());
        let error = failures::inspect_accepted_bytes_detailed(
            text.as_bytes(),
            parsed.tokens(),
            &mut |_| Ok(()),
            &mut || false,
        )
        .err()
        .unwrap();
        let control = NativeControl::new(1).unwrap();
        let execution = compatibility_execution(Some(&control));
        assert_eq!(
            execution.compatibility_error(0, error),
            compatibility_execution(None).compatibility_error(0, failures::Error::ResourceLimit)
        );
        assert_eq!(
            control.terminal().unwrap().primary,
            NativeFailure::invocation(
                NativeCause::CompatibilityBound {
                    site: failures::ResourceSite::InspectorFrames,
                    debit: CheckedDebit {
                        used: 256,
                        requested: 1,
                        limit: 256,
                    },
                },
                NativePhase::Compatibility,
                Some(0),
            )
        );
        assert_eq!(
            failures::inspect_accepted_bytes(
                text.as_bytes(),
                parsed.tokens(),
                &mut |_| Ok(()),
                &mut || false,
            )
            .err(),
            Some(failures::Error::ResourceLimit)
        );
    }

    #[test]
    fn uncontrolled_detailed_inspectors_preserve_legacy_outputs_polls_and_charges() {
        for (family, bytes) in [
            (0, b"pass\n".as_slice()),
            (0, b"\xe1\xb2\x89=1\n".as_slice()),
            (1, b"x=1 # type: \xff\n".as_slice()),
            (2, b"# type: ignore[\xff]\n".as_slice()),
            (3, b"# ordinary\n# type: ignore[\xff]\n".as_slice()),
            (4, b"x=-1 # type: ignore[\xff]\n".as_slice()),
            (5, b"pass # type: ignore[\xff]\n".as_slice()),
        ] {
            let mut parser_check = || false;
            let owner = parse_module_checked(
                bytes,
                options(),
                ByteParseLimits::default(),
                &mut parser_check,
            )
            .unwrap();
            let run =
                |detailed, cancel_at, fail_at| {
                    let execution = compatibility_execution(None);
                    // None is a poll, Some(amount) a charge; preserve their interleaving.
                    let trace = RefCell::new(Vec::new());
                    let mut polls = 0;
                    let mut debits = 0;
                    let mut cancel = Cancellation {
                        expired: false,
                        check: |checkpoint| {
                            assert_eq!(checkpoint, Checkpoint::Compatibility);
                            trace.borrow_mut().push(None);
                            polls += 1;
                            polls == cancel_at
                        },
                    };
                    let mut check =
                        || execution.poll(&mut cancel, Checkpoint::Compatibility, Some(0));
                    let mut budget = |amount| {
                        trace.borrow_mut().push(Some(amount));
                        debits += 1;
                        if debits == fail_at {
                            Err(failures::Error::ResourceLimit)
                        } else {
                            Ok(())
                        }
                    };
                    let domain = source::ByteSourceDomain::OriginalBytes;
                    let result =
                        match (family, detailed) {
                            (0, false) => failures::inspect_accepted_bytes(
                                bytes,
                                owner.tokens(),
                                &mut budget,
                                &mut check,
                            )
                            .map(|v| v.map(|d| d.reason)),
                            (0, true) => failures::inspect_accepted_bytes_detailed(
                                bytes,
                                owner.tokens(),
                                &mut budget,
                                &mut check,
                            )
                            .map(|v| v.map(|d| d.reason)),
                            _ => {
                                let result = match (family, detailed) {
                            (1, false) => byte_type_comment_failure::inspect(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            (1, true) => byte_type_comment_failure::inspect_detailed(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            (2, false) => byte_type_ignore_failure::inspect(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            (2, true) => byte_type_ignore_failure::inspect_detailed(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            (3, false) => byte_type_ignore_failure::inspect_comment_sequence(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            (3, true) => {
                                byte_type_ignore_failure::inspect_comment_sequence_detailed(
                                    &owner, domain, &mut budget, &mut check,
                                )
                            }
                            (4, false) => byte_type_ignore_failure::inspect_attached_assignment(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            (4, true) => {
                                byte_type_ignore_failure::inspect_attached_assignment_detailed(
                                    &owner, domain, &mut budget, &mut check,
                                )
                            }
                            (5, false) => byte_type_ignore_failure::inspect_attached_pass(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            (5, true) => byte_type_ignore_failure::inspect_attached_pass_detailed(
                                &owner, domain, &mut budget, &mut check,
                            ),
                            _ => unreachable!(),
                        };
                                result.map(|v| {
                                    v.map(|failure| {
                                        assert_eq!(
                                            failure.exception,
                                            failures::Exception::UnicodeDecodeError
                                        );
                                        assert_eq!(failure.line, 0);
                                        "certificate"
                                    })
                                })
                            }
                        };
                    (
                        result.map_err(|error| execution.compatibility_error(0, error)),
                        trace.into_inner(),
                    )
                };
            let baseline = run(false, 0, 0);
            assert_eq!(run(true, 0, 0), baseline);
            assert_eq!(
                baseline.0,
                Ok(if family != 0 {
                    Some("certificate")
                } else if bytes == b"pass\n" {
                    None
                } else {
                    Some("invalid Unicode 15 identifier")
                })
            );
            let polls = baseline.1.iter().filter(|event| event.is_none()).count();
            let debits = baseline.1.len() - polls;
            for cancel_at in 1..=polls {
                assert_eq!(run(true, cancel_at, 0), run(false, cancel_at, 0));
            }
            for fail_at in 1..=debits {
                assert_eq!(run(true, 0, fail_at), run(false, 0, fail_at));
            }
        }
    }

    #[test]
    fn observed_resource_mapping_preserves_actual_stage_and_terminal_cause() {
        for (stage, phase, allocation, origin) in [
            (
                ResourceStage::Lexer,
                NativePhase::LexParse,
                AllocationSite::LexerStorage,
                BoundOrigin::LexParse,
            ),
            (
                ResourceStage::Parser,
                NativePhase::LexParse,
                AllocationSite::ParserStorage,
                BoundOrigin::LexParse,
            ),
            (
                ResourceStage::SourceView,
                NativePhase::SourceView,
                AllocationSite::SourceView,
                BoundOrigin::SourceView,
            ),
            (
                ResourceStage::Finish,
                NativePhase::ParserFinish,
                AllocationSite::ParserFinish,
                BoundOrigin::ParserFinish,
            ),
        ] {
            for (cause, expected) in [
                (
                    ResourceCause::Allocation,
                    NativeCause::Allocation { site: allocation },
                ),
                (
                    ResourceCause::ArithmeticOverflow,
                    NativeCause::InternalInvariant {
                        site: InvariantSite::AccountingOverflow,
                    },
                ),
                (
                    ResourceCause::RepresentationLimit,
                    NativeCause::InternalInvariant {
                        site: InvariantSite::ParserRepresentation,
                    },
                ),
                (
                    ResourceCause::IdentityExhausted,
                    NativeCause::InternalInvariant {
                        site: InvariantSite::ParserIdentity,
                    },
                ),
                (
                    ResourceCause::Invariant,
                    NativeCause::InternalInvariant {
                        site: InvariantSite::InvalidScope,
                    },
                ),
                (
                    ResourceCause::Unclassified,
                    NativeCause::UnclassifiedNativeBound { origin },
                ),
            ] {
                let control = NativeControl::new(1).unwrap();
                let failure = native_parser_failure(0, ResourceFailure { stage, cause });
                assert_eq!(failure, NativeFailure::invocation(expected, phase, Some(0)));
                control.record(failure);
                control.record_cancelled(NativePhase::LexParse, Some(0));
                assert_eq!(control.terminal().unwrap().primary, failure);
                assert!(control.local_failure(0).is_none());
            }
        }
    }

    #[test]
    fn cancellation_after_observed_local_parser_quota_is_terminal_not_partial() {
        let sources = [Source {
            path: "unit.py".into(),
            module: "unit".into(),
            bytes: b"pass\n".to_vec(),
            hex: "706173730a".into(),
        }];
        let control = NativeControl::new(1).unwrap();
        let mut outcomes = Vec::new();
        let result = run_native_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |_| control.local_failure(0).is_some(),
            },
            &mut |_, _, _, _, _| panic!("failed parse must not consume"),
            &mut outcomes,
            &control,
            NativeByteLimits {
                source_limits: ByteSourceLimits::default(),
                parse_limits: ByteParseLimits {
                    parser_work: 0,
                    ..ByteParseLimits::default()
                },
            },
        );
        assert_eq!(result.unwrap_err(), FrontEndError::ReportLimit);
        assert!(outcomes.is_empty());
        assert_eq!(
            control.local_failure(0),
            Some(NativeFailure::file_quota(
                0,
                NativePhase::LexParse,
                NativeCounter::ParserWork,
                0,
                1,
                0,
            ))
        );
        assert_eq!(
            control.terminal().unwrap().primary,
            NativeFailure::cancelled(NativePhase::LexParse, Some(0))
        );
    }

    #[test]
    fn vendor_cancelled_after_observation_preserves_legacy_poll_and_error_priority() {
        let limits = ByteParseLimits {
            parser_work: 0,
            ..ByteParseLimits::default()
        };
        let first = Cell::new(None);
        let mut observed_polls = 0;
        let observed_error = parse_module_checked_observed(
            b"pass\n",
            options(),
            limits,
            &mut || {
                observed_polls += 1;
                first.get().is_some()
            },
            &|failure| first.set(Some(failure)),
        )
        .unwrap_err();
        assert!(matches!(
            observed_error,
            ByteParseFailure::Input(ByteLexFailure::Cancelled)
        ));
        assert!(matches!(
            first.get(),
            Some(ResourceFailure {
                stage: ResourceStage::Parser,
                cause: ResourceCause::Quota {
                    counter: ResourceCounter::ParserWork,
                    used: 0,
                    requested: 1,
                    limit: 0
                },
            })
        ));
        let mut legacy_polls = 0;
        let legacy_error = parse_module_checked(b"pass\n", options(), limits, &mut || {
            legacy_polls += 1;
            legacy_polls == observed_polls
        })
        .unwrap_err();
        assert_eq!(observed_error, legacy_error);
        assert_eq!(observed_polls, legacy_polls);
    }

    #[test]
    fn native_report_capacity_records_actual_writer_debit_before_source_work() {
        let control = NativeControl::new(0).unwrap();
        let mut outcomes = Vec::new();
        let mut polls = Vec::new();
        let result = run_native_context(
            &[],
            Limits {
                report: 0,
                ..Limits::default()
            },
            &mut Cancellation {
                expired: false,
                check: |checkpoint| {
                    polls.push(checkpoint);
                    false
                },
            },
            &mut |_, _, _, _, _| panic!("report capacity must reject before consumption"),
            &mut outcomes,
            &control,
            NativeByteLimits {
                source_limits: ByteSourceLimits::default(),
                parse_limits: ByteParseLimits::default(),
            },
        );
        assert_eq!(result.unwrap_err(), FrontEndError::ReportLimit);
        assert!(outcomes.is_empty());
        assert!(polls
            .iter()
            .all(|&checkpoint| checkpoint == Checkpoint::Identity));
        assert_eq!(
            control.terminal().unwrap().primary,
            NativeFailure::invocation(
                NativeCause::Capacity {
                    counter: NativeCounter::ReportBytes,
                    debit: Some(CheckedDebit {
                        used: 0,
                        requested: 1,
                        limit: 0,
                    }),
                },
                NativePhase::Serialize,
                None,
            )
        );
    }

    #[test]
    fn report_reservation_preserves_final_guard_debit_and_overflow_order() {
        assert_eq!(reserve_report_bytes(3, 5, 2, 10), Ok(10));
        let capacity = ReportSizeFailure::Capacity {
            used: 8,
            requested: 2,
            limit: 9,
        };
        assert_eq!(reserve_report_bytes(3, 5, 2, 9), Err(capacity));
        for (used, bytes, allowance, limit) in [
            (usize::MAX, 1, 0, usize::MAX),
            (usize::MAX - 1, 1, 1, usize::MAX),
            (usize::MAX - 1, 1, 1, 0),
        ] {
            assert_eq!(
                reserve_report_bytes(used, bytes, allowance, limit),
                Err(ReportSizeFailure::AccountingOverflow)
            );
        }
        for (failure, cause) in [
            (
                capacity,
                NativeCause::Capacity {
                    counter: NativeCounter::ReportBytes,
                    debit: Some(CheckedDebit {
                        used: 8,
                        requested: 2,
                        limit: 9,
                    }),
                },
            ),
            (
                ReportSizeFailure::AccountingOverflow,
                NativeCause::InternalInvariant {
                    site: InvariantSite::AccountingOverflow,
                },
            ),
            (
                ReportSizeFailure::Serialization,
                NativeCause::InternalInvariant {
                    site: InvariantSite::Serialization,
                },
            ),
        ] {
            let control = NativeControl::new(0).unwrap();
            let execution = Execution {
                source_budget: SourceBudget {
                    limits: ByteSourceLimits::default(),
                    total: 0,
                    detail: None,
                },
                parse_limits: ByteParseLimits::default(),
                control: Some(&control),
                limits: Limits::default(),
            };
            assert_eq!(
                execution.report_size_error(failure),
                FrontEndError::ReportLimit
            );
            assert_eq!(
                control.terminal().unwrap().primary,
                NativeFailure::invocation(cause, NativePhase::Serialize, None)
            );
        }
    }

    #[test]
    fn detailed_json_size_preserves_counting_and_distinguishes_writer_and_serde_errors() {
        let value = ["plain", "\"\\\n"];
        let size = serde_json::to_vec(&value).unwrap().len();
        assert_eq!(json_size_detailed(&value, size), Ok(size));
        for limit in 0..=size {
            assert_eq!(
                json_size(&value, limit),
                json_size_detailed(&value, limit).map_err(|_| FrontEndError::ReportLimit)
            );
        }
        let mut writer = CountWriter {
            count: 3,
            limit: 4,
            failure: None,
        };
        assert!(writer.write(b"xx").is_err());
        assert_eq!(writer.count, 3);
        assert_eq!(
            writer.failure,
            Some(ReportSizeFailure::Capacity {
                used: 3,
                requested: 2,
                limit: 4,
            })
        );
        let mut writer = CountWriter {
            count: usize::MAX,
            limit: usize::MAX,
            failure: None,
        };
        assert!(writer.write(b"x").is_err());
        assert_eq!(writer.count, usize::MAX);
        assert_eq!(writer.failure, Some(ReportSizeFailure::AccountingOverflow));

        struct InvalidJson;
        impl Serialize for InvalidJson {
            fn serialize<S: serde::Serializer>(
                &self,
                _: S,
            ) -> std::result::Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("synthetic serialization failure"))
            }
        }
        assert_eq!(
            json_size_detailed(&InvalidJson, usize::MAX),
            Err(ReportSizeFailure::Serialization)
        );
        assert_eq!(
            json_size(&InvalidJson, usize::MAX),
            Err(FrontEndError::ReportLimit)
        );
    }

    #[test]
    fn source_failure_publication_certifies_every_closed_zero_line_reason() {
        let source = Source {
            path: "unit.py".into(),
            module: "unit".into(),
            bytes: Vec::new(),
            hex: String::new(),
        };
        for reason in [
            source::NULL_BYTE,
            source::BOM_CONFLICT,
            source::CODEC_DECODE,
            source::NON_TEXT_CODEC,
            source::UNDEFINED_CODEC,
            source::INVALID_UTF8,
        ] {
            let mut file = file_report(&source);
            let outcome = publish_source_failure(
                source::Error::Syntax { line: 0, reason },
                &mut file,
                &mut Cancellation {
                    expired: false,
                    check: |checkpoint| {
                        assert_eq!(checkpoint, Checkpoint::Decode);
                        false
                    },
                },
            );
            assert!(matches!(outcome, ByteOutcome::NotParsed(actual) if actual == reason));
            assert_eq!(file.admission, Admission::InvalidSource);
            assert_eq!(file.diagnostic, Some(Diagnostic::SourceSyntax));
            assert_eq!(file.failure_reason, Some(reason));
            assert_eq!(file.syntax_error_line, Some(LogicalLine(0)));
            let failure = file.failure.unwrap();
            assert_eq!(failure.exception, failures::Exception::SyntaxError);
            assert_eq!(failure.line, 0);
            assert_eq!(file.syntax, RuffSyntax::NotParsed);
            assert_eq!(file.syntax_errors, 0);
            assert_eq!(file.unsupported_version_errors, 0);
            assert!(!file.error_counts_capped);
            assert_eq!(file.unsupported_version_line, None);
            assert_eq!(file.tokens_checked, 0);
            assert_eq!(file.max_lexical_depth, 0);
            assert!(!file.lexical_gate_finished);
        }
    }

    #[test]
    fn source_failure_publication_preserves_typed_lines_without_guessing_certificates() {
        let source = Source {
            path: "unit.py".into(),
            module: "unit".into(),
            bytes: Vec::new(),
            hex: String::new(),
        };
        for (line, reason) in [
            (7, source::NULL_BYTE),
            (7, source::BOM_CONFLICT),
            (7, source::CODEC_DECODE),
            (7, source::NON_TEXT_CODEC),
            (7, source::UNDEFINED_CODEC),
            (7, source::INVALID_UTF8),
            (0, "unrecognized source syntax"),
        ] {
            let mut file = file_report(&source);
            let outcome = publish_source_failure(
                source::Error::Syntax { line, reason },
                &mut file,
                &mut Cancellation {
                    expired: false,
                    check: |_| false,
                },
            );
            assert!(matches!(outcome, ByteOutcome::NotParsed(actual) if actual == reason));
            assert_eq!(file.admission, Admission::InvalidSource);
            assert_eq!(file.diagnostic, Some(Diagnostic::SourceSyntax));
            assert_eq!(file.failure_reason, Some(reason));
            assert_eq!(file.syntax_error_line, Some(LogicalLine(line)));
            assert!(file.failure.is_none());
            assert_eq!(file.syntax, RuffSyntax::NotParsed);
            assert_eq!(file.syntax_errors, 0);
            assert_eq!(file.unsupported_version_errors, 0);
            assert_eq!(file.tokens_checked, 0);
        }
    }

    #[test]
    fn source_failure_final_decode_cancellation_publishes_nothing_and_never_consumes() {
        let source = Source {
            path: "unit.py".into(),
            module: "unit".into(),
            bytes: vec![0],
            hex: "00".into(),
        };
        for reason in [
            source::NULL_BYTE,
            source::BOM_CONFLICT,
            source::CODEC_DECODE,
            source::NON_TEXT_CODEC,
            source::UNDEFINED_CODEC,
            source::INVALID_UTF8,
        ] {
            let mut file = file_report(&source);
            let before = serde_json::to_value(&file).unwrap();
            let outcome = publish_source_failure(
                source::Error::Syntax { line: 0, reason },
                &mut file,
                &mut Cancellation {
                    expired: false,
                    check: |checkpoint| {
                        assert_eq!(checkpoint, Checkpoint::Decode);
                        true
                    },
                },
            );
            assert!(matches!(outcome, ByteOutcome::NotParsed("deadline")));
            assert_eq!(serde_json::to_value(&file).unwrap(), before);
        }
        let mut file = file_report(&source);
        let before = serde_json::to_value(&file).unwrap();
        let mut decode_checks = 0;
        let mut callbacks = 0;
        let outcome = classify(
            &source,
            0,
            &mut file,
            &mut Cancellation {
                expired: false,
                check: |checkpoint| {
                    assert_eq!(checkpoint, Checkpoint::Decode);
                    decode_checks += 1;
                    decode_checks == 3
                },
            },
            &mut |_, _, _, _, _| callbacks += 1,
            &mut Execution {
                source_budget: SourceBudget {
                    limits: ByteSourceLimits::default(),
                    total: 0,
                    detail: None,
                },
                parse_limits: ByteParseLimits::default(),
                control: None,
                limits: Limits::default(),
            },
        );
        assert!(matches!(outcome, ByteOutcome::NotParsed("deadline")));
        assert_eq!(decode_checks, 3);
        assert_eq!(callbacks, 0);
        assert_eq!(serde_json::to_value(&file).unwrap(), before);
    }

    #[test]
    fn source_reservations_reject_transactionally_including_overflow() {
        let mut budget = SourceBudget {
            limits: ByteSourceLimits {
                file_bytes: 4,
                total_bytes: 8,
            },
            total: 0,
            detail: None,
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

    #[test]
    fn source_budget_details_preserve_legacy_guards_and_operands() {
        for (used, requested, file_limit, total_limit, expected) in [
            (
                3,
                5,
                4,
                8,
                Some(SourceBudgetFailure::File(CheckedDebit {
                    used: 0,
                    requested: 5,
                    limit: 4,
                })),
            ),
            (
                7,
                2,
                4,
                8,
                Some(SourceBudgetFailure::Invocation(CheckedDebit {
                    used: 7,
                    requested: 2,
                    limit: 8,
                })),
            ),
            (
                usize::MAX,
                1,
                0,
                usize::MAX,
                Some(SourceBudgetFailure::Invocation(CheckedDebit {
                    used: usize::MAX,
                    requested: 1,
                    limit: usize::MAX,
                })),
            ),
            (3, 1, 4, 8, None),
        ] {
            let mut budget = SourceBudget {
                limits: ByteSourceLimits {
                    file_bytes: file_limit,
                    total_bytes: total_limit,
                },
                total: used,
                detail: None,
            };
            let legacy = used
                .checked_add(requested)
                .filter(|&next| requested <= file_limit && next <= total_limit)
                .ok_or(source::Error::ResourceLimit);
            assert_eq!(budget.reserve(requested), legacy.map(|_| ()));
            assert_eq!(budget.detail, expected);
            assert_eq!(budget.total, legacy.unwrap_or(used));
        }
    }

    #[test]
    fn native_aggregate_failure_stops_before_sibling_work() {
        let sources: Vec<_> = (0..3)
            .map(|index| Source {
                path: format!("unit{index}.py"),
                module: format!("unit{index}"),
                bytes: b"pass\n".to_vec(),
                hex: "706173730a".into(),
            })
            .collect();
        let control = NativeControl::new(sources.len()).unwrap();
        let mut outcomes = Vec::new();
        let mut consumed = Vec::new();
        let mut hashes = 0;
        let result = run_native_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |checkpoint| {
                    if checkpoint == Checkpoint::Hash {
                        hashes += 1;
                    }
                    false
                },
            },
            &mut |index, _, _, _, _| consumed.push(index),
            &mut outcomes,
            &control,
            NativeByteLimits {
                source_limits: ByteSourceLimits {
                    file_bytes: 5,
                    total_bytes: 5,
                },
                parse_limits: ByteParseLimits::default(),
            },
        );
        assert!(matches!(result, Err(FrontEndError::ReportLimit)));
        assert_eq!(consumed, [0]);
        assert_eq!(outcomes.len(), 1);
        // Each short digest polls once for its chunk and once on completion.
        assert_eq!(hashes, 4);
        assert_eq!(
            control.terminal().unwrap().primary,
            NativeFailure::invocation(
                NativeCause::Quota {
                    counter: NativeCounter::PreparedTotalBytes,
                    debit: CheckedDebit {
                        used: 5,
                        requested: 5,
                        limit: 5,
                    },
                },
                NativePhase::Preparation,
                Some(1),
            )
        );
    }

    #[test]
    fn native_known_compatibility_and_observed_parser_guards_are_local() {
        let sources = [Source {
            path: "unit.py".into(),
            module: "unit".into(),
            bytes: b"pass\n".to_vec(),
            hex: "706173730a".into(),
        }];
        for local in [true, false] {
            let control = NativeControl::new(1).unwrap();
            let mut outcomes = Vec::new();
            let mut consumed = 0;
            let result = run_native_context(
                &sources,
                Limits {
                    compatibility_working: if local { 0 } else { 1024 * 1024 },
                    ..Limits::default()
                },
                &mut Cancellation {
                    expired: false,
                    check: |_| false,
                },
                &mut |_, _, _, _, _| consumed += 1,
                &mut outcomes,
                &control,
                NativeByteLimits {
                    source_limits: ByteSourceLimits::default(),
                    parse_limits: ByteParseLimits {
                        parser_work: 0,
                        ..ByteParseLimits::default()
                    },
                },
            );
            assert_eq!(consumed, 0);
            if local {
                let report = result.unwrap();
                assert_eq!(report.files[0].admission, Admission::ResourceLimit);
                assert_eq!(
                    control.local_failure(0),
                    Some(NativeFailure::file_quota(
                        0,
                        NativePhase::Compatibility,
                        NativeCounter::CompatibilityBytes,
                        0,
                        5,
                        0,
                    ))
                );
                assert!(control.terminal().is_none());
            } else {
                let report = result.unwrap();
                assert_eq!(report.files[0].admission, Admission::ResourceLimit);
                assert_eq!(outcomes.len(), 1);
                assert_eq!(
                    control.local_failure(0),
                    Some(NativeFailure::file_quota(
                        0,
                        NativePhase::LexParse,
                        NativeCounter::ParserWork,
                        0,
                        1,
                        0,
                    ))
                );
                assert!(control.terminal().is_none());
            }
        }
    }

    #[test]
    fn native_default_success_preserves_legacy_report_outcomes_and_polls() {
        let sources = [Source {
            path: "unit.py".into(),
            module: "unit".into(),
            bytes: b"pass\n".to_vec(),
            hex: "706173730a".into(),
        }];
        let mut legacy_polls = Vec::new();
        let mut native_polls = Vec::new();
        let mut legacy_outcomes = Vec::new();
        let mut native_outcomes = Vec::new();
        let legacy = run_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |checkpoint| {
                    legacy_polls.push(checkpoint);
                    false
                },
            },
            &mut |_, _, _, _, _| {},
            &mut legacy_outcomes,
        )
        .unwrap();
        let control = NativeControl::new(1).unwrap();
        let native = run_native_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |checkpoint| {
                    native_polls.push(checkpoint);
                    false
                },
            },
            &mut |_, _, _, _, _| {},
            &mut native_outcomes,
            &control,
            NativeByteLimits {
                source_limits: ByteSourceLimits::default(),
                parse_limits: ByteParseLimits::default(),
            },
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(legacy).unwrap(),
            serde_json::to_value(native).unwrap()
        );
        assert_eq!(
            format!("{legacy_outcomes:?}"),
            format!("{native_outcomes:?}")
        );
        assert_eq!(legacy_polls, native_polls);
        assert!(control.terminal().is_none());
    }

    #[test]
    fn native_consumer_terminal_exits_without_postconsume_poll_or_publication() {
        let sources = [Source {
            path: "unit.py".into(),
            module: "unit".into(),
            bytes: b"pass\n".to_vec(),
            hex: "706173730a".into(),
        }];
        let control = NativeControl::new(1).unwrap();
        let primary = NativeFailure::invocation(
            NativeCause::UnclassifiedNativeBound {
                origin: BoundOrigin::Semantic,
            },
            NativePhase::Semantic,
            Some(0),
        );
        let mut outcomes = Vec::new();
        let result = run_native_context(
            &sources,
            Limits::default(),
            &mut Cancellation {
                expired: false,
                check: |checkpoint| {
                    assert_ne!(checkpoint, Checkpoint::PostConsume);
                    assert_ne!(checkpoint, Checkpoint::PostDrop);
                    false
                },
            },
            &mut |_, _, _, _, _| control.record(primary),
            &mut outcomes,
            &control,
            NativeByteLimits {
                source_limits: ByteSourceLimits::default(),
                parse_limits: ByteParseLimits::default(),
            },
        );
        assert!(matches!(result, Err(FrontEndError::ReportLimit)));
        assert_eq!(control.terminal().unwrap().primary, primary);
        assert!(outcomes.is_empty());
    }
}
