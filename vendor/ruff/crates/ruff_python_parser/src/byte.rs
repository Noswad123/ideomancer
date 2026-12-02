// SPDX-License-Identifier: MIT
//! Experimental raw-byte Module parser. This is not an engine backend or a
//! CPython exception, encoding, type-comment, hard-time or RSS certificate.
//! Parser entry charges conservatively bound node construction; exact boxed AST
//! allocations and allocator residency are not measured. Recursive grammar and
//! reduction chains must both respect the parser depth envelope.

use std::cell::Cell;
use std::rc::Rc;

use ruff_python_ast::{self as ast, ModModule};
use ruff_text_size::{TextRange, TextSize};

use crate::lexer::byte::{ByteLexFailure, ByteLexerLimits, ByteLexerStats, ByteViewError, SourceControl};
use crate::lexer::byte::{ResourceCause, ResourceCounter, ResourceFailure};
use crate::parser::{PResult, Parser};
use crate::token_source::FinishedSource;
use crate::{Mode, ParseError, ParseOptions, Parsed, Tokens, UnsupportedSyntaxError};

/// Bounded token-state evidence only; this never creates or exposes an AST.
#[doc(hidden)]
#[derive(Debug)]
pub struct TokenCheckpointObservation {
    pub before: Vec<crate::Token>,
    pub relexed: Vec<crate::Token>,
    pub restored: Vec<crate::Token>,
    pub before_current: crate::Token,
    pub restored_current: crate::Token,
}

/// Exercise actual recovery re-lex and checkpoint restoration on a caller's
/// bounded synthetic stream. Storage and work use the same byte-provider ledger.
#[doc(hidden)]
pub fn token_checkpoint_observation(
    source: &[u8], bumps: usize, limits: ByteParseLimits, check: &mut dyn FnMut() -> bool,
) -> Result<TokenCheckpointObservation, ByteParseFailure> {
    token_checkpoint_observation_inner(source, bumps, limits, check).map_err(Into::into)
}

fn token_checkpoint_observation_inner(
    source: &[u8], bumps: usize, limits: ByteParseLimits, check: &mut dyn FnMut() -> bool,
) -> PResult<TokenCheckpointObservation> {
    let mut stream = crate::token_source::TokenSource::from_bytes(source, Mode::Module, limits, check)?;
    for _ in 0..bumps {
        let kind = stream.current_kind();
        if kind.is_eof() { return Err(ByteLexFailure::Incomplete.into()); }
        stream.bump(kind)?;
    }
    let before = stream.copy_retained_tokens()?;
    let before_current = crate::Token::new(stream.current_kind(), stream.current_range(), stream.current_flags());
    let checkpoint = stream.checkpoint()?;
    stream.re_lex_logical_token()?;
    let relexed = stream.copy_retained_tokens()?;
    stream.rewind(checkpoint)?;
    let restored = stream.copy_retained_tokens()?;
    let restored_current = crate::Token::new(stream.current_kind(), stream.current_range(), stream.current_flags());
    Ok(TokenCheckpointObservation { before, relexed, restored, before_current, restored_current })
}

#[derive(Clone, Copy, Debug)]
pub struct ByteParseLimits {
    pub lexer: ByteLexerLimits,
    pub parser_work: usize,
    /// Active grammar/reduction depth AND conservative construction-path entries.
    /// Only seven audited whole-item families (call arguments, function/lambda
    /// parameters, decorators, plain list/tuple/set expression continuations,
    /// statement suites in indented and inline forms, whole match cases,
    /// plain dictionary-display item continuations)
    /// fork from a shared baseline and join their maximum;
    /// Fixed-phase function and class scopes also separate whole declaration fields
    /// and prospectively captured decorators once the declaration kind is known;
    /// invalid decorator recovery only joins conservatively, without resetting.
    /// A separate plain-Name first-call scope captures the charged LHS prefix,
    /// separates only a valid unparenthesized Name from its immediate first call,
    /// and joins before any later postfix adoption. Grouped, dotted, subscripted,
    /// recovered-keyword and non-Name soft-keyword callees do not reset.
    /// These seven whole-item families, Name-call scope and function/class fields
    /// are ten conceptual families; type-parameter internal width is not separated.
    /// Other regions accumulate per top-level statement, including other headers,
    /// branches and speculative alternatives
    /// within an item. During a fork the retained-path bound is the maximum of
    /// current entries and all active scopes' saved maxima, not current alone.
    /// Sequence baselines conservatively keep every already-parsed first-child
    /// charge; they do not recover a minimal height. Independent flat siblings
    /// join by maximum before further composition, so the existing inductive
    /// four-wrappers-per-entry envelope remains `4 * parser_depth + 1`.
    /// Suite baselines retain enclosing headers/defaults/decorators and prior
    /// branch maxima; whole statements are independent flat Vec children.
    /// Match-case baselines retain the full subject/match-body/enclosing prefix;
    /// each independent Vec child includes its entire pattern, guard and body.
    /// Dictionary baselines retain the full first item and enclosing path;
    /// each fresh DictItem keeps its whole key/value or unpack value charged.
    /// This retains the conditional wrapper bound, not a new full-AST height
    /// proof, measured AST height or hard stack bound.
    pub parser_depth: usize,
    pub parser_diagnostics: usize,
    /// Conservative cumulative charges, not live AST residency.
    pub parser_working: usize,
}

