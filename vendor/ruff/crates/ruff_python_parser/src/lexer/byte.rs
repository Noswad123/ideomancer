// SPDX-License-Identifier: MIT
//! Original Ideomancer F1 facade; retain the notice in Ideomancer's root LICENSE.
//! Unstable F1 lexer experiment. No parser, encoding or admission policy.
//! Limits are cooperative and conservatively cumulative, not a hard deadline or
//! an RSS bound. A source fault is a lexer failure, never a Python exception
//! certificate. Invalid UTF-8 in a checked source view does not change stream
//! state; view resource and cancellation failures latch like lexical operations.
use super::Lexer;
use crate::token::Token;
use crate::Mode;
use ruff_text_size::{TextRange, TextSize};
use crate::error::LexicalError;
use crate::token::TokenKind;
use super::{CoreLexer, LexerCheckpoint};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceStage { Lexer, Parser, SourceView, Finish }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceCounter {
    InputBytes, LexerWork, LexerTokens, LexerDepth, LexerCheckpoints,
    LexerDiagnostics, LexerBytes, ParserWork, ParserDepth, ConstructionDepth,
    ParserDiagnostics, ParserBytes, LexerLiveCheckpoints, LexerSnapshotBytes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceCause {
    Quota { counter: ResourceCounter, used: usize, requested: usize, limit: usize },
    Allocation, ArithmeticOverflow, RepresentationLimit, IdentityExhausted,
    Invariant, Unclassified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceFailure { pub stage: ResourceStage, pub cause: ResourceCause }

/// Owned observation view. Conversion moves values without copying payloads.
#[derive(Clone, Debug, PartialEq)]
pub enum ByteTokenValue {
    None,
    Name(ruff_python_ast::name::Name),
    Int(ruff_python_ast::Int),
    Float(f64),
    Complex { real: f64, imag: f64 },
    String(Box<str>),
    InterpolatedStringMiddle(Box<str>),
    IpyEscapeCommand { value: Box<str>, kind: ruff_python_ast::IpyEscapeKind },
}

impl ByteTokenValue {
    pub(crate) fn from_legacy(value: crate::token::TokenValue) -> Self {
        use crate::token::TokenValue;
        match value {
            TokenValue::None => Self::None,
            TokenValue::Name(value) => Self::Name(value),
            TokenValue::Int(value) => Self::Int(value),
            TokenValue::Float(value) => Self::Float(value),
            TokenValue::Complex { real, imag } => Self::Complex { real, imag },
            TokenValue::String(value) => Self::String(value),
            TokenValue::InterpolatedStringMiddle(value) => Self::InterpolatedStringMiddle(value),
            TokenValue::IpyEscapeCommand { value, kind } => Self::IpyEscapeCommand { value, kind },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum CheckpointPolicy {
    /// Frozen strict profile: the checkpoints field is a cumulative admission cap.
    Cumulative,
    /// Practical profile: actual work/allocation remain cumulative, ownership is live.
    Live { count: usize, bytes: usize },
}

#[derive(Clone, Copy, Debug)]
pub struct ByteLexerLimits {
    pub input_bytes: usize,
    pub work: usize,
    pub tokens: usize,
    pub depth: usize,
    /// Cumulative conservative allocation charges, not live residency or RSS.
    pub working: usize,
    pub checkpoints: usize,
    pub diagnostics: usize,
    pub checkpoint_policy: CheckpointPolicy,
}

impl Default for ByteLexerLimits {
    fn default() -> Self {
        Self { input_bytes: 2 * 1024 * 1024, work: 32 * 1024 * 1024,
            tokens: 200_000, depth: 256, working: 32 * 1024 * 1024,
            checkpoints: 1024, diagnostics: 10_000, checkpoint_policy: CheckpointPolicy::Cumulative }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFault {
    pub range: TextRange,
    pub error_len: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ByteLexFailure {
    Source(SourceFault), ResourceLimit, Cancelled, ForeignCheckpoint, InvalidState, Incomplete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteViewError { InvalidRange, InvalidUtf8, ResourceLimit, Cancelled }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteLexerStats {
    pub work: usize,
    pub tokens: usize,
    pub allocated: usize,
    pub checkpoints: usize,
}

pub(super) struct Control<'check, Check: ?Sized = dyn FnMut() -> bool + 'check,
    Observe = &'check dyn Fn(ResourceFailure)> {
    pub(super) limits: Option<ByteLexerLimits>,
    check: Option<&'check mut Check>,
    pub(super) stats: ByteLexerStats,
    pub(super) terminal: Option<ByteLexFailure>,
    observe: Option<Observe>,
    first_resource: Option<ResourceFailure>,
    stage: ResourceStage,
}

impl<'check, Check: FnMut() -> bool + ?Sized, Observe: Fn(ResourceFailure)> Control<'check, Check, Observe> {
    pub(super) fn unlimited() -> Self {
        Self { limits: None, check: None, stats: ByteLexerStats::default(), terminal: None,
            observe: None, first_resource: None, stage: ResourceStage::Lexer }
    }

    pub(super) fn fail<T>(&mut self, error: ByteLexFailure) -> Result<T, ByteLexFailure> {
        if matches!(error, ByteLexFailure::ResourceLimit) { self.record(ResourceCause::Unclassified); }
        self.terminal = Some(error.clone());
        Err(error)
    }

    pub(super) fn record(&mut self, cause: ResourceCause) {
        if self.first_resource.is_none() && self.terminal.is_none() {
            let failure = ResourceFailure { stage: self.stage, cause };
            self.first_resource = Some(failure);
            if let Some(observe) = &self.observe { observe(failure); }
        }
    }

    pub(super) fn resource_error(&mut self, cause: ResourceCause) -> ByteLexFailure {
        self.record(cause);
        ByteLexFailure::ResourceLimit
    }

    pub(super) fn resource<T>(&mut self, cause: ResourceCause) -> Result<T, ByteLexFailure> {
        self.record(cause);
        self.fail(ByteLexFailure::ResourceLimit)
    }

    pub(super) fn poll(&mut self) -> Result<(), ByteLexFailure> {
        if let Some(error) = &self.terminal { return Err(error.clone()) }
        if self.check.as_mut().is_some_and(|check| check()) {
            return self.fail(ByteLexFailure::Cancelled);
        }
        Ok(())
    }

    pub(super) fn work(&mut self, count: usize) -> Result<(), ByteLexFailure> {
        if self.limits.is_none() { return Ok(()) }
        self.poll()?;
        let Some(next) = self.stats.work.checked_add(count) else { return self.resource(ResourceCause::ArithmeticOverflow) };
        if next > self.limits.unwrap().work { return self.resource(ResourceCause::Quota {
            counter: ResourceCounter::LexerWork, used: self.stats.work, requested: count, limit: self.limits.unwrap().work }) }
        self.stats.work = next;
        Ok(())
    }

    /// Validate only the requested fragment, retaining its original byte origin.
    pub(super) fn source_text<'src>(&mut self, bytes: &'src [u8], start: TextSize) -> Result<&'src str, ByteLexFailure> {
        let fault = |offset: usize, error: std::str::Utf8Error| {
            let relative = offset + error.valid_up_to();
            ByteLexFailure::Source(SourceFault {
                range: TextRange::at(start + TextSize::new(relative as u32),
                    TextSize::new(error.error_len().unwrap_or(bytes.len() - relative) as u32)),
                error_len: error.error_len(),
            })
        };
        if self.limits.is_none() {
            return std::str::from_utf8(bytes).map_err(|error| fault(0, error));
        }
        self.poll()?;
        let mut offset = 0;
        while offset < bytes.len() {
            let end = offset + (bytes.len() - offset).min(1024);
            // Charge both this bounded check and the final safe borrowed view.
            // Retried boundary bytes are charged again rather than refunded.
            self.work(2 * (end - offset))?;
            match std::str::from_utf8(&bytes[offset..end]) {
                Ok(_) => offset = end,
                Err(error) if error.error_len().is_none() && end < bytes.len() => {
                    // Retry the incomplete scalar with the next window, not a
                    // standalone continuation byte. At most three bytes overlap.
                    offset += error.valid_up_to();
                }
                Err(error) => return Err(fault(offset, error)),
            }
        }
        self.poll()?;
        // Safe Rust requires this final linear check to construct the borrow.
        // It is precharged above, but is not a hard-interruptible operation.
        std::str::from_utf8(bytes).map_err(|error| fault(0, error))
    }

    pub(super) fn allocate(&mut self, count: usize) -> Result<(), ByteLexFailure> {
        if self.limits.is_none() { return Ok(()) }
        self.poll()?;
        let Some(next) = self.stats.allocated.checked_add(count) else { return self.resource(ResourceCause::ArithmeticOverflow) };
        if next > self.limits.unwrap().working { return self.resource(ResourceCause::Quota {
            counter: ResourceCounter::LexerBytes, used: self.stats.allocated, requested: count, limit: self.limits.unwrap().working }) }
        self.stats.allocated = next;
        Ok(())
    }

    pub(super) fn allocate_scaled(&mut self, len: usize, factor: usize, extra: usize) -> Result<(), ByteLexFailure> {
        if self.limits.is_none() { return Ok(()) }
        let Some(count) = len.checked_mul(factor).and_then(|n| n.checked_add(extra)) else {
            return self.resource(ResourceCause::ArithmeticOverflow);
        };
        self.allocate(count)
    }

    pub(super) fn depth(&mut self, depth: usize) -> Result<(), ByteLexFailure> {
        if let Some(limit) = self.limits.filter(|limit| depth > limit.depth) {
            return self.resource(ResourceCause::Quota { counter: ResourceCounter::LexerDepth,
                used: depth.saturating_sub(1), requested: 1, limit: limit.depth });
        }
        Ok(())
    }
}

/// Experimental token stream over unchanged backing bytes. Malformed-byte
/// admission is promised only for Module-mode ordinary comments, not Python parsing.
pub struct ByteLexer<'src, 'check> {
    core: CoreLexer<'src, 'check>,
    owner: u64,
    initialized: bool,
    source_fault: Option<ByteLexFailure>,
    snapshots: Option<std::rc::Rc<std::cell::Cell<(usize, usize)>>>,
}

#[derive(Debug)]
struct SnapshotLease {
    owned: std::rc::Rc<std::cell::Cell<(usize, usize)>>,
    bytes: usize,
}

impl Drop for SnapshotLease {
    fn drop(&mut self) {
        let (count, bytes) = self.owned.get();
        self.owned.set((count - 1, bytes - self.bytes));
    }
}

pub struct ByteLexerCheckpoint<'src> {
    owner: u64,
    state: LexerCheckpoint,
    initialized: bool,
    source_fault: Option<ByteLexFailure>,
    errors: Vec<LexicalError>,
    source: std::marker::PhantomData<&'src [u8]>,
    _lease: Option<SnapshotLease>,
}

/// Parser-owned continuation of the original lexical control session.
/// Moving the control preserves cumulative charges, terminal failures and the
/// caller's callback borrow; it must not be reconstructed from the limits.
pub(crate) struct SourceControl<'src, 'check> {
    source: &'src [u8],
    control: Control<'check>,
}

impl<'src> SourceControl<'src, '_> {
    #[cfg(test)]
    pub(crate) fn control_limit_for_test(&mut self, work: usize) {
        self.control.limits.as_mut().unwrap().work = work;
    }
    pub(crate) fn original_bytes(&self) -> &'src [u8] { self.source }

    pub(crate) fn check_terminal(&self) -> Result<(), ByteViewError> {
        match &self.control.terminal {
            Some(error) => Err(view_error(error.clone())),
            None => Ok(()),
        }
    }

    pub(crate) fn source_bytes(&self, range: TextRange) -> Result<&'src [u8], ByteViewError> {
        self.check_terminal()?;
        self.source.get(range.start().to_usize()..range.end().to_usize())
            .ok_or(ByteViewError::InvalidRange)
    }

    pub(crate) fn source_text(&mut self, range: TextRange) -> Result<&'src str, ByteViewError> {
        self.control.poll().map_err(view_error)?;
        let bytes = self.source_bytes(range)?;
        let stage = self.control.stage;
        self.control.stage = ResourceStage::SourceView;
        let result = self.control.source_text(bytes, range.start()).map_err(view_error);
        self.control.stage = stage;
        result
    }

    pub(crate) fn work(&mut self, count: usize) -> Result<(), ByteLexFailure> {
        self.control.work(count)
    }

    pub(crate) fn allocate(&mut self, count: usize) -> Result<(), ByteLexFailure> {
        self.control.allocate(count)
    }

    pub(crate) fn resource_limit<T>(&mut self) -> Result<T, ByteLexFailure> {
        self.control.poll()?;
        self.control.fail(ByteLexFailure::ResourceLimit)
    }

    pub(crate) fn record(&mut self, cause: ResourceCause) { self.control.record(cause); }

    pub(crate) fn budget_resource_limit<T>(&mut self, budget: &crate::byte::ParserBudget) -> Result<T, ByteLexFailure> {
        let cause = budget.resource_cause();
        if cause != ResourceCause::Unclassified { self.record(cause); }
        self.resource_limit()
    }

    pub(crate) fn stats(&self) -> ByteLexerStats { self.control.stats }
}

fn view_error(error: ByteLexFailure) -> ByteViewError {
    match error {
        ByteLexFailure::Source(_) => ByteViewError::InvalidUtf8,
        ByteLexFailure::ResourceLimit => ByteViewError::ResourceLimit,
        ByteLexFailure::Cancelled => ByteViewError::Cancelled,
        ByteLexFailure::InvalidState | ByteLexFailure::ForeignCheckpoint | ByteLexFailure::Incomplete => ByteViewError::InvalidRange,
    }
}

impl std::fmt::Debug for ByteLexer<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ByteLexer").field("initialized", &self.initialized).finish_non_exhaustive()
    }
}

