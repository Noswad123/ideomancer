//! Shared observable Python output, independent of any parser or admission policy.
use super::python_scalars::{AsciiJson, JsonError};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::io::{self, Write};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(super) struct Fact {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) path: String,
    pub(super) line: usize,
    #[serde(rename = "endLine")]
    pub(super) end_line: usize,
    pub(super) symbol: String,
    pub(super) value: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(super) struct Warning {
    pub(super) code: &'static str,
    pub(super) path: String,
    pub(super) message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failure {
    Cancelled,
    FactLimit,
    WarningLimit,
    OutputLimit,
    WorkingLimit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SinkOperation {
    Baseline,
    Charge,
    Fact,
    Warning,
    Finalize,
    Serialize,
    Release,
    Rollback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SinkCounter {
    Facts,
    Warnings,
    Output,
    Working,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SinkDebit {
    pub(super) used: usize,
    pub(super) requested: usize,
    pub(super) limit: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SinkCause {
    Quota {
        counter: SinkCounter,
        debit: SinkDebit,
    },
    Allocation,
    Cancelled,
    Invariant,
    Serialization,
}

/// Fixed-size metadata only. Sink capacity is invocation-wide, including charges
/// made by a file projection; adapters must not reinterpret it as file capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SinkFailureDetail {
    pub(super) operation: SinkOperation,
    pub(super) cause: SinkCause,
}

impl SinkFailureDetail {
    fn legacy(self) -> Failure {
        match self.cause {
            SinkCause::Cancelled => Failure::Cancelled,
            SinkCause::Quota { counter, .. } => match counter {
                SinkCounter::Facts => Failure::FactLimit,
                SinkCounter::Warnings => Failure::WarningLimit,
                SinkCounter::Output => Failure::OutputLimit,
                SinkCounter::Working => Failure::WorkingLimit,
            },
            SinkCause::Serialization => Failure::OutputLimit,
            SinkCause::Allocation | SinkCause::Invariant => Failure::WorkingLimit,
        }
    }
}

impl From<JsonError> for Failure {
    fn from(error: JsonError) -> Self {
        match error {
            JsonError::Cancelled => Self::Cancelled,
            JsonError::OutputLimit | JsonError::Io(_) => Self::OutputLimit,
        }
    }
}

fn checkpoint(check: &mut impl FnMut() -> bool) -> Result<(), Failure> {
    if check() {
        Err(Failure::Cancelled)
    } else {
        Ok(())
    }
}

struct HashWriter<'a>(&'a mut Sha256);
impl Write for HashWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn ascii_json(
    text: &str,
    hash: &mut Sha256,
    check: &mut impl FnMut() -> bool,
) -> Result<(), Failure> {
    AsciiJson::new(HashWriter(hash), usize::MAX, check)
        .text(text)
        .map_err(Into::into)
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct FactInput<'a> {
    pub(super) path: &'a str,
    pub(super) kind: &'a str,
    pub(super) line: usize,
    #[serde(rename = "endLine")]
    pub(super) end_line: usize,
    pub(super) symbol: &'a str,
    pub(super) value: &'a str,
}

/// No identity buffer and no digest on error. The caller must latch cancellation
/// for the entire file/run; a subsequent successful callback cannot redeem it.
pub(super) fn fact_id(
    fact: FactInput<'_>,
    check: &mut impl FnMut() -> bool,
) -> Result<String, Failure> {
    checkpoint(check)?;
    let mut hash = Sha256::new();
    if fact.kind == "module" {
        for chunk in fact.path.as_bytes().chunks(256) {
            checkpoint(check)?;
            hash.update(chunk);
        }
    } else {
        let mut writer = AsciiJson::new(HashWriter(&mut hash), usize::MAX, &mut *check);
        writer.raw(b"[")?;
        writer.text(fact.path)?;
        writer.raw(b", ")?;
        writer.text(fact.kind)?;
        writer.raw(format!(", {}, {}, ", fact.line, fact.end_line).as_bytes())?;
        writer.text(fact.symbol)?;
        writer.raw(b", ")?;
        writer.text(fact.value)?;
        writer.raw(b"]")?;
    }
    checkpoint(check)?;
    let prefix = if fact.kind == "module" {
        "module"
    } else {
        "fact"
    };
    Ok(format!("{prefix}_{:x}", hash.finalize()))
}

pub(super) struct Signature<'a> {
    pub(super) positional: &'a [String],
    pub(super) positional_only: usize,
    pub(super) keyword: &'a [String],
    pub(super) vararg: Option<&'a str>,
    pub(super) kwarg: Option<&'a str>,
}

/// Caller reserves 2 * 16384 + 17 working bytes before invoking this encoder.
pub(super) fn signature(
    input: Signature<'_>,
    check: &mut impl FnMut() -> bool,
) -> Result<String, Failure> {
    checkpoint(check)?;
    if input.positional.len().saturating_add(input.keyword.len()) > 128 {
        return Ok("{\"truncated\":true}".into());
    }
    let mut writer = AsciiJson::new(Vec::with_capacity(16384), 16384, check);
    let result = (|| {
        writer.raw(b"{\"keywordOnly\":[")?;
        for (i, name) in input.keyword.iter().enumerate() {
            if i != 0 {
                writer.raw(b",")?;
            }
            writer.text(name)?;
        }
        writer.raw(b"]")?;
        if let Some(name) = input.kwarg {
            writer.raw(b",\"kwarg\":")?;
            writer.text(name)?;
        }
        writer.raw(b",\"positional\":[")?;
        for (i, name) in input.positional.iter().enumerate() {
            if i != 0 {
                writer.raw(b",")?;
            }
            writer.text(name)?;
        }
        writer.raw(b"],\"positionalOnly\":")?;
        writer.raw(input.positional_only.to_string().as_bytes())?;
        if let Some(name) = input.vararg {
            writer.raw(b",\"vararg\":")?;
            writer.text(name)?;
        }
        writer.raw(b"}")
    })();
    match result {
        Ok(()) => Ok(
            String::from_utf8(writer.into_inner().into_boxed_slice().into_vec())
                .expect("ASCII signature"),
        ),
        Err(JsonError::OutputLimit) => Ok("{\"truncated\":true}".into()),
        Err(error) => Err(error.into()),
    }
}

pub(super) struct ImportAlias<'a> {
    pub(super) name: &'a str,
    pub(super) asname: Option<&'a str>,
}

pub(super) struct ImportMetadata<'a> {
    pub(super) module: &'a str,
    pub(super) level: usize,
    pub(super) names: &'a [ImportAlias<'a>],
}

/// Run first with CountWriter, charge the measured buffer before allocation,
/// then run with Vec::with_capacity(count). No JSON Value or alias copies.
pub(super) fn write_import<W: Write>(
    sink: W,
    input: &ImportMetadata<'_>,
    limit: usize,
    check: &mut impl FnMut() -> bool,
) -> Result<W, Failure> {
    let mut writer = AsciiJson::new(sink, limit, check);
    writer.raw(b"{\"level\":")?;
    writer.raw(input.level.to_string().as_bytes())?;
    writer.raw(b",\"module\":")?;
    writer.text(input.module)?;
    writer.raw(b",\"names\":[")?;
    for (i, alias) in input.names.iter().enumerate() {
        if i != 0 {
            writer.raw(b",")?;
        }
        writer.raw(b"{\"asname\":")?;
        if let Some(name) = alias.asname {
            writer.text(name)?;
        } else {
            writer.raw(b"null")?;
        }
        writer.raw(b",\"name\":")?;
        writer.text(alias.name)?;
        writer.raw(b"}")?;
    }
    writer.raw(b"]}")?;
    Ok(writer.into_inner())
}

