use ruff_python_ast::{DebugSourceId, DebugSourceRanges, DebugText};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::byte::{ClassFieldConstructionScope, DecoratedDeclarationHandoffScope, FunctionFieldConstructionScope, PlainNameFirstCallConstructionScope};
use crate::byte::{ArgumentConstructionScope, DecoratorConstructionScope, DictionaryItemConstructionScope, IndentedSuiteConstructionScope, InlineSuiteConstructionScope, MatchCaseConstructionScope, ParameterConstructionScope, SequenceLiteralConstructionScope, ParserFailure, ByteParseLimits, ParseGuard, ParserBudget};
use crate::error::LexicalError;
use crate::lexer::byte::{ByteLexFailure, ByteLexer, ByteLexerCheckpoint, ByteViewError, SourceControl};
use crate::lexer::byte::{ResourceCause, ResourceCounter, ResourceFailure};
use crate::lexer::{Lexer, LexerCheckpoint};
use crate::parser::PResult;
use crate::token::{Token, TokenFlags, TokenKind, TokenValue};
use crate::Mode;

/// Closed source bank: the byte lane never manufactures a whole-source `str`.
#[derive(Debug)]
enum TokenSourceBank<'src, 'check> {
    Legacy { lexer: Lexer<'src>, source: &'src str },
    Bytes { lexer: ByteLexer<'src, 'check>, owner: DebugSourceId, budget: ParserBudget },
}

enum LexerBankCheckpoint<'src> {
    Legacy(LexerCheckpoint),
    Bytes(ByteLexerCheckpoint<'src>),
}

impl std::fmt::Debug for LexerBankCheckpoint<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LexerBankCheckpoint")
    }
}

pub(crate) enum FinishedSource<'src, 'check> {
    Legacy,
    Bytes { control: SourceControl<'src, 'check>, owner: DebugSourceId, budget: ParserBudget },
}

/// The requested additional capacity and its conservative cumulative byte charge.
/// Geometric growth avoids one allocator call per token on the bounded byte lane.
fn reservation<T>(values: &Vec<T>, additional: usize) -> Option<(usize, usize)> {
    let needed = values.len().checked_add(additional)?;
    if needed <= values.capacity() { return Some((0, 0)); }
    let capacity = needed.max(values.capacity().checked_mul(2)?).max(8);
    let charge = capacity.checked_sub(values.capacity())?.checked_mul(std::mem::size_of::<T>())?.checked_mul(2)?;
    Some((capacity.checked_sub(values.len())?, charge))
}

impl FinishedSource<'_, '_> {
    pub(crate) fn stats(&self) -> crate::byte::ParserStats {
        match self {
            Self::Legacy => crate::byte::ParserStats::default(),
            Self::Bytes { control, budget, .. } => crate::byte::ParserStats { lexer: control.stats(), ..budget.stats() },
        }
    }

    pub(crate) fn source_work(&mut self, count: usize) -> PResult<()> {
        if let Self::Bytes { control, .. } = self { control.work(count)?; }
        Ok(())
    }

    pub(crate) fn work(&mut self, count: usize) -> PResult<()> {
        if let Self::Bytes { control, budget, .. } = self {
            control.work(count)?;
            if budget.work(count).is_err() { return control.budget_resource_limit(budget).map_err(Into::into); }
        }
        Ok(())
    }

    pub(crate) fn reserve<T>(&mut self, values: &mut Vec<T>, additional: usize) -> PResult<()> {
        if let Self::Bytes { control, budget, .. } = self {
            control.work(0)?;
            let Some((reserve, charge)) = reservation(values, additional) else {
                control.record(ResourceCause::ArithmeticOverflow);
                return control.resource_limit().map_err(Into::into);
            };
            if budget.allocate(charge).is_err() { return control.budget_resource_limit(budget).map_err(Into::into); }
            control.allocate(charge)?;
            if reserve != 0 && values.try_reserve_exact(reserve).is_err() {
                control.record(ResourceCause::Allocation);
                return control.resource_limit().map_err(Into::into);
            }
        }
        Ok(())
    }

    pub(crate) fn diagnostics(&mut self, count: usize) -> PResult<()> {
        if let Self::Bytes { control, budget, .. } = self {
            control.work(0)?;
            if budget.diagnostics(count).is_err() { return control.budget_resource_limit(budget).map_err(Into::into); }
        }
        Ok(())
    }
}

impl<'src, 'check> TokenSourceBank<'src, 'check> {
    fn is_legacy(&self) -> bool { matches!(self, Self::Legacy { .. }) }