impl std::fmt::Debug for ByteLexerCheckpoint<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ByteLexerCheckpoint").field("initialized", &self.initialized).finish_non_exhaustive()
    }
}

impl<'src, 'check> ByteLexer<'src, 'check> {
    pub fn new(source: &'src [u8], mode: Mode, limits: ByteLexerLimits,
        check: &'check mut dyn FnMut() -> bool) -> Result<Self, ByteLexFailure> {
        Self::new_observed(source, mode, limits, check, None)
    }

    pub(crate) fn new_observed(source: &'src [u8], mode: Mode, limits: ByteLexerLimits,
        check: &'check mut dyn FnMut() -> bool,
        observe: Option<&'check dyn Fn(ResourceFailure)>) -> Result<Self, ByteLexFailure> {
        let mut control = Control { limits: Some(limits), check: Some(check),
            stats: ByteLexerStats::default(), terminal: None, observe,
            first_resource: None, stage: ResourceStage::Lexer };
        if source.len() > limits.input_bytes {
            return control.resource(ResourceCause::Quota { counter: ResourceCounter::InputBytes,
                used: 0, requested: source.len(), limit: limits.input_bytes });
        }
        if source.len() > (u32::MAX / 2) as usize {
            return control.resource(ResourceCause::RepresentationLimit);
        }
        static NEXT_OWNER: AtomicU64 = AtomicU64::new(1);
        let owner = NEXT_OWNER.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| control.resource_error(ResourceCause::IdentityExhausted))?;
        control.poll()?;
        control.depth(usize::from(mode == Mode::ParenthesizedExpression))?;
        let snapshots = if matches!(limits.checkpoint_policy, CheckpointPolicy::Live { .. }) {
            control.allocate(64)?;
            Some(std::rc::Rc::new(std::cell::Cell::new((0, 0))))
        } else { None };
        let core = CoreLexer::new(source, mode, TextSize::new(0), control)?;
        Ok(Self { core, owner, initialized: false, source_fault: None, snapshots })
    }

    fn ready(&self) -> Result<(), ByteLexFailure> {
        if let Some(error) = &self.core.cursor.control.terminal { return Err(error.clone()) }
        if let Some(error) = &self.source_fault { return Err(error.clone()) }
        Ok(())
    }

    fn current_ready(&self) -> Result<(), ByteLexFailure> {
        self.ready()?;
        if !self.initialized { return Err(ByteLexFailure::InvalidState) }
        Ok(())
    }

    pub fn next_token(&mut self) -> Result<TokenKind, ByteLexFailure> {
        self.ready()?;
        self.initialized = false;
        match self.core.next_token() {
            Ok(kind) => { self.initialized = true; Ok(kind) }
            Err(error) => {
                if matches!(error, ByteLexFailure::Source(_)) { self.source_fault = Some(error.clone()); }
                if matches!(error, ByteLexFailure::ResourceLimit) { self.core.cursor.control.record(ResourceCause::Unclassified); }
                if matches!(error, ByteLexFailure::ResourceLimit | ByteLexFailure::Cancelled) {
                    self.core.cursor.control.terminal = Some(error.clone());
                }
                Err(error)
            }
        }
    }

    pub fn current_token(&self) -> Result<Token, ByteLexFailure> {
        self.current_ready()?;
        Ok(Token::new(self.core.current_kind, self.core.current_range, self.core.current_flags))
    }

    pub fn take_value(&mut self) -> Result<ByteTokenValue, ByteLexFailure> {
        self.current_ready()?;
        Ok(ByteTokenValue::from_legacy(self.core.take_value()))
    }

    pub(crate) fn take_value_for_parser(&mut self) -> Result<crate::token::TokenValue, ByteLexFailure> {
        self.current_ready()?;
        Ok(self.core.take_value())
    }

    pub(crate) fn flags_for_parser(&self) -> Result<crate::token::TokenFlags, ByteLexFailure> {
        self.current_ready()?;
        Ok(self.core.current_flags)
    }

    pub(crate) fn parser_work(&mut self, count: usize) -> Result<(), ByteLexFailure> {
        self.ready()?;
        let control = &mut self.core.cursor.control;
        control.stage = ResourceStage::Parser;
        let result = control.work(count);
        control.stage = ResourceStage::Lexer;
        result
    }

    pub(crate) fn parser_allocate(&mut self, count: usize) -> Result<(), ByteLexFailure> {
        self.ready()?;
        let control = &mut self.core.cursor.control;
        control.stage = ResourceStage::Parser;
        let result = control.allocate(count);
        control.stage = ResourceStage::Lexer;
        result
    }

    pub(crate) fn parser_resource_limit<T>(&mut self) -> Result<T, ByteLexFailure> {
        self.ready()?;
        self.core.cursor.control.poll()?;
        self.parser_record(ResourceCause::Unclassified);
        self.core.cursor.control.fail(ByteLexFailure::ResourceLimit)
    }

    pub(crate) fn parser_record(&mut self, cause: ResourceCause) {
        let control = &mut self.core.cursor.control;
        let stage = control.stage;
        control.stage = ResourceStage::Parser;
        control.record(cause);
        control.stage = stage;
    }

    pub(crate) fn budget_resource_limit<T>(&mut self, budget: &crate::byte::ParserBudget) -> Result<T, ByteLexFailure> {
        let cause = budget.resource_cause();
        if cause != ResourceCause::Unclassified { self.parser_record(cause); }
        self.parser_resource_limit()
    }

    pub(crate) fn rewind_for_parser(&mut self, checkpoint: ByteLexerCheckpoint<'src>) -> Result<(), ByteLexFailure> {
        // Unlike ordinary parser work, restoration is allowed after a source
        // fault. It still charges and polls the original monotonic control.
        let control = &mut self.core.cursor.control;
        control.stage = ResourceStage::Parser;
        let result = control.work(1);
        control.stage = ResourceStage::Lexer;
        result?;
        self.rewind(checkpoint)
    }

    pub fn original_bytes(&self) -> &'src [u8] { self.core.source }

    pub(crate) fn reuse_lookahead(&self) -> bool { self.snapshots.is_some() }

    pub fn source_bytes(&self, range: TextRange) -> Result<&'src [u8], ByteViewError> {
        self.core.source.get(range.start().to_usize()..range.end().to_usize()).ok_or(ByteViewError::InvalidRange)
    }

    pub fn source_text(&mut self, range: TextRange) -> Result<&'src str, ByteViewError> {
        // Poll before range checking so terminal limits cannot be bypassed with
        // empty or invalid views. A UTF-8 view error never commits a source fault.
        let stage = self.core.cursor.control.stage;
        self.core.cursor.control.stage = ResourceStage::SourceView;
        let result = self.core.cursor.control.poll().and_then(|()| self.core.source_text(range))
            .map_err(|error| match error {
                ByteLexFailure::Source(_) => ByteViewError::InvalidUtf8,
                ByteLexFailure::ResourceLimit => ByteViewError::ResourceLimit,
                ByteLexFailure::Cancelled => ByteViewError::Cancelled,
                ByteLexFailure::InvalidState | ByteLexFailure::ForeignCheckpoint | ByteLexFailure::Incomplete => ByteViewError::InvalidRange,
            });
        self.core.cursor.control.stage = stage;
        result
    }

    pub fn checkpoint(&mut self) -> Result<ByteLexerCheckpoint<'src>, ByteLexFailure> {
        self.core.cursor.control.poll()?;
        let control = &mut self.core.cursor.control;
        let Some(next) = control.stats.checkpoints.checked_add(1) else { return control.resource(ResourceCause::ArithmeticOverflow) };
        if let Some(limit) = control.limits.filter(|limit| matches!(limit.checkpoint_policy, CheckpointPolicy::Cumulative) && next > limit.checkpoints) { return control.resource(ResourceCause::Quota {
            counter: ResourceCounter::LexerCheckpoints, used: control.stats.checkpoints, requested: 1, limit: limit.checkpoints }) }
        let practical = self.snapshots.is_some();
        // The practical estimate follows owned clone payloads, never token ranges.
        // The strict historical formula and cumulative backstop stay unchanged.
        let bytes = if practical { self.core.practical_checkpoint_bytes()? } else { 0 };
        let lease = if let Some(owned) = &self.snapshots {
            let control = &mut self.core.cursor.control;
            let (used_count, used_bytes) = owned.get();
            if let CheckpointPolicy::Live { count, bytes: limit } = control.limits.unwrap().checkpoint_policy {
                if used_count >= count { return control.resource(ResourceCause::Quota {
                    counter: ResourceCounter::LexerLiveCheckpoints, used: used_count, requested: 1, limit: count }); }
                if bytes > limit.saturating_sub(used_bytes) { return control.resource(ResourceCause::Quota {
                    counter: ResourceCounter::LexerSnapshotBytes, used: used_bytes, requested: bytes, limit }); }
            }
            let Some(total) = used_bytes.checked_add(bytes) else { return control.resource(ResourceCause::ArithmeticOverflow) };
            let Some(count) = used_count.checked_add(1) else { return control.resource(ResourceCause::ArithmeticOverflow) };
            owned.set((count, total));
            Some(SnapshotLease { owned: owned.clone(), bytes })
        } else { None };
        self.core.cursor.control.stats.checkpoints = next;
        // Precharge cloned values and both stacks before the legacy snapshot clones.
        if practical {
            self.core.cursor.control.allocate(bytes)?;
            let mut remaining = bytes;
            while remaining != 0 {
                let count = remaining.min(256);
                self.core.cursor.control.work(count)?;
                remaining -= count;
            }
        } else if let Err(error) = self.core.charge_checkpoint() { return self.core.cursor.control.fail(error) }
        // Preserve diagnostics even if snapshots are restored in non-LIFO order.
        let mut errors = Vec::new();
        let control = &mut self.core.cursor.control;
        if !practical {
            let Some(bytes) = self.core.errors.len().checked_mul(256) else { return control.resource(ResourceCause::ArithmeticOverflow) };
            control.allocate(bytes)?;
        }
        if errors.try_reserve(self.core.errors.len()).is_err() { return control.resource(ResourceCause::Allocation) }
        for error in &self.core.errors {
            control.work(1)?;
            if let crate::error::LexicalErrorType::OtherError(message) = error.error() {
                if !practical {
                    let Some(bytes) = message.len().checked_mul(2) else { return control.resource(ResourceCause::ArithmeticOverflow) };
                    control.allocate(bytes)?;
                    control.work(message.len())?;
                }
            }
            errors.push(error.clone());
        }
        let state = match self.core.try_checkpoint() {
            Ok(state) => state,
            Err(error) => {
                if matches!(error, ByteLexFailure::ResourceLimit) { self.core.cursor.control.record(ResourceCause::Allocation); }
                return self.core.cursor.control.fail(error);
            }
        };
        Ok(ByteLexerCheckpoint { owner: self.owner, state,
            initialized: self.initialized, source_fault: self.source_fault.clone(), errors, source: std::marker::PhantomData, _lease: lease })
    }

    pub fn rewind(&mut self, checkpoint: ByteLexerCheckpoint<'src>) -> Result<(), ByteLexFailure> {
        if checkpoint.owner != self.owner { return Err(ByteLexFailure::ForeignCheckpoint) }
        self.core.cursor.control.poll()?;
        // Restoration moves the incoming state, but dropping the displaced
        // value/diagnostics/stacks also costs work. Poll bounded charge windows
        // without consulting source_fault, which an owned rewind may clear.
        if self.snapshots.is_some() {
            let mut remaining = self.core.practical_checkpoint_bytes()?;
            while remaining != 0 {
                let count = remaining.min(256);
                self.core.cursor.control.work(count)?;
                remaining -= count;
            }
        }
        self.core.rewind(checkpoint.state);
        self.core.errors = checkpoint.errors;
        self.initialized = checkpoint.initialized;
        self.source_fault = checkpoint.source_fault;
        Ok(())
    }

    pub fn re_lex_logical_token(&mut self, start: Option<TextSize>) -> Result<bool, ByteLexFailure> {
        self.current_ready()?;
        if let Some(start) = start {
            if start >= self.core.offset() || !matches!(self.core.source.get(start.to_usize()), Some(b'\n' | b'\r')) {
                return Err(ByteLexFailure::InvalidState);
            }
        }
        match self.core.re_lex_logical_token(start) {
            Ok(changed) => Ok(changed),
            Err(error) => {
                self.initialized = false;
                if matches!(error, ByteLexFailure::Source(_)) { self.source_fault = Some(error.clone()); }
                if matches!(error, ByteLexFailure::ResourceLimit) { self.core.cursor.control.record(ResourceCause::Unclassified); }
                if matches!(error, ByteLexFailure::ResourceLimit | ByteLexFailure::Cancelled) {
                    self.core.cursor.control.terminal = Some(error.clone());
                }
                Err(error)
            }
        }
    }

    pub fn lexical_errors(&self) -> &[LexicalError] { &self.core.errors }
    /// Live snapshot leases only. Adopted state remains covered by cumulative
    /// allocation accounting after its lease is released on ownership transfer.
    #[doc(hidden)]
    pub fn snapshot_usage(&self) -> (usize, usize) {
        self.snapshots.as_ref().map_or((0, 0), |owned| owned.get())
    }
    pub fn stats(&self) -> ByteLexerStats { self.core.cursor.control.stats }

    pub fn finish(mut self) -> Result<Vec<LexicalError>, ByteLexFailure> {
        self.ready()?;
        self.core.cursor.control.poll()?;
        if !self.initialized || !self.core.current_kind.is_eof() || !self.core.cursor.is_eof() {
            return Err(ByteLexFailure::Incomplete);
        }
        Ok(self.core.finish())
    }

    pub(crate) fn finish_for_parser(mut self) -> Result<(Vec<LexicalError>, SourceControl<'src, 'check>), ByteLexFailure> {
        self.core.cursor.control.stage = ResourceStage::Finish;
        self.ready()?;
        self.core.cursor.control.poll()?;
        if !self.initialized || !self.core.current_kind.is_eof() || !self.core.cursor.is_eof() {
            return Err(ByteLexFailure::Incomplete);
        }
        Ok((self.core.errors, SourceControl {
            source: self.core.source,
            control: self.core.cursor.control,
        }))
    }
}