impl Default for ByteParseLimits {
    fn default() -> Self {
        Self {
            lexer: ByteLexerLimits::default(),
            parser_work: 200_000,
            parser_depth: 256,
            parser_diagnostics: 4096,
            parser_working: 32 * 1024 * 1024,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ByteParseFailure {
    Input(ByteLexFailure),
    View { range: TextRange, error: ByteViewError },
    Rejected { errors: Vec<ParseError>, unsupported: Vec<UnsupportedSyntaxError>, stats: ParserStats },
    UnsupportedMode,
    SourceIdExhausted,
}

/// Keep the recursive grammar's error carrier small. Diagnostic arrays and the
/// final statistics report exist only at the outer checked boundary; propagating
/// that large variant through every grammar frame regresses the legacy stack.
#[derive(Debug)]
pub(crate) enum ParserFailure {
    Input(ByteLexFailure),
    View { range: TextRange, error: ByteViewError },
    SourceIdExhausted,
}

impl From<ByteLexFailure> for ParserFailure {
    fn from(error: ByteLexFailure) -> Self { Self::Input(error) }
}

impl From<ParserFailure> for ByteParseFailure {
    fn from(error: ParserFailure) -> Self {
        match error {
            ParserFailure::Input(error) => Self::Input(error),
            ParserFailure::View { range, error } => Self::View { range, error },
            ParserFailure::SourceIdExhausted => Self::SourceIdExhausted,
        }
    }
}

impl From<ByteLexFailure> for ByteParseFailure {
    fn from(error: ByteLexFailure) -> Self { Self::Input(error) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteSourceError {
    ForeignOwner,
    InvalidRange,
    InvalidUtf8,
    ResourceLimit,
    Cancelled,
}

impl From<ByteViewError> for ByteSourceError {
    fn from(error: ByteViewError) -> Self {
        match error {
            ByteViewError::InvalidRange => Self::InvalidRange,
            ByteViewError::InvalidUtf8 => Self::InvalidUtf8,
            ByteViewError::ResourceLimit => Self::ResourceLimit,
            ByteViewError::Cancelled => Self::Cancelled,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteLocation {
    /// One-based logical line; CRLF counts as one newline.
    pub line: usize,
    /// Zero-based UTF-8 byte column, excluding an initial BOM on line one.
    pub column: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct DebugByteParts<'src> {
    pub leading: &'src [u8],
    pub expression: &'src [u8],
    pub trailing: &'src [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParserStats {
    pub parse_invocations: usize,
    pub parser_work: usize,
    pub parser_depth_peak: usize,
    pub construction_entries_peak: usize,
    pub parser_diagnostics: usize,
    pub parser_working: usize,
    pub relex_requests: usize,
    pub relex_applied: usize,
    pub lexer: ByteLexerStats,
}

#[derive(Clone, Copy, Debug, Default)]
struct BudgetState {
    stats: ParserStats,
    depth: usize,
    construction_entries: usize,
    sibling_scope_next: usize,
    sibling_scope_top: usize,
    failed: bool,
    first_resource: Option<ResourceCause>,
}

#[derive(Debug)]
struct Budget {
    limits: ByteParseLimits,
    state: Cell<BudgetState>,
}

// The fixed owner precharge includes the Rc strong/weak counters. Per-item
// scopes only clone that owner and keep fixed-size bookkeeping on the stack.
const _: () = assert!(std::mem::size_of::<Budget>() + 2 * std::mem::size_of::<usize>() <= 512);

#[derive(Clone, Debug)]
pub(crate) struct ParserBudget(Rc<Budget>);

impl ParserBudget {
    pub(crate) fn new(limits: ByteParseLimits) -> Self {
        Self(Rc::new(Budget { limits, state: Cell::new(BudgetState::default()) }))
    }

    fn update(&self, update: impl FnOnce(&mut BudgetState, ByteParseLimits) -> Option<()>) -> PResult<()> {
        self.update_cause(|state, limits| update(state, limits).ok_or(ResourceCause::Invariant))
    }

    fn update_cause(&self, update: impl FnOnce(&mut BudgetState, ByteParseLimits) -> Result<(), ResourceCause>) -> PResult<()> {
        let mut state = self.0.state.get();
        if state.failed { return Err(ByteLexFailure::ResourceLimit.into()); }
        if let Err(cause) = update(&mut state, self.0.limits) {
            state.failed = true;
            if state.first_resource.is_none() { state.first_resource = Some(cause); }
            self.0.state.set(state);
            return Err(ByteLexFailure::ResourceLimit.into());
        }
        self.0.state.set(state);
        Ok(())
    }

    pub(crate) fn work(&self, count: usize) -> PResult<()> {
        self.update_cause(|state, limits| {
            let next = state.stats.parser_work.checked_add(count).ok_or(ResourceCause::ArithmeticOverflow)?;
            if next > limits.parser_work { return Err(ResourceCause::Quota {
                counter: ResourceCounter::ParserWork, used: state.stats.parser_work, requested: count, limit: limits.parser_work }); }
            state.stats.parser_work = next;
            Ok(())
        })
    }

    pub(crate) fn allocate(&self, count: usize) -> PResult<()> {
        self.update_cause(|state, limits| {
            let next = state.stats.parser_working.checked_add(count).ok_or(ResourceCause::ArithmeticOverflow)?;
            if next > limits.parser_working { return Err(ResourceCause::Quota {
                counter: ResourceCounter::ParserBytes, used: state.stats.parser_working, requested: count, limit: limits.parser_working }); }
            state.stats.parser_working = next;
            Ok(())
        })
    }

    pub(crate) fn diagnostics(&self, count: usize) -> PResult<()> {
        self.update_cause(|state, limits| {
            let next = state.stats.parser_diagnostics.checked_add(count).ok_or(ResourceCause::ArithmeticOverflow)?;
            if next > limits.parser_diagnostics { return Err(ResourceCause::Quota {
                counter: ResourceCounter::ParserDiagnostics, used: state.stats.parser_diagnostics, requested: count, limit: limits.parser_diagnostics }); }
            state.stats.parser_diagnostics = next;
            Ok(())
        })
    }

    pub(crate) fn begin_parse(&self) -> PResult<()> {
        self.update_cause(|state, _| {
            state.stats.parse_invocations = state.stats.parse_invocations.checked_add(1).ok_or(ResourceCause::ArithmeticOverflow)?;
            Ok(())
        })
    }

    pub(crate) fn relex(&self, applied: bool) -> PResult<()> {
        self.update_cause(|state, _| {
            let counter = if applied { &mut state.stats.relex_applied } else { &mut state.stats.relex_requests };
            *counter = counter.checked_add(1).ok_or(ResourceCause::ArithmeticOverflow)?;
            Ok(())
        })
    }

    pub(crate) fn enter(&self) -> PResult<ParseGuard> {
        self.update_cause(|state, limits| {
            let depth = state.depth.checked_add(1).ok_or(ResourceCause::ArithmeticOverflow)?;
            let construction_entries = state.construction_entries.checked_add(1).ok_or(ResourceCause::ArithmeticOverflow)?;
            if depth > limits.parser_depth { return Err(ResourceCause::Quota {
                counter: ResourceCounter::ParserDepth, used: state.depth, requested: 1, limit: limits.parser_depth }); }
            if construction_entries > limits.parser_depth { return Err(ResourceCause::Quota {
                counter: ResourceCounter::ConstructionDepth, used: state.construction_entries, requested: 1, limit: limits.parser_depth }); }
            state.depth = depth;
            state.construction_entries = construction_entries;
            state.stats.parser_depth_peak = state.stats.parser_depth_peak.max(depth);
            state.stats.construction_entries_peak = state.stats.construction_entries_peak.max(construction_entries);
            Ok(())
        })?;
        Ok(ParseGuard { budget: Some(self.clone()), entries: 1 })
    }

    pub(crate) fn begin_argument_construction(&self) -> PResult<ArgumentConstructionScope> {
        Ok(ArgumentConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_parameter_construction(&self) -> PResult<ParameterConstructionScope> {
        Ok(ParameterConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_decorator_construction(&self) -> PResult<DecoratorConstructionScope> {
        Ok(DecoratorConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_sequence_literal(&self) -> PResult<SequenceLiteralConstructionScope> {
        Ok(SequenceLiteralConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_indented_suite_construction(&self) -> PResult<IndentedSuiteConstructionScope> {
        Ok(IndentedSuiteConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_inline_suite_construction(&self) -> PResult<InlineSuiteConstructionScope> {
        Ok(InlineSuiteConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_match_case_construction(&self) -> PResult<MatchCaseConstructionScope> {
        Ok(MatchCaseConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_dictionary_item_construction(&self) -> PResult<DictionaryItemConstructionScope> {
        Ok(DictionaryItemConstructionScope(self.begin_sibling_construction()?))
    }

    pub(crate) fn begin_decorated_declaration_handoff(&self) -> PResult<DecoratedDeclarationHandoffScope> {
        let mut engine = self.begin_sibling_construction()?;
        engine.next_sibling_at(self, Some(engine.depth))?;
        Ok(DecoratedDeclarationHandoffScope { engine, phase: DecoratedDeclarationHandoffPhase::Decorators })
    }

    pub(crate) fn begin_function_field_construction(&self) -> PResult<FunctionFieldConstructionScope> {
        let mut engine = self.begin_sibling_construction()?;
        engine.next_sibling_at(self, Some(engine.depth))?;
        Ok(FunctionFieldConstructionScope { engine, phase: FunctionFieldConstructionPhase::Header })
    }

    pub(crate) fn begin_class_field_construction(&self) -> PResult<ClassFieldConstructionScope> {
        let mut engine = self.begin_sibling_construction()?;
        engine.next_sibling_at(self, Some(engine.depth))?;
        Ok(ClassFieldConstructionScope { engine, phase: ClassFieldConstructionPhase::Header })
    }

    pub(crate) fn begin_plain_name_first_call(&self) -> PResult<PlainNameFirstCallConstructionScope> {
        let mut engine = self.begin_sibling_construction()?;
        engine.next_sibling_at(self, Some(engine.depth))?;
        Ok(PlainNameFirstCallConstructionScope { engine, phase: PlainNameFirstCallConstructionPhase::Prospective })
    }

    fn begin_sibling_construction(&self) -> PResult<SiblingConstructionScope> {
        let mut id = 0;
        let mut parent = 0;
        self.update_cause(|state, _| {
            id = state.sibling_scope_next.checked_add(1).ok_or(ResourceCause::IdentityExhausted)?;
            parent = state.sibling_scope_top;
            state.sibling_scope_next = id;
            state.sibling_scope_top = id;
            Ok(())
        })?;
        let state = self.0.state.get();
        Ok(SiblingConstructionScope {
            budget: self.clone(), id, parent, depth: state.depth,
            baseline: None, maximum: state.construction_entries, active: true,
        })
    }

    /// Module-level sibling completion releases the statement's construction path.
    /// Preserve the still-active module frames and every cumulative quota/stat.
    pub(crate) fn finish_top_level_statement(&self) -> PResult<()> {
        self.update(|state, _| {
            if state.sibling_scope_top != 0 { return None; }
            state.construction_entries = state.depth;
            Some(())
        })
    }

    pub(crate) fn stats(&self) -> ParserStats { self.0.state.get().stats }

    pub(crate) fn resource_cause(&self) -> ResourceCause {
        self.0.state.get().first_resource.unwrap_or(ResourceCause::Unclassified)
    }
}

/// Closed, non-cloneable whole-call-argument scope; not a general list reset.
#[derive(Debug)]
pub(crate) struct ArgumentConstructionScope(SiblingConstructionScope);

impl ArgumentConstructionScope {
    pub(crate) fn next_argument(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling(budget)
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

/// Closed, non-cloneable whole-function/lambda-parameter scope.
#[derive(Debug)]
pub(crate) struct ParameterConstructionScope(SiblingConstructionScope);

impl ParameterConstructionScope {
    pub(crate) fn next_parameter(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling(budget)
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

/// Closed, non-cloneable whole-decorator scope for the handwritten decorator loop.
#[derive(Debug)]
pub(crate) struct DecoratorConstructionScope(SiblingConstructionScope);

impl DecoratorConstructionScope {
    pub(crate) fn next_decorator(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling_at(budget, Some(self.0.depth))
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

/// Closed, non-cloneable whole-element continuation scope for the three concrete
/// plain list/tuple/set expression helpers, never patterns or generic lists.
#[derive(Debug)]
pub(crate) struct SequenceLiteralConstructionScope(SiblingConstructionScope);

impl SequenceLiteralConstructionScope {
    pub(crate) fn next_sequence_literal(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling(budget)
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

/// Closed, non-cloneable whole-statement scope inside parse_block's vector guard.
#[derive(Debug)]
pub(crate) struct IndentedSuiteConstructionScope(SiblingConstructionScope);

impl IndentedSuiteConstructionScope {
    pub(crate) fn next_statement(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling(budget)
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

/// Closed, non-cloneable whole-statement scope for the handwritten inline loop.
#[derive(Debug)]
pub(crate) struct InlineSuiteConstructionScope(SiblingConstructionScope);

impl InlineSuiteConstructionScope {
    pub(crate) fn next_statement(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling_at(budget, Some(self.0.depth))
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

/// Closed, non-cloneable whole-case scope for parse_match_case_blocks' direct loop.
#[derive(Debug)]
pub(crate) struct MatchCaseConstructionScope(SiblingConstructionScope);

impl MatchCaseConstructionScope {
    pub(crate) fn next_match_case(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling_at(budget, Some(self.0.depth))
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

/// Closed, non-cloneable whole-item continuation scope for plain dictionary displays.
#[derive(Debug)]
pub(crate) struct DictionaryItemConstructionScope(SiblingConstructionScope);

impl DictionaryItemConstructionScope {
    pub(crate) fn next_dictionary_item(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.next_sibling(budget)
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.0.finish(budget)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum DecoratedDeclarationHandoffPhase {
    Decorators,
    FunctionRemainder,
    ClassRemainder,
    Finished,
}

/// Captures the enclosing prefix before the declaration kind is known. Only a
/// verified function or class may restart from it; invalid recovery only joins.
#[derive(Debug)]
pub(crate) struct DecoratedDeclarationHandoffScope {
    engine: SiblingConstructionScope,
    phase: DecoratedDeclarationHandoffPhase,
}

impl DecoratedDeclarationHandoffScope {
    pub(crate) fn transition_to_function(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != DecoratedDeclarationHandoffPhase::Decorators { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = DecoratedDeclarationHandoffPhase::FunctionRemainder;
        Ok(())
    }

    pub(crate) fn transition_to_class(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != DecoratedDeclarationHandoffPhase::Decorators { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = DecoratedDeclarationHandoffPhase::ClassRemainder;
        Ok(())
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase == DecoratedDeclarationHandoffPhase::Finished { return None; }
            Some(())
        })?;
        self.engine.finish(budget)?;
        self.phase = DecoratedDeclarationHandoffPhase::Finished;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum FunctionFieldConstructionPhase {
    Header,
    Parameters,
    Return,
    Body,
    Finished,
}

/// Whole function fields share the charged entry prefix, never partial children.
#[derive(Debug)]
pub(crate) struct FunctionFieldConstructionScope {
    engine: SiblingConstructionScope,
    phase: FunctionFieldConstructionPhase,
}

impl FunctionFieldConstructionScope {
    pub(crate) fn begin_parameters(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != FunctionFieldConstructionPhase::Header { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = FunctionFieldConstructionPhase::Parameters;
        Ok(())
    }

    pub(crate) fn begin_return(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != FunctionFieldConstructionPhase::Parameters { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = FunctionFieldConstructionPhase::Return;
        Ok(())
    }

    pub(crate) fn begin_body(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != FunctionFieldConstructionPhase::Return { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = FunctionFieldConstructionPhase::Body;
        Ok(())
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != FunctionFieldConstructionPhase::Body { return None; }
            Some(())
        })?;
        self.engine.finish(budget)?;
        self.phase = FunctionFieldConstructionPhase::Finished;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum ClassFieldConstructionPhase {
    Header,
    Arguments,
    Body,
    Finished,
}

/// Whole class fields share the charged entry prefix, never partial children.
#[derive(Debug)]
pub(crate) struct ClassFieldConstructionScope {
    engine: SiblingConstructionScope,
    phase: ClassFieldConstructionPhase,
}

impl ClassFieldConstructionScope {
    pub(crate) fn begin_arguments(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != ClassFieldConstructionPhase::Header { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = ClassFieldConstructionPhase::Arguments;
        Ok(())
    }

    pub(crate) fn begin_body(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != ClassFieldConstructionPhase::Arguments { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = ClassFieldConstructionPhase::Body;
        Ok(())
    }

    pub(crate) fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != ClassFieldConstructionPhase::Body { return None; }
            Some(())
        })?;
        self.engine.finish(budget)?;
        self.phase = ClassFieldConstructionPhase::Finished;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum PlainNameFirstCallConstructionPhase {
    Prospective,
    FirstCall,
    Finished,
}

/// Only an original plain Name may separate its first immediate call's construction.
#[derive(Debug)]
pub(crate) struct PlainNameFirstCallConstructionScope {
    engine: SiblingConstructionScope,
    phase: PlainNameFirstCallConstructionPhase,
}

impl PlainNameFirstCallConstructionScope {
    pub(crate) fn begin_first_call(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != PlainNameFirstCallConstructionPhase::Prospective { return None; }
            Some(())
        })?;
        self.engine.next_sibling_at(budget, Some(self.engine.depth))?;
        self.phase = PlainNameFirstCallConstructionPhase::FirstCall;
        Ok(())
    }

    pub(crate) fn finish_without_call(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != PlainNameFirstCallConstructionPhase::Prospective { return None; }
            Some(())
        })?;
        self.engine.finish(budget)?;
        self.phase = PlainNameFirstCallConstructionPhase::Finished;
        Ok(())
    }

    pub(crate) fn finish_first_call(&mut self, budget: &ParserBudget) -> PResult<()> {
        budget.update(|_, _| {
            if self.phase != PlainNameFirstCallConstructionPhase::FirstCall { return None; }
            Some(())
        })?;
        self.engine.finish_at(budget, self.engine.depth.checked_add(2))?;
        self.phase = PlainNameFirstCallConstructionPhase::Finished;
        Ok(())
    }
}

// The fixed-phase declaration and plain-Name first-call scopes also reuse this engine.
/// Private engine shared only by the seven closed whole-item families above
/// (statement suites have distinct indented and inline wrappers).
/// No checkpoint owns this state; speculation inside an item remains charged.
#[derive(Debug)]
struct SiblingConstructionScope {
    budget: ParserBudget,
    id: usize,
    parent: usize,
    depth: usize,
    baseline: Option<usize>,
    maximum: usize,
    active: bool,
}

impl SiblingConstructionScope {
    fn next_sibling(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.next_sibling_at(budget, self.depth.checked_add(1))
    }

    fn next_sibling_at(&mut self, budget: &ParserBudget, expected_depth: Option<usize>) -> PResult<()> {
        if expected_depth.is_none() {
            return budget.update_cause(|_, _| Err(ResourceCause::ArithmeticOverflow));
        }
        let owned = self.active && Rc::ptr_eq(&self.budget.0, &budget.0);
        budget.update(|state, _| {
            if !owned || state.sibling_scope_top != self.id
                || expected_depth != Some(state.depth) {
                return None;
            }
            self.maximum = self.maximum.max(state.construction_entries);
            if let Some(baseline) = self.baseline {
                state.construction_entries = baseline;
            } else {
                // Capture the charged whole-item entry path; never infer/subtract it.
                self.baseline = Some(state.construction_entries);
            }
            Some(())
        })
    }

    fn finish(&mut self, budget: &ParserBudget) -> PResult<()> {
        self.finish_at(budget, Some(self.depth))
    }

    fn finish_at(&mut self, budget: &ParserBudget, expected_depth: Option<usize>) -> PResult<()> {
        if expected_depth.is_none() {
            return budget.update_cause(|_, _| Err(ResourceCause::ArithmeticOverflow));
        }
        let owned = self.active && Rc::ptr_eq(&self.budget.0, &budget.0);
        budget.update(|state, _| {
            if !owned || state.sibling_scope_top != self.id || expected_depth != Some(state.depth) {
                return None;
            }
            state.construction_entries = state.construction_entries.max(self.maximum);
            state.sibling_scope_top = self.parent;
            Some(())
        })?;
        self.active = false;
        Ok(())
    }
}

impl Drop for SiblingConstructionScope {
    fn drop(&mut self) {
        if !self.active { return; }
        // Unwind cannot poll source control or resume parsing. Even terminal failure
        // must retain every completed sibling's maximum, never a permissive baseline.
        let mut state = self.budget.0.state.get();
        state.construction_entries = state.construction_entries.max(self.maximum);
        if state.sibling_scope_top == self.id && state.depth == self.depth {
            state.sibling_scope_top = self.parent;
        } else {
            state.failed = true;
            if state.first_resource.is_none() { state.first_resource = Some(ResourceCause::Invariant); }
        }
        self.budget.0.state.set(state);
    }
}

/// Owns its depth charge, so it never borrows the parser across grammar calls.
#[derive(Debug, Default)]
pub(crate) struct ParseGuard {
    budget: Option<ParserBudget>,
    entries: usize,
}

impl ParseGuard {
    /// Retain another reduction's depth without allocating a vector of guards.
    pub(crate) fn absorb(&mut self, mut next: Self) -> PResult<()> {
        match (&self.budget, &next.budget) {
            (None, None) => Ok(()),
            (Some(current), Some(other)) if Rc::ptr_eq(&current.0, &other.0) => {
                // Both charges are already included in this owner's depth.
                self.entries += next.entries;
                next.budget = None;
                Ok(())
            }
            _ => Err(ByteLexFailure::InvalidState.into()),
        }
    }
}

impl Drop for ParseGuard {
    fn drop(&mut self) {
        if let Some(budget) = &self.budget {
            let mut state = budget.0.state.get();
            state.depth -= self.entries;
            budget.0.state.set(state);
        }
    }
}

/// The only byte AST access is a callback after both diagnostic channels pass.
/// The callback can borrow or clone nodes but cannot extract an unchecked Parsed.
pub struct AcceptedByteModule<'src, 'check> {
    parsed: Parsed<ModModule>,
    control: SourceControl<'src, 'check>,
    owner: ast::DebugSourceId,
    budget: ParserBudget,
    line_starts: Vec<TextSize>,
}

impl std::fmt::Debug for AcceptedByteModule<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AcceptedByteModule").field("source_id", &self.owner)
            .field("stats", &self.stats()).finish_non_exhaustive()
    }
}

impl<'src> AcceptedByteModule<'src, '_> {
    pub fn original_bytes(&self) -> &'src [u8] { self.control.original_bytes() }

    pub fn source_bytes(&self, range: TextRange) -> Result<&'src [u8], ByteSourceError> {
        self.control.source_bytes(range).map_err(Into::into)
    }

    pub fn source_text(&mut self, range: TextRange) -> Result<&'src str, ByteSourceError> {
        self.control.source_text(range).map_err(Into::into)
    }

    pub fn source_id(&self) -> ast::DebugSourceId { self.owner }

    pub fn debug_bytes(&self, ranges: &ast::DebugSourceRanges) -> Result<DebugByteParts<'src>, ByteSourceError> {
        if ranges.owner() != self.owner { return Err(ByteSourceError::ForeignOwner); }
        if ranges.leading().end() != ranges.expression().start()
            || ranges.expression().end() != ranges.trailing().start() {
            return Err(ByteSourceError::InvalidRange);
        }
        Ok(DebugByteParts {
            leading: self.source_bytes(ranges.leading())?,
            expression: self.source_bytes(ranges.expression())?,
            trailing: self.source_bytes(ranges.trailing())?,
        })
    }

    pub fn with_module(&self, visit: impl FnOnce(&ModModule, &Tokens)) {
        visit(self.parsed.syntax(), self.parsed.tokens());
    }

    pub fn tokens(&self) -> &Tokens { self.parsed.tokens() }

    pub fn stats(&self) -> ParserStats {
        ParserStats { lexer: self.control.stats(), ..self.budget.stats() }
    }

    pub fn location(&self, offset: TextSize) -> Result<ByteLocation, ByteSourceError> {
        self.control.check_terminal()?;
        let offset_usize = offset.to_usize();
        let bytes = self.original_bytes();
        if offset_usize > bytes.len() { return Err(ByteSourceError::InvalidRange); }
        let bom = bytes.starts_with(b"\xef\xbb\xbf");
        if bom && offset_usize < 3 { return Err(ByteSourceError::InvalidRange); }
        let line = self.line_starts.partition_point(|start| *start <= offset) - 1;
        let mut column = offset_usize - self.line_starts[line].to_usize();
        if bom && line == 0 { column -= 3; }
        Ok(ByteLocation { line: line + 1, column })
    }
}

pub fn parse_module_checked<'src, 'check>(
    source: &'src [u8],
    options: ParseOptions,
    limits: ByteParseLimits,
    check: &'check mut dyn FnMut() -> bool,
) -> Result<AcceptedByteModule<'src, 'check>, ByteParseFailure> {
    parse_module_checked_inner(source, options, limits, check, None)
}

/// Reports the first actual resource guard without changing legacy error priority.
/// A later cancellation poll can still determine the returned legacy error.
pub fn parse_module_checked_observed<'src, 'check>(
    source: &'src [u8], options: ParseOptions, limits: ByteParseLimits,
    check: &'check mut dyn FnMut() -> bool, observe: &'check dyn Fn(ResourceFailure),
) -> Result<AcceptedByteModule<'src, 'check>, ByteParseFailure> {
    parse_module_checked_inner(source, options, limits, check, Some(observe))
}

fn parse_module_checked_inner<'src, 'check>(
    source: &'src [u8], options: ParseOptions, limits: ByteParseLimits,
    check: &'check mut dyn FnMut() -> bool, observe: Option<&'check dyn Fn(ResourceFailure)>,
) -> Result<AcceptedByteModule<'src, 'check>, ByteParseFailure> {
    if options.mode != Mode::Module { return Err(ByteParseFailure::UnsupportedMode); }
    let parser = match observe {
        Some(observe) => Parser::new_bytes_observed(source, options, limits, check, Some(observe))?,
        None => Parser::new_bytes(source, options, limits, check)?,
    };
    let (parsed, mut finished) = parser.parse_inner()?;
    // Reject before any AST callback, including unsupported-version-only parses.
    if !parsed.has_no_syntax_errors() {
        let Parsed { syntax, errors, unsupported_syntax_errors, .. } = parsed;
        drop(syntax);
        return Err(ByteParseFailure::Rejected { errors, unsupported: unsupported_syntax_errors, stats: finished.stats() });
    }

    let mut line_starts = Vec::new();
    finished.reserve(&mut line_starts, 1)?;
    line_starts.push(TextSize::new(0));
    let mut previous_cr = false;
    for (offset, byte) in source.iter().copied().enumerate() {
        if offset % 1024 == 0 { finished.source_work((source.len() - offset).min(1024))?; }
        if byte == b'\n' && previous_cr {
            // The preceding CR's provisional start belongs after the whole CRLF.
            if let Some(last) = line_starts.last_mut() { *last = TextSize::new((offset + 1) as u32); }
        } else if matches!(byte, b'\r' | b'\n') {
            finished.reserve(&mut line_starts, 1)?;
            line_starts.push(TextSize::new((offset + 1) as u32));
        }
        previous_cr = byte == b'\r';
    }
    finished.work(0)?;
    match (parsed.try_into_module(), finished) {
        (Some(parsed), FinishedSource::Bytes { control, owner, budget }) => {
            Ok(AcceptedByteModule { parsed, control, owner, budget, line_starts })
        }
        _ => Err(ByteLexFailure::InvalidState.into()),
    }
}

#[cfg(test)]
mod resource_tests {
    use super::*;
    use crate::lexer::byte::{ResourceStage, ResourceCounter};

    #[test]
    fn quota_boundary_and_first_cause_are_sticky() {
        let budget = ParserBudget::new(ByteParseLimits { parser_work: 3, ..ByteParseLimits::default() });
        budget.work(3).unwrap();
        assert!(budget.work(1).is_err());
        let expected = ResourceCause::Quota { counter: ResourceCounter::ParserWork, used: 3, requested: 1, limit: 3 };
        assert_eq!(budget.resource_cause(), expected);
        assert!(budget.allocate(usize::MAX).is_err());
        assert_eq!(budget.resource_cause(), expected);
    }

    #[test]
    fn arithmetic_and_depth_guard_order() {
        let budget = ParserBudget::new(ByteParseLimits { parser_work: usize::MAX, ..ByteParseLimits::default() });
        budget.work(usize::MAX).unwrap();
        assert!(budget.work(1).is_err());
        assert_eq!(budget.resource_cause(), ResourceCause::ArithmeticOverflow);
        let budget = ParserBudget::new(ByteParseLimits { parser_depth: 0, ..ByteParseLimits::default() });
        assert!(budget.enter().is_err());
        assert_eq!(budget.resource_cause(), ResourceCause::Quota {
            counter: ResourceCounter::ParserDepth, used: 0, requested: 1, limit: 0 });
    }

    #[test]
    fn scope_drop_retains_invariant_without_replacing_primary() {
        let budget = ParserBudget::new(ByteParseLimits::default());
        let outer = budget.begin_sibling_construction().unwrap();
        let inner = budget.begin_sibling_construction().unwrap();
        drop(outer);
        assert_eq!(budget.resource_cause(), ResourceCause::Invariant);
        drop(inner);
        assert_eq!(budget.resource_cause(), ResourceCause::Invariant);
        assert!(budget.work(0).is_err());
    }

    #[test]
    fn wrong_owner_and_phase_are_invariants() {
        let budget = ParserBudget::new(ByteParseLimits::default());
        let other = ParserBudget::new(ByteParseLimits::default());
        let mut scope = budget.begin_sibling_construction().unwrap();
        assert!(scope.finish(&other).is_err());
        assert_eq!(other.resource_cause(), ResourceCause::Invariant);
        let mut scope = budget.begin_class_field_construction().unwrap();
        assert!(scope.begin_body(&budget).is_err());
        assert_eq!(budget.resource_cause(), ResourceCause::Invariant);
    }

    #[test]
    fn observer_matches_legacy_and_never_replays() {
        let first = Cell::new(None);
        let calls = Cell::new(0);
        let observe = |failure| { first.set(Some(failure)); calls.set(calls.get() + 1); };
        let limits = ByteParseLimits { parser_work: 0, ..ByteParseLimits::default() };
        let legacy = parse_module_checked(b"pass\n", Mode::Module.into(), limits, &mut || false).unwrap_err();
        let observed = parse_module_checked_observed(b"pass\n", Mode::Module.into(), limits, &mut || false, &observe).unwrap_err();
        assert_eq!(legacy, observed);
        assert_eq!(calls.get(), 1);
        assert_eq!(first.get(), Some(ResourceFailure { stage: ResourceStage::Parser,
            cause: ResourceCause::Quota { counter: ResourceCounter::ParserWork, used: 0, requested: 1, limit: 0 } }));
    }

    #[test]
    fn accepted_source_view_retains_observer_and_legacy_parity() {
        let first = Cell::new(None);
        let calls = Cell::new(0);
        let observe = |failure| { first.set(Some(failure)); calls.set(calls.get() + 1); };
        let mut check = || false;
        let mut legacy_check = || false;
        let mut accepted = parse_module_checked_observed(b"pass\n", Mode::Module.into(), ByteParseLimits::default(), &mut check, &observe).unwrap();
        let mut legacy = parse_module_checked(b"pass\n", Mode::Module.into(), ByteParseLimits::default(), &mut legacy_check).unwrap();
        assert_eq!(accepted.stats(), legacy.stats());
        let range = TextRange::new(0.into(), 5.into());
        accepted.control.control_limit_for_test(accepted.stats().lexer.work);
        legacy.control.control_limit_for_test(legacy.stats().lexer.work);
        assert_eq!(accepted.source_text(range), legacy.source_text(range));
        assert!(matches!(first.get(), Some(ResourceFailure { stage: ResourceStage::SourceView, .. })));
        assert_eq!(accepted.source_text(range), Err(ByteSourceError::ResourceLimit));
        assert_eq!(calls.get(), 1);
    }
}