    fn work(&mut self, count: usize) -> PResult<()> {
        if let Self::Bytes { lexer, budget, .. } = self {
            lexer.parser_work(count)?;
            if budget.work(count).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
        }
        Ok(())
    }

    fn allocate(&mut self, count: usize) -> PResult<()> {
        if let Self::Bytes { lexer, budget, .. } = self {
            lexer.parser_work(0)?;
            if budget.allocate(count).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
            lexer.parser_allocate(count)?;
        }
        Ok(())
    }

    fn source_work(&mut self, count: usize) -> PResult<()> {
        self.work(1)?;
        if let Self::Bytes { lexer, .. } = self { lexer.parser_work(count)?; }
        Ok(())
    }

    fn resource_limit<T>(&mut self) -> PResult<T> {
        match self {
            Self::Bytes { lexer, budget, .. } => lexer.budget_resource_limit(budget).map_err(Into::into),
            Self::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
        }
    }

    fn reserve<T>(&mut self, values: &mut Vec<T>, additional: usize) -> PResult<()> {
        if !self.is_legacy() {
            let Some((reserve, charge)) = reservation(values, additional) else {
                if let Self::Bytes { lexer, .. } = self { lexer.parser_record(ResourceCause::ArithmeticOverflow); }
                return self.resource_limit();
            };
            if reserve != 0 { self.work(values.len())?; }
            self.allocate(charge)?;
            if reserve != 0 && values.try_reserve_exact(reserve).is_err() {
                if let Self::Bytes { lexer, .. } = self { lexer.parser_record(ResourceCause::Allocation); }
                return self.resource_limit();
            }
        }
        Ok(())
    }

    fn next_token(&mut self) -> PResult<Token> {
        self.work(1)?;
        match self {
            Self::Legacy { lexer, .. } => {
                let kind = lexer.next_token();
                Ok(Token::new(kind, lexer.current_range(), lexer.current_flags()))
            }
            Self::Bytes { lexer, .. } => {
                lexer.next_token()?;
                Ok(lexer.current_token()?)
            }
        }
    }

    fn take_value(&mut self) -> PResult<TokenValue> {
        self.work(1)?;
        match self {
            Self::Legacy { lexer, .. } => Ok(lexer.take_value()),
            Self::Bytes { lexer, .. } => Ok(lexer.take_value_for_parser()?),
        }
    }

    fn current_flags(&self) -> PResult<TokenFlags> {
        match self {
            Self::Legacy { lexer, .. } => Ok(lexer.current_flags()),
            Self::Bytes { lexer, .. } => Ok(lexer.flags_for_parser()?),
        }
    }