/// Capture full legacy token/flag/value/error observations for bounded fixtures.
/// This probe is deliberately separate from any future byte facade.
#[doc(hidden)]
pub fn legacy_trace(source: &str, mode: Mode) -> (Vec<String>, String) {
    assert!(source.len() <= 32 * 1024, "bounded F1 fixture");
    let mut lexer = Lexer::new(source, mode, 0.into());
    let mut tokens = Vec::new();
    loop {
        assert!(tokens.len() < 200_000, "bounded F1 tokens");
        let kind = lexer.next_token();
        let token = Token::new(kind, lexer.current_range(), lexer.current_flags());
        let value = lexer.take_value();
        tokens.push(format!("{token:?} {value:?}"));
        if kind.is_eof() {
            break;
        }
    }
    (tokens, format!("{:?}", lexer.finish()))
}

#[cfg(test)]
mod resource_tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn work_boundary_overflow_and_replay() {
        let calls = Cell::new(0);
        let observe = |_| calls.set(calls.get() + 1);
        let mut check = || false;
        let mut control: Control<'_> = Control { limits: Some(ByteLexerLimits {
            work: usize::MAX, ..ByteLexerLimits::default()
        }), check: Some(&mut check), stats: ByteLexerStats::default(), terminal: None,
            observe: Some(&observe), first_resource: None, stage: ResourceStage::Lexer };
        control.work(usize::MAX).unwrap();
        assert_eq!(control.work(1), Err(ByteLexFailure::ResourceLimit));
        assert_eq!(control.first_resource.unwrap().cause, ResourceCause::ArithmeticOverflow);
        assert_eq!(control.work(0), Err(ByteLexFailure::ResourceLimit));
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn cancellation_poll_precedes_work_and_observation() {
        let calls = Cell::new(0);
        let observe = |_| calls.set(calls.get() + 1);
        let mut check = || true;
        let mut control: Control<'_> = Control { limits: Some(ByteLexerLimits {
            work: 0, ..ByteLexerLimits::default()
        }), check: Some(&mut check), stats: ByteLexerStats::default(), terminal: None,
            observe: Some(&observe), first_resource: None, stage: ResourceStage::Lexer };
        assert_eq!(control.work(1), Err(ByteLexFailure::Cancelled));
        control.record(ResourceCause::Unclassified);
        assert_eq!(control.poll(), Err(ByteLexFailure::Cancelled));
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn actual_cause_precedes_later_cancellation_without_changing_error() {
        let first = Cell::new(None);
        let observe = |failure| first.set(Some(failure));
        let mut check = || true;
        let mut control: Control<'_> = Control { limits: Some(ByteLexerLimits::default()),
            check: Some(&mut check), stats: ByteLexerStats::default(), terminal: None,
            observe: Some(&observe), first_resource: None, stage: ResourceStage::Parser };
        control.record(ResourceCause::Allocation);
        assert_eq!(control.poll(), Err(ByteLexFailure::Cancelled));
        assert_eq!(first.get(), Some(ResourceFailure { stage: ResourceStage::Parser, cause: ResourceCause::Allocation }));
    }
}
