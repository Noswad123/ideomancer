//! Parser-independent path scopes and helper-order scheduling primitives.
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ScopeId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Error {
    Unsupported,
    WorkingLimit,
    Cancelled,
    Detailed(Failure),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) struct Failure {
    pub(super) site: Site,
    pub(super) cause: Cause,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) enum Cause {
    // An existing helper bound, not an invocation quota or a recoverability policy.
    Bound {
        used: usize,
        requested: usize,
        limit: usize,
    },
    Allocation,
    ArithmeticOverflow,
    Invariant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) enum Site {
    ScopeStorage,
    ScopeParent,
    ScopeDepth,
    ScopeName,
    ChildStorage,
    ChildCollision,
    AliasScope,
    AliasStorage,
    AliasLocal,
    AliasTarget,
    AliasCharge,
    PersistentCharge,
    AliasCollision,
    LookupScope,
    LookupCollision,
    MetadataState,
    MetadataCount,
    MetadataCharge,
    MetadataStorage,
    VisitState,
    VisitCount,
    VisitValue,
    VisitCallee,
    VisitPayload,
    VisitCharge,
    VisitStorage,
    BeforeState,
    BeforeGroups,
    BeforeMetadata,
    AfterState,
}

impl Site {
    fn failure(self, cause: Cause) -> Error {
        Error::Detailed(Failure { site: self, cause })
    }
}

impl Error {
    fn erase(self) -> Self {
        match self {
            Self::Detailed(Failure {
                cause: Cause::Invariant,
                ..
            }) => Self::Unsupported,
            Self::Detailed(_) => Self::WorkingLimit,
            other => other,
        }
    }
}

// A zero charge is a replay checkpoint. Positive charges precede allocation;
// callers retain charges on failure until their whole-file transaction rolls back.
type Result<T> = std::result::Result<T, Error>;

#[derive(Default)]
pub(super) struct AliasScope {
    parent: Option<ScopeId>,
    children: HashMap<[u8; 32], (String, ScopeId)>,
    aliases: HashMap<[u8; 32], (String, String)>,
    depth: usize,
}

#[derive(Default)]
pub(super) struct Projection {
    scopes: Vec<AliasScope>,
}

#[derive(Clone, Copy)]
pub(super) struct AliasId(ScopeId, [u8; 32]);

fn key(text: &str, work: &mut impl FnMut(usize) -> Result<()>) -> Result<[u8; 32]> {
    let mut hash = Sha256::new();
    for chunk in text.as_bytes().chunks(256) {
        work(0)?;
        hash.update(chunk);
    }
    Ok(hash.finalize().into())
}

fn same(a: &str, b: &str, work: &mut impl FnMut(usize) -> Result<()>) -> Result<bool> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.as_bytes().chunks(256).zip(b.as_bytes().chunks(256)) {
        work(0)?;
        if a != b {
            return Ok(false);
        }
    }
    Ok(true)
}

fn copy(text: &str, site: Site, work: &mut impl FnMut(usize) -> Result<()>) -> Result<String> {
    let mut value = String::new();
    value
        .try_reserve_exact(text.len())
        .map_err(|_| site.failure(Cause::Allocation))?;
    for (i, ch) in text.chars().enumerate() {
        if i % 256 == 0 {
            work(0)?;
        }
        value.push(ch);
    }
    Ok(value)
}

impl Projection {
    pub(super) fn root(&mut self, work: &mut impl FnMut(usize) -> Result<()>) -> Result<()> {
        self.root_detailed(work).map_err(Error::erase)
    }