    fn checkpoint(&mut self) -> PResult<LexerBankCheckpoint<'src>> {
        self.work(1)?;
        match self {
            Self::Legacy { lexer, .. } => Ok(LexerBankCheckpoint::Legacy(lexer.checkpoint())),
            Self::Bytes { lexer, .. } => Ok(LexerBankCheckpoint::Bytes(lexer.checkpoint()?)),
        }
    }

    fn rewind(&mut self, checkpoint: LexerBankCheckpoint<'src>) -> PResult<()> {
        // Do not call parser_work/ready here: an owned snapshot must be able to
        // restore a source fault. ByteLexer::rewind still polls terminal control.
        match (self, checkpoint) {
            (Self::Legacy { lexer, .. }, LexerBankCheckpoint::Legacy(checkpoint)) => {
                lexer.rewind(checkpoint);
                Ok(())
            }
            (Self::Bytes { lexer, budget, .. }, LexerBankCheckpoint::Bytes(checkpoint)) => {
                lexer.rewind_for_parser(checkpoint)?;
                if budget.work(1).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                Ok(())
            }
            _ => Err(ByteLexFailure::ForeignCheckpoint.into()),
        }
    }

    fn relex(&mut self, start: Option<TextSize>) -> PResult<(bool, Token)> {
        self.work(1)?;
        match self {
            Self::Legacy { lexer, .. } => {
                let changed = lexer.re_lex_logical_token(start);
                Ok((changed, Token::new(lexer.current_kind(), lexer.current_range(), lexer.current_flags())))
            }
            Self::Bytes { lexer, budget, .. } => {
                if budget.relex(false).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                let changed = lexer.re_lex_logical_token(start)?;
                if changed && budget.relex(true).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                Ok((changed, lexer.current_token()?))
            }
        }
    }

    fn source_bytes(&self, range: TextRange) -> PResult<&'src [u8]> {
        let bytes = match self {
            Self::Legacy { source, .. } => source.as_bytes(),
            Self::Bytes { lexer, .. } => lexer.original_bytes(),
        };
        bytes.get(range.start().to_usize()..range.end().to_usize())
            .ok_or(ParserFailure::View { range, error: ByteViewError::InvalidRange })
    }

    fn source_text(&mut self, range: TextRange) -> PResult<&'src str> {
        self.work(1)?;
        match self {
            Self::Legacy { source, .. } => Ok(&source[range]),
            Self::Bytes { lexer, .. } => lexer.source_text(range).map_err(|error| match error {
                ByteViewError::Cancelled => ParserFailure::Input(ByteLexFailure::Cancelled),
                ByteViewError::ResourceLimit => ParserFailure::Input(ByteLexFailure::ResourceLimit),
                ByteViewError::InvalidRange | ByteViewError::InvalidUtf8 => ParserFailure::View { range, error },
            }),
        }
    }

    fn debug_text(&mut self, leading: TextRange, expression: TextRange, trailing: TextRange) -> PResult<DebugText> {
        self.work(1)?;
        match self {
            Self::Legacy { source, .. } => Ok(DebugText::Text {
                leading: source[leading].to_string(),
                trailing: source[trailing].to_string(),
            }),
            Self::Bytes { lexer, owner, .. } => {
                DebugSourceRanges::new(*owner, leading, expression, trailing,
                    TextSize::new(lexer.original_bytes().len() as u32))
                    .map(DebugText::Source)
                    .ok_or(ParserFailure::View { range: trailing, error: ByteViewError::InvalidRange })
            }
        }
    }

    fn finish(self) -> PResult<(Vec<LexicalError>, FinishedSource<'src, 'check>)> {
        match self {
            Self::Legacy { lexer, .. } => Ok((lexer.finish(), FinishedSource::Legacy)),
            Self::Bytes { lexer, owner, budget } => {
                let (errors, control) = lexer.finish_for_parser()?;
                Ok((errors, FinishedSource::Bytes { control, owner, budget }))
            }
        }
    }
}

/// Trivia-retaining stream with a cache established only by successful advance.
#[derive(Debug)]
pub(crate) struct TokenSource<'src, 'check> {
    bank: TokenSourceBank<'src, 'check>,
    current: Token,
    flags: TokenFlags,
    tokens: Vec<Token>,
    future: [Option<FutureToken<'src>>; 2],
    history: Vec<TokenEvent>,
    version: usize,
    leases: Option<std::rc::Rc<std::cell::Cell<usize>>>,
    depth_observe: Option<crate::byte::DepthObserver<'check>>,
}

#[derive(Debug)]
struct FutureToken<'src> {
    token: Token,
    trivia: Vec<Token>,
    // Reuse the fully owned lexer representation rather than reconstructing
    // state from offsets: it includes indentation, f-strings, one-shot values
    // and diagnostics. Only two futures survive; snapshot copying is charged
    // cumulatively and the practical lease bounds their owned snapshot storage.
    // The bank itself always remains at the parser-visible current token.
    state: LexerBankCheckpoint<'src>,
}

#[derive(Clone, Copy, Debug)]
enum TokenMutation { Append(Token), Remove(Token) }

#[derive(Clone, Copy, Debug)]
struct TokenEvent { parent: usize, depth: usize, mutation: TokenMutation }

struct HistoryLease(std::rc::Rc<std::cell::Cell<usize>>);

impl Drop for HistoryLease {
    fn drop(&mut self) { self.0.set(self.0.get() - 1); }
}

impl<'src, 'check> TokenSource<'src, 'check> {
    fn from_bank(mut bank: TokenSourceBank<'src, 'check>) -> PResult<Self> {
        let mut tokens = Vec::new();
        let current = loop {
            let token = bank.next_token()?;
            if !token.kind().is_trivia() { break token; }
            bank.reserve(&mut tokens, 1)?;
            tokens.push(token);
        };
        let flags = bank.current_flags()?;
        let leases = if bank.is_legacy() { None } else {
            bank.allocate(64)?;
            Some(std::rc::Rc::new(std::cell::Cell::new(0)))
        };
        Ok(Self { bank, current, flags, tokens, future: [None, None], history: Vec::new(), version: 0, leases, depth_observe: None })
    }

    pub(crate) fn from_source(source: &'src str, mode: Mode, start_offset: TextSize) -> PResult<Self> {
        Self::from_bank(TokenSourceBank::Legacy { lexer: Lexer::new(source, mode, start_offset), source })
    }