pub(super) struct CountWriter {
    count: usize,
    limit: usize,
}
impl CountWriter {
    pub(super) fn new(limit: usize) -> Self {
        Self { count: 0, limit }
    }
    pub(super) fn count(&self) -> usize {
        self.count
    }
}
impl Write for CountWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self
            .count
            .checked_add(bytes.len())
            .filter(|&n| n <= self.limit)
            .ok_or_else(|| io::Error::other("output limit"))?;
        self.count = count;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Measures the complete client report, including identity/files/private fields.
/// This is mandatory before publication, even when sink reservations succeeded.
pub(super) fn measure(
    value: &impl Serialize,
    limit: usize,
    check: &mut impl FnMut() -> bool,
) -> Result<usize, Failure> {
    measure_detailed(value, limit, check).map_err(SinkFailureDetail::legacy)
}

pub(super) fn measure_detailed(
    value: &impl Serialize,
    limit: usize,
    check: &mut impl FnMut() -> bool,
) -> Result<usize, SinkFailureDetail> {
    struct Checked<'a, C> {
        count: CountWriter,
        check: &'a mut C,
        cancelled: bool,
        rejected: Option<SinkDebit>,
    }
    impl<C: FnMut() -> bool> Write for Checked<'_, C> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            for _ in bytes.chunks(256) {
                if (self.check)() {
                    self.cancelled = true;
                    return Err(io::Error::other("cancelled"));
                }
            }
            let result = self.count.write(bytes);
            if result.is_err() {
                self.rejected = Some(SinkDebit {
                    used: self.count.count(),
                    requested: bytes.len(),
                    limit: self.count.limit,
                });
            }
            result
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let detail = |cause| SinkFailureDetail {
        operation: SinkOperation::Serialize,
        cause,
    };
    checkpoint(check).map_err(|_| detail(SinkCause::Cancelled))?;
    let mut writer = Checked {
        count: CountWriter::new(limit),
        check,
        cancelled: false,
        rejected: None,
    };
    let result = serde_json::to_writer(&mut writer, value);
    if writer.cancelled {
        return Err(detail(SinkCause::Cancelled));
    }
    result.map_err(|_| {
        detail(match writer.rejected {
            Some(debit) => SinkCause::Quota {
                counter: SinkCounter::Output,
                debit,
            },
            None => SinkCause::Serialization,
        })
    })?;
    checkpoint(writer.check).map_err(|_| detail(SinkCause::Cancelled))?;
    Ok(writer.count.count())
}

#[derive(Clone, Copy)]
pub(super) struct SinkLimits {
    pub(super) facts: usize,
    pub(super) warnings: usize,
    pub(super) output: usize,
    pub(super) working: usize,
}
impl Default for SinkLimits {
    fn default() -> Self {
        Self {
            facts: 100_000,
            warnings: 100_000,
            output: 32 * 1024 * 1024,
            working: 32 * 1024 * 1024,
        }
    }
}

/// Marks are file-local and must be used in reverse order, before finalization.
/// Establish them only after reserving every source's module baseline.
#[derive(Clone, Copy)]
pub(super) struct FileMark {
    facts: usize,
    warnings: usize,
    used: usize,
    working: usize,
}

pub(super) struct FactSink {
    facts: Vec<Fact>,
    warnings: Vec<Warning>,
    limits: SinkLimits,
    used: usize,
    working: usize,
    // Container high-water charges survive rollback; record text is output-bound.
    storage: usize,
    fact_slots: usize,
    warning_slots: usize,
    baselines: usize,
    first_failure: Option<SinkFailureDetail>,
}

impl FactSink {
    pub(super) fn new(limits: SinkLimits) -> Self {
        Self {
            facts: Vec::new(),
            warnings: Vec::new(),
            limits,
            used: 0,
            working: 0,
            storage: 0,
            fact_slots: 0,
            warning_slots: 0,
            baselines: 0,
            first_failure: None,
        }
    }

    /// First failure wins, even across successful calls and rollback. Reading
    /// does not clear it; only an explicit take starts a fresh diagnostic slot.
    pub(super) fn failure_detail(&self) -> Option<SinkFailureDetail> {
        self.first_failure
    }

    pub(super) fn take_failure_detail(&mut self) -> Option<SinkFailureDetail> {
        self.first_failure.take()
    }

    fn fail(&mut self, operation: SinkOperation, cause: SinkCause) -> Failure {
        let detail = SinkFailureDetail { operation, cause };
        self.first_failure.get_or_insert(detail);
        detail.legacy()
    }

    fn quota(
        &mut self,
        operation: SinkOperation,
        counter: SinkCounter,
        used: usize,
        requested: usize,
        limit: usize,
    ) -> Failure {
        self.fail(
            operation,
            SinkCause::Quota {
                counter,
                debit: SinkDebit {
                    used,
                    requested,
                    limit,
                },
            },
        )
    }