    pub(super) fn root_detailed(
        &mut self,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<()> {
        work(4 * std::mem::size_of::<AliasScope>())?;
        self.scopes
            .try_reserve(1)
            .map_err(|_| Site::ScopeStorage.failure(Cause::Allocation))?;
        self.scopes.push(AliasScope::default());
        Ok(())
    }

    pub(super) fn enter(
        &mut self,
        parent: ScopeId,
        name: &str,
        max_depth: usize,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<ScopeId> {
        self.enter_detailed(parent, name, max_depth, work)
            .map_err(Error::erase)
    }

    pub(super) fn enter_detailed(
        &mut self,
        parent: ScopeId,
        name: &str,
        max_depth: usize,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<ScopeId> {
        work(0)?;
        let scope = self
            .scopes
            .get(parent.0)
            .ok_or_else(|| Site::ScopeParent.failure(Cause::Invariant))?;
        if scope.depth >= max_depth {
            return Err(Site::ScopeDepth.failure(Cause::Bound {
                used: scope.depth,
                requested: 1,
                limit: max_depth,
            }));
        }
        let depth = scope
            .depth
            .checked_add(1)
            .ok_or_else(|| Site::ScopeDepth.failure(Cause::ArithmeticOverflow))?;
        let key = key(name, work)?;
        if let Some((stored, id)) = scope.children.get(&key) {
            return if same(stored, name, work)? {
                Ok(*id)
            } else {
                Err(Site::ChildCollision.failure(Cause::Invariant))
            };
        }
        // Four logical slots cover initial/geometric vector and hash capacity,
        // including control bytes and transient old buffers during growth.
        let charge = (4
            * (std::mem::size_of::<AliasScope>()
                + std::mem::size_of::<([u8; 32], (String, ScopeId))>()
                + 64))
            .checked_add(name.len())
            .ok_or_else(|| Site::ScopeName.failure(Cause::ArithmeticOverflow))?;
        work(charge)?;
        let name = copy(name, Site::ScopeName, work)?;
        self.scopes
            .try_reserve(1)
            .map_err(|_| Site::ScopeStorage.failure(Cause::Allocation))?;
        self.scopes[parent.0]
            .children
            .try_reserve(1)
            .map_err(|_| Site::ChildStorage.failure(Cause::Allocation))?;
        let id = ScopeId(self.scopes.len());
        self.scopes.push(AliasScope {
            parent: Some(parent),
            depth,
            ..AliasScope::default()
        });
        self.scopes[parent.0].children.insert(key, (name, id));
        Ok(id)
    }

    // Returns the replaced target's charge, released only after replacement.
    pub(super) fn import(
        &mut self,
        scope: ScopeId,
        local: &str,
        prefix: &str,
        name: &str,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<usize> {
        self.import_detailed(scope, local, prefix, name, work)
            .map_err(Error::erase)
    }

    pub(super) fn import_detailed(
        &mut self,
        scope: ScopeId,
        local: &str,
        prefix: &str,
        name: &str,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<usize> {
        work(0)?;
        let key = key(local, work)?;
        let aliases = &mut self
            .scopes
            .get_mut(scope.0)
            .ok_or_else(|| Site::AliasScope.failure(Cause::Invariant))?
            .aliases;
        let old = if let Some((stored, target)) = aliases.get(&key) {
            if !same(stored, local, work)? {
                return Err(Site::AliasCollision.failure(Cause::Invariant));
            }
            Some(target.len())
        } else {
            None
        };
        let size = prefix
            .len()
            .checked_add(usize::from(!prefix.is_empty()))
            .and_then(|n| n.checked_add(name.len()))
            .ok_or_else(|| Site::AliasTarget.failure(Cause::ArithmeticOverflow))?;
        let entry = if old.is_none() {
            local
                .len()
                .checked_add(4 * (std::mem::size_of::<([u8; 32], (String, String))>() + 64))
                .ok_or_else(|| Site::AliasLocal.failure(Cause::ArithmeticOverflow))?
        } else {
            0
        };
        work(
            size.checked_add(entry)
                .ok_or_else(|| Site::AliasCharge.failure(Cause::ArithmeticOverflow))?,
        )?;
        let mut target = String::new();
        target
            .try_reserve_exact(size)
            .map_err(|_| Site::AliasTarget.failure(Cause::Allocation))?;
        for part in [prefix, if prefix.is_empty() { "" } else { "." }, name] {
            for (i, ch) in part.chars().enumerate() {
                if i % 256 == 0 {
                    work(0)?;
                }
                target.push(ch);
            }
        }
        if let Some(old) = old {
            aliases.get_mut(&key).unwrap().1 = target;
            Ok(old)
        } else {
            let local = copy(local, Site::AliasLocal, work)?;
            aliases
                .try_reserve(1)
                .map_err(|_| Site::AliasStorage.failure(Cause::Allocation))?;
            aliases.insert(key, (local, target));
            Ok(0)
        }
    }

    // Resolve exactly once at the nearest lexical prefix. Targets stay unclipped.
    pub(super) fn lookup(
        &self,
        scope: ScopeId,
        head: &str,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<Option<AliasId>> {
        self.lookup_detailed(scope, head, work)
            .map_err(Error::erase)
    }

    pub(super) fn lookup_detailed(
        &self,
        mut scope: ScopeId,
        head: &str,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<Option<AliasId>> {
        let key = key(head, work)?;
        loop {
            work(0)?;
            let current = self
                .scopes
                .get(scope.0)
                .ok_or_else(|| Site::LookupScope.failure(Cause::Invariant))?;
            if let Some((stored, _)) = current.aliases.get(&key) {
                if !same(stored, head, work)? {
                    return Err(Site::LookupCollision.failure(Cause::Invariant));
                }
                return Ok(Some(AliasId(scope, key)));
            }
            let Some(parent) = current.parent else {
                return Ok(None);
            };
            scope = parent;
        }
    }

    pub(super) fn target(&self, id: AliasId) -> &str {
        &self.scopes[id.0 .0].aliases[&id.1].1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DefinitionKind {
    Function,
    Class,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Metadata,
    Arguments,
    Bases,
    Keywords,
    Body,
    Decorators,
    Return,
    TypeParameters,
}

pub(super) struct CallFact {
    pub(super) kind: &'static str,
    pub(super) value: String,
}

pub(super) struct CallObservation {
    pub(super) line: usize,
    pub(super) end: usize,
    pub(super) value: String,
    // Deliberately unresolved until the scheduled visit, under its owner.
    pub(super) callee: String,
    // Emitted at this call's span under the replay owner, never a capture snapshot.
    pub(super) preceding: Option<CallFact>,
}

pub(super) struct Shape {
    pub(super) line: usize,
    pub(super) end: usize,
    pub(super) value: String,
}

pub(super) enum HeaderMetadata {
    Parameter {
        order: u8,
        name: String,
        line: usize,
        end: usize,
        annotation: Option<String>,
        default: Option<Shape>,
    },
    Base(Shape),
    Return(Shape),
}

pub(super) enum HeaderEvent {
    Metadata(HeaderMetadata),
    Visit(CallObservation),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HeaderGroup {
    PositionalOnlyAnnotations,
    PositionalAnnotations,
    VarargAnnotation,
    KeywordOnlyAnnotations,
    KeywordDefaults,
    KwargAnnotation,
    PositionalDefaults,
    Bases,
    Keywords,
    Decorators,
    ReturnAnnotation,
    TypeParameters,
}

impl HeaderGroup {
    pub(super) const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Default)]
pub(super) struct HeaderSchedule {
    metadata: Vec<Option<HeaderMetadata>>,
    // Arguments/bases/keywords precede Body; decorators/return/type params follow.
    // Capture is not syntax admission; each frontend owns its header-call guards.
    visits: [Vec<CallObservation>; 12],
    state: u8,
    kind: Option<DefinitionKind>,
}

impl HeaderSchedule {
    pub(super) fn stage(
        &mut self,
        metadata: HeaderMetadata,
        text: usize,
        limit: usize,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<usize> {
        self.stage_detailed(metadata, text, limit, work)
            .map_err(Error::erase)
    }

    pub(super) fn stage_detailed(
        &mut self,
        metadata: HeaderMetadata,
        text: usize,
        limit: usize,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<usize> {
        work(0)?;
        if self.state != 0 {
            return Err(Site::MetadataState.failure(Cause::Invariant));
        }
        if self.metadata.len() >= limit {
            return Err(Site::MetadataCount.failure(Cause::Bound {
                used: self.metadata.len(),
                requested: 1,
                limit,
            }));
        }
        // Lowering has already charged the incoming owned text. Retain that
        // charge (or a conservative replacement) plus container growth/transients.
        let charge = (4 * std::mem::size_of::<Option<HeaderMetadata>>())
            .checked_add(text)
            .ok_or_else(|| Site::MetadataCharge.failure(Cause::ArithmeticOverflow))?;
        work(charge)?;
        self.metadata
            .try_reserve(1)
            .map_err(|_| Site::MetadataStorage.failure(Cause::Allocation))?;
        self.metadata.push(Some(metadata));
        Ok(charge)
    }

    pub(super) fn capture_visit(
        &mut self,
        group: HeaderGroup,
        call: CallObservation,
        limit: usize,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<()> {
        self.capture_visit_detailed(group, call, limit, work)
            .map_err(Error::erase)
    }

    pub(super) fn capture_visit_detailed(
        &mut self,
        group: HeaderGroup,
        call: CallObservation,
        limit: usize,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<()> {
        work(0)?;
        if self.state != 0 {
            return Err(Site::VisitState.failure(Cause::Invariant));
        }
        let count = self
            .visits
            .iter()
            .try_fold(0usize, |n, group| n.checked_add(group.len()))
            .ok_or_else(|| Site::VisitCount.failure(Cause::ArithmeticOverflow))?;
        if count >= limit {
            return Err(Site::VisitCount.failure(Cause::Bound {
                used: count,
                requested: 1,
                limit,
            }));
        }
        if call.value.len() > 512 {
            return Err(Site::VisitValue.failure(Cause::Bound {
                used: 0,
                requested: call.value.len(),
                limit: 512,
            }));
        }
        if call.callee.len() > 512 {
            return Err(Site::VisitCallee.failure(Cause::Bound {
                used: 0,
                requested: call.callee.len(),
                limit: 512,
            }));
        }
        let preceding = if let Some(fact) = &call.preceding {
            if fact.value.capacity() > 32 * 1024 {
                return Err(Site::VisitPayload.failure(Cause::Bound {
                    used: 0,
                    requested: fact.value.capacity(),
                    limit: 32 * 1024,
                }));
            }
            fact.value
                .capacity()
                .checked_add(std::mem::size_of::<CallFact>())
                .ok_or_else(|| Site::VisitPayload.failure(Cause::ArithmeticOverflow))?
        } else {
            0
        };
        // Incoming text is already charged by lowering; this additional fixed
        // allowance conservatively double-charges its bounded retained strings.
        // The producer must precharge payload construction. The old 1024-byte
        // allowance does not cover metadata; charge its capacity/control separately.
        let charge = (4 * std::mem::size_of::<CallObservation>())
            .checked_add(1024)
            .and_then(|n| n.checked_add(preceding))
            .ok_or_else(|| Site::VisitCharge.failure(Cause::ArithmeticOverflow))?;
        work(charge)?;
        self.visits[group.index()]
            .try_reserve(1)
            .map_err(|_| Site::VisitStorage.failure(Cause::Allocation))?;
        self.visits[group.index()].push(call);
        Ok(())
    }

    pub(super) fn before(
        &mut self,
        kind: DefinitionKind,
        check: &mut impl FnMut() -> Result<()>,
        emit: &mut impl FnMut(HeaderEvent) -> Result<()>,
    ) -> Result<()> {
        self.before_detailed(kind, check, emit)
            .map_err(Error::erase)
    }

    pub(super) fn before_detailed(
        &mut self,
        kind: DefinitionKind,
        check: &mut impl FnMut() -> Result<()>,
        emit: &mut impl FnMut(HeaderEvent) -> Result<()>,
    ) -> Result<()> {
        use HeaderGroup::*;
        check()?;
        if self.state != 0 {
            return Err(Site::BeforeState.failure(Cause::Invariant));
        }
        // Poison before consuming: a failed drain cannot be resumed as a prefix.
        self.state = 3;
        self.kind = Some(kind);
        let invalid = match kind {
            DefinitionKind::Function => {
                !self.visits[Bases.index()].is_empty() || !self.visits[Keywords.index()].is_empty()
            }
            DefinitionKind::Class => {
                self.visits[..Bases.index()]
                    .iter()
                    .any(|group| !group.is_empty())
                    || !self.visits[ReturnAnnotation.index()].is_empty()
            }
        };
        if invalid {
            return Err(Site::BeforeGroups.failure(Cause::Invariant));
        }
        for order in 0..=4 {
            for item in &mut self.metadata {
                check()?;
                let rank = match item {
                    Some(HeaderMetadata::Parameter { order, .. })
                        if kind == DefinitionKind::Function && *order <= 2 =>
                    {
                        *order
                    }
                    Some(HeaderMetadata::Base(_)) if kind == DefinitionKind::Class => 3,
                    Some(HeaderMetadata::Return(_)) if kind == DefinitionKind::Function => 4,
                    Some(_) => return Err(Site::BeforeMetadata.failure(Cause::Invariant)),
                    None => continue,
                };
                if rank == order {
                    emit(HeaderEvent::Metadata(item.take().unwrap()))?;
                }
            }
        }
        let groups: &[HeaderGroup] = match kind {
            // ast.arguments field order, distinct from parameter metadata order:
            // posonlyargs, args, vararg, kwonlyargs, kw_defaults, kwarg, defaults.
            DefinitionKind::Function => &[
                PositionalOnlyAnnotations,
                PositionalAnnotations,
                VarargAnnotation,
                KeywordOnlyAnnotations,
                KeywordDefaults,
                KwargAnnotation,
                PositionalDefaults,
            ],
            DefinitionKind::Class => &[Bases, Keywords],
        };
        for &group in groups {
            for call in std::mem::take(&mut self.visits[group.index()]) {
                check()?;
                emit(HeaderEvent::Visit(call))?;
            }
        }
        self.state = 1;
        Ok(())
    }

    pub(super) fn after(
        &mut self,
        kind: DefinitionKind,
        check: &mut impl FnMut() -> Result<()>,
        emit: &mut impl FnMut(HeaderEvent) -> Result<()>,
    ) -> Result<()> {
        self.after_detailed(kind, check, emit).map_err(Error::erase)
    }

    pub(super) fn after_detailed(
        &mut self,
        kind: DefinitionKind,
        check: &mut impl FnMut() -> Result<()>,
        emit: &mut impl FnMut(HeaderEvent) -> Result<()>,
    ) -> Result<()> {
        use HeaderGroup::*;
        check()?;
        if self.state != 1 || self.kind != Some(kind) {
            return Err(Site::AfterState.failure(Cause::Invariant));
        }
        self.state = 3;
        let groups: &[HeaderGroup] = match kind {
            DefinitionKind::Function => &[Decorators, ReturnAnnotation, TypeParameters],
            DefinitionKind::Class => &[Decorators, TypeParameters],
        };
        for &group in groups {
            for call in std::mem::take(&mut self.visits[group.index()]) {
                check()?;
                emit(HeaderEvent::Visit(call))?;
            }
        }
        self.state = 2;
        Ok(())
    }
}

#[cfg(test)]
impl DefinitionKind {
    // Metadata runs under the pushed owner, before generic_visit's field groups.
    pub(super) fn phases(self) -> impl Iterator<Item = Phase> {
        use Phase::*;
        let groups: &'static [Phase] = match self {
            Self::Function => &[
                Metadata,
                Arguments,
                Body,
                Decorators,
                Return,
                TypeParameters,
            ],
            Self::Class => &[Metadata, Bases, Keywords, Body, Decorators, TypeParameters],
        };
        groups.iter().copied()
    }
}

// Intrusive call chains have no queue allocation or renderer edges. A parent
// concatenates child chains in helper order, each edge a constant number of times.
#[derive(Clone, Copy, Default)]
pub(super) struct Calls {
    pub(super) first: Option<usize>,
    pub(super) last: Option<usize>,
}

impl Calls {
    pub(super) fn append(&mut self, other: Self, mut link: impl FnMut(usize, Option<usize>)) {
        if let Some(first) = other.first {
            if let Some(last) = self.last {
                link(last, Some(first));
            } else {
                self.first = Some(first);
            }
            self.last = other.last;
            link(other.last.unwrap(), None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unlimited(_: usize) -> Result<()> {
        Ok(())
    }

    fn metadata() -> HeaderMetadata {
        HeaderMetadata::Return(Shape {
            line: 1,
            end: 1,
            value: "R".into(),
        })
    }

    #[test]
    fn detailed_bounds_retain_actual_sites_and_operands() {
        let mut p = Projection::default();
        p.root_detailed(&mut unlimited).unwrap();
        let child = p
            .enter_detailed(ScopeId(0), "child", 2, &mut unlimited)
            .unwrap();
        assert_eq!(
            p.enter_detailed(child, "nested", 1, &mut unlimited),
            Err(Site::ScopeDepth.failure(Cause::Bound {
                used: 1,
                requested: 1,
                limit: 1
            }))
        );
        let mut s = HeaderSchedule::default();
        s.stage_detailed(metadata(), 1, 1, &mut unlimited).unwrap();
        assert_eq!(
            s.stage_detailed(metadata(), 1, 1, &mut unlimited),
            Err(Site::MetadataCount.failure(Cause::Bound {
                used: 1,
                requested: 1,
                limit: 1
            }))
        );
        use HeaderGroup::{Decorators, PositionalDefaults};
        s.capture_visit_detailed(Decorators, observation(Decorators), 2, &mut unlimited)
            .unwrap();
        s.capture_visit_detailed(
            PositionalDefaults,
            observation(PositionalDefaults),
            2,
            &mut unlimited,
        )
        .unwrap();
        assert_eq!(
            s.capture_visit_detailed(Decorators, observation(Decorators), 2, &mut unlimited),
            Err(Site::VisitCount.failure(Cause::Bound {
                used: 2,
                requested: 1,
                limit: 2
            }))
        );
        for site in [Site::VisitValue, Site::VisitCallee, Site::VisitPayload] {
            let mut call = observation(Decorators);
            let (requested, limit) = match site {
                Site::VisitValue => {
                    call.value = "x".repeat(513);
                    (513, 512)
                }
                Site::VisitCallee => {
                    call.callee = "x".repeat(513);
                    (513, 512)
                }
                Site::VisitPayload => {
                    // The existing bound is capacity, including empty payloads.
                    let value = String::with_capacity(32 * 1024 + 1);
                    let capacity = value.capacity();
                    call.preceding = Some(CallFact {
                        kind: "metadata",
                        value,
                    });
                    (capacity, 32 * 1024)
                }
                _ => unreachable!(),
            };
            let mut trace = Vec::new();
            assert_eq!(
                s.capture_visit_detailed(Decorators, call, 3, &mut |n| {
                    trace.push(n);
                    Ok(())
                }),
                Err(site.failure(Cause::Bound {
                    used: 0,
                    requested,
                    limit
                }))
            );
            assert_eq!(trace, [0]);
        }
        assert_eq!(s.metadata.len(), 1);
        assert_eq!(s.visits.iter().map(Vec::len).sum::<usize>(), 2);
        let mut call = observation(Decorators);
        call.value = "\u{e9}".repeat(256);
        call.callee = "x".repeat(512);
        call.preceding = Some(CallFact {
            kind: "metadata",
            value: String::with_capacity(32 * 1024),
        });
        s.capture_visit_detailed(Decorators, call, 3, &mut unlimited)
            .unwrap();
    }

    #[test]
    fn detailed_stage_overflow_is_not_a_callback_budget_failure() {
        let mut s = HeaderSchedule::default();
        let mut trace = Vec::new();
        assert_eq!(
            s.stage_detailed(metadata(), usize::MAX, 1, &mut |n| {
                trace.push(n);
                Ok(())
            }),
            Err(Site::MetadataCharge.failure(Cause::ArithmeticOverflow))
        );
        assert_eq!(trace, [0]);
        assert!(s.metadata.is_empty());
        assert_eq!(s.state, 0);
        assert_eq!(
            s.stage(metadata(), usize::MAX, 1, &mut unlimited),
            Err(Error::WorkingLimit)
        );
    }

    #[test]
    fn detailed_scope_and_collision_invariants_are_distinct() {
        let mut p = Projection::default();
        assert_eq!(
            p.enter_detailed(ScopeId(0), "x", 1, &mut unlimited),
            Err(Site::ScopeParent.failure(Cause::Invariant))
        );
        assert_eq!(
            p.import_detailed(ScopeId(0), "x", "", "y", &mut unlimited),
            Err(Site::AliasScope.failure(Cause::Invariant))
        );
        assert!(matches!(
            p.lookup_detailed(ScopeId(0), "x", &mut unlimited),
            Err(Error::Detailed(Failure {
                site: Site::LookupScope,
                cause: Cause::Invariant
            }))
        ));
        p.root_detailed(&mut unlimited).unwrap();
        let hash = key("x", &mut unlimited).unwrap();
        p.scopes[0]
            .children
            .insert(hash, ("collision".into(), ScopeId(0)));
        p.scopes[0]
            .aliases
            .insert(hash, ("collision".into(), "target".into()));
        assert_eq!(
            p.enter_detailed(ScopeId(0), "x", 1, &mut unlimited),
            Err(Site::ChildCollision.failure(Cause::Invariant))
        );
        assert_eq!(
            p.import_detailed(ScopeId(0), "x", "", "y", &mut unlimited),
            Err(Site::AliasCollision.failure(Cause::Invariant))
        );
        assert!(matches!(
            p.lookup_detailed(ScopeId(0), "x", &mut unlimited),
            Err(Error::Detailed(Failure {
                site: Site::LookupCollision,
                cause: Cause::Invariant
            }))
        ));
        assert_eq!(p.scopes.len(), 1);
        assert_eq!(p.scopes[0].aliases[&hash].1, "target");
    }

    #[test]
    fn detailed_schedule_invariants_preserve_poisoning() {
        use DefinitionKind::{Class, Function};
        use HeaderGroup::Bases;
        let mut s = HeaderSchedule::default();
        assert_eq!(
            s.after_detailed(Function, &mut || Ok(()), &mut |_| Ok(())),
            Err(Site::AfterState.failure(Cause::Invariant))
        );
        s.capture_visit_detailed(Bases, observation(Bases), 1, &mut unlimited)
            .unwrap();
        assert_eq!(
            s.before_detailed(Function, &mut || Ok(()), &mut |_| panic!(
                "invalid groups emitted"
            )),
            Err(Site::BeforeGroups.failure(Cause::Invariant))
        );
        assert_eq!(s.state, 3);
        assert_eq!(
            s.before_detailed(Function, &mut || Ok(()), &mut |_| Ok(())),
            Err(Site::BeforeState.failure(Cause::Invariant))
        );
        assert_eq!(
            s.stage_detailed(metadata(), 1, 1, &mut unlimited),
            Err(Site::MetadataState.failure(Cause::Invariant))
        );
        assert_eq!(
            s.capture_visit_detailed(Bases, observation(Bases), 1, &mut unlimited),
            Err(Site::VisitState.failure(Cause::Invariant))
        );
        for kind in [Class, Function] {
            let mut s = HeaderSchedule::default();
            let invalid = if kind == Class {
                metadata()
            } else {
                HeaderMetadata::Parameter {
                    order: 3,
                    name: "x".into(),
                    line: 1,
                    end: 1,
                    annotation: None,
                    default: None,
                }
            };
            s.stage_detailed(invalid, 1, 1, &mut unlimited).unwrap();
            assert_eq!(
                s.before_detailed(kind, &mut || Ok(()), &mut |_| panic!(
                    "invalid metadata emitted"
                )),
                Err(Site::BeforeMetadata.failure(Cause::Invariant))
            );
            assert_eq!(s.state, 3);
        }
        let mut s = HeaderSchedule::default();
        s.before_detailed(Function, &mut || Ok(()), &mut |_| Ok(()))
            .unwrap();
        assert_eq!(
            s.after_detailed(Class, &mut || Ok(()), &mut |_| Ok(())),
            Err(Site::AfterState.failure(Cause::Invariant))
        );
        assert_eq!(s.state, 1);
        s.after_detailed(Function, &mut || Ok(()), &mut |_| Ok(()))
            .unwrap();
        assert_eq!(
            s.after_detailed(Function, &mut || Ok(()), &mut |_| Ok(())),
            Err(Site::AfterState.failure(Cause::Invariant))
        );
    }

    // Run identical operations through either surface, including copy checkpoints,
    // reuse, replacement, lexical lookup, and a missing alias.
    fn projection_sequence(
        detailed: bool,
        work: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<Vec<String>> {
        let mut p = Projection::default();
        if detailed {
            p.root_detailed(work)
        } else {
            p.root(work)
        }?;
        let long = "\u{e9}".repeat(300);
        let mut targets = Vec::new();
        let mut scope = ScopeId(0);
        for (local, prefix, name) in [
            ("probe", "outer", "eval"),
            ("probe", "", long.as_str()),
            ("probe", "safe", "exec"),
            ("other", "inner", "read"),
        ] {
            let replaced = if detailed {
                p.import_detailed(scope, local, prefix, name, work)
            } else {
                p.import(scope, local, prefix, name, work)
            }?;
            targets.push(replaced.to_string());
            let entered = if detailed {
                p.enter_detailed(ScopeId(0), "owner", 4, work)
            } else {
                p.enter(ScopeId(0), "owner", 4, work)
            }?;
            scope = entered;
            for head in [local, "probe", "missing"] {
                let id = if detailed {
                    p.lookup_detailed(scope, head, work)
                } else {
                    p.lookup(scope, head, work)
                }?;
                targets.push(id.map_or("missing", |id| p.target(id)).to_owned());
            }
        }
        Ok(targets)
    }

    #[test]
    fn detailed_projection_matches_legacy_success_and_every_callback_failure() {
        let mut legacy = Vec::new();
        let expected = projection_sequence(false, &mut |n| {
            legacy.push(n);
            Ok(())
        })
        .unwrap();
        let mut detailed = Vec::new();
        assert_eq!(
            projection_sequence(true, &mut |n| {
                detailed.push(n);
                Ok(())
            })
            .unwrap(),
            expected
        );
        assert_eq!(legacy, detailed);
        for error in [
            Error::Cancelled,
            Error::WorkingLimit,
            Error::Unsupported,
            Site::AfterState.failure(Cause::Invariant),
        ] {
            for stop in 0..detailed.len() {
                let mut trace = Vec::new();
                assert_eq!(
                    projection_sequence(true, &mut |n| {
                        trace.push(n);
                        if trace.len() == stop + 1 {
                            Err(error)
                        } else {
                            Ok(())
                        }
                    }),
                    Err(error)
                );
                assert_eq!(trace, detailed[..=stop]);
            }
        }
    }

    fn schedule_sequence(
        detailed: bool,
        kind: DefinitionKind,
        work: &mut impl FnMut(usize) -> Result<()>,
        check: &mut impl FnMut() -> Result<()>,
        emit: &mut impl FnMut(HeaderEvent) -> Result<()>,
    ) -> Result<()> {
        use HeaderGroup::*;
        let mut s = HeaderSchedule::default();
        let metadata = if kind == DefinitionKind::Function {
            metadata()
        } else {
            HeaderMetadata::Base(Shape {
                line: 1,
                end: 1,
                value: "Base".into(),
            })
        };
        if detailed {
            s.stage_detailed(metadata, 4, 1, work)
        } else {
            s.stage(metadata, 4, 1, work)
        }?;
        let groups: &[HeaderGroup] = if kind == DefinitionKind::Function {
            &[
                PositionalOnlyAnnotations,
                PositionalAnnotations,
                VarargAnnotation,
                KeywordOnlyAnnotations,
                KeywordDefaults,
                KwargAnnotation,
                PositionalDefaults,
                Decorators,
                ReturnAnnotation,
                TypeParameters,
            ]
        } else {
            &[Bases, Keywords, Decorators, TypeParameters]
        };
        for &group in groups.iter().rev() {
            let mut call = observation(group);
            call.preceding = Some(CallFact {
                kind: "metadata",
                value: "payload".into(),
            });
            if detailed {
                s.capture_visit_detailed(group, call, 12, work)
            } else {
                s.capture_visit(group, call, 12, work)
            }?;
        }
        if detailed {
            s.before_detailed(kind, check, emit)
        } else {
            s.before(kind, check, emit)
        }?;
        if detailed {
            s.after_detailed(kind, check, emit)
        } else {
            s.after(kind, check, emit)
        }
    }

    #[test]
    fn detailed_schedule_matches_legacy_output_and_poll_debit_order() {
        use std::cell::RefCell;
        for kind in [DefinitionKind::Function, DefinitionKind::Class] {
            let mut runs = Vec::new();
            for detailed in [false, true] {
                let trace = RefCell::new(Vec::new());
                let mut output = Vec::new();
                schedule_sequence(
                    detailed,
                    kind,
                    &mut |n| {
                        trace.borrow_mut().push(("work", n));
                        Ok(())
                    },
                    &mut || {
                        trace.borrow_mut().push(("check", 0));
                        Ok(())
                    },
                    &mut |event| {
                        trace.borrow_mut().push(("emit", 0));
                        output.push(match event {
                            HeaderEvent::Metadata(
                                HeaderMetadata::Return(shape) | HeaderMetadata::Base(shape),
                            ) => shape.value,
                            HeaderEvent::Visit(call) => format!(
                                "{}:{}:{}:{}:{}",
                                call.line,
                                call.end,
                                call.value,
                                call.callee,
                                call.preceding.unwrap().value
                            ),
                            _ => panic!("unexpected metadata"),
                        });
                        Ok(())
                    },
                )
                .unwrap();
                runs.push((trace.into_inner(), output));
            }
            assert_eq!(runs[0], runs[1]);
            let expected = &runs[1].0;
            for error in [
                Error::Cancelled,
                Error::WorkingLimit,
                Error::Unsupported,
                Site::ScopeParent.failure(Cause::Invariant),
            ] {
                for stop in 0..expected.len() {
                    let trace = RefCell::new(Vec::new());
                    let record = |kind, n| {
                        let mut trace = trace.borrow_mut();
                        trace.push((kind, n));
                        if trace.len() == stop + 1 {
                            Err(error)
                        } else {
                            Ok(())
                        }
                    };
                    assert_eq!(
                        schedule_sequence(
                            true,
                            kind,
                            &mut |n| record("work", n),
                            &mut || record("check", 0),
                            &mut |_| record("emit", 0)
                        ),
                        Err(error)
                    );
                    assert_eq!(*trace.borrow(), expected[..=stop]);
                }
            }
        }
    }

    #[test]
    fn detailed_failure_carrier_is_bounded_copy_serializable_and_keeps_auto_traits() {
        fn traits<
            T: Copy + Send + Sync + Unpin + std::panic::UnwindSafe + std::panic::RefUnwindSafe,
        >() {
        }
        traits::<Failure>();
        traits::<Error>();
        assert!(std::mem::size_of::<Failure>() <= 5 * std::mem::size_of::<usize>());
        let failure = Failure {
            site: Site::VisitCount,
            cause: Cause::Bound {
                used: 2,
                requested: 1,
                limit: 2,
            },
        };
        assert_eq!(
            serde_json::to_value(failure).unwrap(),
            serde_json::json!({"site": "VisitCount", "cause": {"Bound": {"used": 2, "requested": 1, "limit": 2}}})
        );
        for cause in [
            Cause::Bound {
                used: 2,
                requested: 1,
                limit: 2,
            },
            Cause::ArithmeticOverflow,
            Cause::Invariant,
            Cause::Allocation,
        ] {
            // Allocation mapping is synthetic only: no allocator/OOM injection.
            let error = Site::MetadataStorage.failure(cause);
            assert_eq!(
                error.erase(),
                if cause == Cause::Invariant {
                    Error::Unsupported
                } else {
                    Error::WorkingLimit
                }
            );
            serde_json::to_value(Failure {
                site: Site::MetadataStorage,
                cause,
            })
            .unwrap();
        }
        for error in [Error::WorkingLimit, Error::Cancelled, Error::Unsupported] {
            assert_eq!(error.erase(), error);
        }
    }

    fn target<'a>(p: &'a Projection, scope: ScopeId, head: &str) -> Option<&'a str> {
        p.lookup(scope, head, &mut unlimited)
            .unwrap()
            .map(|id| p.target(id))
    }

    #[test]
    fn projection_path_aliases_nearest_overwrite_once_and_restore() {
        let mut p = Projection::default();
        p.root(&mut unlimited).unwrap();
        let root = ScopeId::default();
        p.import(root, "probe", "outer", "eval", &mut unlimited)
            .unwrap();
        let owner = p.enter(root, "Owner", 4, &mut unlimited).unwrap();
        let inner = p.enter(owner, "inner", 4, &mut unlimited).unwrap();
        assert_eq!(target(&p, inner, "probe"), Some("outer.eval"));
        p.import(owner, "probe", "safe", "read", &mut unlimited)
            .unwrap();
        assert_eq!(target(&p, inner, "probe"), Some("safe.read"));
        assert_eq!(target(&p, root, "probe"), Some("outer.eval"));
        p.import(inner, "probe", "", "other", &mut unlimited)
            .unwrap();
        p.import(inner, "other", "nested", "exec", &mut unlimited)
            .unwrap();
        assert_eq!(target(&p, inner, "probe"), Some("other"));
        assert_eq!(p.enter(root, "Owner", 4, &mut unlimited).unwrap(), owner);
        assert_eq!(p.enter(owner, "inner", 4, &mut unlimited).unwrap(), inner);
        assert_eq!(target(&p, owner, "probe"), Some("safe.read"));
        let long = format!("{}.eval", "path".repeat(600));
        p.import(root, "long", "", &long, &mut unlimited).unwrap();
        assert_eq!(target(&p, inner, "long"), Some(long.as_str()));
    }

    #[test]
    fn projection_bounds_precede_allocation_and_collisions_fail_closed() {
        let mut p = Projection::default();
        assert_eq!(
            p.root(&mut |_| Err(Error::WorkingLimit)),
            Err(Error::WorkingLimit)
        );
        assert!(p.scopes.is_empty());
        p.root(&mut unlimited).unwrap();
        let root = ScopeId::default();
        assert_eq!(
            p.enter(root, "child", 0, &mut unlimited),
            Err(Error::WorkingLimit)
        );
        assert_eq!(
            p.enter(root, "child", 4, &mut |_| Err(Error::Cancelled)),
            Err(Error::Cancelled)
        );
        let mut checkpoints = 0;
        assert_eq!(
            p.enter(root, "child", 4, &mut |n| {
                checkpoints += 1;
                if n > 0 {
                    Err(Error::WorkingLimit)
                } else {
                    Ok(())
                }
            }),
            Err(Error::WorkingLimit)
        );
        assert!(checkpoints >= 3);
        assert_eq!(p.scopes.len(), 1);
        assert!(p.scopes[0].children.is_empty());
        assert_eq!(
            p.import(root, "probe", "", "eval", &mut |n| {
                if n > 0 {
                    Err(Error::WorkingLimit)
                } else {
                    Ok(())
                }
            }),
            Err(Error::WorkingLimit)
        );
        assert!(p.scopes[0].aliases.is_empty());
        let hash = key("probe", &mut unlimited).unwrap();
        p.scopes[0]
            .aliases
            .insert(hash, ("different".into(), "eval".into()));
        assert!(matches!(
            p.lookup(root, "probe", &mut unlimited),
            Err(Error::Unsupported)
        ));
        assert_eq!(
            p.import(root, "probe", "", "read", &mut unlimited),
            Err(Error::Unsupported)
        );
        p.scopes[0]
            .children
            .insert(hash, ("different".into(), root));
        assert_eq!(
            p.enter(root, "probe", 4, &mut unlimited),
            Err(Error::Unsupported)
        );
    }

    #[test]
    fn projection_future_definition_group_trace_is_not_header_admission() {
        use Phase::*;
        let mut p = Projection::default();
        p.root(&mut unlimited).unwrap();
        let root = ScopeId::default();
        p.import(root, "probe", "before", "eval", &mut unlimited)
            .unwrap();
        let owner = p.enter(root, "same", 8, &mut unlimited).unwrap();
        let mut trace = Vec::new();
        // Hand-authored future groups: frontend header calls remain unsupported.
        for phase in DefinitionKind::Function.phases() {
            if phase == Body {
                p.import(owner, "probe", "after", "exec", &mut unlimited)
                    .unwrap();
                let child = p.enter(owner, "nested", 8, &mut unlimited).unwrap();
                p.import(child, "probe", "child", "read", &mut unlimited)
                    .unwrap();
                assert_eq!(target(&p, child, "probe"), Some("child.read"));
            }
            trace.push((phase, target(&p, owner, "probe").unwrap().to_owned()));
        }
        assert_eq!(
            trace,
            [
                (Metadata, "before.eval".into()),
                (Arguments, "before.eval".into()),
                (Body, "after.exec".into()),
                (Decorators, "after.exec".into()),
                (Return, "after.exec".into()),
                (TypeParameters, "after.exec".into()),
            ]
        );
        assert_eq!(target(&p, root, "probe"), Some("before.eval"));
        // Class/function identity is intentionally absent from path keys.
        let repeated = p.enter(root, "same", 8, &mut unlimited).unwrap();
        assert_eq!(target(&p, repeated, "probe"), Some("after.exec"));
        assert_eq!(
            DefinitionKind::Class.phases().collect::<Vec<_>>(),
            [Metadata, Bases, Keywords, Body, Decorators, TypeParameters]
        );
    }

    fn observation(group: HeaderGroup) -> CallObservation {
        let group = group.index();
        CallObservation {
            line: group + 1,
            end: group + 1,
            value: format!("group{group}()"),
            callee: "probe".into(),
            preceding: None,
        }
    }

    #[test]
    fn call_preludes_move_through_drains_and_capture_failure_is_atomic() {
        use HeaderGroup::{PositionalDefaults, ReturnAnnotation};
        let mut schedule = HeaderSchedule::default();
        for group in [PositionalDefaults, ReturnAnnotation] {
            let mut call = observation(group);
            // Producers precharge before creating this owned payload. Capture's
            // extra capacity charge is conservative, not construction permission.
            let mut value = String::with_capacity(96);
            value.push_str(r#"{"value":"bounded"}"#);
            let capacity = value.capacity();
            call.preceding = Some(CallFact {
                kind: "metadata",
                value,
            });
            let mut charged = 0;
            schedule
                .capture_visit(group, call, 4, &mut |bytes| {
                    charged += bytes;
                    Ok(())
                })
                .unwrap();
            assert_eq!(
                charged,
                4 * std::mem::size_of::<CallObservation>()
                    + 1024
                    + capacity
                    + std::mem::size_of::<CallFact>()
            );
        }
        let mut rejected = observation(PositionalDefaults);
        rejected.preceding = Some(CallFact {
            kind: "metadata",
            value: "x".repeat(32 * 1024 + 1),
        });
        assert_eq!(
            schedule.capture_visit(PositionalDefaults, rejected, 4, &mut unlimited),
            Err(Error::WorkingLimit)
        );
        let mut rejected = observation(PositionalDefaults);
        rejected.preceding = Some(CallFact {
            kind: "metadata",
            value: String::with_capacity(32 * 1024 + 1),
        });
        assert_eq!(
            schedule.capture_visit(PositionalDefaults, rejected, 4, &mut unlimited),
            Err(Error::WorkingLimit)
        );
        assert_eq!(
            schedule.capture_visit(
                PositionalDefaults,
                observation(PositionalDefaults),
                4,
                &mut |bytes| if bytes == 0 {
                    Ok(())
                } else {
                    Err(Error::WorkingLimit)
                },
            ),
            Err(Error::WorkingLimit)
        );
        assert_eq!(schedule.visits.iter().map(Vec::len).sum::<usize>(), 2);
        let mut trace = Vec::new();
        for (after, owner) in [(false, "before.body"), (true, "after.body")] {
            let mut emit = |event| {
                let HeaderEvent::Visit(call) = event else {
                    panic!("unexpected metadata event")
                };
                let fact = call.preceding.unwrap();
                trace.push((owner, call.line, call.end, fact.kind, fact.value));
                Ok(())
            };
            if after {
                schedule.after(DefinitionKind::Function, &mut || Ok(()), &mut emit)
            } else {
                schedule.before(DefinitionKind::Function, &mut || Ok(()), &mut emit)
            }
            .unwrap();
        }
        assert_eq!(trace.len(), 2);
        for (i, group) in [PositionalDefaults, ReturnAnnotation]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                trace[i].0,
                if i == 0 { "before.body" } else { "after.body" }
            );
            assert_eq!(trace[i].1, group.index() + 1);
            assert_eq!(trace[i].2, group.index() + 1);
            assert_eq!(trace[i].3, "metadata");
            assert_eq!(trace[i].4, r#"{"value":"bounded"}"#);
        }
        assert!(schedule.visits.iter().all(Vec::is_empty));
    }

    #[test]
    fn phase_batch_owned_groups_share_the_collector_driver_and_resolve_at_drain() {
        use HeaderGroup::*;
        for kind in [DefinitionKind::Function, DefinitionKind::Class] {
            let mut p = Projection::default();
            p.root(&mut unlimited).unwrap();
            let root = ScopeId::default();
            p.import(root, "probe", "early", "eval", &mut unlimited)
                .unwrap();
            let owner = p.enter(root, "repeat", 8, &mut unlimited).unwrap();
            let mut schedule = HeaderSchedule::default();
            let groups: &[HeaderGroup] = match kind {
                DefinitionKind::Function => &[
                    PositionalOnlyAnnotations,
                    PositionalAnnotations,
                    VarargAnnotation,
                    KeywordOnlyAnnotations,
                    KeywordDefaults,
                    KwargAnnotation,
                    PositionalDefaults,
                    Decorators,
                    ReturnAnnotation,
                    TypeParameters,
                ],
                DefinitionKind::Class => &[Bases, Keywords, Decorators, TypeParameters],
            };
            for &group in groups.iter().rev() {
                schedule
                    .capture_visit(group, observation(group), 20, &mut unlimited)
                    .unwrap();
            }
            let mut trace = Vec::new();
            schedule
                .before(kind, &mut || Ok(()), &mut |event| {
                    let HeaderEvent::Visit(call) = event else {
                        panic!("unexpected metadata")
                    };
                    let id = p.lookup(owner, &call.callee, &mut unlimited)?.unwrap();
                    trace.push((call.value, p.target(id).to_owned()));
                    Ok(())
                })
                .unwrap();
            // Body callback: nested imports must not affect the restored owner.
            p.import(owner, "probe", "late", "exec", &mut unlimited)
                .unwrap();
            let child = p.enter(owner, "nested", 8, &mut unlimited).unwrap();
            p.import(child, "probe", "child", "read", &mut unlimited)
                .unwrap();
            assert_eq!(target(&p, child, "probe"), Some("child.read"));
            schedule
                .after(kind, &mut || Ok(()), &mut |event| {
                    let HeaderEvent::Visit(call) = event else {
                        panic!("unexpected metadata")
                    };
                    let id = p.lookup(owner, &call.callee, &mut unlimited)?.unwrap();
                    trace.push((call.value, p.target(id).to_owned()));
                    Ok(())
                })
                .unwrap();
            assert_eq!(
                trace,
                groups
                    .iter()
                    .map(|&group| (
                        format!("group{}()", group.index()),
                        if group.index() < Decorators.index() {
                            "early.eval".into()
                        } else {
                            "late.exec".into()
                        }
                    ))
                    .collect::<Vec<_>>()
            );
            assert_eq!(target(&p, root, "probe"), Some("early.eval"));
            assert_eq!(p.enter(root, "repeat", 8, &mut unlimited).unwrap(), owner);
            assert_eq!(target(&p, owner, "probe"), Some("late.exec"));
            assert_eq!(
                schedule.before(kind, &mut || Ok(()), &mut |_| panic!("consumed twice")),
                Err(Error::Unsupported)
            );
            assert_eq!(
                schedule.after(kind, &mut || Ok(()), &mut |_| panic!("consumed twice")),
                Err(Error::Unsupported)
            );
            assert!(schedule.visits.iter().all(Vec::is_empty));
        }
    }

    #[test]
    fn phase_batch_owned_group_bounds_and_failed_drains_are_not_resumable() {
        use HeaderGroup::PositionalOnlyAnnotations as Group;
        let mut schedule = HeaderSchedule::default();
        assert_eq!(
            schedule.after(DefinitionKind::Function, &mut || Ok(()), &mut |_| Ok(())),
            Err(Error::Unsupported)
        );
        assert_eq!(
            schedule.capture_visit(Group, observation(Group), 0, &mut unlimited),
            Err(Error::WorkingLimit)
        );
        assert_eq!(
            schedule.capture_visit(Group, observation(Group), 2, &mut |_| Err(Error::Cancelled)),
            Err(Error::Cancelled)
        );
        assert_eq!(
            schedule.capture_visit(Group, observation(Group), 2, &mut |n| if n > 0 {
                Err(Error::WorkingLimit)
            } else {
                Ok(())
            }),
            Err(Error::WorkingLimit)
        );
        assert!(schedule.visits.iter().all(Vec::is_empty));
        schedule
            .capture_visit(Group, observation(Group), 2, &mut unlimited)
            .unwrap();
        schedule
            .capture_visit(Group, observation(Group), 2, &mut unlimited)
            .unwrap();
        assert_eq!(
            schedule.capture_visit(Group, observation(Group), 2, &mut unlimited),
            Err(Error::WorkingLimit)
        );
        let mut consumed = 0;
        assert_eq!(
            schedule.before(DefinitionKind::Function, &mut || Ok(()), &mut |_| {
                consumed += 1;
                Err(Error::Cancelled)
            }),
            Err(Error::Cancelled)
        );
        assert_eq!(consumed, 1);
        assert_eq!(
            schedule.before(DefinitionKind::Function, &mut || Ok(()), &mut |_| panic!(
                "resumed failed drain"
            )),
            Err(Error::Unsupported)
        );
        assert_eq!(
            schedule.after(DefinitionKind::Function, &mut || Ok(()), &mut |_| panic!(
                "resumed failed drain"
            )),
            Err(Error::Unsupported)
        );
        assert_eq!(
            schedule.stage(
                HeaderMetadata::Return(Shape {
                    line: 1,
                    end: 1,
                    value: "R".into()
                }),
                1,
                2,
                &mut unlimited
            ),
            Err(Error::Unsupported)
        );
    }

    #[test]
    fn phase_batch_metadata_order_is_distinct_from_generic_argument_order() {
        use HeaderGroup::PositionalOnlyAnnotations as Group;
        let mut schedule = HeaderSchedule::default();
        for (order, name) in [(0, "a"), (1, "v"), (0, "k"), (2, "w")] {
            schedule
                .stage(
                    HeaderMetadata::Parameter {
                        order,
                        name: name.into(),
                        line: 1,
                        end: 1,
                        annotation: None,
                        default: None,
                    },
                    name.len(),
                    8,
                    &mut unlimited,
                )
                .unwrap();
        }
        schedule
            .stage(
                HeaderMetadata::Return(Shape {
                    line: 1,
                    end: 1,
                    value: "R".into(),
                }),
                1,
                8,
                &mut unlimited,
            )
            .unwrap();
        schedule
            .capture_visit(Group, observation(Group), 8, &mut unlimited)
            .unwrap();
        let mut trace = Vec::new();
        schedule
            .before(DefinitionKind::Function, &mut || Ok(()), &mut |event| {
                trace.push(match event {
                    HeaderEvent::Metadata(HeaderMetadata::Parameter { name, .. }) => name,
                    HeaderEvent::Metadata(HeaderMetadata::Return(shape)) => shape.value,
                    HeaderEvent::Visit(call) => call.value,
                    _ => panic!("unexpected class metadata"),
                });
                Ok(())
            })
            .unwrap();
        assert_eq!(trace, ["a", "k", "v", "w", "R", "group0()"]);
        assert!(schedule.metadata.iter().all(Option::is_none));
        assert_eq!(
            schedule.capture_visit(Group, observation(Group), 8, &mut unlimited),
            Err(Error::Unsupported)
        );
        assert_eq!(
            schedule.stage(
                HeaderMetadata::Return(Shape {
                    line: 1,
                    end: 1,
                    value: "R".into()
                }),
                1,
                8,
                &mut unlimited
            ),
            Err(Error::Unsupported)
        );
    }
}