    pub(crate) fn from_bytes(source: &'src [u8], mode: Mode, limits: ByteParseLimits,
        check: &'check mut dyn FnMut() -> bool) -> PResult<Self> {
        Self::from_bytes_observed(source, mode, limits, check, None)
    }

    pub(crate) fn from_bytes_observed(source: &'src [u8], mode: Mode, limits: ByteParseLimits,
        check: &'check mut dyn FnMut() -> bool,
        observe: Option<&'check dyn Fn(ResourceFailure)>) -> PResult<Self> {
        Self::from_bytes_profiled(source, mode, limits, check, observe, None)
    }

    pub(crate) fn from_bytes_profiled(source: &'src [u8], mode: Mode, limits: ByteParseLimits,
        check: &'check mut dyn FnMut() -> bool,
        observe: Option<&'check dyn Fn(ResourceFailure)>,
        depth_observe: Option<&'check dyn Fn(crate::byte::DepthFailure)>) -> PResult<Self> {
        let owner = DebugSourceId::fresh().ok_or(ParserFailure::SourceIdExhausted)?;
        let mut lexer = ByteLexer::new_observed(source, mode, limits.lexer, check, observe)?;
        // Precharge the small shared quota owner before allocating its Rc.
        if limits.parser_working < 512 {
            lexer.parser_record(ResourceCause::Quota { counter: ResourceCounter::ParserBytes,
                used: 0, requested: 512, limit: limits.parser_working });
            return lexer.parser_resource_limit().map_err(Into::into);
        }
        lexer.parser_allocate(512)?;
        let budget = ParserBudget::new(limits);
        if budget.allocate(512).is_err() { return lexer.budget_resource_limit(&budget).map_err(Into::into); }
        let mut tokens = Self::from_bank(TokenSourceBank::Bytes { lexer, owner, budget })?;
        tokens.depth_observe = depth_observe.map(crate::byte::DepthObserver);
        Ok(tokens)
    }

    pub(crate) fn is_legacy(&self) -> bool { self.bank.is_legacy() }
    pub(crate) fn stats(&self) -> crate::byte::ParserStats {
        match &self.bank {
            TokenSourceBank::Legacy { .. } => crate::byte::ParserStats::default(),
            TokenSourceBank::Bytes { lexer, budget, .. } => crate::byte::ParserStats { lexer: lexer.stats(), ..budget.stats() },
        }
    }
    pub(crate) fn reuse_lookahead(&self) -> bool {
        matches!(&self.bank, TokenSourceBank::Bytes { lexer, .. } if lexer.reuse_lookahead())
    }

    fn observe(&self, event: crate::byte::StreamEvent) -> PResult<()> {
        if let TokenSourceBank::Bytes { budget, .. } = &self.bank { budget.stream_event(event)?; }
        Ok(())
    }

    // Versions are indices in a flat arena, not an Rc chain. Checkpoints on
    // divergent branches keep their ancestors alive without recursive destruction.
    fn journal(&mut self, mutation: TokenMutation) -> PResult<()> {
        if self.leases.as_ref().is_none_or(|leases| leases.get() == 0) {
            self.history.clear();
            self.version = 0;
            return Ok(());
        }
        self.bank.work(1)?;
        self.bank.reserve(&mut self.history, 1)?;
        let depth = self.depth(self.version) + 1;
        self.history.push(TokenEvent { parent: self.version, depth, mutation });
        self.version = self.history.len();
        self.observe(crate::byte::StreamEvent::History)?;
        Ok(())
    }

    fn depth(&self, version: usize) -> usize {
        if version == 0 { 0 } else { self.history[version - 1].depth }
    }

    fn retain(&mut self, token: Token) -> PResult<()> {
        self.bank.reserve(&mut self.tokens, 1)?;
        self.journal(TokenMutation::Append(token))?;
        self.tokens.push(token);
        Ok(())
    }

    fn restore_mutation(&mut self, mutation: TokenMutation, undo: bool) -> PResult<()> {
        self.bank.work(1)?;
        match (mutation, undo) {
            (TokenMutation::Append(token), false) | (TokenMutation::Remove(token), true) => {
                self.bank.reserve(&mut self.tokens, 1)?;
                self.tokens.push(token);
            }
            (TokenMutation::Append(_), true) | (TokenMutation::Remove(_), false) => { self.tokens.pop(); }
        }
        self.observe(crate::byte::StreamEvent::Restore)
    }

