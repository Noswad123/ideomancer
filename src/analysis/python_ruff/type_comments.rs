//! CPython 3.12 `ast.parse(type_comments=True)` attachment compatibility.
//!
//! This is a pre-semantic pass over an already diagnostic-free Ruff module. It
//! never parses comment payloads, retains source text, or walks expression trees.
//! The caller charges through `budget`, and must drop the plan before refunding
//! `working_charge` (also on rollback). Charges include temporary event storage;
//! deliberately retaining that high-water charge avoids a refund callback API.
//! Integrators apply Assign to assignment spans, Parameter to both arg-backed
//! fact kinds, and Statement to all other statement/declaration spans before
//! using their own LineIndex. This does not correct decorator-inclusive starts.
//! Actual comments inside f-string replacement fields use a bounded, partial
//! concrete-prefix proof of CPython's PEG mark, otherwise a finite exclusion.
//! Parameter-internal comments with a lexically active complex-expression prefix
//! are also excluded, except for concrete conditional, root-lambda and bounded
//! root list-comprehension/generator/yield prefixes.
use ruff_python_ast::{ExceptHandler, Expr, Mod, ModModule, Parameter, Stmt};
use ruff_python_parser::{Parsed, Token, TokenKind, Tokens};
use ruff_text_size::{Ranged, TextRange, TextSize};
use std::mem::size_of;