    fn poll(
        &mut self,
        operation: SinkOperation,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(), Failure> {
        checkpoint(check).map_err(|_| self.fail(operation, SinkCause::Cancelled))
    }

    fn working_guard(&mut self, operation: SinkOperation, bytes: usize) -> Result<(), Failure> {
        let used = self
            .storage
            .checked_add(self.working)
            .ok_or_else(|| self.fail(operation, SinkCause::Invariant))?;
        if bytes > self.limits.working.saturating_sub(used) {
            return Err(self.quota(
                operation,
                SinkCounter::Working,
                used,
                bytes,
                self.limits.working,
            ));
        }
        Ok(())
    }

    fn measure_record(
        &mut self,
        operation: SinkOperation,
        value: &impl Serialize,
        check: &mut impl FnMut() -> bool,
    ) -> Result<usize, Failure> {
        let available = self.remaining_output().checked_sub(1).ok_or_else(|| {
            self.quota(
                operation,
                SinkCounter::Output,
                self.used,
                1,
                self.limits.output,
            )
        })?;
        measure_detailed(value, available, check)
            .map_err(|detail| {
                // Include the record's comma and all earlier reservations, without
                // inventing an overflowing sum for the rejecting writer call.
                let cause = match detail.cause {
                    SinkCause::Quota { counter, debit } => {
                        match self
                            .used
                            .checked_add(1)
                            .and_then(|n| n.checked_add(debit.used))
                        {
                            Some(used) => SinkCause::Quota {
                                counter,
                                debit: SinkDebit {
                                    used,
                                    requested: debit.requested,
                                    limit: self.limits.output,
                                },
                            },
                            None => SinkCause::Invariant,
                        }
                    }
                    cause => cause,
                };
                self.fail(operation, cause)
            })
            .map(|size| size + 1)
    }

    pub(super) fn facts(&self) -> &[Fact] {
        &self.facts
    }
    pub(super) fn warnings(&self) -> &[Warning] {
        &self.warnings
    }
    pub(super) fn working(&self) -> usize {
        self.working
    }
    pub(super) fn remaining_output(&self) -> usize {
        self.limits.output.saturating_sub(self.used)
    }

    /// Reserve wrapper/file/identity overhead before any baselines or parsing.
    /// Include array punctuation; records additionally reserve one comma each.
    pub(super) fn reserve_output_baseline(&mut self, bytes: usize) -> Result<(), Failure> {
        if bytes > self.remaining_output() {
            return Err(self.quota(
                SinkOperation::Baseline,
                SinkCounter::Output,
                self.used,
                bytes,
                self.limits.output,
            ));
        }
        self.used += bytes;
        Ok(())
    }

    /// Pending normalization/scopes/renderers/temporaries only, not total RSS.
    /// Owned symbol/value/message must already be charged before construction.
    pub(super) fn charge(
        &mut self,
        bytes: usize,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(), Failure> {
        self.charge_for(SinkOperation::Charge, bytes, check)
    }

    fn charge_for(
        &mut self,
        operation: SinkOperation,
        bytes: usize,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(), Failure> {
        self.poll(operation, check)?;
        self.working_guard(operation, bytes)?;
        self.working = self
            .working
            .checked_add(bytes)
            .ok_or_else(|| self.fail(operation, SinkCause::Invariant))?;
        Ok(())
    }

    pub(super) fn release_checked(&mut self, bytes: usize) -> Result<(), SinkFailureDetail> {
        match self.working.checked_sub(bytes) {
            Some(working) => {
                self.working = working;
                Ok(())
            }
            None => {
                let detail = SinkFailureDetail {
                    operation: SinkOperation::Release,
                    cause: SinkCause::Invariant,
                };
                self.first_failure.get_or_insert(detail);
                Err(detail)
            }
        }
    }

    pub(super) fn release(&mut self, bytes: usize) {
        self.working = self
            .working
            .checked_sub(bytes)
            .expect("balanced working charge");
    }

    pub(super) fn mark(&self) -> FileMark {
        FileMark {
            facts: self.facts.len(),
            warnings: self.warnings.len(),
            used: self.used,
            working: self.working,
        }
    }

    pub(super) fn rollback(&mut self, mark: FileMark) {
        assert!(mark.facts >= self.baselines && mark.facts <= self.facts.len());
        assert!(mark.warnings <= self.warnings.len());
        self.facts.truncate(mark.facts);
        self.warnings.truncate(mark.warnings);
        self.used = mark.used;
        self.working = mark.working;
    }

    pub(super) fn rollback_checked(&mut self, mark: FileMark) -> Result<(), SinkFailureDetail> {
        if mark.facts < self.baselines
            || mark.facts > self.facts.len()
            || mark.warnings > self.warnings.len()
        {
            let detail = SinkFailureDetail {
                operation: SinkOperation::Rollback,
                cause: SinkCause::Invariant,
            };
            self.first_failure.get_or_insert(detail);
            return Err(detail);
        }
        self.rollback(mark);
        Ok(())
    }

    /// Call for every admitted path before taking any per-file mark. No parser
    /// status affects these labels. Failure means the batch cannot be admitted.
    pub(super) fn module_baseline(
        &mut self,
        path: &str,
        module: &str,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(), Failure> {
        assert_eq!(self.facts.len(), self.baselines);
        let temporary = module
            .len()
            .checked_mul(2)
            .ok_or_else(|| self.fail(SinkOperation::Baseline, SinkCause::Invariant))?;
        self.charge_for(SinkOperation::Baseline, temporary, check)?;
        let result = (|| {
            // Bound the copies before constructing the owned incoming payload.
            self.preview(
                FactInput {
                    path,
                    kind: "module",
                    line: 1,
                    end_line: 1,
                    symbol: module,
                    value: module,
                },
                SinkOperation::Baseline,
                check,
            )?;
            let symbol = copy_text(module, check)
                .map_err(|_| self.fail(SinkOperation::Baseline, SinkCause::Cancelled))?;
            let value = copy_text(module, check)
                .map_err(|_| self.fail(SinkOperation::Baseline, SinkCause::Cancelled))?;
            self.emit(path, "module", 1, 1, symbol, value, check)
        })();
        self.release(temporary);
        result?;
        self.baselines += 1;
        Ok(())
    }

    fn preview(
        &mut self,
        input: FactInput<'_>,
        operation: SinkOperation,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(usize, usize), Failure> {
        self.poll(operation, check)?;
        if self.facts.len() >= self.limits.facts {
            return Err(self.quota(
                operation,
                SinkCounter::Facts,
                self.facts.len(),
                1,
                self.limits.facts,
            ));
        }
        #[derive(Serialize)]
        struct Preview<'a> {
            id: &'a str,
            #[serde(flatten)]
            input: FactInput<'a>,
        }
        let id = if input.kind == "module" {
            concat!(
                "module_",
                "0000000000000000000000000000000000000000000000000000000000000000"
            )
        } else {
            concat!(
                "fact_",
                "0000000000000000000000000000000000000000000000000000000000000000"
            )
        };
        let growth = if self.facts.len() == self.fact_slots {
            4 * std::mem::size_of::<Fact>()
        } else {
            0
        };
        self.working_guard(operation, growth)?;
        Ok((
            self.measure_record(operation, &Preview { id, input }, check)?,
            growth,
        ))
    }

    /// Caller retains its symbol/value working charges until this returns, then
    /// releases them whether accepted or rejected. Charge their capacities, not
    /// just lengths. Compact retained strings so persistent text is output-bound.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit(
        &mut self,
        path: &str,
        kind: &str,
        line: usize,
        end_line: usize,
        symbol: String,
        value: String,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(), Failure> {
        let input = FactInput {
            path,
            kind,
            line,
            end_line,
            symbol: &symbol,
            value: &value,
        };
        let operation = if kind == "module" {
            SinkOperation::Baseline
        } else {
            SinkOperation::Fact
        };
        let (size, growth) = self.preview(input, operation, check)?;
        let id = fact_id(input, check).map_err(|error| match error {
            Failure::Cancelled => self.fail(operation, SinkCause::Cancelled),
            error => error,
        })?;
        let path =
            copy_text(path, check).map_err(|_| self.fail(operation, SinkCause::Cancelled))?;
        let kind =
            copy_text(kind, check).map_err(|_| self.fail(operation, SinkCause::Cancelled))?;
        let symbol = symbol.into_boxed_str().into_string();
        let value = value.into_boxed_str().into_string();
        self.poll(operation, check)?;
        self.facts
            .try_reserve(1)
            .map_err(|_| self.fail(operation, SinkCause::Allocation))?;
        self.facts.push(Fact {
            id,
            kind,
            path,
            line,
            end_line,
            symbol,
            value,
        });
        self.used += size;
        self.storage += growth;
        self.fact_slots = self.fact_slots.max(self.facts.len());
        Ok(())
    }

    /// As with emit, the incoming message capacity is caller-precharged until
    /// return. The persistent compact message/path are bounded by encoded output.
    pub(super) fn warn(
        &mut self,
        code: &'static str,
        path: &str,
        message: String,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(), Failure> {
        let operation = SinkOperation::Warning;
        self.poll(operation, check)?;
        if self.warnings.len() >= self.limits.warnings {
            return Err(self.quota(
                operation,
                SinkCounter::Warnings,
                self.warnings.len(),
                1,
                self.limits.warnings,
            ));
        }
        #[derive(Serialize)]
        struct Preview<'a> {
            code: &'static str,
            path: &'a str,
            message: &'a str,
        }
        let growth = if self.warnings.len() == self.warning_slots {
            4 * std::mem::size_of::<Warning>()
        } else {
            0
        };
        self.working_guard(operation, growth)?;
        let size = self.measure_record(
            operation,
            &Preview {
                code,
                path,
                message: &message,
            },
            check,
        )?;
        let path =
            copy_text(path, check).map_err(|_| self.fail(operation, SinkCause::Cancelled))?;
        let message = message.into_boxed_str().into_string();
        self.poll(operation, check)?;
        self.warnings
            .try_reserve(1)
            .map_err(|_| self.fail(operation, SinkCause::Allocation))?;
        self.warnings.push(Warning {
            code,
            path,
            message,
        });
        self.used += size;
        self.storage += growth;
        self.warning_slots = self.warning_slots.max(self.warnings.len());
        Ok(())
    }

    /// In-place sorting needs no scratch. ID dedup scratch is charged separately,
    /// with borrowed IDs (never a second fact array). An error invalidates the
    /// whole run, not merely the current file; do not publish partially sorted data.
    pub(super) fn finalize(&mut self, check: &mut impl FnMut() -> bool) -> Result<(), Failure> {
        let scratch = self
            .facts
            .len()
            .checked_mul(4 * (std::mem::size_of::<&str>() + 64) + 1)
            .ok_or_else(|| self.fail(SinkOperation::Finalize, SinkCause::Invariant))?;
        self.charge_for(SinkOperation::Finalize, scratch, check)?;
        let result = (|| {
            let mut ids = HashSet::new();
            let mut keep = Vec::new();
            ids.try_reserve(self.facts.len())
                .map_err(|_| self.fail(SinkOperation::Finalize, SinkCause::Allocation))?;
            keep.try_reserve(self.facts.len())
                .map_err(|_| self.fail(SinkOperation::Finalize, SinkCause::Allocation))?;
            let first_failure = &mut self.first_failure;
            let mut checked = || {
                let cancelled = check();
                if cancelled {
                    first_failure.get_or_insert(SinkFailureDetail {
                        operation: SinkOperation::Finalize,
                        cause: SinkCause::Cancelled,
                    });
                }
                cancelled
            };
            let check = &mut checked;
            for fact in &self.facts {
                checkpoint(check)?;
                // IDs are bounded output, but hashing still needs scan checkpoints.
                for _ in fact.id.as_bytes().chunks(256) {
                    checkpoint(check)?;
                }
                keep.push(ids.insert(fact.id.as_str()));
            }
            drop(ids);
            let mut keep = keep.into_iter();
            let mut cancelled = false;
            self.facts.retain(|_| {
                cancelled |= check();
                let retain = keep.next().unwrap();
                cancelled || retain
            });
            if cancelled {
                return Err(Failure::Cancelled);
            }
            heap_sort(&mut self.facts, check, |a, b, check| {
                let order = compare_text(&a.path, &b.path, check)?;
                if !order.is_eq() {
                    return Ok(order);
                }
                let order = (a.line, a.end_line).cmp(&(b.line, b.end_line));
                if !order.is_eq() {
                    return Ok(order);
                }
                for (a, b) in [
                    (&a.kind, &b.kind),
                    (&a.symbol, &b.symbol),
                    (&a.value, &b.value),
                    (&a.id, &b.id),
                ] {
                    let order = compare_text(a, b, check)?;
                    if !order.is_eq() {
                        return Ok(order);
                    }
                }
                Ok(Ordering::Equal)
            })?;
            heap_sort(&mut self.warnings, check, |a, b, check| {
                for (a, b) in [
                    (a.path.as_str(), b.path.as_str()),
                    (a.code, b.code),
                    (a.message.as_str(), b.message.as_str()),
                ] {
                    let order = compare_text(a, b, check)?;
                    if !order.is_eq() {
                        return Ok(order);
                    }
                }
                Ok(Ordering::Equal)
            })
        })();
        self.release(scratch);
        result
    }

    fn compact_finalize_scratch(len: usize) -> Option<usize> {
        // Double the exact vector payloads, cover minimum capacities and leave a
        // fixed envelope for their headers/allocator bookkeeping. Not an RSS bound.
        len.max(4)
            .checked_mul(std::mem::size_of::<usize>() + std::mem::size_of::<bool>())?
            .checked_mul(2)?
            .checked_add(256)
    }

    /// Practical-only ID deduplication with bounded index/flag scratch. As with
    /// finalize, any error invalidates the entire run; no partial publication.
    pub(super) fn finalize_compact(
        &mut self,
        check: &mut impl FnMut() -> bool,
    ) -> Result<(), Failure> {
        let scratch = Self::compact_finalize_scratch(self.facts.len())
            .ok_or_else(|| self.fail(SinkOperation::Finalize, SinkCause::Invariant))?;
        self.charge_for(SinkOperation::Finalize, scratch, check)?;
        let result = (|| {
            let mut indices = Vec::new();
            let mut keep = Vec::new();
            indices
                .try_reserve_exact(self.facts.len())
                .map_err(|_| self.fail(SinkOperation::Finalize, SinkCause::Allocation))?;
            keep.try_reserve_exact(self.facts.len())
                .map_err(|_| self.fail(SinkOperation::Finalize, SinkCause::Allocation))?;
            let first_failure = &mut self.first_failure;
            let mut checked = || {
                let cancelled = check();
                if cancelled {
                    first_failure.get_or_insert(SinkFailureDetail {
                        operation: SinkOperation::Finalize,
                        cause: SinkCause::Cancelled,
                    });
                }
                cancelled
            };
            let check = &mut checked;
            for index in 0..self.facts.len() {
                checkpoint(check)?;
                indices.push(index);
                keep.push(true);
            }
            heap_sort(&mut indices, check, |&a, &b, check| {
                let order = compare_text(&self.facts[a].id, &self.facts[b].id, check)?;
                // Conflicting records with equal IDs still retain the first seen.
                Ok(order.then_with(|| a.cmp(&b)))
            })?;
            for pair in indices.windows(2) {
                checkpoint(check)?;
                if compare_text(&self.facts[pair[0]].id, &self.facts[pair[1]].id, check)?.is_eq() {
                    keep[pair[1]] = false;
                }
            }
            drop(indices);
            let mut keep = keep.into_iter();
            let mut cancelled = false;
            self.facts.retain(|_| {
                cancelled |= check();
                let retain = keep.next().unwrap();
                cancelled || retain
            });
            if cancelled {
                return Err(Failure::Cancelled);
            }
            heap_sort(&mut self.facts, check, |a, b, check| {
                let order = compare_text(&a.path, &b.path, check)?;
                if !order.is_eq() {
                    return Ok(order);
                }
                let order = (a.line, a.end_line).cmp(&(b.line, b.end_line));
                if !order.is_eq() {
                    return Ok(order);
                }
                for (a, b) in [
                    (&a.kind, &b.kind),
                    (&a.symbol, &b.symbol),
                    (&a.value, &b.value),
                    (&a.id, &b.id),
                ] {
                    let order = compare_text(a, b, check)?;
                    if !order.is_eq() {
                        return Ok(order);
                    }
                }
                Ok(Ordering::Equal)
            })?;
            heap_sort(&mut self.warnings, check, |a, b, check| {
                for (a, b) in [
                    (a.path.as_str(), b.path.as_str()),
                    (a.code, b.code),
                    (a.message.as_str(), b.message.as_str()),
                ] {
                    let order = compare_text(a, b, check)?;
                    if !order.is_eq() {
                        return Ok(order);
                    }
                }
                Ok(Ordering::Equal)
            })
        })();
        // Both temporary vectors have dropped, including on early error. Retained
        // fact/warning capacity and any caller-owned working charges stay debited.
        self.release(scratch);
        result
    }

    pub(super) fn into_records(self) -> (Vec<Fact>, Vec<Warning>) {
        (self.facts, self.warnings)
    }

    /// Failure cleanup after a run-wide cancellation/sort error. Marks cannot be
    /// used after sorting: the original prefix may have moved. This bounded scan
    /// deliberately ignores an expired callback and retains only admitted source
    /// labels, in path order. No application-derived values survive this cleanup.
    pub(super) fn retain_baselines(&mut self) {
        self.facts.retain(|fact| fact.kind == "module");
        self.warnings.clear();
        self.facts.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        // Reservations stay conservative; measure the final fallback report too.
    }
}

// String construction, hashing format buffers and compacting boxed strings still
// use infallible allocation. Process OOM/abort there is not a typed sink failure.
fn copy_text(text: &str, check: &mut impl FnMut() -> bool) -> Result<String, Failure> {
    let mut result = String::with_capacity(text.len());
    for (i, ch) in text.chars().enumerate() {
        if i % 256 == 0 {
            checkpoint(check)?;
        }
        result.push(ch);
    }
    Ok(result)
}

fn compare_text(a: &str, b: &str, check: &mut impl FnMut() -> bool) -> Result<Ordering, Failure> {
    for (a, b) in a.as_bytes().chunks(256).zip(b.as_bytes().chunks(256)) {
        checkpoint(check)?;
        let order = a.cmp(b);
        if !order.is_eq() {
            return Ok(order);
        }
    }
    Ok(a.len().cmp(&b.len()))
}

fn heap_sort<T, C: FnMut() -> bool>(
    values: &mut [T],
    check: &mut C,
    compare: impl Fn(&T, &T, &mut C) -> Result<Ordering, Failure>,
) -> Result<(), Failure> {
    fn sift<T, C: FnMut() -> bool>(
        values: &mut [T],
        mut root: usize,
        end: usize,
        check: &mut C,
        compare: &impl Fn(&T, &T, &mut C) -> Result<Ordering, Failure>,
    ) -> Result<(), Failure> {
        loop {
            checkpoint(check)?;
            let left = root * 2 + 1;
            if left >= end {
                return Ok(());
            }
            let mut child = left;
            if left + 1 < end && compare(&values[left], &values[left + 1], check)?.is_lt() {
                child += 1;
            }
            if !compare(&values[root], &values[child], check)?.is_lt() {
                return Ok(());
            }
            values.swap(root, child);
            root = child;
        }
    }
    checkpoint(check)?;
    let len = values.len();
    for root in (0..len / 2).rev() {
        sift(values, root, len, check, &compare)?;
    }
    for end in (1..values.len()).rev() {
        checkpoint(check)?;
        values.swap(0, end);
        sift(values, 0, end, check, &compare)?;
    }
    checkpoint(check)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compact_fixture() -> FactSink {
        let mut sink = FactSink::new(SinkLimits::default());
        sink.module_baseline("sample.py", "sample", &mut || false)
            .unwrap();
        sink.module_baseline("sample.py", "conflicting module", &mut || false)
            .unwrap();
        for (line, value, id) in [
            (9, "z()", "z"),
            (2, "first", "same"),
            (7, "a()", "a"),
            (2, "conflicting", "same"),
            (3, "b()", "b"),
            (2, "aaa sorts before first", "same"),
            (2, "first", "same"),
        ] {
            emit(&mut sink, line, value).unwrap();
            // Exercise chunked ID comparison and first-observed retention without
            // relying on the absence of real digest collisions.
            sink.facts.last_mut().unwrap().id = format!("{}{id}", "x".repeat(513));
        }
        for (path, code, message) in [
            ("z.py", "a", "a"),
            ("a.py", "b", "b"),
            ("a.py", "a", "z"),
            ("a.py", "a", "z"),
            ("a.py", "a", "a"),
        ] {
            sink.warn(code, path, message.into(), &mut || false)
                .unwrap();
        }
        sink.charge(7, &mut || false).unwrap();
        sink
    }

    #[test]
    fn compact_finalize_matches_legacy_records_first_ids_and_warning_order() {
        let mut legacy = compact_fixture();
        let mut compact = compact_fixture();
        let before = (
            compact.storage,
            compact.used,
            compact.fact_slots,
            compact.warning_slots,
        );
        legacy.finalize(&mut || false).unwrap();
        compact.finalize_compact(&mut || false).unwrap();
        assert_eq!(compact.facts(), legacy.facts());
        assert_eq!(compact.warnings(), legacy.warnings());
        assert_eq!(compact.facts().len(), 5);
        assert_eq!(compact.facts()[0].value, "sample");
        assert_eq!(compact.facts()[1].value, "first");
        assert_eq!(compact.warnings().len(), 5);
        assert_eq!(compact.warnings()[1], compact.warnings()[2]);
        assert_eq!(compact.working(), 7);
        assert_eq!(compact.failure_detail(), None);
        assert_eq!(
            (
                compact.storage,
                compact.used,
                compact.fact_slots,
                compact.warning_slots,
            ),
            before
        );
    }

    #[test]
    fn compact_finalize_empty_singleton_and_canonical_tie_breaks_match_legacy() {
        for count in [0, 1, 128] {
            let make = || {
                let mut sink = FactSink::new(SinkLimits::default());
                for index in (0..count).rev() {
                    emit(&mut sink, 2, "same").unwrap();
                    let fact = sink.facts.last_mut().unwrap();
                    fact.id = format!("id{index:02}");
                    fact.path = format!("{}.py", index / 64 % 2);
                    fact.end_line = 2 + index / 32 % 2;
                    fact.kind = format!("kind{}", index / 16 % 2);
                    fact.symbol = format!("symbol{}", index / 8 % 2);
                    fact.value = format!("value{}", index / 4 % 2);
                }
                sink
            };
            let mut legacy = make();
            let mut compact = make();
            legacy.finalize(&mut || false).unwrap();
            compact.finalize_compact(&mut || false).unwrap();
            assert_eq!(compact.into_records(), legacy.into_records());
        }
    }

    #[test]
    fn compact_finalize_large_synthetic_rows_fit_where_hash_scratch_does_not() {
        let count = 4096;
        let scratch = FactSink::compact_finalize_scratch(count).unwrap();
        let make = || {
            let mut sink = FactSink::new(SinkLimits::default());
            for line in (1..=count).rev() {
                emit(&mut sink, line, "f()").unwrap();
            }
            sink.charge(7, &mut || false).unwrap();
            sink.limits.working = sink.storage + 7 + scratch;
            sink
        };
        let mut legacy = make();
        let mut compact = make();
        let storage = compact.storage;
        let used = compact.used;
        let hash_scratch = count * (4 * (std::mem::size_of::<&str>() + 64) + 1);
        assert!(scratch < hash_scratch);
        assert_eq!(legacy.finalize(&mut || false), Err(Failure::WorkingLimit));
        assert_eq!(
            legacy.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Finalize,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Working,
                    debit: SinkDebit {
                        used: storage + 7,
                        requested: hash_scratch,
                        limit: compact.limits.working,
                    },
                },
            })
        );
        compact.finalize_compact(&mut || false).unwrap();
        assert_eq!(compact.facts().len(), count);
        assert!(compact
            .facts()
            .iter()
            .enumerate()
            .all(|(i, fact)| fact.line == i + 1));
        assert_eq!(
            (compact.storage, compact.used, compact.working()),
            (storage, used, 7)
        );
        assert_eq!(legacy.working(), 7);
    }

    #[test]
    fn compact_finalize_exact_scratch_boundary_preserves_actual_debit_and_balances() {
        let mut exact = compact_fixture();
        let mut below = compact_fixture();
        let scratch = FactSink::compact_finalize_scratch(exact.facts.len()).unwrap();
        assert_eq!(
            scratch,
            2 * exact.facts.len().max(4)
                * (std::mem::size_of::<usize>() + std::mem::size_of::<bool>())
                + 256
        );
        let used = exact.storage + exact.working();
        exact.limits.working = used + scratch;
        below.limits.working = used + scratch - 1;
        let before = (
            below.facts.clone(),
            below.warnings.clone(),
            below.used,
            below.storage,
        );
        assert_eq!(
            below.finalize_compact(&mut || false),
            Err(Failure::WorkingLimit)
        );
        assert_eq!(
            below.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Finalize,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Working,
                    debit: SinkDebit {
                        used,
                        requested: scratch,
                        limit: used + scratch - 1,
                    },
                },
            })
        );
        assert_eq!(
            (below.facts, below.warnings, below.used, below.storage),
            before
        );
        assert_eq!(below.working, 7);
        exact.finalize_compact(&mut || false).unwrap();
        assert_eq!(exact.working(), 7);
        assert_eq!(exact.storage + exact.working(), used);
    }

    #[test]
    fn compact_finalize_every_observed_poll_cancels_and_preserves_primary_and_balance() {
        let mut successful = compact_fixture();
        let mut polls = 0;
        successful
            .finalize_compact(&mut || {
                polls += 1;
                false
            })
            .unwrap();
        assert!(polls > 100);
        for primary in [
            None,
            Some(SinkFailureDetail {
                operation: SinkOperation::Fact,
                cause: SinkCause::Allocation,
            }),
        ] {
            for cancel_at in 1..=polls {
                let mut sink = compact_fixture();
                sink.first_failure = primary;
                let storage = sink.storage;
                let used = sink.used;
                let mut observed = 0;
                assert_eq!(
                    sink.finalize_compact(&mut || {
                        observed += 1;
                        observed == cancel_at
                    }),
                    Err(Failure::Cancelled),
                    "cancel_at={cancel_at}"
                );
                assert!(observed >= cancel_at);
                assert_eq!(
                    sink.failure_detail(),
                    primary.or(Some(SinkFailureDetail {
                        operation: SinkOperation::Finalize,
                        cause: SinkCause::Cancelled,
                    }))
                );
                assert_eq!(
                    (sink.working(), sink.storage, sink.used),
                    (7, storage, used)
                );
            }
        }
    }

    #[test]
    fn compact_finalize_checked_scratch_arithmetic_and_live_ledger_invariant() {
        assert!(FactSink::compact_finalize_scratch(0).is_some());
        assert_eq!(FactSink::compact_finalize_scratch(usize::MAX), None);
        let width = 2 * (std::mem::size_of::<usize>() + std::mem::size_of::<bool>());
        let largest = (usize::MAX - 256) / width;
        assert_eq!(
            FactSink::compact_finalize_scratch(largest),
            Some(largest * width + 256)
        );
        assert_eq!(FactSink::compact_finalize_scratch(largest + 1), None);
        let mut sink = compact_fixture();
        sink.storage = usize::MAX;
        assert_eq!(
            sink.finalize_compact(&mut || false),
            Err(Failure::WorkingLimit)
        );
        assert_eq!(
            sink.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Finalize,
                cause: SinkCause::Invariant,
            })
        );
        assert_eq!(sink.working(), 7);
        assert_eq!(sink.storage, usize::MAX);
    }

    #[test]
    fn detailed_counts_baselines_and_first_failure_are_sticky() {
        let mut sink = FactSink::new(SinkLimits {
            facts: 0,
            warnings: 0,
            ..SinkLimits::default()
        });
        assert_eq!(sink.failure_detail(), None);
        assert_eq!(
            sink.module_baseline("a.py", "", &mut || false),
            Err(Failure::FactLimit)
        );
        let baseline = SinkFailureDetail {
            operation: SinkOperation::Baseline,
            cause: SinkCause::Quota {
                counter: SinkCounter::Facts,
                debit: SinkDebit {
                    used: 0,
                    requested: 1,
                    limit: 0,
                },
            },
        };
        assert_eq!(sink.failure_detail(), Some(baseline));
        sink.charge(1, &mut || false).unwrap();
        sink.release(1);
        let mark = sink.mark();
        sink.rollback(mark);
        assert_eq!(
            sink.warn("w", "a.py", String::new(), &mut || false),
            Err(Failure::WarningLimit)
        );
        assert_eq!(sink.take_failure_detail(), Some(baseline));
        assert_eq!(sink.failure_detail(), None);
        assert_eq!(emit(&mut sink, 1, ""), Err(Failure::FactLimit));
        assert_eq!(
            sink.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Fact,
                ..baseline
            })
        );
        let _ = sink.take_failure_detail();
        assert_eq!(
            sink.warn("w", "a.py", String::new(), &mut || false),
            Err(Failure::WarningLimit)
        );
        assert_eq!(
            sink.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Warning,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Warnings,
                    debit: SinkDebit {
                        used: 0,
                        requested: 1,
                        limit: 0,
                    },
                },
            })
        );
    }

    #[test]
    fn detailed_working_includes_retained_pending_and_container_growth() {
        let mut sink = FactSink::new(SinkLimits::default());
        emit(&mut sink, 1, "").unwrap();
        let storage = sink.storage;
        sink.limits.working = storage + 10;
        sink.charge(7, &mut || false).unwrap();
        assert_eq!(sink.charge(4, &mut || false), Err(Failure::WorkingLimit));
        assert_eq!(
            sink.take_failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Charge,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Working,
                    debit: SinkDebit {
                        used: storage + 7,
                        requested: 4,
                        limit: storage + 10,
                    },
                },
            })
        );
        for (operation, growth) in [
            (SinkOperation::Fact, 4 * std::mem::size_of::<Fact>()),
            (SinkOperation::Warning, 4 * std::mem::size_of::<Warning>()),
        ] {
            let result = if operation == SinkOperation::Fact {
                sink.emit("p", "call", 1, 1, String::new(), String::new(), &mut || {
                    false
                })
            } else {
                sink.warn("w", "p", String::new(), &mut || false)
            };
            assert_eq!(result, Err(Failure::WorkingLimit));
            assert_eq!(
                sink.take_failure_detail(),
                Some(SinkFailureDetail {
                    operation,
                    cause: SinkCause::Quota {
                        counter: SinkCounter::Working,
                        debit: SinkDebit {
                            used: storage + 7,
                            requested: growth,
                            limit: storage + 10,
                        },
                    },
                })
            );
        }
        // Reject an overflowing addition with its real operands, not a wrapped sum.
        sink.release(7);
        assert_eq!(
            sink.charge(usize::MAX, &mut || false),
            Err(Failure::WorkingLimit)
        );
        assert_eq!(
            sink.failure_detail().unwrap().cause,
            SinkCause::Quota {
                counter: SinkCounter::Working,
                debit: SinkDebit {
                    used: storage,
                    requested: usize::MAX,
                    limit: storage + 10,
                },
            }
        );
    }

    #[test]
    fn detailed_output_reports_baseline_comma_and_rejecting_write() {
        let mut sink = FactSink::new(SinkLimits {
            output: 5,
            ..SinkLimits::default()
        });
        sink.reserve_output_baseline(3).unwrap();
        assert_eq!(sink.reserve_output_baseline(3), Err(Failure::OutputLimit));
        assert_eq!(
            sink.take_failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Baseline,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Output,
                    debit: SinkDebit {
                        used: 3,
                        requested: 3,
                        limit: 5,
                    },
                },
            })
        );
        sink.reserve_output_baseline(1).unwrap();
        assert_eq!(emit(&mut sink, 1, ""), Err(Failure::OutputLimit));
        assert_eq!(
            sink.take_failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Fact,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Output,
                    debit: SinkDebit {
                        used: 5,
                        requested: 1,
                        limit: 5,
                    },
                },
            })
        );
        sink.reserve_output_baseline(1).unwrap();
        assert_eq!(
            sink.warn("w", "p", String::new(), &mut || false),
            Err(Failure::OutputLimit)
        );
        assert_eq!(
            sink.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Warning,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Output,
                    debit: SinkDebit {
                        used: 5,
                        requested: 1,
                        limit: 5,
                    },
                },
            })
        );
    }

    #[test]
    fn detailed_finalize_owns_scratch_failure_and_cancellation_refund() {
        let mut sink = FactSink::new(SinkLimits::default());
        emit(&mut sink, 1, "").unwrap();
        let scratch = 4 * (std::mem::size_of::<&str>() + 64) + 1;
        sink.charge(7, &mut || false).unwrap();
        sink.limits.working = sink.storage + 7 + scratch - 1;
        assert_eq!(sink.finalize(&mut || false), Err(Failure::WorkingLimit));
        assert_eq!(
            sink.take_failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Finalize,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Working,
                    debit: SinkDebit {
                        used: sink.storage + 7,
                        requested: scratch,
                        limit: sink.limits.working,
                    },
                },
            })
        );
        sink.limits.working += 1;
        let mut polls = 0;
        assert_eq!(
            sink.finalize(&mut || {
                polls += 1;
                polls == 2
            }),
            Err(Failure::Cancelled)
        );
        assert_eq!(polls, 2);
        assert_eq!(sink.working(), 7);
        assert_eq!(
            sink.take_failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Finalize,
                cause: SinkCause::Cancelled,
            })
        );
        assert_eq!(sink.charge(0, &mut || true), Err(Failure::Cancelled));
        assert_eq!(
            sink.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Charge,
                cause: SinkCause::Cancelled,
            })
        );
    }

    #[test]
    fn detailed_measure_preserves_legacy_polls_and_distinguishes_serde_errors() {
        assert_eq!(
            measure_detailed(&12345, 4, &mut || false),
            Err(SinkFailureDetail {
                operation: SinkOperation::Serialize,
                cause: SinkCause::Quota {
                    counter: SinkCounter::Output,
                    debit: SinkDebit {
                        used: 0,
                        requested: 5,
                        limit: 4,
                    },
                },
            })
        );
        struct Broken;
        impl Serialize for Broken {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom(
                    "output limit allocation cancelled",
                ))
            }
        }
        assert_eq!(
            measure_detailed(&Broken, 100, &mut || false),
            Err(SinkFailureDetail {
                operation: SinkOperation::Serialize,
                cause: SinkCause::Serialization,
            })
        );
        assert_eq!(
            measure(&Broken, 100, &mut || false),
            Err(Failure::OutputLimit)
        );
        for limit in [0, 4, 5] {
            for cancel_at in 1..=4 {
                let mut old_polls = 0;
                let old = measure(&12345, limit, &mut || {
                    old_polls += 1;
                    old_polls == cancel_at
                });
                let mut new_polls = 0;
                let new = measure_detailed(&12345, limit, &mut || {
                    new_polls += 1;
                    new_polls == cancel_at
                });
                assert_eq!(old, new.map_err(SinkFailureDetail::legacy));
                assert_eq!(old_polls, new_polls);
                let expected_polls = if cancel_at == 1 {
                    1
                } else if limit < 5 || cancel_at == 2 {
                    2
                } else {
                    3
                };
                assert_eq!(new_polls, expected_polls);
                if new_polls == cancel_at {
                    assert_eq!(new.unwrap_err().cause, SinkCause::Cancelled);
                }
            }
        }
    }

    #[test]
    fn detailed_checked_accounting_and_allocation_never_invent_quota() {
        let mut sink = FactSink::new(SinkLimits::default());
        let mark = sink.mark();
        sink.charge(3, &mut || false).unwrap();
        sink.release_checked(2).unwrap();
        let release = SinkFailureDetail {
            operation: SinkOperation::Release,
            cause: SinkCause::Invariant,
        };
        assert_eq!(sink.release_checked(2), Err(release));
        assert_eq!(sink.working(), 1);
        sink.rollback_checked(mark).unwrap();
        assert_eq!(sink.working(), 0);
        assert_eq!(sink.take_failure_detail(), Some(release));
        assert_eq!(
            sink.rollback_checked(FileMark { facts: 1, ..mark }),
            Err(SinkFailureDetail {
                operation: SinkOperation::Rollback,
                cause: SinkCause::Invariant,
            })
        );
        let _ = sink.take_failure_detail();
        // Exercise the allocation mapping without inducing process-wide OOM.
        assert_eq!(
            sink.fail(SinkOperation::Finalize, SinkCause::Allocation),
            Failure::WorkingLimit
        );
        assert_eq!(
            sink.failure_detail(),
            Some(SinkFailureDetail {
                operation: SinkOperation::Finalize,
                cause: SinkCause::Allocation,
            })
        );
    }

    fn input<'a>(kind: &'a str, value: &'a str) -> FactInput<'a> {
        FactInput {
            path: "sample.py",
            kind,
            line: 2,
            end_line: 4,
            symbol: "sample.f",
            value,
        }
    }

    #[test]
    fn shared_ids_preserve_spaced_ascii_identity_and_path_only_modules() {
        let value = "{\"keywordOnly\":[],\"positional\":[\"x\"],\"positionalOnly\":0}";
        assert_eq!(
            fact_id(input("signature", value), &mut || false).unwrap(),
            "fact_4c2230a6b0ddf75dd5b169675fd2b4c61806e40ff1239be8faf133a48b128511"
        );
        let module = fact_id(input("module", "ignored"), &mut || false).unwrap();
        assert_eq!(module, format!("module_{:x}", Sha256::digest(b"sample.py")));
        assert_eq!(
            module,
            fact_id(input("module", "changed"), &mut || false).unwrap()
        );
        let value = "\u{e9}\u{1f600}";
        assert_eq!(
            fact_id(input("call", value), &mut || false).unwrap(),
            format!(
                "fact_{:x}",
                Sha256::digest(br#"["sample.py", "call", 2, 4, "sample.f", "\u00e9\ud83d\ude00"]"#)
            )
        );
        let mut calls = 0;
        assert_eq!(
            fact_id(input("call", value), &mut || {
                calls += 1;
                calls == 8
            }),
            Err(Failure::Cancelled)
        );
    }

    #[test]
    fn shared_signature_sorted_ascii_optional_fields_and_limits() {
        let positional = ["z\u{e9}".into(), "a".into()];
        let keyword = ["k".into()];
        assert_eq!(
            signature(
                Signature {
                    positional: &positional,
                    positional_only: 1,
                    keyword: &keyword,
                    vararg: Some("v"),
                    kwarg: Some("w")
                },
                &mut || false
            )
            .unwrap(),
            r#"{"keywordOnly":["k"],"kwarg":"w","positional":["z\u00e9","a"],"positionalOnly":1,"vararg":"v"}"#
        );
        let positional = vec!["x".into(); 128];
        assert_ne!(
            signature(
                Signature {
                    positional: &positional,
                    positional_only: 0,
                    keyword: &[],
                    vararg: None,
                    kwarg: None
                },
                &mut || false
            )
            .unwrap(),
            "{\"truncated\":true}"
        );
        let keyword = ["extra".into()];
        assert_eq!(
            signature(
                Signature {
                    positional: &positional,
                    positional_only: 0,
                    keyword: &keyword,
                    vararg: None,
                    kwarg: None
                },
                &mut || false
            )
            .unwrap(),
            "{\"truncated\":true}"
        );
        let positional = ["x".repeat(16384)];
        assert_eq!(
            signature(
                Signature {
                    positional: &positional,
                    positional_only: 0,
                    keyword: &[],
                    vararg: None,
                    kwarg: None
                },
                &mut || false
            )
            .unwrap(),
            "{\"truncated\":true}"
        );
        let empty_name = [String::new()];
        let overhead = signature(
            Signature {
                positional: &empty_name,
                positional_only: 0,
                keyword: &[],
                vararg: None,
                kwarg: None,
            },
            &mut || false,
        )
        .unwrap()
        .len();
        let positional = ["x".repeat(16384 - overhead)];
        assert_eq!(
            signature(
                Signature {
                    positional: &positional,
                    positional_only: 0,
                    keyword: &[],
                    vararg: None,
                    kwarg: None
                },
                &mut || false
            )
            .unwrap()
            .len(),
            16384
        );
        assert_eq!(
            signature(
                Signature {
                    positional: &[],
                    positional_only: 0,
                    keyword: &[],
                    vararg: None,
                    kwarg: None
                },
                &mut || true
            ),
            Err(Failure::Cancelled)
        );
    }

    #[test]
    fn shared_import_compact_sorted_ascii_null_and_count_pass() {
        let names = [
            ImportAlias {
                name: "n\u{1f600}",
                asname: None,
            },
            ImportAlias {
                name: "other",
                asname: Some("a\u{e9}"),
            },
        ];
        let metadata = ImportMetadata {
            module: "p\u{e9}",
            level: 2,
            names: &names,
        };
        let expected = br#"{"level":2,"module":"p\u00e9","names":[{"asname":null,"name":"n\ud83d\ude00"},{"asname":"a\u00e9","name":"other"}]}"#;
        let count = write_import(CountWriter::new(4096), &metadata, 4096, &mut || false)
            .unwrap()
            .count();
        assert_eq!(count, expected.len());
        assert_eq!(
            write_import(Vec::with_capacity(count), &metadata, count, &mut || false).unwrap(),
            expected.as_slice()
        );
        assert!(matches!(
            write_import(Vec::new(), &metadata, count - 1, &mut || false),
            Err(Failure::OutputLimit)
        ));
        let mut calls = 0;
        assert!(matches!(
            write_import(CountWriter::new(4096), &metadata, 4096, &mut || {
                calls += 1;
                calls == 12
            }),
            Err(Failure::Cancelled)
        ));
    }

    fn emit(sink: &mut FactSink, line: usize, value: &str) -> Result<(), Failure> {
        sink.charge(value.len() + 1, &mut || false)?;
        let result = sink.emit(
            "sample.py",
            "call",
            line,
            line,
            "s".into(),
            value.into(),
            &mut || false,
        );
        sink.release(value.len() + 1);
        result
    }

    #[test]
    fn shared_sink_rollback_keeps_all_baselines_and_resets_pending() {
        let mut sink = FactSink::new(SinkLimits::default());
        sink.reserve_output_baseline(100).unwrap();
        sink.module_baseline("a.py", "a", &mut || false).unwrap();
        sink.module_baseline("b.py", "b", &mut || false).unwrap();
        let mark = sink.mark();
        let remaining = sink.remaining_output();
        sink.charge(500, &mut || false).unwrap();
        emit(&mut sink, 2, "f()").unwrap();
        sink.warn("dynamic", "a.py", "warning".into(), &mut || false)
            .unwrap();
        sink.rollback(mark);
        assert_eq!(sink.facts().len(), 2);
        assert!(sink.warnings().is_empty());
        assert_eq!(sink.working(), 0);
        assert_eq!(sink.remaining_output(), remaining);
        assert!(sink.storage > 0); // Capacity survives, so its charge must too.
    }

    #[test]
    fn shared_sink_dedups_ids_only_sorts_and_retains_duplicate_warnings() {
        let mut sink = FactSink::new(SinkLimits::default());
        sink.module_baseline("sample.py", "sample", &mut || false)
            .unwrap();
        emit(&mut sink, 3, "z()").unwrap();
        emit(&mut sink, 2, "b()").unwrap();
        emit(&mut sink, 2, "a()").unwrap();
        emit(&mut sink, 2, "a()").unwrap();
        for (path, code, message) in [
            ("z.py", "a", "a"),
            ("a.py", "b", "b"),
            ("a.py", "a", "z"),
            ("a.py", "a", "z"),
            ("a.py", "a", "a"),
        ] {
            sink.warn(code, path, message.into(), &mut || false)
                .unwrap();
        }
        sink.finalize(&mut || false).unwrap();
        assert_eq!(
            sink.facts()
                .iter()
                .map(|f| (f.line, f.value.as_str()))
                .collect::<Vec<_>>(),
            [(1, "sample"), (2, "a()"), (2, "b()"), (3, "z()")]
        );
        assert_eq!(
            sink.warnings()
                .iter()
                .map(|w| (w.path.as_str(), w.code, w.message.as_str()))
                .collect::<Vec<_>>(),
            [
                ("a.py", "a", "a"),
                ("a.py", "a", "z"),
                ("a.py", "a", "z"),
                ("a.py", "b", "b"),
                ("z.py", "a", "a")
            ]
        );
        assert_eq!(sink.working(), 0);
        let (facts, warnings) = sink.into_records();
        assert_eq!((facts.len(), warnings.len()), (4, 5));
    }

    #[test]
    fn shared_sink_bounds_refuse_before_record_growth() {
        let mut sink = FactSink::new(SinkLimits {
            facts: 1,
            warnings: 0,
            ..SinkLimits::default()
        });
        sink.module_baseline("sample.py", "sample", &mut || false)
            .unwrap();
        assert_eq!(emit(&mut sink, 1, "f()"), Err(Failure::FactLimit));
        assert_eq!(
            sink.warn("code", "p", "m".into(), &mut || false),
            Err(Failure::WarningLimit)
        );
        assert_eq!(sink.facts().len(), 1);
        let mut sink = FactSink::new(SinkLimits {
            output: 1,
            ..SinkLimits::default()
        });
        assert_eq!(emit(&mut sink, 1, "f()"), Err(Failure::OutputLimit));
        assert!(sink.facts().is_empty());
        assert_eq!(
            sink.reserve_output_baseline(usize::MAX),
            Err(Failure::OutputLimit)
        );
        let mut sink = FactSink::new(SinkLimits {
            working: 1,
            ..SinkLimits::default()
        });
        assert_eq!(
            sink.charge(usize::MAX, &mut || false),
            Err(Failure::WorkingLimit)
        );
        assert_eq!(sink.working(), 0);
        assert_eq!(
            sink.emit("p", "call", 1, 1, String::new(), String::new(), &mut || {
                false
            }),
            Err(Failure::WorkingLimit)
        );
        assert!(sink.facts().is_empty());
    }

    #[test]
    fn shared_sink_cancelled_sort_requires_baseline_fallback_and_releases_scratch() {
        let mut sink = FactSink::new(SinkLimits::default());
        sink.module_baseline("sample.py", "sample", &mut || false)
            .unwrap();
        for line in (2..20).rev() {
            emit(&mut sink, line, "f()").unwrap();
        }
        let mut calls = 0;
        assert_eq!(
            sink.finalize(&mut || {
                calls += 1;
                calls == 80
            }),
            Err(Failure::Cancelled)
        );
        assert_eq!(sink.working(), 0);
        sink.retain_baselines();
        assert_eq!(sink.facts().len(), 1);
        assert_eq!(sink.facts()[0].kind, "module");
        assert!(sink.warnings().is_empty());
        assert_eq!(
            sink.emit("p", "call", 1, 1, "s".into(), "f()".into(), &mut || true),
            Err(Failure::Cancelled)
        );
        assert_eq!(sink.facts().len(), 1);
    }

    #[test]
    fn shared_measure_includes_wrapper_overhead_and_cancelled_writes() {
        #[derive(Serialize)]
        struct Report<'a> {
            facts: &'a [Fact],
            private_evidence: &'a str,
        }
        let sink = FactSink::new(SinkLimits::default());
        let report = Report {
            facts: sink.facts(),
            private_evidence: "\"\u{e9}",
        };
        let expected = serde_json::to_vec(&report).unwrap().len();
        assert_eq!(measure(&report, expected, &mut || false), Ok(expected));
        assert_eq!(
            measure(&report, expected - 1, &mut || false),
            Err(Failure::OutputLimit)
        );
        let mut calls = 0;
        assert_eq!(
            measure(&report, expected, &mut || {
                calls += 1;
                calls == 4
            }),
            Err(Failure::Cancelled)
        );
    }
}