    fn restore_version(&mut self, target: usize) -> PResult<()> {
        let mut current = self.version;
        let mut other = target;
        let mut replay = Vec::new();
        while current != other {
            self.bank.work(1)?;
            if self.depth(current) >= self.depth(other) {
                let event = self.history[current - 1];
                self.restore_mutation(event.mutation, true)?;
                current = event.parent;
            } else {
                self.bank.work(1)?;
                self.bank.reserve(&mut replay, 1)?;
                replay.push(other);
                other = self.history[other - 1].parent;
            }
        }
        for version in replay.into_iter().rev() {
            let event = self.history[version - 1];
            self.restore_mutation(event.mutation, false)?;
        }
        self.version = target;
        Ok(())
    }
    pub(crate) fn copy_retained_tokens(&mut self) -> PResult<Vec<Token>> {
        let mut copy = Vec::new();
        self.bank.reserve(&mut copy, self.tokens.len())?;
        for chunk in self.tokens.chunks(256) {
            self.bank.work(chunk.len())?;
            copy.extend_from_slice(chunk);
        }
        Ok(copy)
    }
    pub(crate) fn current_kind(&self) -> TokenKind { self.current.kind() }
    pub(crate) fn current_range(&self) -> TextRange { self.current.range() }
    pub(crate) fn current_flags(&self) -> TokenFlags { self.flags }
    pub(crate) fn take_value(&mut self) -> PResult<TokenValue> { self.bank.take_value() }
    pub(crate) fn work(&mut self, count: usize) -> PResult<()> { self.bank.work(count) }
    pub(crate) fn source_work(&mut self, count: usize) -> PResult<()> { self.bank.source_work(count) }
    pub(crate) fn allocate(&mut self, count: usize) -> PResult<()> { self.bank.allocate(count) }
    pub(crate) fn reserve<T>(&mut self, values: &mut Vec<T>, additional: usize) -> PResult<()> {
        self.bank.reserve(values, additional)
    }
    pub(crate) fn source_bytes(&self, range: TextRange) -> PResult<&'src [u8]> { self.bank.source_bytes(range) }
    pub(crate) fn source_text(&mut self, range: TextRange) -> PResult<&'src str> { self.bank.source_text(range) }
    pub(crate) fn debug_text(&mut self, leading: TextRange, expression: TextRange, trailing: TextRange) -> PResult<DebugText> {
        self.bank.debug_text(leading, expression, trailing)
    }

    pub(crate) fn begin_parse(&mut self) -> PResult<()> {
        self.work(0)?;
        if let TokenSourceBank::Bytes { budget, .. } = &self.bank {
            if budget.begin_parse().is_err() { return self.bank.resource_limit(); }
        }
        Ok(())
    }

    pub(crate) fn finish_top_level_statement(&mut self) -> PResult<()> {
        self.work(0)?;
        if let TokenSourceBank::Bytes { budget, .. } = &self.bank {
            if budget.finish_top_level_statement().is_err() { return self.bank.resource_limit(); }
        }
        Ok(())
    }