const COMPLEX_PARAMETER_COMMENT: &str =
    "actual type comment in parameter expression with unresolved complex prefix";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Error {
    Syntax { line: usize },
    WorkingLimit,
    Cancelled,
    UnsupportedCategory(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ContextResource {
    Nodes {
        used: usize,
        requested: usize,
        limit: usize,
    },
    Depth {
        used: usize,
        requested: usize,
        limit: usize,
    },
    Allocation,
    ArithmeticOverflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum NodeKind {
    Assign,
    Parameter,
    /// Any other statement, including function/class declarations. A final
    /// assignment's comment extends every enclosing suite's end as well.
    Statement,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Limits {
    pub(super) nodes: usize,
    pub(super) depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            nodes: 200_000,
            depth: 256,
        }
    }
}

#[derive(Debug)]
pub(super) struct CommentPlan {
    overrides: Vec<Override>,
    /// Total successful charge callbacks, including scratch high-water storage.
    pub(super) working_charge: usize,
    /// Token, source-byte and compatibility-node checkpoints, not semantic nodes.
    pub(super) normalization_work: usize,
    pub(super) compatibility_nodes: usize,
    pub(super) max_depth: usize,
    pub(super) ignore_count: usize,
}

impl CommentPlan {
    /// Use Parameter for both parameter and parameter_annotation fact spans.
    pub(super) fn corrected_range(&self, kind: NodeKind, raw: TextRange) -> TextRange {
        let key = (kind, raw.start(), raw.end());
        if let Ok(index) = self
            .overrides
            .binary_search_by_key(&key, |item| (item.kind, item.raw.start(), item.raw.end()))
        {
            return self.overrides[index].corrected;
        }
        if kind == NodeKind::Statement {
            let count = self
                .overrides
                .partition_point(|item| item.kind == NodeKind::Assign);
            // Assign statements cannot nest inside one another, so their ends
            // are ordered just like their starts. This avoids per-ancestor data.
            if let Ok(index) =
                self.overrides[..count].binary_search_by_key(&raw.end(), |item| item.raw.end())
            {
                return TextRange::new(raw.start(), self.overrides[index].corrected.end());
            }
        }
        raw
    }
}

#[derive(Debug)]
struct Override {
    kind: NodeKind,
    raw: TextRange,
    corrected: TextRange,
}

struct Event {
    token: usize,
    attached: bool,
}

#[derive(Clone, Copy)]
struct FstringFailure {
    trigger: TextSize,
    reported: Option<TextSize>,
}

/// Frozen integration API. `check() == true` means cancellation, as in the
/// semantic driver. Only the module callback with BOTH diagnostic lists empty
/// may call this function, with the exact UTF-8 text view Ruff parsed. Failure
/// emits no facts; caller owns transactional
/// rollback and the budget scope containing all successful charges.
pub(super) fn analyze(
    text: &str,
    parsed: &Parsed<Mod>,
    budget: &mut impl FnMut(usize) -> Result<(), Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<CommentPlan, Error> {
    analyze_with_limits(text, parsed, budget, check, Limits::default())
}

pub(super) fn analyze_with_limits(
    text: &str,
    parsed: &Parsed<Mod>,
    budget: &mut impl FnMut(usize) -> Result<(), Error>,
    check: &mut dyn FnMut() -> bool,
    limits: Limits,
) -> Result<CommentPlan, Error> {
    if !parsed.has_no_syntax_errors() {
        return Err(Error::UnsupportedCategory(
            "type-comment pass requires validated AST",
        ));
    }
    let Mod::Module(module) = parsed.syntax() else {
        return Err(Error::UnsupportedCategory("non-module type-comment input"));
    };
    analyze_module_with_limits(
        text.as_bytes(),
        module,
        parsed.tokens(),
        budget,
        check,
        limits,
    )
}

/// Byte-pipeline admission only: ordinary comments are opaque, but CPython's
/// type/ignore payload semantics for malformed UTF-8 are not established here.
/// Call only with tokens from the same diagnostic-free accepted byte module.
pub(super) fn check_byte_comment_payloads(
    bytes: &[u8],
    tokens: &Tokens,
    check: &mut dyn FnMut() -> bool,
) -> Result<(), Error> {
    for token in tokens {
        if check() {
            return Err(Error::Cancelled);
        }
        if token.kind() != TokenKind::Comment {
            continue;
        }
        let mut tail = bytes
            .get(token.start().to_usize()..token.end().to_usize())
            .and_then(|raw| raw.strip_prefix(b"#"))
            .ok_or(Error::UnsupportedCategory("invalid byte comment range"))?;
        while matches!(tail.first(), Some(b' ' | b'\t')) {
            if check() {
                return Err(Error::Cancelled);
            }
            tail = &tail[1..];
        }
        if let Some(payload) = tail.strip_prefix(b"type:") {
            // Checkpoints bound cooperative work around the local UTF-8 view;
            // validation itself is bounded by the caller's source-size limit.
            for _ in payload.chunks(256) {
                if check() {
                    return Err(Error::Cancelled);
                }
            }
            if std::str::from_utf8(payload).is_err() {
                return Err(Error::UnsupportedCategory(
                    "malformed UTF-8 type-comment payload",
                ));
            }
        }
    }
    if check() {
        return Err(Error::Cancelled);
    }
    Ok(())
}

/// Private shared pass, not an engine API. The caller must supply the borrowed
/// module and tokens from the same source after BOTH diagnostic channels are
/// empty. Byte callers separately exclude malformed type/ignore payloads before
/// this pass; ordinary comments remain opaque. No payload parsing or reparse.
pub(super) fn analyze_module_with_limits(
    bytes: &[u8],
    module: &ModModule,
    tokens: &Tokens,
    budget: &mut impl FnMut(usize) -> Result<(), Error>,
    check: &mut dyn FnMut() -> bool,
    limits: Limits,
) -> Result<CommentPlan, Error> {
    analyze_module_with_limits_observed(bytes, module, tokens, budget, check, limits, &mut |_| {})
}

/// Observe only resources rejected by this pass, before lowering to WorkingLimit.
/// Caller budget failures retain their caller-owned resource origin.
pub(super) fn analyze_module_with_limits_observed(
    bytes: &[u8],
    module: &ModModule,
    tokens: &Tokens,
    budget: &mut impl FnMut(usize) -> Result<(), Error>,
    check: &mut dyn FnMut() -> bool,
    limits: Limits,
    observe: &mut dyn FnMut(ContextResource),
) -> Result<CommentPlan, Error> {
    let mut pass = Pass {
        bytes,
        tokens,
        events: Vec::new(),
        excluded_fstring: None,
        budget,
        check,
        observe,
        limits,
        plan: CommentPlan {
            overrides: Vec::new(),
            working_charge: 0,
            normalization_work: 0,
            compatibility_nodes: 0,
            max_depth: 0,
            ignore_count: 0,
        },
    };
    // Count before reserving: every push below is covered, without geometric
    // Vec growth or an uncharged second copy of the token/source buffers.
    let mut count = 0usize;
    let tokens: &[Token] = tokens;
    for token in tokens {
        pass.tick()?;
        if token.kind() == TokenKind::Comment && pass.comment_kind(token.range())? == Some(false) {
            count = count.checked_add(1).ok_or_else(|| {
                (pass.observe)(ContextResource::ArithmeticOverflow);
                Error::WorkingLimit
            })?;
        }
    }
    pass.reserve(count)?;
    let mut fstrings = 0usize;
    let mut fstring_root = 0usize;
    for (index, token) in tokens.iter().enumerate() {
        pass.tick()?;
        match token.kind() {
            TokenKind::FStringStart => {
                if fstrings == 0 {
                    fstring_root = index;
                }
                fstrings += 1;
            }
            TokenKind::FStringEnd => fstrings = fstrings.saturating_sub(1),
            _ => {}
        }
        if token.kind() == TokenKind::Comment {
            match pass.comment_kind(token.range())? {
                Some(true) => pass.plan.ignore_count += 1,
                Some(false) => {
                    // The trigger orders failures; a proved PEG retry mark can
                    // precede it. Never make these comments attachable events.
                    if fstrings != 0 {
                        if pass.excluded_fstring.is_none() {
                            let reported = pass.fstring_comment(fstring_root, index)?;
                            pass.excluded_fstring = Some(FstringFailure {
                                trigger: token.start(),
                                reported,
                            });
                        }
                        continue;
                    }
                    pass.events.push(Event {
                        token: index,
                        attached: false,
                    });
                }
                None => {}
            }
        }
    }
    if !pass.events.is_empty() {
        pass.body(&module.body, 1)?;
        for index in 0..pass.events.len() {
            pass.tick()?;
            if !pass.events[index].attached {
                return Err(pass.syntax(pass.tokens[pass.events[index].token].start())?);
            }
        }
    }
    if let Some(barrier) = pass.excluded_fstring {
        return Err(pass.syntax(barrier.trigger)?);
    }
    pass.tick()?;
    pass.plan
        .overrides
        .sort_unstable_by_key(|item| (item.kind, item.raw.start(), item.raw.end()));
    Ok(pass.plan)
}

pub(super) struct RawCommentPayload {
    pub(super) ignore: bool,
    pub(super) payload: TextRange,
}

/// Raw CPython type-comment classification, with the normal pass's exact
/// whitespace checkpoints. Bounds and the comment marker are checked before use.
pub(super) fn raw_comment_payload<E>(
    bytes: &[u8],
    range: TextRange,
    tick: &mut impl FnMut() -> Result<(), E>,
) -> Result<Option<RawCommentPayload>, E> {
    let Some(raw) = bytes.get(range.start().to_usize()..range.end().to_usize()) else {
        return Ok(None);
    };
    if raw.first() != Some(&b'#') {
        return Ok(None);
    }
    let mut start = range.start().to_usize() + 1;
    let end = range.end().to_usize();
    while start < end && matches!(bytes[start], b' ' | b'\t') {
        tick()?;
        start += 1;
    }
    if !bytes[start..end].starts_with(b"type:") {
        return Ok(None);
    }
    start += 5;
    while start < end && matches!(bytes[start], b' ' | b'\t') {
        tick()?;
        start += 1;
    }
    let tail = &bytes[start..end];
    let ignore = tail.starts_with(b"ignore")
        && tail
            .get(6)
            .is_none_or(|byte| !byte.is_ascii_alphanumeric() && byte.is_ascii());
    Ok(Some(RawCommentPayload {
        ignore,
        payload: TextRange::new(TextSize::new(start as u32), range.end()),
    }))
}

struct Pass<'a, 'b, B> {
    bytes: &'a [u8],
    tokens: &'a [Token],
    events: Vec<Event>,
    excluded_fstring: Option<FstringFailure>,
    budget: &'b mut B,
    check: &'b mut dyn FnMut() -> bool,
    observe: &'b mut dyn FnMut(ContextResource),
    limits: Limits,
    plan: CommentPlan,
}

impl<B: FnMut(usize) -> Result<(), Error>> Pass<'_, '_, B> {
    fn tick(&mut self) -> Result<(), Error> {
        if (self.check)() {
            return Err(Error::Cancelled);
        }
        self.plan.normalization_work =
            self.plan.normalization_work.checked_add(1).ok_or_else(|| {
                (self.observe)(ContextResource::ArithmeticOverflow);
                Error::WorkingLimit
            })?;
        Ok(())
    }

    fn node(&mut self, depth: usize) -> Result<(), Error> {
        self.tick()?;
        if depth > self.limits.depth {
            (self.observe)(ContextResource::Depth {
                used: 0,
                requested: depth,
                limit: self.limits.depth,
            });
            return Err(Error::WorkingLimit);
        }
        if self.plan.compatibility_nodes >= self.limits.nodes {
            (self.observe)(ContextResource::Nodes {
                used: self.plan.compatibility_nodes,
                requested: 1,
                limit: self.limits.nodes,
            });
            return Err(Error::WorkingLimit);
        }
        self.plan.compatibility_nodes += 1;
        self.plan.max_depth = self.plan.max_depth.max(depth);
        Ok(())
    }

    fn reserve(&mut self, count: usize) -> Result<(), Error> {
        let bytes = count
            .checked_mul(size_of::<Event>() + size_of::<Override>())
            .ok_or_else(|| {
                (self.observe)(ContextResource::ArithmeticOverflow);
                Error::WorkingLimit
            })?;
        (self.budget)(bytes)?;
        self.plan.working_charge = bytes;
        self.events.try_reserve_exact(count).map_err(|_| {
            (self.observe)(ContextResource::Allocation);
            Error::WorkingLimit
        })?;
        self.plan.overrides.try_reserve_exact(count).map_err(|_| {
            (self.observe)(ContextResource::Allocation);
            Error::WorkingLimit
        })?;
        Ok(())
    }

    /// None = ordinary, true = TYPE_IGNORE, false = TYPE_COMMENT. CPython's
    /// suffix boundary is ASCII alphanumeric OR any non-ASCII byte, not XID.
    fn comment_kind(&mut self, range: TextRange) -> Result<Option<bool>, Error> {
        let bytes = self.bytes;
        Ok(raw_comment_payload(bytes, range, &mut || self.tick())?.map(|raw| raw.ignore))
    }

    fn syntax(&mut self, at: TextSize) -> Result<Error, Error> {
        self.syntax_at(at, at)
    }

    fn syntax_at(&mut self, trigger: TextSize, reported: TextSize) -> Result<Error, Error> {
        // Attachments before an error are processed in source order. An earlier
        // unclaimed TYPE_COMMENT wins over a later contextual grammar failure.
        let mut trigger = trigger;
        let mut at = reported;
        for index in 0..self.events.len() {
            self.tick()?;
            let event = &self.events[index];
            let start = self.tokens[event.token].start();
            if start >= trigger {
                break;
            }
            if !event.attached {
                trigger = start;
                at = start;
                break;
            }
        }
        if let Some(barrier) = self
            .excluded_fstring
            .filter(|barrier| barrier.trigger <= trigger)
        {
            let Some(reported) = barrier.reported else {
                return Ok(Error::UnsupportedCategory(
                    "actual type comment in f-string replacement field",
                ));
            };
            at = reported;
        }
        let mut line = 1;
        let mut cr = false;
        for byte in &self.bytes[..at.to_usize()] {
            self.tick()?;
            if *byte == b'\r' || (*byte == b'\n' && !cr) {
                line += 1;
            }
            cr = *byte == b'\r';
        }
        Ok(Error::Syntax { line })
    }

    fn after(&self, end: TextSize) -> usize {
        self.tokens.partition_point(|token| token.end() <= end)
    }

    fn event_at(&self, token: usize) -> Option<usize> {
        self.events
            .binary_search_by_key(&token, |event| event.token)
            .ok()
    }

    // Return the next grammar token, retaining TYPE_COMMENT but filtering
    // ordinary/ignore comments. Parameter slots additionally ignore physical NL.
    fn next(&mut self, mut index: usize, parameter: bool) -> Result<usize, Error> {
        while let Some(token) = self.tokens.get(index).copied() {
            self.tick()?;
            if self
                .excluded_fstring
                .is_some_and(|barrier| token.start() >= barrier.trigger)
            {
                return Err(self.syntax(token.start())?);
            }
            match token.kind() {
                TokenKind::Comment if self.event_at(index).is_none() => {}
                TokenKind::NonLogicalNewline if parameter => {}
                _ => break,
            }
            index += 1;
        }
        Ok(index)
    }

    fn attach(&mut self, event: usize) {
        self.events[event].attached = true;
    }

    fn assignment(&mut self, raw: TextRange) -> Result<(), Error> {
        let index = self.next(self.after(raw.end()), false)?;
        if let Some(event) = self.event_at(index) {
            self.attach(event);
            self.plan.overrides.push(Override {
                kind: NodeKind::Assign,
                raw,
                corrected: TextRange::new(raw.start(), self.tokens[index].end()),
            });
        }
        Ok(())
    }

    fn parameter(
        &mut self,
        parameter: &Parameter,
        default: Option<&Expr>,
        end: TextSize,
        depth: usize,
    ) -> Result<(), Error> {
        self.node(depth)?;
        self.parameter_internal(parameter, default, end)?;
        let mut index = self.next(self.after(end), true)?;
        let comma = self
            .tokens
            .get(index)
            .is_some_and(|token| token.kind() == TokenKind::Comma);
        if comma {
            index = self.next(index + 1, true)?;
        }
        if let Some(event) = self.event_at(index) {
            self.attach(event);
            let following = self.next(index + 1, true)?;
            if !comma
                && self
                    .tokens
                    .get(following)
                    .is_none_or(|token| token.kind() != TokenKind::Rpar)
            {
                return Err(self.syntax(
                    self.tokens
                        .get(following)
                        .map_or(self.tokens[index].end(), Ranged::start),
                )?);
            }
            // CPython keeps arg's original name/annotation extent, not the
            // comment or default extent. The kind is shared by both fact uses.
            let raw = parameter.range();
            self.plan.overrides.push(Override {
                kind: NodeKind::Parameter,
                raw,
                corrected: TextRange::new(parameter.name.start(), raw.end()),
            });
        }
        Ok(())
    }

    fn parameter_internal(
        &mut self,
        parameter: &Parameter,
        default: Option<&Expr>,
        end: TextSize,
    ) -> Result<(), Error> {
        let event = self
            .events
            .partition_point(|event| self.tokens[event.token].start() < parameter.name.end());
        let Some(comment) = self.events.get(event).map(|event| self.tokens[event.token]) else {
            return Ok(());
        };
        if comment.start() >= end {
            return Ok(());
        }
        // Inspect only the expression containing the first internal comment.
        // The annotation preceding a default has already completed successfully.
        let start = if comment.start() >= parameter.end() {
            parameter.end()
        } else {
            parameter.name.end()
        };
        let expression = parameter
            .annotation()
            .filter(|expr| expr.start() <= comment.start() && comment.start() < expr.end())
            .or_else(|| {
                default
                    .filter(|expr| expr.start() <= comment.start() && comment.start() < expr.end())
            });
        if let Some(at) = self.conditional_comment(expression, start, self.events[event].token)? {
            return Err(self.syntax_at(comment.start(), at)?);
        }
        if let Some(at) = self.lambda_comment(expression, start, self.events[event].token)? {
            return Err(self.syntax_at(at, at)?);
        }
        // Yield's normalized range can end at its value, before this comment
        // and the physical closing parenthesis. Do not widen the older proofs.
        let root = expression.or_else(|| {
            let candidate = if comment.start() >= parameter.end() {
                default
            } else {
                parameter.annotation()
            };
            candidate.filter(|expr| matches!(expr, Expr::Yield(_)))
        });
        if self.delimited_comment(root, start, self.events[event].token)? {
            return Err(self.syntax_at(comment.start(), comment.start())?);
        }
        let mut nesting = 0usize;
        // A lambda/if/else/for/async/yield token remains active until its
        // containing delimiter closes (or this whole expression ends). Keeping
        // only the shallowest such depth is conservative: no PEG completeness
        // claim is made for these productions. Closed subexpressions and opaque
        // f-strings do not contaminate an otherwise ordinary prefix.
        let mut complex_depth: Option<usize> = None;
        let mut fstrings = 0usize;
        let mut previous = TokenKind::Name;
        for index in self.after(start)..self.events[event].token {
            self.tick()?;
            let kind = self.tokens[index].kind();
            match kind {
                TokenKind::FStringStart => {
                    fstrings += 1;
                    continue;
                }
                TokenKind::FStringEnd => {
                    fstrings -= 1;
                    if fstrings == 0 {
                        previous = kind;
                    }
                    continue;
                }
                _ if fstrings != 0 => continue,
                TokenKind::Comment | TokenKind::NonLogicalNewline => continue,
                TokenKind::Lpar | TokenKind::Lsqb | TokenKind::Lbrace => nesting += 1,
                TokenKind::Rpar | TokenKind::Rsqb | TokenKind::Rbrace => {
                    nesting -= 1;
                    if complex_depth.is_some_and(|depth| nesting < depth) {
                        complex_depth = None;
                    }
                }
                TokenKind::Lambda
                | TokenKind::If
                | TokenKind::Else
                | TokenKind::For
                | TokenKind::Async
                | TokenKind::Yield => {
                    complex_depth = Some(complex_depth.map_or(nesting, |depth| depth.min(nesting)));
                }
                _ => {}
            }
            previous = kind;
        }
        if complex_depth.is_some() {
            // Preserve an earlier ordinary grammar failure instead of letting a
            // later finite exclusion hide it. No payloads or ASTs are reparsed.
            for prior in 0..event {
                self.tick()?;
                if !self.events[prior].attached {
                    return Err(self.syntax(self.tokens[self.events[prior].token].start())?);
                }
            }
            if let Some(barrier) = self
                .excluded_fstring
                .filter(|barrier| barrier.trigger < comment.start())
            {
                return Err(self.syntax(barrier.trigger)?);
            }
            return Err(Error::UnsupportedCategory(COMPLEX_PARAMETER_COMMENT));
        }
        // In the remaining ordinary expression grammar, a terminal token at
        // parameter depth zero completes a prefix. CPython consumes TYPE_COMMENT
        // there, then fails the required ')' lookahead at the following token.
        let at = if nesting == 0
            && matches!(
                previous,
                TokenKind::Name
                    | TokenKind::Case
                    | TokenKind::Match
                    | TokenKind::Type
                    | TokenKind::Int
                    | TokenKind::Float
                    | TokenKind::Complex
                    | TokenKind::String
                    | TokenKind::FStringEnd
                    | TokenKind::True
                    | TokenKind::False
                    | TokenKind::None
                    | TokenKind::Ellipsis
                    | TokenKind::Rpar
                    | TokenKind::Rsqb
                    | TokenKind::Rbrace
            ) {
            self.attach(event);
            let following = self.next(self.events[event].token + 1, true)?;
            self.tokens
                .get(following)
                .map_or(comment.end(), Ranged::start)
        } else {
            comment.start()
        };
        Err(self.syntax(at)?)
    }

    // CPython invalid_expression's known range starts at the disjunction body,
    // but the actual TYPE_COMMENT (not that backwards location) triggers it.
    // The AST selects the root only; concrete NAME tokens prove the two atoms.
    fn conditional_comment(
        &mut self,
        expression: Option<&Expr>,
        start: TextSize,
        comment: usize,
    ) -> Result<Option<TextSize>, Error> {
        let Some(Expr::If(expr)) = expression else {
            return Ok(None);
        };
        if !matches!(expr.body.as_ref(), Expr::Name(_))
            || !matches!(expr.test.as_ref(), Expr::Name(_))
            || matches!(expr.orelse.as_ref(), Expr::If(_))
            || expr.start() != expr.body.start()
            || expr.end() != expr.orelse.end()
        {
            return Ok(None);
        }
        let mut stage = 0;
        let mut end = start;
        for index in self.after(start)..comment {
            self.tick()?;
            let token = self.tokens[index];
            for byte in &self.bytes[end.to_usize()..token.start().to_usize()] {
                self.tick()?;
                if !matches!(byte, b' ' | b'\t' | b'\x0c' | b'\r' | b'\n') {
                    return Ok(None);
                }
            }
            end = token.end();
            if matches!(
                token.kind(),
                TokenKind::Comment | TokenKind::NonLogicalNewline
            ) {
                continue;
            }
            let raw = &self.bytes[token.start().to_usize()..token.end().to_usize()];
            let valid = match stage {
                0 => {
                    (token.kind() == TokenKind::Colon && raw == b":")
                        || (token.kind() == TokenKind::Equal && raw == b"=")
                }
                1 | 3 => {
                    let atom = if stage == 1 { &expr.body } else { &expr.test };
                    if token.range() != atom.range()
                        || !matches!(
                            token.kind(),
                            TokenKind::Name | TokenKind::Match | TokenKind::Case | TokenKind::Type
                        )
                        || raw.is_empty()
                    {
                        return Ok(None);
                    }
                    for (offset, byte) in raw.iter().enumerate() {
                        self.tick()?;
                        if !(*byte == b'_'
                            || byte.is_ascii_alphabetic()
                            || (offset != 0 && byte.is_ascii_digit()))
                        {
                            return Ok(None);
                        }
                    }
                    true
                }
                2 => token.kind() == TokenKind::If && raw == b"if",
                _ => false,
            };
            if !valid {
                return Ok(None);
            }
            stage += 1;
        }
        if stage != 4 {
            return Ok(None);
        }
        for byte in &self.bytes[end.to_usize()..self.tokens[comment].start().to_usize()] {
            self.tick()?;
            if !matches!(byte, b' ' | b'\t' | b'\x0c' | b'\r' | b'\n') {
                return Ok(None);
            }
        }
        let following = self.next(comment + 1, true)?;
        let Some(token) = self.tokens.get(following).copied() else {
            return Ok(None);
        };
        if token.kind() != TokenKind::Else
            || &self.bytes[token.start().to_usize()..token.end().to_usize()] != b"else"
            || token.end() > expr.orelse.start()
        {
            return Ok(None);
        }
        let mut end = self.tokens[comment].end();
        for index in comment + 1..=following {
            self.tick()?;
            let token = self.tokens[index];
            for byte in &self.bytes[end.to_usize()..token.start().to_usize()] {
                self.tick()?;
                if !matches!(byte, b' ' | b'\t' | b'\x0c' | b'\r' | b'\n') {
                    return Ok(None);
                }
            }
            end = token.end();
        }
        Ok(Some(expr.body.start()))
    }

    // lambdef has no TYPE_COMMENT production. A completed NAME body prefix can
    // instead finish the outer function parameter, whose comment requires ')'.
    // Ruff's full body can be A+B (or A.attr/A[B]); it is not that prefix proof.
    fn lambda_comment(
        &mut self,
        expression: Option<&Expr>,
        start: TextSize,
        comment: usize,
    ) -> Result<Option<TextSize>, Error> {
        let Some(Expr::Lambda(expr)) = expression else {
            return Ok(None);
        };
        if let Some(parameters) = &expr.parameters {
            for parameter in parameters.iter() {
                self.tick()?;
                if parameter.default().is_some() {
                    return Ok(None);
                }
            }
        }
        #[derive(Clone, Copy)]
        enum Header {
            Parameter,
            AfterParameter,
            AfterSlash,
            Star,
            BareStar,
            DoubleStar,
            AfterKwarg,
            End,
        }
        let mut header = Header::Parameter;
        let mut positional = false;
        let mut slash = false;
        let mut keyword = false;
        let mut stage = 0;
        let mut end = start;
        for index in self.after(start)..comment {
            self.tick()?;
            let token = self.tokens[index];
            if !self.proof_gap(end, token.start())? {
                return Ok(None);
            }
            end = token.end();
            if matches!(
                token.kind(),
                TokenKind::Comment | TokenKind::NonLogicalNewline
            ) {
                continue;
            }
            match stage {
                0 => {
                    if !matches!(token.kind(), TokenKind::Colon | TokenKind::Equal) {
                        return Ok(None);
                    }
                    stage = 1;
                }
                1 => {
                    if token.kind() != TokenKind::Lambda || token.start() != expr.start() {
                        return Ok(None);
                    }
                    stage = 2;
                }
                2 => {
                    if token.kind() == TokenKind::Colon {
                        if matches!(header, Header::Star | Header::BareStar | Header::DoubleStar) {
                            return Ok(None);
                        }
                        stage = 3;
                        continue;
                    }
                    header = match (header, token.kind()) {
                        (Header::Parameter | Header::BareStar, _) if self.proof_name(token)? => {
                            positional |= !keyword;
                            Header::AfterParameter
                        }
                        (Header::Star, _) if self.proof_name(token)? => Header::AfterParameter,
                        (Header::DoubleStar, _) if self.proof_name(token)? => Header::AfterKwarg,
                        (Header::Parameter, TokenKind::Slash)
                            if positional && !slash && !keyword =>
                        {
                            slash = true;
                            Header::AfterSlash
                        }
                        (Header::Parameter, TokenKind::Star) if !keyword => {
                            keyword = true;
                            Header::Star
                        }
                        (Header::Parameter, TokenKind::DoubleStar) => {
                            keyword = true;
                            Header::DoubleStar
                        }
                        (Header::Star, TokenKind::Comma) => Header::BareStar,
                        (Header::AfterParameter | Header::AfterSlash, TokenKind::Comma) => {
                            Header::Parameter
                        }
                        (Header::AfterKwarg, TokenKind::Comma) => Header::End,
                        _ => return Ok(None),
                    };
                }
                3 => {
                    if token.start() != expr.body.start() || !self.proof_name(token)? {
                        return Ok(None);
                    }
                    stage = 4;
                }
                _ => return Ok(None),
            }
        }
        if !self.proof_gap(end, self.tokens[comment].start())? {
            return Ok(None);
        }
        if stage == 2 && !matches!(header, Header::Star | Header::BareStar | Header::DoubleStar) {
            return Ok(Some(self.tokens[comment].start()));
        }
        if stage != 4 {
            return Ok(None);
        }
        let Some(event) = self.event_at(comment) else {
            return Ok(None);
        };
        self.attach(event);
        let following = self.next(comment + 1, true)?;
        Ok(Some(
            self.tokens
                .get(following)
                .map_or(self.tokens[comment].end(), Ranged::start),
        ))
    }

    // for_if_clauses is required after an exact NAME element; neither it nor
    // '(' yield_expr ')' consumes TYPE_COMMENT. A valid NAME target also rules
    // out an earlier invalid_for_target diagnostic. Prove only the prefix: no
    // arbitrary suffix grammar, repaired source or expression traversal.
    fn delimited_comment(
        &mut self,
        expression: Option<&Expr>,
        start: TextSize,
        comment: usize,
    ) -> Result<bool, Error> {
        let (root, open, elt, generator, value) = match expression {
            Some(Expr::ListComp(expr)) => (
                expr.start(),
                TokenKind::Lsqb,
                Some(expr.elt.as_ref()),
                expr.generators.first(),
                None,
            ),
            Some(Expr::Generator(expr)) if expr.parenthesized => (
                expr.start(),
                TokenKind::Lpar,
                Some(expr.elt.as_ref()),
                expr.generators.first(),
                None,
            ),
            Some(Expr::Yield(expr)) => (
                expr.start(),
                TokenKind::Lpar,
                None,
                None,
                expr.value.as_deref(),
            ),
            _ => return Ok(false),
        };
        let mut prefix = [None; 8];
        let mut count = 0;
        let mut end = start;
        for index in self.after(start)..comment {
            self.tick()?;
            let token = self.tokens[index];
            if !self.proof_gap(end, token.start())? {
                return Ok(false);
            }
            end = token.end();
            match token.kind() {
                TokenKind::Comment => {
                    if self.event_at(index).is_some() {
                        return Ok(false);
                    }
                    continue;
                }
                TokenKind::NonLogicalNewline => continue,
                _ => {}
            }
            let Some(slot) = prefix.get_mut(count) else {
                return Ok(false);
            };
            *slot = Some(token);
            count += 1;
        }
        if !self.proof_gap(end, self.tokens[comment].start())? {
            return Ok(false);
        }
        let Some(introducer) = prefix[0] else {
            return Ok(false);
        };
        let Some(delimiter) = prefix[1] else {
            return Ok(false);
        };
        if !matches!(introducer.kind(), TokenKind::Colon | TokenKind::Equal)
            || delimiter.kind() != open
        {
            return Ok(false);
        }
        if let Some(value) = value {
            let (Some(keyword), Some(atom)) = (prefix[2], prefix[3]) else {
                return Ok(false);
            };
            return Ok(count == 4
                && keyword.kind() == TokenKind::Yield
                && keyword.start() == root
                && matches!(value, Expr::Name(_))
                && atom.range() == value.range()
                && self.proof_name(atom)?);
        }
        let (Some(Expr::Name(elt)), Some(generator), Some(atom)) = (elt, generator, prefix[2])
        else {
            return Ok(false);
        };
        if delimiter.start() != root || atom.range() != elt.range() || !self.proof_name(atom)? {
            return Ok(false);
        }
        let mut cursor = 3;
        if prefix[cursor].is_some_and(|token| token.kind() == TokenKind::Async) {
            if !generator.is_async {
                return Ok(false);
            }
            cursor += 1;
            if cursor == count {
                return Ok(true);
            }
        } else if generator.is_async && count != cursor {
            return Ok(false);
        }
        // The header-NAME cut is already ordinary; retaining it here also
        // establishes the same concrete parenthesized generator boundary.
        if cursor == count {
            return Ok(true);
        }
        if prefix[cursor].is_none_or(|token| token.kind() != TokenKind::For) {
            return Ok(false);
        }
        cursor += 1;
        let Some(target) = prefix[cursor] else {
            return Ok(false);
        };
        if !matches!(&generator.target, Expr::Name(_))
            || target.range() != generator.target.range()
            || !self.proof_name(target)?
        {
            return Ok(false);
        }
        cursor += 1;
        if cursor == count {
            return Ok(true);
        }
        if prefix[cursor].is_none_or(|token| token.kind() != TokenKind::In) {
            return Ok(false);
        }
        cursor += 1;
        let Some(iterable) = prefix.get(cursor).copied().flatten() else {
            return Ok(false);
        };
        Ok(count == cursor + 1
            && matches!(&generator.iter, Expr::Name(_))
            && iterable.range() == generator.iter.range()
            && self.proof_name(iterable)?)
    }

    fn proof_gap(&mut self, start: TextSize, end: TextSize) -> Result<bool, Error> {
        for byte in &self.bytes[start.to_usize()..end.to_usize()] {
            self.tick()?;
            if !matches!(byte, b' ' | b'\t' | b'\x0c' | b'\r' | b'\n') {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Bounded partial proof: invalid_replacement_field retries annotated_rhs at
    /// its original mark, not the furthest token reached. A failed group/list
    /// rewinds to its opener; an unfinished primary suffix leaves that suffix's
    /// opener after the preceding safe primary. This proves only these prefixes,
    /// including completed safe fields before the first actual TYPE_COMMENT.
    fn fstring_comment(&mut self, root: usize, comment: usize) -> Result<Option<TextSize>, Error> {
        #[derive(Clone, Copy)]
        enum Frame {
            Literal,
            Expression {
                primary: bool,
                // One pending group/list or call/subscript, never nested.
                pending: Option<TextSize>,
            },
            Format,
        }
        let start = self.tokens[root];
        let raw = &self.bytes[start.start().to_usize()..start.end().to_usize()];
        let mut prefix = 0;
        let mut f = false;
        let mut r = false;
        for byte in raw {
            self.tick()?;
            match byte {
                b'f' | b'F' if !f && prefix < 2 => f = true,
                b'r' | b'R' if !r && prefix < 2 => r = true,
                _ => break,
            }
            prefix += 1;
        }
        if !f || !matches!(&raw[prefix..], b"'" | b"\"" | b"'''" | b"\"\"\"") {
            return Ok(None);
        }
        // CPython 3.12.11's tokenizer MAX_EXPR_NESTING is three active
        // replacement fields. Frame zero is the literal root; a fourth field
        // can fail before TYPE_COMMENT, outside this proof, not a resource quota.
        let mut frames = [Frame::Literal; 4];
        let mut depth = 1;
        let mut end = start.end();
        let mut skip_until = root + 1;
        for index in root + 1..=comment {
            self.tick()?;
            if index < skip_until {
                continue;
            }
            let token = self.tokens[index];
            if !self.proof_gap(end, token.start())? {
                return Ok(None);
            }
            end = token.end();
            let frame = frames[depth - 1];
            if index == comment {
                return Ok(match frame {
                    Frame::Expression {
                        primary: true,
                        pending: None,
                    } => Some(token.start()),
                    Frame::Expression {
                        primary: true,
                        pending: Some(at),
                    } => Some(at),
                    _ => None,
                });
            }
            let raw = &self.bytes[token.start().to_usize()..token.end().to_usize()];
            match frame {
                Frame::Literal | Frame::Format => match token.kind() {
                    TokenKind::FStringMiddle => {
                        for byte in raw {
                            self.tick()?;
                            if !byte.is_ascii() || matches!(byte, b'\\' | 0) {
                                return Ok(None);
                            }
                        }
                    }
                    TokenKind::Lbrace if raw == b"{" => {
                        if depth == frames.len() {
                            return Ok(None);
                        }
                        frames[depth] = Frame::Expression {
                            primary: false,
                            pending: None,
                        };
                        depth += 1;
                    }
                    TokenKind::Rbrace if raw == b"}" && matches!(frame, Frame::Format) => {
                        depth -= 1;
                    }
                    _ => return Ok(None),
                },
                Frame::Expression { primary, pending } => {
                    match token.kind() {
                        TokenKind::Comment if self.comment_kind(token.range())? != Some(false) => {
                            continue;
                        }
                        TokenKind::NonLogicalNewline => continue,
                        _ => {}
                    }
                    if primary && token.kind() == TokenKind::Lpar && raw == b"(" {
                        // Completed empty calls also belong to the inner safe
                        // primary of a pending wrapper. No second pending frame.
                        let mut following = index + 1;
                        let mut gap = token.end();
                        while following < comment {
                            self.tick()?;
                            let next = self.tokens[following];
                            if !self.proof_gap(gap, next.start())? {
                                return Ok(None);
                            }
                            gap = next.end();
                            match next.kind() {
                                TokenKind::NonLogicalNewline => {}
                                TokenKind::Comment
                                    if self.comment_kind(next.range())? != Some(false) => {}
                                _ => break,
                            }
                            following += 1;
                        }
                        if following < comment {
                            let next = self.tokens[following];
                            if next.kind() == TokenKind::Rpar
                                && &self.bytes[next.start().to_usize()..next.end().to_usize()]
                                    == b")"
                            {
                                skip_until = following + 1;
                                end = next.end();
                                continue;
                            }
                        }
                    }
                    if !primary {
                        let mut atom = self.proof_name(token)?;
                        if token.kind() == TokenKind::Int {
                            if raw.len() > 64 {
                                return Ok(None);
                            }
                            atom = !raw.is_empty();
                            let mut nonzero = false;
                            for byte in raw {
                                self.tick()?;
                                atom &= byte.is_ascii_digit();
                                nonzero |= *byte != b'0';
                            }
                            atom &= raw.len() == 1 || raw.first() != Some(&b'0') || !nonzero;
                        }
                        if atom {
                            frames[depth - 1] = Frame::Expression {
                                primary: true,
                                pending,
                            };
                        } else if pending.is_none()
                            && matches!(
                                (token.kind(), raw),
                                (TokenKind::Lpar, b"(") | (TokenKind::Lsqb, b"[")
                            )
                        {
                            frames[depth - 1] = Frame::Expression {
                                primary: false,
                                pending: Some(token.start()),
                            };
                        } else {
                            return Ok(None);
                        }
                    } else if pending.is_some() {
                        // Completed nonempty calls, subscripts and groups are not
                        // part of safe_primary, even if Ruff accepted the suffix.
                        return Ok(None);
                    } else {
                        match (token.kind(), raw) {
                            (TokenKind::Lpar, b"(") | (TokenKind::Lsqb, b"[") => {
                                frames[depth - 1] = Frame::Expression {
                                    primary: false,
                                    pending: Some(token.start()),
                                };
                            }
                            (TokenKind::Colon, b":") => frames[depth - 1] = Frame::Format,
                            (TokenKind::Rbrace, b"}") => depth -= 1,
                            _ => return Ok(None),
                        }
                    }
                }
            }
        }
        Ok(None)
    }

    fn proof_name(&mut self, token: Token) -> Result<bool, Error> {
        if !matches!(
            token.kind(),
            TokenKind::Name | TokenKind::Match | TokenKind::Case | TokenKind::Type
        ) {
            return Ok(false);
        }
        let raw = &self.bytes[token.start().to_usize()..token.end().to_usize()];
        for (offset, byte) in raw.iter().enumerate() {
            self.tick()?;
            if !(*byte == b'_'
                || byte.is_ascii_alphabetic()
                || (offset != 0 && byte.is_ascii_digit()))
            {
                return Ok(false);
            }
        }
        Ok(!raw.is_empty())
    }

    fn header(&mut self, body: &[Stmt], function: bool) -> Result<(), Error> {
        let Some(first) = body.first() else {
            return Ok(());
        };
        let body_start = first.start();
        let mut index = self
            .tokens
            .partition_point(|token| token.start() < body_start);
        // The final non-trivia token before the first statement is the suite's
        // colon. This also handles decorators on that first statement.
        while index > 0 {
            self.tick()?;
            index -= 1;
            match self.tokens[index].kind() {
                TokenKind::Comment
                | TokenKind::Newline
                | TokenKind::NonLogicalNewline
                | TokenKind::Indent
                | TokenKind::Dedent => {}
                TokenKind::Colon => break,
                _ => return Err(Error::UnsupportedCategory("suite boundary")),
            }
        }
        let colon = index;
        index += 1;
        let mut newline = false;
        let mut inline = false;
        let mut standalone = false;
        while index < self.tokens.len() && self.tokens[index].start() < body_start {
            self.tick()?;
            if self
                .excluded_fstring
                .is_some_and(|barrier| self.tokens[index].start() >= barrier.trigger)
            {
                return Err(self.syntax(self.tokens[index].start())?);
            }
            let kind = self.tokens[index].kind();
            if matches!(kind, TokenKind::Newline | TokenKind::NonLogicalNewline) {
                newline = true;
            }
            if let Some(event) = self.event_at(index) {
                if !newline {
                    self.attach(event);
                    inline = true;
                } else if function && !standalone {
                    self.attach(event);
                    standalone = true;
                } else {
                    return Err(self.syntax(self.tokens[index].start())?);
                }
            }
            index += 1;
        }
        if inline && standalone {
            return Err(self.syntax(body_start)?);
        }
        // Colon is used only as an attachment boundary; never change declaration
        // ranges (Ruff includes decorators, corrected separately by the driver).
        debug_assert_eq!(self.tokens[colon].kind(), TokenKind::Colon);
        Ok(())
    }

    fn body(&mut self, body: &[Stmt], depth: usize) -> Result<(), Error> {
        for stmt in body {
            self.node(depth)?;
            match stmt {
                Stmt::Assign(assign) => self.assignment(assign.range())?,
                Stmt::FunctionDef(function) => {
                    self.node(depth + 1)?; // arguments wrapper
                    for arg in function
                        .parameters
                        .posonlyargs
                        .iter()
                        .chain(&function.parameters.args)
                    {
                        self.parameter(&arg.parameter, arg.default(), arg.end(), depth + 2)?;
                    }
                    if let Some(arg) = &function.parameters.vararg {
                        self.parameter(arg, None, arg.end(), depth + 2)?;
                    }
                    for arg in &function.parameters.kwonlyargs {
                        self.parameter(&arg.parameter, arg.default(), arg.end(), depth + 2)?;
                    }
                    if let Some(arg) = &function.parameters.kwarg {
                        self.parameter(arg, None, arg.end(), depth + 2)?;
                    }
                    self.header(&function.body, true)?;
                    self.body(&function.body, depth + 1)?;
                }
                Stmt::ClassDef(class) => self.body(&class.body, depth + 1)?,
                Stmt::For(for_stmt) => {
                    self.header(&for_stmt.body, false)?;
                    self.body(&for_stmt.body, depth + 1)?;
                    self.body(&for_stmt.orelse, depth + 1)?;
                }
                Stmt::With(with_stmt) => {
                    self.header(&with_stmt.body, false)?;
                    self.body(&with_stmt.body, depth + 1)?;
                }
                Stmt::While(while_stmt) => {
                    self.body(&while_stmt.body, depth + 1)?;
                    self.body(&while_stmt.orelse, depth + 1)?;
                }
                Stmt::If(if_stmt) => {
                    self.body(&if_stmt.body, depth + 1)?;
                    for clause in &if_stmt.elif_else_clauses {
                        self.node(depth + 1)?;
                        self.body(&clause.body, depth + 2)?;
                    }
                }
                Stmt::Try(try_stmt) => {
                    self.body(&try_stmt.body, depth + 1)?;
                    for handler in &try_stmt.handlers {
                        self.node(depth + 1)?;
                        let ExceptHandler::ExceptHandler(handler) = handler;
                        self.body(&handler.body, depth + 2)?;
                    }
                    self.body(&try_stmt.orelse, depth + 1)?;
                    self.body(&try_stmt.finalbody, depth + 1)?;
                }
                Stmt::Match(match_stmt) => {
                    for case in &match_stmt.cases {
                        self.node(depth + 1)?;
                        self.body(&case.body, depth + 2)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruff_python_ast::PythonVersion;
    use ruff_python_parser::{parse_unchecked, Mode, ParseOptions};

    fn parse(text: &str) -> Parsed<Mod> {
        let parsed = parse_unchecked(
            text,
            ParseOptions::from(Mode::Module)
                .with_target_version(PythonVersion::PY312)
                .with_ast_only(true),
        );
        assert!(
            parsed.has_no_syntax_errors(),
            "synthetic Ruff fixture must be diagnostic-free"
        );
        parsed
    }

    fn plan(text: &str) -> Result<CommentPlan, Error> {
        analyze(text, &parse(text), &mut |_| Ok(()), &mut || false)
    }

    #[test]
    fn observed_wrapper_preserves_reports_charges_and_every_cancellation_poll() {
        for text in [
            "x=1 # type: A\n",
            "def f(a, # type: A\n):\n x=1 # type: B\n",
            "# type: ignore[unit]\nx=1\n",
            "pass # type: A\n",
            "def f(a=A if B\n # type:X\n else C):pass\n",
            "def f(a=\n A\n if B\n # type:X\n else C):pass\n",
            "def f(a=A if B\n # type:ignore\n else C):pass\n",
            "def f(a=lambda first,second,/,*args,keyword,**kwargs\n # type:X\n : first):pass\n",
            "def f(a=lambda first,:\n _Value12\n # ordinary\n # type:ignore\n # type:X\n\n + B):pass\n",
            "def f(a=lambda first,second=1\n # type:X\n : first):pass\n",
            "def f(a=lambda x: A # type:X\n # type:Y\n + B):pass\n",
            "def f(a=lambda x: A # type:X\n + f'{1 # type:Y\n}'):pass\n",
            "def f(a=[x for x # type:X\n in xs]):pass\n",
            "def f(a=[x for x in xs # type:X\n if x]):pass\n",
            "def f(a=[x async # type:X\n for x in xs]):pass\n",
            "def f(a=(x for x # type:X\n in xs)):pass\n",
            "def f(a=(x for x in xs # type:X\n if x)):pass\n",
            "def f(a=(x async # type:X\n for x in xs)):pass\n",
            "def f(a=(yield A # type:X\n)):pass\n",
            "def f(*args: (yield A # type:X\n)):pass\n",
            "def f(a: (yield A # type:X\n)=lambda: B):pass\n",
            "def f(a: (yield A)=(yield B # type:X\n)):pass\n",
            "def f(a=[x async for x in xs for y # type:X\n in ys]):pass\n",
            "def f(a=[x # ordinary\n # type:ignore\n async # type:X\n for x in xs]):pass\n",
            "def f(a=[x for (x) # type:X\n in xs]):pass\n",
            "def f(a=A if B else C, # type:X\n):pass\n",
            "def f(a=_Alpha12 if _Beta34\n # type:X\n # ordinary\n # type:ignore\n else C):pass\n",
            "x=f'{1 # type:Y\n}'\ndef f(a=A if B\n # type:X\n else C):pass\n",
            "def f(a=A if B\n # type:X\n else C):pass\nx=f'{1 # type:Y\n}'\n",
            "def f(a=A if f'{1 # type:Y\n}'\n # type:X\n else C):pass\n",
            "def f(a=f'{1 # type:Y\n}' # type:X\n + B):pass\n",
            "def f(a=f'{1 # type:Y\n}', # type:X\n):pass\n",
            "def f()->f'{1 # type:Y\n}': # type:X\n pass\n",
        ] {
            let parsed = parse(text);
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            let mut total = 0;
            let _ = analyze_module_with_limits(
                text.as_bytes(),
                module,
                parsed.tokens(),
                &mut |_| Ok(()),
                &mut || {
                    total += 1;
                    false
                },
                Limits::default(),
            );
            for cancel_at in 0..=total {
                let mut expected_polls = 0;
                let mut expected_charges = Vec::new();
                let expected = analyze_module_with_limits(
                    text.as_bytes(),
                    module,
                    parsed.tokens(),
                    &mut |bytes| {
                        expected_charges.push(bytes);
                        Ok(())
                    },
                    &mut || {
                        expected_polls += 1;
                        expected_polls == cancel_at
                    },
                    Limits::default(),
                );
                let mut actual_polls = 0;
                let mut actual_charges = Vec::new();
                let mut observed = Vec::new();
                let actual = analyze_module_with_limits_observed(
                    text.as_bytes(),
                    module,
                    parsed.tokens(),
                    &mut |bytes| {
                        actual_charges.push(bytes);
                        Ok(())
                    },
                    &mut || {
                        actual_polls += 1;
                        actual_polls == cancel_at
                    },
                    Limits::default(),
                    &mut |resource| observed.push(resource),
                );
                // Debug includes every plan field and every attachment range.
                assert_eq!(format!("{actual:?}"), format!("{expected:?}"), "{text:?}");
                assert_eq!(actual_polls, expected_polls);
                assert_eq!(actual_charges, expected_charges);
                assert!(observed.is_empty());
                if cancel_at != 0 {
                    assert_eq!(actual.unwrap_err(), Error::Cancelled);
                }
            }
        }
    }

    #[test]
    fn observed_context_limits_report_actual_debits_and_depth_first_rejection() {
        let text =
            "match value:\n case _:\n  class C:\n   def f(a, # type: A\n   ):\n    x=1 # type: B\n";
        let parsed = parse(text);
        let Mod::Module(module) = parsed.syntax() else {
            panic!()
        };
        for (limits, expected) in [
            (
                Limits {
                    nodes: 6,
                    depth: 256,
                },
                ContextResource::Nodes {
                    used: 6,
                    requested: 1,
                    limit: 6,
                },
            ),
            (
                Limits {
                    nodes: 200_000,
                    depth: 5,
                },
                ContextResource::Depth {
                    used: 0,
                    requested: 6,
                    limit: 5,
                },
            ),
            (
                Limits { nodes: 0, depth: 0 },
                ContextResource::Depth {
                    used: 0,
                    requested: 1,
                    limit: 0,
                },
            ),
        ] {
            let mut observed = Vec::new();
            let result = analyze_module_with_limits_observed(
                text.as_bytes(),
                module,
                parsed.tokens(),
                &mut |_| Ok(()),
                &mut || false,
                limits,
                &mut |resource| observed.push(resource),
            );
            assert_eq!(result.unwrap_err(), Error::WorkingLimit);
            assert_eq!(observed, [expected]);
        }
    }

    #[test]
    fn observed_caller_budget_failures_do_not_invent_context_origins() {
        for text in [
            "x=1 # type: A\n",
            "def f(a=lambda first,/,*args,keyword,**kwargs\n # type:X\n : first):pass\n",
            "def f(a=lambda x: A # type:X\n + B):pass\n",
            "def f(a=[x for x # type:X\n in xs]):pass\n",
            "def f(a=[x for x in xs # type:X\n if x]):pass\n",
            "def f(a=[x async # type:X\n for x in xs]):pass\n",
            "def f(a=(x for x # type:X\n in xs)):pass\n",
            "def f(a=(x for x in xs # type:X\n if x)):pass\n",
            "def f(a=(x async # type:X\n for x in xs)):pass\n",
            "def f(a=(yield A # type:X\n)):pass\n",
        ] {
            let parsed = parse(text);
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            for error in [Error::WorkingLimit, Error::Cancelled] {
                let mut observed = Vec::new();
                let mut charges = Vec::new();
                let result = analyze_module_with_limits_observed(
                    text.as_bytes(),
                    module,
                    parsed.tokens(),
                    &mut |bytes| {
                        charges.push(bytes);
                        Err(error)
                    },
                    &mut || false,
                    Limits::default(),
                    &mut |resource| observed.push(resource),
                );
                assert_eq!(result.unwrap_err(), error);
                assert_eq!(charges, [size_of::<Event>() + size_of::<Override>()]);
                assert!(observed.is_empty());
            }
        }
    }

    #[test]
    fn observed_guards_reject_before_increment_and_preserve_cancel_before_overflow() {
        use std::cell::Cell;

        let cancelled = Cell::new(false);
        let polls = Cell::new(0);
        let budget_calls = Cell::new(0);
        let mut observed = Vec::new();
        {
            let mut budget = |_| {
                budget_calls.set(budget_calls.get() + 1);
                Ok(())
            };
            let mut check = || {
                polls.set(polls.get() + 1);
                cancelled.get()
            };
            let mut observe = |resource| observed.push(resource);
            let mut pass = Pass {
                bytes: b"",
                tokens: &[],
                events: Vec::new(),
                excluded_fstring: None,
                budget: &mut budget,
                check: &mut check,
                observe: &mut observe,
                limits: Limits { nodes: 1, depth: 2 },
                plan: CommentPlan {
                    overrides: Vec::new(),
                    working_charge: 0,
                    normalization_work: 0,
                    compatibility_nodes: 0,
                    max_depth: 0,
                    ignore_count: 0,
                },
            };
            pass.node(2).unwrap();
            assert_eq!(pass.node(3), Err(Error::WorkingLimit));
            assert_eq!(pass.node(2), Err(Error::WorkingLimit));
            assert_eq!(pass.plan.compatibility_nodes, 1);
            assert_eq!(pass.plan.max_depth, 2);
            assert_eq!(pass.plan.normalization_work, 3);

            // Exercise real checked arithmetic without enormous fixtures or OOM.
            assert_eq!(pass.reserve(usize::MAX), Err(Error::WorkingLimit));
            assert_eq!(budget_calls.get(), 0);
            assert_eq!(pass.plan.working_charge, 0);
            assert!(pass.events.is_empty());
            assert!(pass.plan.overrides.is_empty());
            pass.plan.normalization_work = usize::MAX;
            cancelled.set(true);
            assert_eq!(pass.tick(), Err(Error::Cancelled));
            assert_eq!(pass.plan.normalization_work, usize::MAX);
            cancelled.set(false);
            assert_eq!(pass.tick(), Err(Error::WorkingLimit));
            assert_eq!(pass.plan.normalization_work, usize::MAX);
            assert_eq!(polls.get(), 5);
        }
        assert_eq!(
            observed,
            [
                ContextResource::Depth {
                    used: 0,
                    requested: 3,
                    limit: 2,
                },
                ContextResource::Nodes {
                    used: 1,
                    requested: 1,
                    limit: 1,
                },
                ContextResource::ArithmeticOverflow,
                ContextResource::ArithmeticOverflow,
            ]
        );
    }

    #[test]
    fn borrowed_module_pass_preserves_text_plans_and_errors() {
        let mut cases = parameter_expression_cases();
        cases.extend(complex_parameter_cases().into_iter().map(|text| (text, 0)));
        cases.extend(delimited_comment_cases());
        cases.extend([
            ("x=1 # type: A\n".to_owned(), 0),
            ("# type: ignore[unit]\nx=1\n".to_owned(), 0),
            ("def f():\n x=1 # type:A\n".to_owned(), 0),
            ("pass # type:A\n".to_owned(), 0),
        ]);
        for (text, _) in cases {
            let parsed = parse(&text);
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            let expected = analyze(&text, &parsed, &mut |_| Ok(()), &mut || false);
            let actual = analyze_module_with_limits(
                text.as_bytes(),
                module,
                parsed.tokens(),
                &mut |_| Ok(()),
                &mut || false,
                Limits::default(),
            );
            match (actual, expected) {
                (Ok(actual), Ok(expected)) => {
                    assert_eq!(actual.working_charge, expected.working_charge);
                    assert_eq!(actual.normalization_work, expected.normalization_work);
                    assert_eq!(actual.compatibility_nodes, expected.compatibility_nodes);
                    assert_eq!(actual.max_depth, expected.max_depth);
                    assert_eq!(actual.ignore_count, expected.ignore_count);
                    let rows = |plan: CommentPlan| {
                        plan.overrides
                            .into_iter()
                            .map(|item| (item.kind, item.raw, item.corrected))
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(rows(actual), rows(expected), "{text:?}");
                }
                (Err(actual), Err(expected)) => assert_eq!(actual, expected, "{text:?}"),
                (actual, expected) => panic!("{text:?}: {actual:?} != {expected:?}"),
            }
        }
    }

    #[test]
    fn byte_payload_gate_excludes_only_malformed_type_and_ignore_comments() {
        use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};

        for (bytes, excluded) in [
            (b"# ordinary \xff\r\nx=1 # type:A\r\n".as_slice(), false),
            (b"#\x0ctype: \xff\nx=1\n".as_slice(), false),
            (b"# Type: \xff\nx=1\n".as_slice(), false),
            (b"# type : \xff\nx=1\n".as_slice(), false),
            (b"x=f'{1 # ordinary \xff\n}'\n".as_slice(), false),
            (b"# type: ignore[unit]\nx=1\n".as_slice(), false),
            (b"x=1 # type: \xff\n".as_slice(), true),
            (b"#\t type: ignore[\xff]\nx=1\n".as_slice(), true),
            (b"# type: ignore\xff\nx=1\n".as_slice(), true),
            (b"x=f'{1 # type: ignore[\xff]\n}'\n".as_slice(), true),
        ] {
            let mut check = || false;
            let parsed = parse_module_checked(
                bytes,
                ParseOptions::from(Mode::Module)
                    .with_target_version(PythonVersion::PY312)
                    .with_ast_only(true),
                ByteParseLimits::default(),
                &mut check,
            )
            .unwrap();
            let gate = check_byte_comment_payloads(bytes, parsed.tokens(), &mut || false);
            if excluded {
                assert_eq!(
                    gate,
                    Err(Error::UnsupportedCategory(
                        "malformed UTF-8 type-comment payload"
                    )),
                    "{bytes:?}"
                );
                continue;
            }
            gate.unwrap();
            parsed.with_module(|module, tokens| {
                let plan = analyze_module_with_limits(
                    bytes,
                    module,
                    tokens,
                    &mut |_| Ok(()),
                    &mut || false,
                    Limits::default(),
                )
                .unwrap();
                if bytes.starts_with(b"# ordinary") {
                    let raw = module.body[0].range();
                    assert_eq!(
                        plan.corrected_range(NodeKind::Assign, raw).end().to_usize(),
                        bytes.len() - 2
                    );
                }
            });
        }
    }

    #[test]
    fn byte_payload_gate_is_cancellable_and_text_wrapper_checks_both_channels() {
        let text = format!(
            "#{}type: ignore[{}]\nx=1\n",
            " ".repeat(512),
            "a".repeat(1024)
        );
        let parsed = parse(&text);
        let mut total = 0;
        check_byte_comment_payloads(text.as_bytes(), parsed.tokens(), &mut || {
            total += 1;
            false
        })
        .unwrap();
        for cancel_at in 1..=total {
            let mut calls = 0;
            assert_eq!(
                check_byte_comment_payloads(text.as_bytes(), parsed.tokens(), &mut || {
                    calls += 1;
                    calls == cancel_at
                }),
                Err(Error::Cancelled)
            );
        }
        for text in ["x=)\n", "type A[T = int] = int\n"] {
            let parsed = parse_unchecked(
                text,
                ParseOptions::from(Mode::Module)
                    .with_target_version(PythonVersion::PY312)
                    .with_ast_only(true),
            );
            assert!(parsed.has_syntax_errors());
            assert_eq!(
                analyze(text, &parsed, &mut |_| Ok(()), &mut || false).unwrap_err(),
                Error::UnsupportedCategory("type-comment pass requires validated AST")
            );
        }
    }

    #[test]
    fn placement_payloads_and_error_lines() {
        for text in [
            "x=1 # type: A[B ! not parsed\n",
            "x=1 # type:\n",
            "x=1; y=2 # type: A\n",
            "for x in xs: # type: A\n pass\n",
            "async for x in xs: # type: A\n pass\n",
            "with a: # type: A\n pass\n",
            "async with a: # type: A\n pass\n",
            "def f(): # type:\n pass\n",
            "async def f(a: T)->R: # type: nonsense\n pass\n",
            "def f():\n # ordinary\n\n# type: nonsense\n pass\n",
            "def f(a: T, # type: A\n /, b=1, # type: B\n *args, # type: C\n c: U=2, # type: D\n **kw # type: E\n): pass\n",
            "def f(a\n # type: A\n): pass\n",
            "x='# type: A'\n",
            "x=f'# type: A {1}'\n",
            "x=f'{1 # type: ignore\n}'\n",
            "#\x0ctype: A\npass\n",
        ] {
            assert!(plan(text).is_ok(), "valid fixture");
        }
        for (text, line) in [
            ("# type: A\nx=1\n", 1),
            ("pass # type: A\n", 1),
            ("x: T=1 # type: A\n", 1),
            ("x+=1 # type: A\n", 1),
            ("x=1; # type: A\n", 1),
            ("if x: # type: A\n pass\n", 1),
            ("for x in xs:\n # type: A\n pass\n", 2),
            ("def f(a, /, # type: A\n):pass\n", 1),
            ("def f(*, # type: A\n a):pass\n", 1),
            ("def f(a # type: A\n, b):pass\n", 2),
            ("def f(a # type: A\n=1):pass\n", 2),
            ("def f(a # type: A\n: T):pass\n", 2),
            ("def f(a: T # type: A\n=1):pass\n", 2),
            ("def f(a: (\n T\n) # type:A\n=1):pass\n", 4),
            ("def f(a # type:A\n # type:B\n=1):pass\n", 2),
            ("def f(a, # type: A\n # type: B\n):pass\n", 2),
            ("def f():\n # type: A\n # type: B\n pass\n", 3),
            ("def f(): # type: A\n # type: B\n pass\n", 3),
            ("def f(): # type: A\n # type: B\n # type: C\n pass\n", 3),
            ("x=(1 # type: A\n)\n", 1),
            ("f(1, # type: A\n)\n", 1),
            ("x=(lambda a: a # type: A\n)\n", 1),
            ("# type:A\ndef f(): # type:A\n # type:B\n pass\n", 1),
            ("def f(*args, # type:A\n b # type:B\n, c):pass\n", 3),
        ] {
            assert_eq!(plan(text).unwrap_err(), Error::Syntax { line }, "{text:?}");
        }
    }

    #[test]
    fn ignore_suffix_boundary_and_lexical_comments_only() {
        for suffix in ["", "_", "!", "[", "[code]", "[malformed", " rest", "\t"] {
            let text = format!("# type: ignore{suffix}\nx=(1 # type: ignore{suffix}\n)\n");
            let plan = plan(&text).unwrap();
            assert_eq!(plan.ignore_count, 2);
            assert!(plan.overrides.is_empty());
        }
        for suffix in ["A", "0", "XYZ", "\u{e9}", "\u{200c}", "\u{a0}"] {
            assert_eq!(
                plan(&format!("# type: ignore{suffix}\n")).unwrap_err(),
                Error::Syntax { line: 1 }
            );
            let text = format!("x=1 # type: ignore{suffix}\n");
            assert_eq!(plan(&text).unwrap().ignore_count, 0);
        }
        let lexical_plan = plan("x='''# type: A\n# type: ignore'''\ny=f'# type: A {1}'\n").unwrap();
        assert!(lexical_plan.overrides.is_empty());
        assert_eq!(lexical_plan.ignore_count, 0);
        assert_eq!(
            plan("x=f'''{(\n1 # type: A\n)}'''\n").unwrap_err(),
            Error::Syntax { line: 1 }
        );
    }

    #[test]
    fn spans_are_end_exclusive_and_propagate_through_suites() {
        for newline in ["\n", "\r\n", "\r"] {
            let text = format!(
                "def f():{newline} x=(1){space}\\{newline} # type: \u{e9}{newline}",
                space = " "
            );
            let parsed = parse(&text);
            let plan = analyze(&text, &parsed, &mut |_| Ok(()), &mut || false).unwrap();
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            let Stmt::FunctionDef(function) = &module.body[0] else {
                panic!()
            };
            let raw = function.body[0].range();
            let corrected = plan.corrected_range(NodeKind::Assign, raw);
            let comment_end = text.find("\u{e9}").unwrap() + "\u{e9}".len();
            assert_eq!(corrected.end().to_usize(), comment_end);
            assert_eq!(corrected.start(), raw.start());
            assert_eq!(
                plan.corrected_range(NodeKind::Statement, function.range())
                    .end(),
                corrected.end()
            );
            assert_eq!(plan.corrected_range(NodeKind::Parameter, raw), raw);
        }
        let text = "def f(a: T,\n # type: A\n b=1,\n # type: B\n *args,\n # type: C\n **kw\n # type: D\n):pass\n";
        let parsed = parse(text);
        let plan = analyze(text, &parsed, &mut |_| Ok(()), &mut || false).unwrap();
        let Mod::Module(module) = parsed.syntax() else {
            panic!()
        };
        let Stmt::FunctionDef(function) = &module.body[0] else {
            panic!()
        };
        for parameter in function.parameters.iter() {
            let parameter = parameter.as_parameter();
            let corrected = plan.corrected_range(NodeKind::Parameter, parameter.range());
            assert_eq!(corrected.start(), parameter.name.start());
            assert_eq!(corrected.end(), parameter.end());
        }
    }

    #[cfg(unix)]
    #[test]
    fn parameter_spans_exclude_defaults_but_keep_annotation_parentheses() {
        let text = "def f(a=1, # type:A\n b: (T)=2, # type:B\n *args: U, # type:C\n **kw # type:D\n):pass\n";
        let parsed = parse(text);
        let plan = analyze(text, &parsed, &mut |_| Ok(()), &mut || false).unwrap();
        assert_eq!(
            selected_spans(text, &parsed, &plan),
            vec![
                [1, 1, 6, 1, 7],
                [1, 2, 1, 2, 7],
                [1, 3, 2, 3, 9],
                [1, 4, 3, 4, 5],
                [2, 0, 0, 5, 6],
            ]
        );
    }

    fn parameter_expression_cases() -> Vec<(String, usize)> {
        let mut cases = Vec::new();
        for (expression, line) in [
            ("A # type:X\n | B", 2),
            ("A | # type:X\n B", 1),
            ("(A # type:X\n | B)", 1),
            ("(A) # type:X\n | B", 2),
            ("A # type:X\n .b", 2),
            ("A. # type:X\n b", 1),
            ("A # type:X\n [B]", 2),
            ("A[B # type:X\n ]", 1),
            ("A(B # type:X\n )", 1),
            ("[A, # type:X\n B]", 1),
            ("{A: # type:X\n B}", 1),
            ("not A # type:X\n and B", 2),
            ("A is # type:X\n not B", 1),
            ("A is not # type:X\n B", 1),
            ("await # type:X\n A", 1),
            ("await A # type:X\n + B", 2),
            ("A # type:X\n if B else C", 2),
            ("A # type:X\n # type:Y\n | B", 2),
            ("A # type:X\n # type:ignore\n | B", 3),
            ("A # type:X\n # ordinary\n | B", 3),
            ("A # type:ignore\n | B", 0),
            ("\"A\" # type:X\n \"B\"", 2),
            ("f\"{A}\" # type:X\n + B", 2),
            ("... # type:X\n or B", 2),
            ("match # type:X\n | case", 2),
            ("(lambda x: x)(A) # type:X\n + B", 2),
            ("(A if B else C) # type:X\n + D", 2),
            ("[x for x in xs] # type:X\n + B", 2),
            ("[x # type:X\n for x in xs]", 1),
            ("A # type:X\r\n | B", 2),
            ("A | # type:X\r B", 1),
        ] {
            for slot in [
                "a: EXPR",
                "a=EXPR",
                "*, a=EXPR",
                "*args: EXPR",
                "**kw: EXPR",
                "a: T=EXPR",
            ] {
                for leader in ["def f(", "async def f("] {
                    cases.push((
                        format!("{leader}{}):pass\n", slot.replace("EXPR", expression)),
                        line,
                    ));
                }
            }
        }
        cases.extend([
            (
                "# type:earlier\ndef f(a: A # type:X\n | B):pass\n".to_owned(),
                1,
            ),
            (
                "# type:earlier\ndef f(a=A if B\n # type:X\n else C):pass\n".to_owned(),
                1,
            ),
            ("def f(a=1, /, b=A # type:X\n + B):pass\n".to_owned(), 2),
            ("def f(*args: *A # type:X\n | B):pass\n".to_owned(), 2),
            (
                "def f(a: (lambda x: x)=A # type:X\n + B):pass\n".to_owned(),
                2,
            ),
            ("def f(a=A if B else C, # type:X\n):pass\n".to_owned(), 0),
        ]);
        cases
    }

    fn complex_parameter_cases() -> Vec<String> {
        let mut cases = Vec::new();
        for expression in [
            "A if B\n # type:X\n else C",
            "lambda x\n # type:X\n : x",
            "lambda x: A # type:X\n + B",
            "[x for x # type:X\n in xs]",
            "[x for x in xs # type:X\n if x]",
            "(yield A # type:X\n)",
            "[x async # type:X\n for x in xs]",
        ] {
            for slot in [
                "a: EXPR",
                "a=EXPR",
                "*, a=EXPR",
                "*args: EXPR",
                "**kw: EXPR",
                "a: T=EXPR",
            ] {
                cases.push(format!(
                    "def f({}):pass\n",
                    slot.replace("EXPR", expression)
                ));
            }
        }
        cases
    }

    #[test]
    fn parameter_expression_comments_match_locations_or_explicitly_exclude_complex_prefixes() {
        for (text, line) in parameter_expression_cases() {
            let actual = plan(&text);
            if line == 0 {
                assert!(actual.is_ok(), "{text:?}: {actual:?}");
            } else {
                assert_eq!(actual.unwrap_err(), Error::Syntax { line }, "{text:?}");
            }
        }
        for (index, text) in complex_parameter_cases().into_iter().enumerate() {
            assert_eq!(
                plan(&text).unwrap_err(),
                if (6..18).contains(&index) {
                    Error::Syntax { line: 2 }
                } else {
                    Error::Syntax { line: 1 }
                },
                "{text:?}"
            );
            assert!(plan(&text.replace("# type:X", "# type:ignore")).is_ok());
        }
    }

    fn delimited_comment_cases() -> Vec<(String, usize)> {
        let mut cases = Vec::new();
        for (expression, line) in [
            ("[x for x # type:X\n in xs]", 1),
            ("[x for x in xs # type:X\n if x]", 1),
            ("(yield A # type:X\n)", 1),
            ("[x async # type:X\n for x in xs]", 1),
            ("(x for x # type:X\n in xs)", 1),
            ("(x for x in xs # type:X\n if x)", 1),
            ("(x async # type:X\n for x in xs)", 1),
            ("[\n x\n for\n x\n # type:X\n in xs]", 5),
            ("[\n x\n for\n x\n in\n xs\n # type:X\n if x]", 7),
            ("(\n yield\n A\n # type:X\n)", 4),
            ("[\n x\n async\n # type:X\n for x in xs]", 4),
            ("(\n x\n for\n x\n # type:X\n in xs)", 5),
            ("(\n x\n for\n x\n in\n xs\n # type:X\n if x)", 7),
            ("(\n x\n async\n # type:X\n for x in xs)", 4),
        ] {
            for slot in [
                "a: EXPR",
                "a=EXPR",
                "*, a=EXPR",
                "*args: EXPR",
                "**kw: EXPR",
                "a: T=EXPR",
            ] {
                for leader in ["def f(", "async def f("] {
                    for newline in ["\n", "\r\n", "\r"] {
                        cases.push((
                            format!("{leader}{}):pass\n", slot.replace("EXPR", expression))
                                .replace('\n', newline),
                            line,
                        ));
                    }
                }
            }
        }
        cases.extend([
            (
                "def f(a=[match for case # type:X\n in type]):pass\n".to_owned(),
                1,
            ),
            (
                "def f(a=(match for case in type # type:X\n if case)):pass\n".to_owned(),
                1,
            ),
            ("def f(a=(yield _Value12 # type:X\n)):pass\n".to_owned(), 1),
            (
                "def f(a=[x # ordinary\n # type:ignore\n async # type:X\n for x in xs]):pass\n"
                    .to_owned(),
                3,
            ),
            (
                "def f(a=[x async for x # type:X\n in xs]):pass\n".to_owned(),
                1,
            ),
            (
                "def f(a=(x async for x in xs # type:X\n if x)):pass\n".to_owned(),
                1,
            ),
            (
                "def f(a=[x for x # type:X\n in xs for y in ys]):pass\n".to_owned(),
                1,
            ),
            ("def f(a=(x # type:X\n for x in xs)):pass\n".to_owned(), 1),
            (
                "# type:earlier\ndef f(a=[x for x # type:X\n in xs]):pass\n".to_owned(),
                1,
            ),
            (
                "x=1 # type:attached\ndef f(a=(x for x # type:X\n in xs)):pass\n".to_owned(),
                2,
            ),
            (
                "def f(a=[x for x in xs # type:X\n if x]):pass\nx=f'{1 # type:Y\n}'\n".to_owned(),
                1,
            ),
            (
                "def f(a=(yield A # type:X\n), b=f'{1 # type:Y\n}'):pass\n".to_owned(),
                1,
            ),
            (
                "def f(a: (yield A # type:X\n)=lambda: B):pass\n".to_owned(),
                1,
            ),
            (
                "def f(a: (yield A)=(yield B # type:X\n)):pass\n".to_owned(),
                1,
            ),
        ]);
        cases
    }

    fn delimited_decline_cases() -> Vec<String> {
        [
            "def f(a={x for x # type:X\n in xs}):pass\n",
            "def f(a={x:x for x # type:X\n in xs}):pass\n",
            "def f(a=(yield from A # type:X\n)):pass\n",
            "def f(a=([x for x # type:X\n in xs])):pass\n",
            "def f(a=((x for x # type:X\n in xs))):pass\n",
            "def f(a=((yield A # type:X\n))):pass\n",
            "def f(a=[(x) for x # type:X\n in xs]):pass\n",
            "def f(a=[x for (x) # type:X\n in xs]):pass\n",
            "def f(a=[x for x in (xs) # type:X\n if x]):pass\n",
            "def f(a=[x+y for x # type:X\n in xs]):pass\n",
            "def f(a=[x for x in xs+ys # type:X\n if x]):pass\n",
            "def f(a=[\u{e9} for x # type:X\n in xs]):pass\n",
            "def f(a=[x for \u{e9} # type:X\n in xs]):pass\n",
            "def f(a=(yield \u{e9} # type:X\n)):pass\n",
            "def f(a=\\\n [x for x # type:X\n in xs]):pass\n",
            "def f(a=[x for x \\\n # type:X\n in xs]):pass\n",
            "def f(a=[[x for x # type:X\n in xs]]):pass\n",
            "def f(a=[x for x in xs for y # type:X\n in ys]):pass\n",
            "def f(a=[x async for x in xs for y # type:X\n in ys]):pass\n",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    }

    fn delimited_success_cases() -> Vec<String> {
        // Seven base families, six slots and sync/async; one newline spelling.
        delimited_comment_cases()
            .into_iter()
            .take(252)
            .step_by(3)
            .map(|(text, _)| {
                text.replace("# type:X", "# type:ignore[unit]")
                    .replace("):pass\n", ", # type:outer\n):pass\n")
            })
            .collect()
    }

    fn delimited_fstring_barrier_cases() -> Vec<(String, usize)> {
        [
            (
                "x=f'{1 # type:Y\n}'\ndef f(a=[x for x # type:X\n in xs]):pass\n",
                1,
            ),
            (
                "x=f'{1 # type:Y\n}'\ndef f(a=(x async # type:X\n for x in xs)):pass\n",
                1,
            ),
            ("def f(a: f'{1 # type:Y\n}'=(yield A # type:X\n)):pass\n", 1),
        ]
        .into_iter()
        .map(|(source, line)| (source.to_owned(), line))
        .collect()
    }

    #[test]
    fn delimited_comments_prove_only_concrete_open_root_prefixes() {
        let cases = delimited_comment_cases();
        assert_eq!(cases.len(), 518);
        for (text, line) in cases {
            assert_eq!(plan(&text).unwrap_err(), Error::Syntax { line }, "{text:?}");
            if !text.contains("# type:earlier") && !text.contains("# type:Y") {
                assert!(plan(&text.replace("# type:X", "# type:ignore")).is_ok());
            }
        }
        for text in delimited_decline_cases() {
            assert_eq!(
                plan(&text).unwrap_err(),
                Error::UnsupportedCategory(COMPLEX_PARAMETER_COMMENT),
                "{text:?}"
            );
        }
        for (text, line) in delimited_fstring_barrier_cases() {
            assert_eq!(plan(&text).unwrap_err(), Error::Syntax { line }, "{text:?}");
        }
        // Header cuts need not become exclusions when the old ordinary path
        // already rejects them; they are outside the new concrete proof.
        for text in [
            "def f(a=[\u{e9} # type:X\n for x in xs]):pass\n",
            "def f(a=[(x) # type:X\n for x in xs]):pass\n",
        ] {
            assert_eq!(plan(text).unwrap_err(), Error::Syntax { line: 1 });
        }
        let success = delimited_success_cases();
        assert_eq!(success.len(), 84);
        for text in success {
            let parsed = parse(&text);
            let plan = analyze(&text, &parsed, &mut |_| Ok(()), &mut || false).unwrap();
            assert_eq!(plan.ignore_count, 1);
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            let Stmt::FunctionDef(function) = &module.body[0] else {
                panic!()
            };
            for parameter in function.parameters.iter() {
                let parameter = parameter.as_parameter();
                assert_eq!(
                    plan.corrected_range(NodeKind::Parameter, parameter.range()),
                    TextRange::new(parameter.name.start(), parameter.end()),
                    "{text:?}"
                );
            }
        }
    }

    fn conditional_comment_cases() -> Vec<(String, usize)> {
        let mut cases = Vec::new();
        for (expression, line) in [
            ("A if B\n # type:X\n else C", 1),
            ("A\n if B\n # type:X\n else C", 1),
            (
                "\n A\n if B\n # ordinary\n # type:ignore[unit]\n # type:X\n else C",
                2,
            ),
            ("match if case\n # type:X\n else C", 1),
        ] {
            for slot in [
                "a: EXPR",
                "a=EXPR",
                "*, a=EXPR",
                "*args: EXPR",
                "**kw: EXPR",
                "a: T=EXPR",
            ] {
                for leader in ["def f(", "async def f("] {
                    for newline in ["\n", "\r\n", "\r"] {
                        cases.push((
                            format!("{leader}{}):pass\n", slot.replace("EXPR", expression))
                                .replace('\n', newline),
                            line,
                        ));
                    }
                }
            }
        }
        cases.extend([
            (
                "# type:earlier\ndef f(a=\n A if B\n # type:X\n else C):pass\n".to_owned(),
                1,
            ),
            (
                "def f(a=A if B\n # type:X\n else C):pass\nx=f'{1 # type:Y\n}'\n".to_owned(),
                1,
            ),
            (
                "def f(a=A if B\n # type:X\n else C, b=f'{1 # type:Y\n}'):pass\n".to_owned(),
                1,
            ),
        ]);
        cases
    }

    fn lambda_comment_cases() -> Vec<(String, usize)> {
        let mut cases = Vec::new();
        for (expression, line) in [
            ("lambda\n # type:X\n : A", 2),
            ("lambda renamed\n # type:X\n : renamed", 2),
            ("lambda first,second,/,*args,keyword,**kwargs\n # type:X\n : first", 2),
            ("lambda first, # type:X\n second: A", 1),
            ("lambda first,/, # type:X\n *tail,flag,**opts: A", 1),
            ("lambda *,flag, # type:X\n **opts: A", 1),
            ("lambda **opts, # type:X\n : A", 1),
            ("lambda head,: A # type:X\n + B", 2),
            ("lambda head: A # type:X\n .field", 2),
            ("lambda head: A # type:X\n [B]", 2),
            ("lambda: A # type:X\n + B", 2),
            ("lambda first,second,/,*args,keyword,**kwargs: _Value12 # type:X\n + B", 2),
            ("lambda match,case,type: match # type:X\n + case", 2),
            ("lambda x:\n A\n # type:X\n\n + B", 5),
            ("\n lambda first,\n # ordinary\n # type:ignore\n second:\n # ordinary\n A\n # type:X\n # ordinary\n # type:ignore\n + B", 11),
            ("lambda x: A # type:X\n # type:Y\n + B", 2),
            ("lambda x # type:X\n # type:Y\n : A", 1),
        ] {
            for slot in [
                "a: EXPR",
                "a=EXPR",
                "*, a=EXPR",
                "*args: EXPR",
                "**kw: EXPR",
                "a: T=EXPR",
            ] {
                for leader in ["def f(", "async def f("] {
                    for newline in ["\n", "\r\n", "\r"] {
                        cases.push((
                            format!("{leader}{}):pass\n", slot.replace("EXPR", expression))
                                .replace('\n', newline),
                            line,
                        ));
                    }
                }
            }
        }
        cases.extend([
            ("# type:earlier\ndef f(a=lambda x\n # type:X\n : A):pass\n".to_owned(), 1),
            ("# type:earlier\ndef f(a=lambda x: A # type:X\n + B):pass\n".to_owned(), 1),
            ("x=1 # type:attached\ndef f(a=lambda x\n # type:X\n : A):pass\n".to_owned(), 3),
            ("x=1 # type:attached\ndef f(a=lambda x: A # type:X\n + B):pass\n".to_owned(), 3),
            ("def f(a=lambda x\n # type:X\n : f'{1 # type:Y\n}'):pass\n".to_owned(), 2),
            ("def f(a=lambda x: A # type:X\n + f'{1 # type:Y\n}'):pass\n".to_owned(), 2),
            ("def f(a=lambda x: A # type:X\n # ordinary\n # type:ignore\n + f'{1 # type:Y\n}'):pass\n".to_owned(), 4),
            ("def f(a=lambda x: A # type:X\n if f'{1 # type:Y\n}' else B):pass\n".to_owned(), 2),
        ]);
        cases
    }

    fn lambda_decline_cases() -> Vec<String> {
        [
            "def f(a=lambda x=1\n # type:X\n : A):pass\n",
            "def f(a=lambda first, # type:X\n second=1: A):pass\n",
            "def f(a=lambda *,flag=1: A # type:X\n + B):pass\n",
            "def f(a=lambda x: (A # type:X\n + B)):pass\n",
            "def f(a=(lambda x: A # type:X\n + B)):pass\n",
            "def f(a=lambda x: lambda y: A # type:X\n + B):pass\n",
            "def f(a=lambda x: [A # type:X\n for A in B]):pass\n",
            "def f(a=lambda x: \u{e9} # type:X\n + B):pass\n",
            "def f(a=lambda \u{e9}\n # type:X\n : A):pass\n",
            "def f(a=lambda * # type:X\n args: A):pass\n",
            "def f(a=lambda ** # type:X\n kwargs: A):pass\n",
            "def f(a=lambda *, # type:X\n keyword: A):pass\n",
            "def f(a=lambda x: # type:X\n A):pass\n",
            "def f(a=\\\n lambda x: A # type:X\n + B):pass\n",
            "def f(a=lambda x: A \\\n # type:X\n + B):pass\n",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    }

    fn lambda_fstring_barrier_cases() -> Vec<(String, usize)> {
        [
            (
                "x=f'{1 # type:Y\n}'\ndef f(a=lambda x\n # type:X\n : A):pass\n",
                1,
            ),
            (
                "x=f'{1 # type:Y\n}'\ndef f(a=lambda x: A # type:X\n + B):pass\n",
                1,
            ),
            (
                "def f(a: f'{1 # type:Y\n}'=lambda x\n # type:X\n : A):pass\n",
                1,
            ),
        ]
        .into_iter()
        .map(|(source, line)| (source.to_owned(), line))
        .collect()
    }

    fn lambda_success_cases() -> Vec<String> {
        let mut cases = Vec::new();
        for expression in [
            "lambda first,second,/,*args,keyword,**kwargs\n # type:ignore[unit]\n : first",
            "lambda first,: A # type:ignore\n + B",
            "lambda first,/,*,keyword,**kwargs: A + B",
        ] {
            for slot in [
                "a: EXPR",
                "a=EXPR",
                "*, a=EXPR",
                "*args: EXPR",
                "**kw: EXPR",
                "a: T=EXPR",
            ] {
                for leader in ["def f(", "async def f("] {
                    cases.push(format!(
                        "{leader}{}, # type:outer\n):pass\n",
                        slot.replace("EXPR", expression)
                    ));
                }
            }
        }
        cases
    }

    #[test]
    fn lambda_comments_prove_headers_and_completed_body_prefixes() {
        let cases = lambda_comment_cases();
        assert_eq!(cases.len(), 620);
        for (text, line) in cases {
            assert_eq!(plan(&text).unwrap_err(), Error::Syntax { line }, "{text:?}");
        }
        for text in lambda_decline_cases() {
            assert_eq!(
                plan(&text).unwrap_err(),
                Error::UnsupportedCategory(COMPLEX_PARAMETER_COMMENT),
                "{text:?}"
            );
        }
        for (text, line) in lambda_fstring_barrier_cases() {
            assert_eq!(plan(&text).unwrap_err(), Error::Syntax { line }, "{text:?}");
        }
        for text in lambda_success_cases() {
            let parsed = parse(&text);
            let plan = analyze(&text, &parsed, &mut |_| Ok(()), &mut || false).unwrap();
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            let Stmt::FunctionDef(function) = &module.body[0] else {
                panic!()
            };
            for parameter in function.parameters.iter() {
                let parameter = parameter.as_parameter();
                assert_eq!(
                    plan.corrected_range(NodeKind::Parameter, parameter.range()),
                    TextRange::new(parameter.name.start(), parameter.end()),
                    "{text:?}"
                );
            }
        }
    }

    #[test]
    fn lambda_header_stays_unclaimed_and_body_consumption_keeps_later_barriers() {
        for (text, body, line) in [
            ("def f(a=lambda x\n # type:X\n : A):pass\n", false, 2),
            ("def f(a=lambda x: A # type:X\n + B):pass\n", true, 2),
            ("def f(a=[x for x # type:X\n in xs]):pass\n", false, 1),
            ("def f(a=[x for x in xs # type:X\n if x]):pass\n", false, 1),
            ("def f(a=[x async # type:X\n for x in xs]):pass\n", false, 1),
            ("def f(a=(x for x # type:X\n in xs)):pass\n", false, 1),
            ("def f(a=(x for x in xs # type:X\n if x)):pass\n", false, 1),
            ("def f(a=(x async # type:X\n for x in xs)):pass\n", false, 1),
            ("def f(a=(yield A # type:X\n)):pass\n", false, 1),
        ] {
            let parsed = parse(text);
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            let Stmt::FunctionDef(function) = &module.body[0] else {
                panic!()
            };
            let arg = &function.parameters.args[0];
            let tokens: &[Token] = parsed.tokens();
            let comment = tokens
                .iter()
                .position(|token| token.kind() == TokenKind::Comment)
                .unwrap();
            for barrier in [None, Some(tokens[comment].end())] {
                let mut budget = |_| Ok(());
                let mut check = || false;
                let mut observe = |_| panic!("no context resource failure expected");
                let mut pass = Pass {
                    bytes: text.as_bytes(),
                    tokens,
                    events: vec![Event {
                        token: comment,
                        attached: false,
                    }],
                    // Inject the ordering boundary just after TYPE_COMMENT,
                    // before next() reaches the failing continuation token.
                    excluded_fstring: barrier.map(|trigger| FstringFailure {
                        trigger,
                        reported: None,
                    }),
                    budget: &mut budget,
                    check: &mut check,
                    observe: &mut observe,
                    limits: Limits::default(),
                    plan: CommentPlan {
                        overrides: Vec::new(),
                        working_charge: 0,
                        normalization_work: 0,
                        compatibility_nodes: 0,
                        max_depth: 0,
                        ignore_count: 0,
                    },
                };
                let error = pass
                    .parameter_internal(&arg.parameter, arg.default(), arg.end())
                    .unwrap_err();
                assert_eq!(pass.events[0].attached, body);
                assert_eq!(
                    error,
                    if body && barrier.is_some() {
                        Error::UnsupportedCategory(
                            "actual type comment in f-string replacement field",
                        )
                    } else {
                        Error::Syntax { line }
                    }
                );
                assert!(pass.plan.overrides.is_empty());
            }
        }
    }

    #[test]
    fn conditional_comments_use_concrete_atoms_and_trigger_order() {
        let cases = conditional_comment_cases();
        assert_eq!(cases.len(), 147);
        for (text, line) in cases {
            assert_eq!(plan(&text).unwrap_err(), Error::Syntax { line }, "{text:?}");
        }
        for text in [
            "def f(a=(A) if B\n # type:X\n else C):pass\n",
            "def f(a=A if (B)\n # type:X\n else C):pass\n",
            "def f(a=(A if B\n # type:X\n else C)):pass\n",
            "def f(a=A.B if C\n # type:X\n else D):pass\n",
            "def f(a=A if B.C\n # type:X\n else D):pass\n",
            "def f(a=A if B and C\n # type:X\n else D):pass\n",
            "def f(a=A if B\n # type:X\n else C if D else E):pass\n",
            "def f(a=A if B\n # type:X\n # type:Y\n else C):pass\n",
            "def f(a=\u{e9} if B\n # type:X\n else C):pass\n",
            "def f(a=A if \u{e9}\n # type:X\n else C):pass\n",
            "def f(a=f'{A}' if B\n # type:X\n else C):pass\n",
        ] {
            assert_eq!(
                plan(text).unwrap_err(),
                Error::UnsupportedCategory(COMPLEX_PARAMETER_COMMENT),
                "{text:?}"
            );
        }
        for (text, line) in [
            (
                "x=f'{1 # type:Y\n}'\ndef f(a=A if B\n # type:X\n else C):pass\n",
                1,
            ),
            (
                "def f(a: f'{1 # type:Y\n}'=A if B\n # type:X\n else C):pass\n",
                1,
            ),
            (
                "def f(a=A if f'{1 # type:Y\n}'\n # type:X\n else C):pass\n",
                1,
            ),
            ("x=f'{1 # type:Y\n}'\ndef f(a=A # type:X\n + B):pass\n", 1),
            ("x=f'{1 # type:Y\n}'\ndef f(a, # type:X\n):pass\n", 1),
            ("x=f'{1 # type:Y\n}'\ndef f(): # type:X\n pass\n", 1),
            (
                "x=f'{1 # type:Y\n}'\ndef f(a=lambda x\n # type:X\n : x):pass\n",
                1,
            ),
            ("def f(a=f'{1 # type:Y\n}' # type:X\n + B):pass\n", 1),
            ("def f(a=f'{1 # type:Y\n}', # type:X\n):pass\n", 1),
            ("def f()->f'{1 # type:Y\n}': # type:X\n pass\n", 1),
        ] {
            assert_eq!(plan(text).unwrap_err(), Error::Syntax { line }, "{text:?}");
        }
        assert_eq!(
            plan("# type:earlier\nx=f'{1 # type:Y\n}'\ndef f(a=A if B\n # type:X\n else C):pass\n")
                .unwrap_err(),
            Error::Syntax { line: 1 }
        );
    }

    #[test]
    fn backward_syntax_locations_do_not_reorder_comments_or_fstring_barriers() {
        let text = "A\n# type:earlier\n# type:later\n";
        let parsed = parse(text);
        let tokens: &[Token] = parsed.tokens();
        let comments: Vec<usize> = tokens
            .iter()
            .enumerate()
            .filter_map(|(index, token)| (token.kind() == TokenKind::Comment).then_some(index))
            .collect();
        let earlier = tokens[comments[0]].start();
        let later = tokens[comments[1]].start();
        let mut budget = |_| Ok(());
        let mut check = || false;
        let mut observe = |_| panic!("no context resource failure expected");
        let mut pass = Pass {
            bytes: text.as_bytes(),
            tokens,
            events: comments
                .into_iter()
                .map(|token| Event {
                    token,
                    attached: false,
                })
                .collect(),
            excluded_fstring: None,
            budget: &mut budget,
            check: &mut check,
            observe: &mut observe,
            limits: Limits::default(),
            plan: CommentPlan {
                overrides: Vec::new(),
                working_charge: 0,
                normalization_work: 0,
                compatibility_nodes: 0,
                max_depth: 0,
                ignore_count: 0,
            },
        };
        assert_eq!(
            pass.syntax_at(later, TextSize::new(0)).unwrap(),
            Error::Syntax { line: 2 }
        );
        pass.excluded_fstring = Some(FstringFailure {
            trigger: earlier + TextSize::new(1),
            reported: None,
        });
        assert_eq!(
            pass.syntax_at(later, TextSize::new(0)).unwrap(),
            Error::Syntax { line: 2 }
        );
        pass.attach(0);
        assert_eq!(
            pass.syntax_at(later, TextSize::new(0)).unwrap(),
            Error::UnsupportedCategory("actual type comment in f-string replacement field")
        );
    }

    // Independent inputs: expected marks are authored from the PEG retry rules,
    // not from Ruff expression spans or from running the classifier on fixtures.
    fn fstring_prefix_cases() -> Vec<(String, Option<Error>)> {
        let mut cases = Vec::new();
        for (source, line) in [
            ("x=f'{1 # type:X\n}'\n", 1),
            ("x=f'''{(\n1 # type:X\n)}'''\n", 1),
            ("x=f'''{1:\n{2 # type:X\n}}'''\n", 2),
            ("x=f'''{\nread() # type:X\n}'''\n", 2),
            ("x=f'''{\n(\nname # type:X\n)}'''\n", 2),
            ("x=f'''{\n[\nname # type:X\n]}'''\n", 2),
            ("x=f'''{\n(\nread()() # type:X\n)}'''\n", 2),
            ("x=f'''{\nbase\n[\nread()()\n# type:X\n]}'''\n", 3),
            ("x=f'''{\nbase\n(\ninner\n# type:X\n)}'''\n", 3),
            ("x=f'''{\nbase\n[\ninner\n# type:X\n]}'''\n", 3),
            ("x=Fr'''prefix{match()() # type:X\n}'''\n", 1),
            ("x=f'''{0000 # type:X\n}'''\n", 1),
            ("x=f'''{case}{type():ascii{read() # type:X\n}}'''\n", 1),
            (
                "x=f'''{\n# ordinary\n# type:ignore[unit]\nread()\n# type:X\n}'''\n",
                5,
            ),
            ("x=f'''# type:literal\n{read() # type:X\n}'''\n", 2),
            ("x=f'''{a:\n{b:\n{c\n# type:X\n}}}'''\n", 4),
            (
                "def f(a=lambda x: A # type:X\n + f'{read() # type:Y\n}'):pass\n",
                2,
            ),
        ] {
            for newline in ["\n", "\r\n", "\r"] {
                cases.push((source.replace('\n', newline), Some(Error::Syntax { line })));
            }
        }
        // These prefixes exceed CPython's tokenizer nesting premise. Do not
        // attribute the earlier tokenizer failure's class/line to this pass.
        for source in [
            "x=f'''{a:{b:{c:{d:{e:{g:{h # type:X\n}}}}}}}'''\n",
            "x=f'''{a:\n{b:\n{c:\n{d\n# type:X\n}}}}'''\n",
        ] {
            for newline in ["\n", "\r\n", "\r"] {
                cases.push((
                    source.replace('\n', newline),
                    Some(Error::UnsupportedCategory(
                        "actual type comment in f-string replacement field",
                    )),
                ));
            }
        }
        for source in [
            "x=f'{1+2 # type:X\n}'\n",
            "x=f'''{a!r:{b # type:X\n}}'''\n",
            "x=f'''{a+b:{c # type:X\n}}'''\n",
            "x=f'''{a+b}{c # type:X\n}'''\n",
            "x=f'''{a!r}{c # type:X\n}'''\n",
            "x=f'''{f'{a}'}{b # type:X\n}'''\n",
            "x=f'''{a+b # type:X\n}{c # type:Y\n}'''\n",
            "x=f'''{a=}{b # type:X\n}'''\n",
            "x=f'''\\x41{a # type:X\n}'''\n",
            "x=f'''\u{e9}{a # type:X\n}'''\n",
            "x=f'''{a \\\n # type:X\n}'''\n",
            "x=f'''{((a # type:X\n))}'''\n",
            "x=f'''{a:{b:{c:{d:{e:{g:{h:{i # type:X\n}}}}}}}}'''\n",
            "def f(a=lambda x=1 # type:X\n : A):pass\nx=f'{1 # type:Y\n}'\n",
        ] {
            let reason = if source.starts_with("def ") {
                COMPLEX_PARAMETER_COMMENT
            } else {
                "actual type comment in f-string replacement field"
            };
            cases.push((source.to_owned(), Some(Error::UnsupportedCategory(reason))));
        }
        for source in [
            "x=f'''# type:literal {read()}'''\n",
            "x=f'''{read() # ordinary\n}'''\n",
            "x=f'''{read() # type:ignore[unit]\n}'''\n",
            "x=f'''{read() # ordinary\n=}'''\n",
        ] {
            cases.push((source.to_owned(), None));
        }
        for (digits, expected) in [
            (64, Some(Error::Syntax { line: 1 })),
            (
                65,
                Some(Error::UnsupportedCategory(
                    "actual type comment in f-string replacement field",
                )),
            ),
        ] {
            cases.push((
                format!("x=f'{{{} # type:X\n}}'\n", "1".repeat(digits)),
                expected,
            ));
        }
        for prefix in [
            "x=f'{1+2 # type:Y\n}'\n",
            "x=f'''{a!r:{b # type:Y\n}}'''\n",
            "x=f'''{f'{a}'}{b # type:Y\n}'''\n",
        ] {
            for suffix in [
                "def f(a=lambda x\n # type:X\n : A):pass\n",
                "def f(a=[x for x # type:X\n in xs]):pass\n",
                "def f(a=(yield A # type:X\n)):pass\n",
                "def f(a, # type:X\n):pass\n",
                "def f(): # type:X\n pass\n",
            ] {
                cases.push((
                    format!("{prefix}{suffix}"),
                    Some(Error::UnsupportedCategory(
                        "actual type comment in f-string replacement field",
                    )),
                ));
            }
            cases.push((
                format!("# type:earlier\n{prefix}"),
                Some(Error::Syntax { line: 1 }),
            ));
            cases.push((
                format!("def f(a=A if B\n # type:X\n else C):pass\n{prefix}"),
                Some(Error::Syntax { line: 1 }),
            ));
        }
        cases
    }

    #[test]
    fn fstring_prefix_marks_are_bounded_and_do_not_skip_unproved_prefixes() {
        let cases = fstring_prefix_cases();
        assert_eq!(cases.len(), 98);
        for (source, expected) in cases {
            assert_eq!(plan(&source).err(), expected, "{source:?}");
            let parsed = parse(&source);
            let Mod::Module(module) = parsed.syntax() else {
                panic!()
            };
            let mut observed = Vec::new();
            let actual = analyze_module_with_limits_observed(
                source.as_bytes(),
                module,
                parsed.tokens(),
                &mut |_| Ok(()),
                &mut || false,
                Limits::default(),
                &mut |resource| observed.push(resource),
            );
            assert_eq!(actual.err(), expected, "{source:?}");
            assert!(
                observed.is_empty(),
                "proof scope is not a quota: {source:?}"
            );
        }
    }

    #[test]
    fn conditional_byte_comments_keep_payload_gate_and_opaque_ordinary_bytes() {
        use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};

        for (bytes, malformed_payload, line) in [
            (
                b"def f(a=A if B\n # ordinary \xff\n # type:X\n else C):pass\n".as_slice(),
                false,
                1,
            ),
            (
                b"def f(a=A if B\n # type:\xff\n else C):pass\n".as_slice(),
                true,
                0,
            ),
            (
                b"def f(a=A if B\n # type:ignore[\xff]\n else C):pass\n".as_slice(),
                true,
                0,
            ),
            (
                b"def f(a=[x for x # ordinary \xff\n # type:X\n in xs]):pass\n".as_slice(),
                false,
                2,
            ),
            (
                b"def f(a=(x async # type:\xff\n for x in xs)):pass\n".as_slice(),
                true,
                0,
            ),
            (
                b"def f(a=(yield A # type:ignore[\xff]\n)):pass\n".as_slice(),
                true,
                0,
            ),
            (
                b"def f(a=(x for x # ordinary \xff\n # type:X\n in xs)):pass\n".as_slice(),
                false,
                2,
            ),
            (
                b"def f(a=(yield A # ordinary \xff\n # type:X\n)):pass\n".as_slice(),
                false,
                2,
            ),
        ] {
            let mut cancel = || false;
            let parsed = parse_module_checked(
                bytes,
                ParseOptions::from(Mode::Module)
                    .with_target_version(PythonVersion::PY312)
                    .with_ast_only(true),
                ByteParseLimits::default(),
                &mut cancel,
            )
            .unwrap();
            let gate = check_byte_comment_payloads(bytes, parsed.tokens(), &mut || false);
            if malformed_payload {
                assert_eq!(
                    gate,
                    Err(Error::UnsupportedCategory(
                        "malformed UTF-8 type-comment payload"
                    ))
                );
                continue;
            }
            gate.unwrap();
            parsed.with_module(|module, tokens| {
                for error in [None, Some(Error::WorkingLimit), Some(Error::Cancelled)] {
                    let mut observed = Vec::new();
                    let mut charges = Vec::new();
                    let actual = analyze_module_with_limits_observed(
                        bytes,
                        module,
                        tokens,
                        &mut |bytes| {
                            charges.push(bytes);
                            error.map_or(Ok(()), Err)
                        },
                        &mut || false,
                        Limits::default(),
                        &mut |resource| observed.push(resource),
                    );
                    assert_eq!(actual.unwrap_err(), error.unwrap_or(Error::Syntax { line }));
                    assert_eq!(charges, [size_of::<Event>() + size_of::<Override>()]);
                    assert!(observed.is_empty());
                }
            });
        }
    }

    #[test]
    fn parameter_internal_scans_are_cancelable_including_exclusion_paths() {
        for text in [
            "def f(a: (lambda x: x)(A) # type:X\n + B):pass\n",
            "def f(a=A if B\n # type:X\n else C):pass\n",
            "def f(a=lambda first,second,/,*args,keyword,**kwargs\n # type:X\n : first):pass\n",
            "def f(a=lambda first,:\n _Value12\n # ordinary\n # type:ignore\n # type:X\n\n + B):pass\n",
            "def f(a=lambda first,second=1\n # type:X\n : first):pass\n",
            "def f(a=[x for x # type:X\n in xs]):pass\n",
            "def f(a=[x for x in xs # type:X\n if x]):pass\n",
            "def f(a=[x async # type:X\n for x in xs]):pass\n",
            "def f(a=(x for x # type:X\n in xs)):pass\n",
            "def f(a=(x for x in xs # type:X\n if x)):pass\n",
            "def f(a=(x async # type:X\n for x in xs)):pass\n",
            "def f(a=(yield _Value12 # type:X\n)):pass\n",
            "def f(*args: (yield A # type:X\n)):pass\n",
            "def f(a=[x # ordinary\n # type:ignore\n async for x in xs # type:X\n if x]):pass\n",
            "def f(a=(x # type:X\n for x in xs)):pass\n",
            "def f(a=[x for (x) # type:X\n in xs]):pass\n",
            "def f(a=[x for x in xs if x # type:X\n ]):pass\n",
            "def f(a=[x for \u{e9} # type:X\n in xs]):pass\n",
            "def f(a=[x for x \\\n # type:X\n in xs]):pass\n",
        ] {
            let parsed = parse(text);
            let mut checkpoints = 0;
            assert!(analyze(text, &parsed, &mut |_| Ok(()), &mut || {
                checkpoints += 1;
                false
            })
            .is_err());
            for cancel_at in 0..checkpoints {
                let mut calls = 0;
                assert!(matches!(
                    analyze(text, &parsed, &mut |_| Ok(()), &mut || {
                        let cancelled = calls == cancel_at;
                        calls += 1;
                        cancelled
                    }),
                    Err(Error::Cancelled)
                ));
            }
        }
    }

    #[test]
    fn charge_cancellation_and_separate_compatibility_limits() {
        let text =
            "match value:\n case _:\n  class C:\n   def f(a, # type: A\n   ):\n    x=1 # type: B\n";
        let parsed = parse(text);
        let mut charged = 0;
        let plan = analyze(
            text,
            &parsed,
            &mut |bytes| {
                charged += bytes;
                Ok(())
            },
            &mut || false,
        )
        .unwrap();
        assert_eq!(plan.working_charge, charged);
        assert_eq!(charged, 2 * (size_of::<Event>() + size_of::<Override>()));
        assert_eq!(plan.compatibility_nodes, 7); // match, case, class, def, arguments, arg, assign
        assert_eq!(plan.max_depth, 6);
        let work = plan.normalization_work;
        drop(plan); // caller may refund `charged` only now
        for cancel_at in 0..work {
            let mut calls = 0;
            let result = analyze(text, &parsed, &mut |_| Ok(()), &mut || {
                let cancelled = calls == cancel_at;
                calls += 1;
                cancelled
            });
            assert!(matches!(result, Err(Error::Cancelled)));
        }
        assert!(matches!(
            analyze(
                text,
                &parsed,
                &mut |_| Err(Error::WorkingLimit),
                &mut || false
            ),
            Err(Error::WorkingLimit)
        ));
        for limits in [
            Limits {
                nodes: 6,
                depth: 256,
            },
            Limits {
                nodes: 200_000,
                depth: 5,
            },
        ] {
            assert!(matches!(
                analyze_with_limits(text, &parsed, &mut |_| Ok(()), &mut || false, limits),
                Err(Error::WorkingLimit)
            ));
        }
    }

    #[cfg(unix)]
    fn oracle_cases() -> Vec<String> {
        let mut cases = Vec::new();
        for suffix in [
            "",
            "_",
            "!",
            "[",
            "[code]",
            "[malformed",
            " rest",
            "\t",
            "A",
            "0",
            "XYZ",
            "\u{e9}",
            "\u{200c}",
            "\u{a0}",
        ] {
            for context in [
                "# type: ignoreSUFFIX\npass\n",
                "x=1 # type: ignoreSUFFIX\n",
                "x=(1 # type: ignoreSUFFIX\n)\n",
                "pass # type: ignoreSUFFIX\n",
                "def f(a, # type: ignoreSUFFIX\n):pass\n",
                "def f(): # type: ignoreSUFFIX\n pass\n",
                "class C: # type: ignoreSUFFIX\n pass\n",
            ] {
                cases.push(context.replace("SUFFIX", suffix));
            }
        }
        for parameter in ["a", "a: T", "a=1", "a: T=1", "*a", "*a: T", "**a", "**a: T"] {
            for placement in [
                ", # type:A\n",
                ",\n # type:A\n",
                " # type:A\n",
                "\n # type:A\n",
                " # type:A\n,\n",
                ", # type:A\n # type:B\n",
            ] {
                cases.push(format!("def f({parameter}{placement}):pass\n"));
            }
        }
        for asynchronous in ["", "async "] {
            for inline in ["", " # type:A", " # type:ignore", " # ordinary"] {
                for standalone in [
                    "",
                    " # type:B\n",
                    " # ordinary\n # type:B\n",
                    " # type:B\n # type:C\n",
                ] {
                    cases.push(format!(
                        "{asynchronous}def f(a: T)->R:{inline}\n{standalone} pass\n"
                    ));
                }
            }
        }
        for statement in [
            "x=1",
            "x: T=1",
            "x+=1",
            "pass",
            "return 1",
            "break",
            "continue",
            "del x",
            "raise E",
            "assert x",
            "import p",
            "from p import x",
            "global x",
            "nonlocal x",
            "f()",
            "type A = int",
        ] {
            for marker in ["A", "ignore"] {
                cases.push(format!("{statement} # type: {marker}\n"));
            }
        }
        for header in [
            "class C",
            "if x",
            "while x",
            "for x in xs",
            "async for x in xs",
            "with a",
            "async with a",
            "def f()",
            "async def f()",
        ] {
            for marker in ["A", "ignore"] {
                cases.push(format!("{header}: # type: {marker}\n pass\n"));
            }
        }
        for newline in ["\n", "\r\n", "\r"] {
            for body in [
                "x=(\n 1\n) # type: A\n",
                "x=1 \\\n # type: \u{e9}\n",
                "def f():\n x=1 \\\n # type: A\n",
                "class C:\n if x:\n  y=1 \\\n # type: A\n",
                "x=1; y=2 # type:\n",
                "x=1; # type: A\n",
                "def f(a,\n # type: A\n):pass\n",
                "def f(): # type: A\n # type: B\n pass\n",
            ] {
                cases.push(body.replace('\n', newline));
            }
        }
        for source in [
            "x=1 #type : A\n",
            "x=1 #\x0ctype: A\n",
            "x=1 #\ttype: A\n",
            "x=1 #  type: A\n",
            "x=1 # type:\x0cignore\n",
            "x=1 # type:\x0bignore\n",
            "x=1 # type: [not an annotation!!\n",
            "# type:\npass\n",
            "x=1 \\\n # ordinary\n # type: A\n",
            "x='''# type: A\n# type: ignore'''\n",
            "x=f'# type: A {1}'\n",
            "x=f'{1 # type: ignore\n}'\n",
            "x=f'''{(\n1 # type: ignore\n)}'''\n",
            "x=(lambda a: a # type: A\n)\n",
            "f(1, # type: A\n)\n",
            "x=[1, # type: A\n]\n",
            "x={1:2, # type: A\n}\n",
            "x=[a # type: A\n for a in b]\n",
            "@dec # type: A\ndef f():pass\n",
            "@dec # type: ignore\ndef f():pass\n",
            "def f():\n# type: A\n pass\n",
            "def f():\n\n # ordinary\n # type: A\n pass\n",
            "def f():\\\n # type: A\n pass\n",
            "def f(): # type:A\n # type:B\n @dec\n def g():pass\n",
            "def f(): # type:A\n # type:B\n # type:C\n pass\n",
            "def f(a # type:A\n=1):pass\n",
            "def f(a: T # type:A\n=1):pass\n",
            "def f(a, /, # type:A\n):pass\n",
            "def f(*, # type:A\n a):pass\n",
            "def f(a, # type:A\n /, b=1, # type:B\n *args: T, # type:C\n c: U=2, # type:D\n **kw # type:E\n):pass\n",
            "def f(a: (\n T\n),\n # type:A\n b=2):pass\n",
            "for x in xs:\n # type:A\n pass\n",
            "with a:\n # type:A\n pass\n",
            "with (a, # type:A\n b):pass\n",
            "with (a, b): # type:A\n pass\n",
            "for x in xs: # type:A\n pass\nelse: # type:B\n pass\n",
            "try: # type:A\n pass\nexcept:pass\n",
            "try:\n x=1 # type:A\nexcept E:\n x=2 # type:B\nelse:\n x=3 # type:C\nfinally:\n x=4 # type:D\n",
            "try:\n pass\nexcept* E:\n x=1 # type:A\n",
            "if a:\n x=1 # type:A\nelif b:\n x=2 # type:B\nelse:\n x=3 # type:C\n",
            "while a:\n x=1 # type:A\nelse:\n x=2 # type:B\n",
            "match a:\n case [x] if b:\n  x=1 # type:A\n case _:\n  x=2 # type:B\n",
            "match a: # type:A\n case _:pass\n",
            "match a:\n case _: # type:A\n  pass\n",
            "def f(a, / # type:A\n):pass\n",
            "def f(* # type:A\n, a):pass\n",
            "pass; x=1 # type:A\n",
            "x=y=1 # type:A\n",
            "a,b=(1,2) # type:A\n",
            "with (\n a,\n b,\n): # type:A\n pass\n",
            "async with (a, b): # type:A\n pass\n",
            "def f(a)->(T): # type:A\n pass\n",
            "@dec # type:ignore\nclass C:\n x=1 # type:A\n",
            "def f():\n x=1 # type:A\n\n",
            "def f(*\n args, # type:A\n):pass\n",
            "def f(**\n kw, # type:A\n):pass\n",
            "def f(a: (\n T\n) # type:A\n):pass\n",
            "def f(a, # type:A\n # type:ignore\n b):pass\n",
            "def f(a # type:A\n # type:ignore\n):pass\n",
            "# type:ignore\n\n@dec\nclass C:pass\n",
        ] {
            cases.push(source.to_owned());
        }
        cases
    }

    #[cfg(unix)]
    fn location(text: &str, offset: TextSize) -> (usize, usize) {
        let mut line = 1;
        let mut column = 0;
        let mut cr = false;
        for byte in &text.as_bytes()[..offset.to_usize()] {
            if *byte == b'\r' || (*byte == b'\n' && !cr) {
                line += 1;
                column = 0;
            } else if *byte != b'\n' || !cr {
                column += 1;
            }
            cr = *byte == b'\r';
        }
        (line, column)
    }

    #[cfg(unix)]
    fn selected_spans(text: &str, parsed: &Parsed<Mod>, plan: &CommentPlan) -> Vec<[usize; 5]> {
        let Mod::Module(module) = parsed.syntax() else {
            panic!()
        };
        let row = |kind, range: TextRange| {
            let (line, column) = location(text, range.start());
            let (end_line, end_column) = location(text, range.end());
            [kind, line, column, end_line, end_column]
        };
        let mut rows = Vec::new();
        for statement in &module.body {
            let range = plan.corrected_range(NodeKind::Statement, statement.range());
            let (line, column) = location(text, range.end());
            rows.push([2, 0, 0, line, column]);
            if let Stmt::Assign(assign) = statement {
                rows.push(row(
                    0,
                    plan.corrected_range(NodeKind::Assign, assign.range()),
                ));
            }
            if let Stmt::FunctionDef(function) = statement {
                for parameter in function.parameters.iter() {
                    // AnyParameterRef::range includes the default for ordinary
                    // parameters; production and CPython use the inner arg.
                    let parameter = parameter.as_parameter();
                    let range = plan.corrected_range(NodeKind::Parameter, parameter.range());
                    rows.push(row(1, TextRange::new(parameter.name.start(), range.end())));
                }
            }
        }
        rows.sort_unstable();
        rows
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "requires explicit trusted CPython 3.12.11 / Unicode 15 oracle"]
    fn trusted_type_comment_matrix_acceptance_lines_and_selected_spans() {
        use std::path::PathBuf;
        use std::process::{Command, Stdio};

        #[derive(serde::Deserialize)]
        struct Observation {
            exception: Option<String>,
            line: usize,
            ignores: usize,
            spans: Vec<[usize; 5]>,
        }

        let python = PathBuf::from(
            std::env::var_os("IDEOMANCER_TEST_PYTHON")
                .expect("explicit trusted CPython 3.12.11 executable required"),
        );
        assert!(python.is_absolute(), "trusted oracle path must be absolute");
        let mut cases = oracle_cases();
        assert_eq!(cases.len(), 312, "preserve the complete contextual matrix");
        cases.extend([
            "def f(a # type:A\n: T):pass\n".to_owned(),
            "def f(a # type:A\n: T # type:B\n=1):pass\n".to_owned(),
            "def f(a # type:A\n # type:B\n=1):pass\n".to_owned(),
            "def f(a: (\n T\n) # type:A\n=1):pass\n".to_owned(),
            "def f(a # type:A\r\n=1):pass\r\n".to_owned(),
            "def f(a: T # type:A\r=1):pass\r".to_owned(),
            "# type:X\ndef f(a # type:A\n=1):pass\n".to_owned(),
            "def f(a=1, b: (T)=2):pass\n".to_owned(),
            "def f(a=(\n 1\n), # type:A\n b: (T)=2):pass\n".to_owned(),
            "def f(a=1, # type:A\n b: (T)=2, # type:B\n *args: U, # type:C\n **kw # type:D\n):pass\n".to_owned(),
        ]);
        cases.extend(
            parameter_expression_cases()
                .into_iter()
                .map(|(text, _)| text),
        );
        let complex = complex_parameter_cases();
        cases.extend(
            complex
                .iter()
                .map(|text| text.replace("# type:X", "# type:ignore")),
        );
        let supported_cases = cases.len();
        assert_eq!(
            supported_cases, 742,
            "preserve ordinary and ignore controls"
        );
        cases.extend(complex);
        let complex_cases = cases.len();
        cases.extend([
            "x=f'{1 # type: A\n}'\n".to_owned(),
            "x=f'''{(\n1 # type: A\n)}'''\n".to_owned(),
            "x=f'''{1:\n{2 # type: A\n}}'''\n".to_owned(),
        ]);
        let original_cases = cases.len();
        assert_eq!(original_cases, 787, "preserve every original input");
        let promotions = supported_cases..supported_cases + 42;
        assert_eq!(supported_cases + promotions.len(), 784);
        assert_eq!(original_cases - supported_cases - promotions.len(), 3);
        let synthetic = conditional_comment_cases();
        assert_eq!(synthetic.len(), 147);
        cases.extend(synthetic.into_iter().map(|(text, _)| text));
        let lambda = lambda_comment_cases();
        assert_eq!(lambda.len(), 620);
        cases.extend(lambda.into_iter().map(|(text, _)| text));
        let syntax_cases = cases.len();
        let success = lambda_success_cases();
        assert_eq!(success.len(), 36);
        cases.extend(success);
        let lambda_complex_start = cases.len();
        let declines = lambda_decline_cases();
        assert_eq!(declines.len(), 15);
        cases.extend(declines);
        let lambda_fstring_start = cases.len();
        let barriers = lambda_fstring_barrier_cases();
        assert_eq!(barriers.len(), 3);
        cases.extend(barriers.into_iter().map(|(text, _)| text));
        assert_eq!(cases.len(), 1608);
        let delimited_start = cases.len();
        let delimited = delimited_comment_cases();
        assert_eq!(delimited.len(), 518);
        cases.extend(delimited.into_iter().map(|(text, _)| text));
        let delimited_syntax_end = cases.len();
        let success = delimited_success_cases();
        assert_eq!(success.len(), 84);
        cases.extend(success);
        let delimited_complex_start = cases.len();
        let declines = delimited_decline_cases();
        assert_eq!(declines.len(), 19);
        cases.extend(declines);
        let delimited_fstring_start = cases.len();
        let barriers = delimited_fstring_barrier_cases();
        assert_eq!(barriers.len(), 3);
        cases.extend(barriers.into_iter().map(|(text, _)| text));
        assert_eq!(cases.len(), 2232);
        let fstring_start = cases.len();
        let fstring_cases = fstring_prefix_cases();
        assert_eq!(fstring_cases.len(), 98);
        cases.extend(fstring_cases.iter().map(|(source, _)| source.clone()));
        assert_eq!(cases.len(), 2330);
        // This script only parses independently synthetic strings. It neither
        // evaluates nor compiles/imports their contents. No comment payloads are
        // returned: only acceptance, exception classes/lines, ignores and positions.
        let script = r#"
import ast, json, sys, unicodedata
assert sys.version_info[:3] == (3, 12, 11), sys.version
assert unicodedata.unidata_version == '15.0.0'
result = []
def span(kind, node):
    return [kind, node.lineno, node.col_offset, node.end_lineno, node.end_col_offset]
for source in json.load(sys.stdin):
    try:
        tree = ast.parse(source, type_comments=True)
    except SyntaxError as error:
        result.append(dict(exception=type(error).__name__, line=error.lineno, ignores=0, spans=[]))
        continue
    rows = []
    for node in tree.body:
        rows.append([2, 0, 0, node.end_lineno, node.end_col_offset])
        if isinstance(node, ast.Assign):
            rows.append(span(0, node))
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            args = node.args
            for arg in args.posonlyargs + args.args + args.kwonlyargs:
                rows.append(span(1, arg))
            for arg in (args.vararg, args.kwarg):
                if arg is not None:
                    rows.append(span(1, arg))
    result.append(dict(exception=None, line=0, ignores=len(tree.type_ignores), spans=sorted(rows)))
json.dump(result, sys.stdout)
"#;
        let mut command = Command::new(python);
        command
            .args(["-I", "-S", "-B", "-c", script])
            .current_dir("/")
            .env_clear()
            .env("TMPDIR", "/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let output = crate::analysis::run_bounded(
            command,
            serde_json::to_vec(&cases).unwrap(),
            "trusted type-comment oracle",
        )
        .unwrap();
        let observations: Vec<Observation> = serde_json::from_slice(&output).unwrap();
        assert_eq!(observations.len(), cases.len());
        for (index, (text, expected)) in cases.iter().zip(observations).enumerate() {
            let parsed = parse(text);
            let actual = analyze(text, &parsed, &mut |_| Ok(()), &mut || false);
            if let Some((_, error)) = index
                .checked_sub(fstring_start)
                .and_then(|i| fstring_cases.get(i))
            {
                assert_eq!(
                    actual.as_ref().err().copied(),
                    *error,
                    "case {index}: {text:?}"
                );
                if matches!(error, Some(Error::UnsupportedCategory(_))) {
                    assert_eq!(
                        expected.exception.as_deref(),
                        Some("SyntaxError"),
                        "case {index}"
                    );
                    assert!(expected.line > 0, "case {index}");
                    continue;
                }
            }
            let promoted = promotions.contains(&index)
                || (original_cases..syntax_cases).contains(&index)
                || (delimited_start..delimited_syntax_end).contains(&index)
                || (complex_cases..original_cases).contains(&index)
                || (lambda_fstring_start..delimited_start).contains(&index)
                || (delimited_fstring_start..fstring_start).contains(&index)
                || (index >= fstring_start && actual.is_err());
            if promoted {
                assert_eq!(
                    expected.exception.as_deref(),
                    Some("SyntaxError"),
                    "case {index}: exception class"
                );
                assert!(expected.line > 0, "case {index}: Python must reject");
            }
            let retained_complex = (promotions.end..complex_cases).contains(&index)
                || (lambda_complex_start..lambda_fstring_start).contains(&index)
                || (delimited_complex_start..delimited_fstring_start).contains(&index);
            if (complex_cases..original_cases).contains(&index) {
                assert_eq!(
                    expected.line,
                    [1, 1, 2][index - complex_cases],
                    "original f-string mark"
                );
            }
            if retained_complex {
                assert_eq!(
                    expected.exception.as_deref(),
                    Some("SyntaxError"),
                    "case {index}: excluded exception class"
                );
                assert!(
                    expected.line > 0,
                    "case {index}: Python must reject this finite exclusion"
                );
                assert_eq!(
                    actual.unwrap_err(),
                    Error::UnsupportedCategory(COMPLEX_PARAMETER_COMMENT),
                    "case {index}"
                );
                continue;
            }
            match actual {
                Ok(plan) => {
                    assert_eq!(expected.line, 0, "case {index}: Python rejected");
                    assert_eq!(plan.ignore_count, expected.ignores, "case {index}: ignores");
                    assert_eq!(
                        selected_spans(text, &parsed, &plan),
                        expected.spans,
                        "case {index}: spans"
                    );
                }
                Err(Error::Syntax { line }) => {
                    // New proved families check the exact class above. Older
                    // controls retain their contextual-line-only contract.
                    assert_eq!(line, expected.line, "case {index}: syntax line")
                }
                Err(error) => panic!("case {index}: unexpected compatibility failure {error:?}"),
            }
        }
    }
}