    pub(crate) fn begin_argument_construction(&mut self) -> PResult<Option<ArgumentConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_argument_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn next_argument_construction(&mut self, scope: &mut ArgumentConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_argument(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_argument_construction(&mut self, scope: &mut ArgumentConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_parameter_construction(&mut self) -> PResult<Option<ParameterConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_parameter_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn next_parameter_construction(&mut self, scope: &mut ParameterConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_parameter(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_parameter_construction(&mut self, scope: &mut ParameterConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_decorator_construction(&mut self) -> PResult<Option<DecoratorConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_decorator_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn next_decorator_construction(&mut self, scope: &mut DecoratorConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_decorator(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_decorator_construction(&mut self, scope: &mut DecoratorConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_sequence_literal(&mut self) -> PResult<Option<SequenceLiteralConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_sequence_literal() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn next_sequence_literal(&mut self, scope: &mut SequenceLiteralConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_sequence_literal(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_sequence_literal(&mut self, scope: &mut SequenceLiteralConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_indented_suite_construction(&mut self) -> PResult<Option<IndentedSuiteConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_indented_suite_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn next_indented_suite_construction(&mut self, scope: &mut IndentedSuiteConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_statement(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_indented_suite_construction(&mut self, scope: &mut IndentedSuiteConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_inline_suite_construction(&mut self) -> PResult<Option<InlineSuiteConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_inline_suite_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn next_inline_suite_construction(&mut self, scope: &mut InlineSuiteConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_statement(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_inline_suite_construction(&mut self, scope: &mut InlineSuiteConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_match_case_construction(&mut self) -> PResult<Option<MatchCaseConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_match_case_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn next_match_case_construction(&mut self, scope: &mut MatchCaseConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_match_case(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_match_case_construction(&mut self, scope: &mut MatchCaseConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_dictionary_item_construction(&mut self) -> PResult<Option<DictionaryItemConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_dictionary_item_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn begin_import_aliases(&mut self) -> PResult<Option<crate::byte::ImportAliasConstructionScope>> {
        if !self.reuse_lookahead() { return Ok(None); }
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_import_aliases() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn begin_practical_construction(&mut self, kind: crate::byte::PracticalRegion)
        -> PResult<Option<crate::byte::PracticalConstructionScope>> {
        if !self.reuse_lookahead() { return Ok(None); }
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_practical_construction(kind) {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn capture_adoption(&mut self) -> PResult<Option<crate::byte::AdoptionScope>> {
        if !self.reuse_lookahead() { return Ok(None); }
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.capture_adoption() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    fn adoption_operation(&mut self, scope: &mut Option<crate::byte::AdoptionScope>,
        operation: impl FnOnce(&mut crate::byte::AdoptionScope, &ParserBudget) -> PResult<()>) -> PResult<()> {
        let Some(scope) = scope else { return Ok(()); };
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if operation(scope, budget).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                Ok(())
            }
        }
    }

    pub(crate) fn complete_adoption_lhs(&mut self, scope: &mut Option<crate::byte::AdoptionScope>) -> PResult<()> {
        self.adoption_operation(scope, crate::byte::AdoptionScope::complete_lhs)
    }
    pub(crate) fn pay_adoption_guard(&mut self, scope: &mut Option<crate::byte::AdoptionScope>, guard: &mut ParseGuard) -> PResult<()> {
        if scope.is_none() { return Ok(()); }
        self.adoption_operation(scope, |scope, budget| scope.pay(budget, std::mem::take(guard)))
    }
    pub(crate) fn begin_adoption_child(&mut self, scope: &mut Option<crate::byte::AdoptionScope>) -> PResult<()> {
        self.adoption_operation(scope, crate::byte::AdoptionScope::begin_child)
    }
    pub(crate) fn join_adoption_child(&mut self, scope: &mut Option<crate::byte::AdoptionScope>) -> PResult<()> {
        self.adoption_operation(scope, crate::byte::AdoptionScope::join)
    }
    pub(crate) fn finish_adoption(&mut self, scope: &mut Option<crate::byte::AdoptionScope>) -> PResult<()> {
        self.adoption_operation(scope, crate::byte::AdoptionScope::finish)
    }

    pub(crate) fn next_practical_child(&mut self, scope: &mut Option<crate::byte::PracticalConstructionScope>) -> PResult<()> {
        let Some(scope) = scope else { return Ok(()); };
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.next(budget).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_practical_construction(&mut self, scope: &mut Option<crate::byte::PracticalConstructionScope>) -> PResult<()> {
        let Some(scope) = scope else { return Ok(()); };
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                Ok(())
            }
        }
    }

    pub(crate) fn next_import_alias(&mut self, scope: &mut crate::byte::ImportAliasConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.next_alias(budget).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_import_aliases(&mut self, scope: &mut crate::byte::ImportAliasConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() { return lexer.budget_resource_limit(budget).map_err(Into::into); }
                Ok(())
            }
        }
    }

    pub(crate) fn next_dictionary_item_construction(&mut self, scope: &mut DictionaryItemConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                // Source cancellation and sticky budget failure precede any decrease.
                lexer.parser_work(0)?;
                if scope.next_dictionary_item(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_dictionary_item_construction(&mut self, scope: &mut DictionaryItemConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_decorated_declaration_handoff(&mut self) -> PResult<Option<DecoratedDeclarationHandoffScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_decorated_declaration_handoff() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn transition_to_function(&mut self, scope: &mut DecoratedDeclarationHandoffScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.transition_to_function(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn transition_to_class(&mut self, scope: &mut DecoratedDeclarationHandoffScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.transition_to_class(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_decorated_declaration_handoff(&mut self, scope: &mut DecoratedDeclarationHandoffScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_function_field_construction(&mut self) -> PResult<Option<FunctionFieldConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_function_field_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn begin_function_parameters(&mut self, scope: &mut FunctionFieldConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.begin_parameters(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_function_return(&mut self, scope: &mut FunctionFieldConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.begin_return(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_function_body(&mut self, scope: &mut FunctionFieldConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.begin_body(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_function_field_construction(&mut self, scope: &mut FunctionFieldConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_class_field_construction(&mut self) -> PResult<Option<ClassFieldConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_class_field_construction() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn begin_class_arguments(&mut self, scope: &mut ClassFieldConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.begin_arguments(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_class_body(&mut self, scope: &mut ClassFieldConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.begin_body(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn finish_class_field_construction(&mut self, scope: &mut ClassFieldConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn begin_plain_name_first_call(&mut self) -> PResult<Option<PlainNameFirstCallConstructionScope>> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Ok(None),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                match budget.begin_plain_name_first_call() {
                    Ok(scope) => Ok(Some(scope)),
                    Err(_) => lexer.budget_resource_limit(budget).map_err(Into::into),
                }
            }
        }
    }

    pub(crate) fn plain_name_begin_first_call(&mut self, scope: &mut PlainNameFirstCallConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.begin_first_call(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn plain_name_finish_without_call(&mut self, scope: &mut PlainNameFirstCallConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish_without_call(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    pub(crate) fn plain_name_finish_first_call(&mut self, scope: &mut PlainNameFirstCallConstructionScope) -> PResult<()> {
        match &mut self.bank {
            TokenSourceBank::Legacy { .. } => Err(ByteLexFailure::InvalidState.into()),
            TokenSourceBank::Bytes { lexer, budget, .. } => {
                lexer.parser_work(0)?;
                if scope.finish_first_call(budget).is_err() {
                    return lexer.budget_resource_limit(budget).map_err(Into::into);
                }
                Ok(())
            }
        }
    }

    #[track_caller]
    pub(crate) fn enter_parse(&mut self) -> PResult<ParseGuard> {
        self.work(1)?;
        self.bank.allocate(512)?;
        match &self.bank {
            TokenSourceBank::Legacy { .. } => Ok(ParseGuard::default()),
            TokenSourceBank::Bytes { budget, .. } => match budget.enter() {
                Ok(guard) => Ok(guard),
                Err(_) => {
                    if let Some(observe) = self.depth_observe {
                        if let Some(failure) = budget.depth_failure(self.current.range(), self.current.kind(), std::panic::Location::caller()) {
                            (observe.0)(failure);
                        }
                    }
                    self.bank.resource_limit()
                }
            },
        }
    }

    pub(crate) fn diagnostic(&mut self) -> PResult<()> {
        self.work(1)?;
        if let TokenSourceBank::Bytes { budget, .. } = &self.bank {
            if budget.diagnostics(1).is_err() { return self.bank.resource_limit(); }
        }
        Ok(())
    }

    pub(crate) fn re_lex_logical_token(&mut self) -> PResult<()> {
        self.future = [None, None];
        let mut start = None;
        for index in (0..self.tokens.len()).rev() {
            self.work(1)?;
            let token = self.tokens[index];
            match token.kind() {
                TokenKind::NonLogicalNewline => start = Some(token.start()),
                TokenKind::Comment => continue,
                _ => break,
            }
        }
        let (changed, current) = self.bank.relex(start)?;
        self.flags = self.bank.current_flags()?;
        self.current = current;
        if changed {
            while self.tokens.last().is_some_and(|last| last.start() >= current.start()) {
                self.work(1)?;
                let token = *self.tokens.last().unwrap();
                self.journal(TokenMutation::Remove(token))?;
                self.tokens.pop();
            }
        }
        Ok(())
    }

    pub(crate) fn peek(&mut self) -> PResult<TokenKind> {
        if self.reuse_lookahead() {
            self.fill_future(1)?;
            return Ok(self.future[0].as_ref().unwrap().token.kind());
        }
        let checkpoint = self.bank.checkpoint()?;
        let result = self.next_non_trivia_token();
        let restored = self.bank.rewind(checkpoint);
        // Restoration can clear a source fault, but it must not erase the error
        // observed by this peek. Terminal control errors always survive rewind.
        restored?;
        result.map(|token| token.kind())
    }

    pub(crate) fn peek2(&mut self) -> PResult<(TokenKind, TokenKind)> {
        if self.reuse_lookahead() {
            self.fill_future(2)?;
            return Ok((self.future[0].as_ref().unwrap().token.kind(), self.future[1].as_ref().unwrap().token.kind()));
        }
        let checkpoint = self.bank.checkpoint()?;
        let result = (|| {
            let first = self.next_non_trivia_token()?;
            let second = self.next_non_trivia_token()?;
            Ok((first.kind(), second.kind()))
        })();
        let restored = self.bank.rewind(checkpoint);
        restored?;
        result
    }

    pub(crate) fn bump(&mut self, kind: TokenKind) -> PResult<()> {
        self.bank.work(0)?;
        self.retain(Token::new(kind, self.current_range(), self.current_flags()))?;
        if let Some(future) = self.future[0].take() {
            self.bank.rewind(future.state)?;
            for token in future.trivia { self.bank.work(1)?; self.retain(token)?; }
            self.current = future.token;
            self.flags = self.bank.current_flags()?;
            self.future[0] = self.future[1].take();
            return Ok(());
        }
        loop {
            let token = self.bank.next_token()?;
            if token.kind().is_trivia() {
                self.retain(token)?;
            } else {
                self.flags = self.bank.current_flags()?;
                self.current = token;
                return Ok(());
            }
        }
    }

    fn next_non_trivia_token(&mut self) -> PResult<Token> {
        loop {
            let token = self.bank.next_token()?;
            if !token.kind().is_trivia() { return Ok(token); }
        }
    }

    fn fill_future(&mut self, count: usize) -> PResult<()> {
        self.bank.work(1)?; // Includes cache-hit cancellation/sticky-failure polling.
        if self.future[count - 1].is_some() {
            self.observe(crate::byte::StreamEvent::CacheHit)?;
            return Ok(());
        }
        let saved = self.bank.checkpoint()?;
        let result = (|| {
            let start = if let Some(mut first) = self.future[0].take() {
                self.bank.rewind(first.state)?;
                first.state = self.bank.checkpoint()?;
                self.future[0] = Some(first);
                1
            } else { 0 };
            for index in start..count {
                let mut trivia = Vec::new();
                let token = loop {
                    let token = self.bank.next_token()?;
                    if !token.kind().is_trivia() { break token; }
                    self.bank.work(1)?;
                    self.bank.reserve(&mut trivia, 1)?;
                    trivia.push(token);
                };
                let state = self.bank.checkpoint()?;
                self.future[index] = Some(FutureToken { token, trivia, state });
            }
            Ok(())
        })();
        let restored = self.bank.rewind(saved);
        if result.is_err() { self.future = [None, None]; }
        restored?;
        result
    }

    pub(crate) fn checkpoint(&mut self) -> PResult<TokenSourceCheckpoint<'src>> {
        self.future = [None, None];
        let lexer = self.bank.checkpoint()?;
        let history = if let Some(leases) = &self.leases {
            if leases.get() == 0 {
                self.history.clear();
                self.version = 0;
            }
            leases.set(leases.get() + 1);
            Some(HistoryLease(leases.clone()))
        } else { None };
        Ok(TokenSourceCheckpoint { lexer, current: self.current, flags: self.flags,
            tokens_position: self.tokens.len(), version: self.version, history })
    }

    pub(crate) fn rewind(&mut self, checkpoint: TokenSourceCheckpoint<'src>) -> PResult<()> {
        self.future = [None, None];
        self.bank.rewind(checkpoint.lexer)?;
        if checkpoint.history.is_some() { self.restore_version(checkpoint.version)?; }
        self.current = checkpoint.current;
        self.flags = checkpoint.flags;
        if checkpoint.history.is_none() {
            self.tokens.truncate(checkpoint.tokens_position);
        }
        Ok(())
    }

    pub(crate) fn in_range(&mut self, range: TextRange) -> PResult<&[Token]> {
        self.work(self.tokens.len().saturating_mul(2))?;
        let start = self.tokens.iter().rposition(|tok| tok.start() == range.start());
        let end = self.tokens.iter().rposition(|tok| tok.end() == range.end());
        let (Some(start), Some(end)) = (start, end) else { return Ok(&self.tokens); };
        Ok(&self.tokens[start..=end])
    }

    pub(crate) fn finish(mut self) -> PResult<(Vec<Token>, Vec<LexicalError>, FinishedSource<'src, 'check>)> {
        self.future = [None, None];
        if self.current_kind() != TokenKind::EndOfFile { return Err(ByteLexFailure::Incomplete.into()); }
        if let Some(last) = self.tokens.pop() {
            if last.kind() != TokenKind::EndOfFile { return Err(ByteLexFailure::InvalidState.into()); }
        }
        let (errors, finished) = self.bank.finish()?;
        Ok((self.tokens, errors, finished))
    }
}

pub(crate) struct TokenSourceCheckpoint<'src> {
    lexer: LexerBankCheckpoint<'src>,
    current: Token,
    flags: TokenFlags,
    tokens_position: usize,
    version: usize,
    history: Option<HistoryLease>,
}
