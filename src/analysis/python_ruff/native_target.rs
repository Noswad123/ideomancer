//! Private finite reference intent, distinct from the legacy Python >=3.12 helper.
//! Metadata presence does not establish G4 acceptance or resource compliance.

use super::{failures, CompatibilityStatus};
use crate::analysis::python_projection as projection;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::cell::RefCell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum NativePhase {
    Capture,
    Identity,
    Hash,
    Preparation,
    LexParse,
    SourceView,
    ParserFinish,
    Compatibility,
    Context,
    Semantic,
    SinkBaseline,
    SinkEmit,
    Finalize,
    Serialize,
    PostConsume,
    PostDrop,
    Final,
}

impl NativePhase {
    pub(super) fn from_checkpoint(checkpoint: super::Checkpoint) -> Self {
        match checkpoint {
            super::Checkpoint::Admission => Self::Capture,
            super::Checkpoint::Identity => Self::Identity,
            super::Checkpoint::Hash => Self::Hash,
            super::Checkpoint::Decode => Self::Preparation,
            super::Checkpoint::Token
            | super::Checkpoint::PreParse
            | super::Checkpoint::PostParse => Self::LexParse,
            super::Checkpoint::Compatibility => Self::Compatibility,
            super::Checkpoint::Semantic => Self::Semantic,
            super::Checkpoint::PostConsume => Self::PostConsume,
            super::Checkpoint::PostDrop => Self::PostDrop,
            super::Checkpoint::Output => Self::Serialize,
            super::Checkpoint::Final => Self::Final,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum NativeScope {
    File { index: usize },
    Invocation { file: Option<usize> },
}

/// Preserve the operands even when their sum cannot be represented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) struct CheckedDebit {
    pub(super) used: usize,
    pub(super) requested: usize,
    pub(super) limit: usize,
}

impl CheckedDebit {
    fn rejects(self) -> bool {
        self.used
            .checked_add(self.requested)
            .is_none_or(|next| next > self.limit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum NativeCounter {
    CaptureFiles,
    RawFileBytes,
    RawTotalBytes,
    PreparedFileBytes,
    PreparedTotalBytes,
    CompatibilityBytes,
    LexerInputBytes,
    LexerWork,
    LexerTokens,
    LexerDepth,
    LexerCheckpoints,
    LexerLiveCheckpoints,
    LexerSnapshotBytes,
    LexerDiagnostics,
    LexerBytes,
    ParserWork,
    ParserDepth,
    ConstructionDepth,
    ParserDiagnostics,
    ParserBytes,
    ContextNodes,
    ContextDepth,
    SemanticNodes,
    SemanticEdges,
    SemanticDepth,
    SemanticWorking,
    ReportBytes,
    OutputBytes,
    SinkFacts,
    SinkWarnings,
    SinkWorking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum AllocationSite {
    ControlVector,
    ReportFiles,
    Outcomes,
    PreparedSource,
    SpellingTable,
    LexerStorage,
    ParserStorage,
    SourceView,
    ParserFinish,
    ContextStorage,
    SinkStorage,
    FinalizeScratch,
    IdentitySerialize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum InvariantSite {
    AccountingUnderflow,
    DirtyArena,
    AccountingOverflow,
    InvalidScope,
    InvalidDebit,
    ProjectionState,
    SinkState,
    ParserIdentity,
    ParserRepresentation,
    Serialization,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum BoundOrigin {
    Preparation,
    LexParse,
    SourceView,
    ParserFinish,
    Compatibility,
    Context,
    Semantic,
    Report,
    Sink,
    Finalize,
    Serialize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum NativeInput {
    InvalidPath,
    DuplicatePath,
    InvalidModule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) enum NativeCause {
    Quota {
        counter: NativeCounter,
        debit: CheckedDebit,
    },
    Capacity {
        counter: NativeCounter,
        debit: Option<CheckedDebit>,
    },
    Allocation {
        site: AllocationSite,
    },
    Cancelled,
    InvalidInput {
        kind: NativeInput,
    },
    InternalInvariant {
        site: InvariantSite,
    },
    ProjectionBound {
        site: projection::Site,
        debit: CheckedDebit,
    },
    ProjectionAllocation {
        site: projection::Site,
    },
    ProjectionArithmeticOverflow {
        site: projection::Site,
    },
    ProjectionInvariant {
        site: projection::Site,
    },
    CompatibilityBound {
        site: failures::ResourceSite,
        debit: CheckedDebit,
    },
    CompatibilityAllocation {
        site: failures::ResourceSite,
    },
    CompatibilityArithmeticOverflow {
        site: failures::ResourceSite,
    },
    UnclassifiedNativeBound {
        origin: BoundOrigin,
    },
}

impl From<projection::Failure> for NativeCause {
    fn from(failure: projection::Failure) -> Self {
        let site = failure.site;
        match failure.cause {
            projection::Cause::Bound {
                used,
                requested,
                limit,
            } => Self::ProjectionBound {
                site,
                debit: CheckedDebit {
                    used,
                    requested,
                    limit,
                },
            },
            projection::Cause::Allocation => Self::ProjectionAllocation { site },
            projection::Cause::ArithmeticOverflow => Self::ProjectionArithmeticOverflow { site },
            projection::Cause::Invariant => Self::ProjectionInvariant { site },
        }
    }
}

impl From<failures::ResourceFailure> for NativeCause {
    fn from(failure: failures::ResourceFailure) -> Self {
        let site = failure.site;
        match failure.cause {
            failures::ResourceCause::Bound {
                used,
                requested,
                limit,
            } => Self::CompatibilityBound {
                site,
                debit: CheckedDebit {
                    used,
                    requested,
                    limit,
                },
            },
            failures::ResourceCause::Allocation => Self::CompatibilityAllocation { site },
            failures::ResourceCause::ArithmeticOverflow => {
                Self::CompatibilityArithmeticOverflow { site }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) struct NativeFailure {
    pub(super) cause: NativeCause,
    pub(super) phase: NativePhase,
    pub(super) scope: NativeScope,
}

impl NativeFailure {
    pub(super) fn file_quota(
        index: usize,
        phase: NativePhase,
        counter: NativeCounter,
        used: usize,
        requested: usize,
        limit: usize,
    ) -> Self {
        let failure = Self {
            cause: NativeCause::Quota {
                counter,
                debit: CheckedDebit {
                    used,
                    requested,
                    limit,
                },
            },
            phase,
            scope: NativeScope::File { index },
        }
        .checked_debit();
        if failure.is_file_local_quota() {
            failure
        } else {
            Self::invocation(failure.cause, phase, Some(index))
        }
    }

    pub(super) fn invocation(cause: NativeCause, phase: NativePhase, file: Option<usize>) -> Self {
        Self {
            cause,
            phase,
            scope: NativeScope::Invocation { file },
        }
        .checked_debit()
    }

    fn checked_debit(mut self) -> Self {
        if let NativeCause::Quota { debit, .. } = self.cause {
            if !debit.rejects() {
                let file = match self.scope {
                    NativeScope::File { index } => Some(index),
                    NativeScope::Invocation { file } => file,
                };
                self.cause = NativeCause::InternalInvariant {
                    site: InvariantSite::InvalidDebit,
                };
                self.scope = NativeScope::Invocation { file };
            }
        }
        self
    }

    pub(super) fn cancelled(phase: NativePhase, file: Option<usize>) -> Self {
        Self::invocation(NativeCause::Cancelled, phase, file)
    }

    pub(super) fn is_file_local_quota(&self) -> bool {
        if let NativeCause::Quota { debit, .. } = self.cause {
            if !debit.rejects() {
                return false;
            }
        }
        matches!(
            (self.scope, self.cause),
            (
                NativeScope::File { .. },
                NativeCause::Quota {
                    counter: NativeCounter::PreparedFileBytes
                        | NativeCounter::CompatibilityBytes
                        | NativeCounter::LexerInputBytes
                        | NativeCounter::LexerWork
                        | NativeCounter::LexerTokens
                        | NativeCounter::LexerDepth
                        | NativeCounter::LexerCheckpoints
                        | NativeCounter::LexerLiveCheckpoints
                        | NativeCounter::LexerSnapshotBytes
                        | NativeCounter::LexerDiagnostics
                        | NativeCounter::LexerBytes
                        | NativeCounter::ParserWork
                        | NativeCounter::ParserDepth
                        | NativeCounter::ConstructionDepth
                        | NativeCounter::ParserDiagnostics
                        | NativeCounter::ParserBytes
                        | NativeCounter::ContextNodes
                        | NativeCounter::ContextDepth
                        | NativeCounter::SemanticNodes
                        | NativeCounter::SemanticEdges
                        | NativeCounter::SemanticDepth
                        | NativeCounter::SemanticWorking,
                    ..
                }
            )
        )
    }

    fn normalized(mut self, files: usize) -> Self {
        self = self.checked_debit();
        let file = match self.scope {
            NativeScope::File { index } => Some(index),
            NativeScope::Invocation { file } => file,
        };
        if file.is_some_and(|index| index >= files) {
            return Self::invocation(
                NativeCause::InternalInvariant {
                    site: InvariantSite::InvalidScope,
                },
                self.phase,
                file,
            );
        }
        if self.is_file_local_quota() {
            self
        } else {
            Self::invocation(self.cause, self.phase, file)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(in crate::analysis) struct NativeTerminal {
    pub(super) primary: NativeFailure,
    pub(super) cleanup: Option<NativeFailure>,
}

pub(in crate::analysis) type NativeResult<T> = Result<T, NativeTerminal>;

#[derive(Debug)]
struct State {
    file_controls: Vec<Option<NativeFailure>>,
    terminal: Option<NativeTerminal>,
}

#[derive(Debug)]
pub(super) struct NativeControl {
    state: RefCell<State>,
}

impl NativeControl {
    #[allow(
        clippy::result_large_err,
        reason = "allocation failure must be reportable without boxing the fixed-size error"
    )]
    pub(super) fn new(files: usize) -> NativeResult<Self> {
        let limit = super::super::MAX_FILES;
        if files > limit {
            return Err(NativeTerminal {
                primary: NativeFailure::invocation(
                    NativeCause::Quota {
                        counter: NativeCounter::CaptureFiles,
                        debit: CheckedDebit {
                            used: 0,
                            requested: files,
                            limit,
                        },
                    },
                    NativePhase::Capture,
                    None,
                ),
                cleanup: None,
            });
        }
        let mut file_controls = Vec::new();
        file_controls
            .try_reserve_exact(files)
            .map_err(|_| NativeTerminal {
                primary: NativeFailure::invocation(
                    NativeCause::Allocation {
                        site: AllocationSite::ControlVector,
                    },
                    NativePhase::Capture,
                    None,
                ),
                cleanup: None,
            })?;
        file_controls.resize(files, None);
        Ok(Self {
            state: RefCell::new(State {
                file_controls,
                terminal: None,
            }),
        })
    }

    pub(super) fn record(&self, failure: NativeFailure) {
        let mut state = self.state.borrow_mut();
        if state.terminal.is_some() {
            return;
        }
        let failure = failure.normalized(state.file_controls.len());
        if failure.is_file_local_quota() {
            if let NativeScope::File { index } = failure.scope {
                state.file_controls[index].get_or_insert(failure);
            }
        } else {
            state.terminal = Some(NativeTerminal {
                primary: failure,
                cleanup: None,
            });
        }
    }

    /// Cleanup is explicit; ordinary later failures never replace the primary.
    pub(super) fn record_cleanup(&self, failure: NativeFailure) {
        let mut state = self.state.borrow_mut();
        let failure = failure.normalized(state.file_controls.len());
        let file = match failure.scope {
            NativeScope::File { index } => Some(index),
            NativeScope::Invocation { file } => file,
        };
        let failure = NativeFailure::invocation(failure.cause, failure.phase, file);
        if let Some(terminal) = &mut state.terminal {
            terminal.cleanup.get_or_insert(failure);
        } else {
            let primary = file.and_then(|index| state.file_controls.get(index).copied().flatten());
            state.terminal = Some(match primary {
                Some(primary) => NativeTerminal {
                    primary,
                    cleanup: Some(failure),
                },
                None => NativeTerminal {
                    primary: failure,
                    cleanup: None,
                },
            });
        }
    }

    pub(super) fn record_cancelled(&self, phase: NativePhase, file: Option<usize>) {
        self.record(NativeFailure::cancelled(phase, file));
    }

    pub(super) fn terminal(&self) -> Option<NativeTerminal> {
        self.state.borrow().terminal
    }

    pub(super) fn local_failure(&self, index: usize) -> Option<NativeFailure> {
        self.state
            .borrow()
            .file_controls
            .get(index)
            .copied()
            .flatten()
    }

    pub(super) fn into_file_controls(self) -> Vec<Option<NativeFailure>> {
        self.state.into_inner().file_controls
    }
}

pub(in crate::analysis) struct NativeCandidateReport<'a> {
    pub(super) candidate: super::facts::ByteCandidateReport<'a>,
    pub(super) controls: Vec<Option<NativeFailure>>,
    pub(super) complete: bool,
}

impl std::fmt::Debug for NativeCandidateReport<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NativeCandidateReport")
            .field("report", &self.candidate.report)
            .field("outcomes", &self.candidate.outcomes)
            .field("controls", &self.controls)
            .field("complete", &self.complete)
            .finish()
    }
}

#[cfg(test)]
mod control_tests {
    use super::*;

    #[test]
    fn terminal_carrier_is_copy_and_bounded_without_heap_storage() {
        fn require_copy<T: Copy>() {}
        require_copy::<crate::analysis::python_projection::Failure>();
        require_copy::<failures::ResourceFailure>();
        require_copy::<NativeCause>();
        require_copy::<NativeFailure>();
        require_copy::<NativeTerminal>();
        let cause_size = std::mem::size_of::<NativeCause>();
        assert!(cause_size <= 40, "NativeCause size: {cause_size} > 40");
        let terminal_size = std::mem::size_of::<NativeTerminal>();
        assert!(
            terminal_size <= 128,
            "NativeTerminal size: {terminal_size} > 128"
        );
    }

    #[test]
    fn nonrejecting_quota_debits_are_terminal_invariants() {
        for debit in [
            CheckedDebit {
                used: 0,
                requested: 0,
                limit: 0,
            },
            CheckedDebit {
                used: 1,
                requested: 1,
                limit: 2,
            },
            CheckedDebit {
                used: 0,
                requested: 1,
                limit: 2,
            },
        ] {
            let cause = NativeCause::Quota {
                counter: NativeCounter::SemanticNodes,
                debit,
            };
            let expected = NativeFailure::invocation(
                NativeCause::InternalInvariant {
                    site: InvariantSite::InvalidDebit,
                },
                NativePhase::Semantic,
                Some(0),
            );
            assert_eq!(
                NativeFailure::file_quota(
                    0,
                    NativePhase::Semantic,
                    NativeCounter::SemanticNodes,
                    debit.used,
                    debit.requested,
                    debit.limit,
                ),
                expected,
            );
            assert_eq!(
                NativeFailure::invocation(cause, NativePhase::Semantic, Some(0)),
                expected,
            );
            for scope in [
                NativeScope::File { index: 0 },
                NativeScope::Invocation { file: Some(0) },
            ] {
                let control = NativeControl::new(1).unwrap();
                let failure = NativeFailure {
                    cause,
                    phase: NativePhase::Semantic,
                    scope,
                };
                assert!(!failure.is_file_local_quota());
                control.record(failure);
                assert_eq!(control.local_failure(0), None);
                assert_eq!(control.terminal().unwrap().primary, expected);
            }
        }
    }

    #[test]
    fn only_closed_file_quota_counters_remain_local() {
        for (counter, local) in [
            (NativeCounter::CaptureFiles, false),
            (NativeCounter::RawFileBytes, false),
            (NativeCounter::RawTotalBytes, false),
            (NativeCounter::PreparedFileBytes, true),
            (NativeCounter::PreparedTotalBytes, false),
            (NativeCounter::CompatibilityBytes, true),
            (NativeCounter::LexerInputBytes, true),
            (NativeCounter::LexerWork, true),
            (NativeCounter::LexerTokens, true),
            (NativeCounter::LexerDepth, true),
            (NativeCounter::LexerCheckpoints, true),
            (NativeCounter::LexerLiveCheckpoints, true),
            (NativeCounter::LexerSnapshotBytes, true),
            (NativeCounter::LexerDiagnostics, true),
            (NativeCounter::LexerBytes, true),
            (NativeCounter::ParserWork, true),
            (NativeCounter::ParserDepth, true),
            (NativeCounter::ConstructionDepth, true),
            (NativeCounter::ParserDiagnostics, true),
            (NativeCounter::ParserBytes, true),
            (NativeCounter::ContextNodes, true),
            (NativeCounter::ContextDepth, true),
            (NativeCounter::SemanticNodes, true),
            (NativeCounter::SemanticEdges, true),
            (NativeCounter::SemanticDepth, true),
            (NativeCounter::SemanticWorking, true),
            (NativeCounter::ReportBytes, false),
            (NativeCounter::OutputBytes, false),
            (NativeCounter::SinkFacts, false),
            (NativeCounter::SinkWarnings, false),
            (NativeCounter::SinkWorking, false),
        ] {
            let control = NativeControl::new(1).unwrap();
            let failure = NativeFailure::file_quota(0, NativePhase::Semantic, counter, 2, 1, 2);
            assert_eq!(failure.is_file_local_quota(), local);
            control.record(failure);
            assert_eq!(control.local_failure(0).is_some(), local);
            assert_eq!(control.terminal().is_none(), local);

            let control = NativeControl::new(1).unwrap();
            control.record(NativeFailure::invocation(
                failure.cause,
                failure.phase,
                Some(0),
            ));
            assert!(control.local_failure(0).is_none());
            assert!(control.terminal().is_some());
        }
    }

    #[test]
    fn first_local_quota_survives_and_later_cancellation_is_terminal() {
        let control = NativeControl::new(2).unwrap();
        let first = NativeFailure::file_quota(
            0,
            NativePhase::Preparation,
            NativeCounter::PreparedFileBytes,
            8,
            1,
            8,
        );
        control.record(first);
        control.record(NativeFailure::file_quota(
            0,
            NativePhase::Context,
            NativeCounter::ContextDepth,
            2,
            1,
            2,
        ));
        assert_eq!(control.local_failure(0), Some(first));
        assert!(control.terminal().is_none());
        control.record_cancelled(NativePhase::PostDrop, Some(0));
        assert_eq!(
            control.terminal(),
            Some(NativeTerminal {
                primary: NativeFailure::cancelled(NativePhase::PostDrop, Some(0)),
                cleanup: None,
            })
        );
        control.record(NativeFailure::file_quota(
            1,
            NativePhase::Context,
            NativeCounter::ContextNodes,
            2,
            1,
            2,
        ));
        assert_eq!(control.into_file_controls(), vec![Some(first), None]);
    }

    #[test]
    fn unknown_native_bounds_and_nonquota_file_failures_are_terminal() {
        for cause in [
            NativeCause::UnclassifiedNativeBound {
                origin: BoundOrigin::LexParse,
            },
            NativeCause::Capacity {
                counter: NativeCounter::SemanticNodes,
                debit: None,
            },
            NativeCause::Allocation {
                site: AllocationSite::PreparedSource,
            },
            NativeCause::Cancelled,
            NativeCause::InvalidInput {
                kind: NativeInput::InvalidPath,
            },
            NativeCause::InternalInvariant {
                site: InvariantSite::DirtyArena,
            },
        ] {
            let control = NativeControl::new(1).unwrap();
            control.record(NativeFailure {
                cause,
                phase: NativePhase::LexParse,
                scope: NativeScope::File { index: 0 },
            });
            assert!(control.local_failure(0).is_none());
            assert_eq!(
                control.terminal().unwrap().primary,
                NativeFailure::invocation(cause, NativePhase::LexParse, Some(0))
            );
        }
    }

    #[test]
    fn invalid_scope_becomes_a_terminal_invariant() {
        for scope in [
            NativeScope::File { index: 1 },
            NativeScope::Invocation { file: Some(1) },
        ] {
            let control = NativeControl::new(1).unwrap();
            control.record(NativeFailure {
                cause: NativeCause::Quota {
                    counter: NativeCounter::ContextNodes,
                    debit: CheckedDebit {
                        used: 0,
                        requested: 1,
                        limit: 0,
                    },
                },
                phase: NativePhase::Context,
                scope,
            });
            assert_eq!(
                control.terminal().unwrap().primary,
                NativeFailure::invocation(
                    NativeCause::InternalInvariant {
                        site: InvariantSite::InvalidScope,
                    },
                    NativePhase::Context,
                    Some(1),
                )
            );
            assert!(control.local_failure(1).is_none());
        }
    }

    #[test]
    fn first_terminal_and_explicit_first_cleanup_are_sticky() {
        let control = NativeControl::new(0).unwrap();
        let primary = NativeFailure::cancelled(NativePhase::Finalize, None);
        let cleanup = NativeFailure::invocation(
            NativeCause::InternalInvariant {
                site: InvariantSite::AccountingUnderflow,
            },
            NativePhase::PostDrop,
            None,
        );
        control.record(primary);
        control.record(cleanup);
        assert_eq!(control.terminal().unwrap().cleanup, None);
        control.record_cleanup(cleanup);
        control.record_cleanup(primary);
        control.record_cancelled(NativePhase::Final, None);
        assert_eq!(
            control.terminal(),
            Some(NativeTerminal {
                primary,
                cleanup: Some(cleanup),
            })
        );
        let control = NativeControl::new(0).unwrap();
        control.record_cleanup(cleanup);
        assert_eq!(control.terminal().unwrap().primary, cleanup);
    }

    #[test]
    fn local_quota_remains_primary_when_cleanup_is_terminal() {
        let control = NativeControl::new(1).unwrap();
        let primary = NativeFailure::file_quota(
            0,
            NativePhase::Preparation,
            NativeCounter::PreparedFileBytes,
            8,
            1,
            8,
        );
        let cleanup = NativeFailure::invocation(
            NativeCause::InternalInvariant {
                site: InvariantSite::AccountingUnderflow,
            },
            NativePhase::PostDrop,
            Some(0),
        );
        control.record(primary);
        control.record(NativeFailure::file_quota(
            0,
            NativePhase::Context,
            NativeCounter::ContextNodes,
            2,
            1,
            2,
        ));
        assert!(control.terminal().is_none());
        control.record_cleanup(cleanup);
        control.record_cleanup(NativeFailure::cancelled(NativePhase::Final, Some(0)));
        control.record_cancelled(NativePhase::Final, Some(0));
        assert_eq!(
            control.terminal(),
            Some(NativeTerminal {
                primary,
                cleanup: Some(cleanup),
            })
        );
        assert_eq!(control.local_failure(0), Some(primary));
        assert!(control.terminal().unwrap().primary.is_file_local_quota());
    }

    #[test]
    fn existing_terminal_precedes_local_quota_during_cleanup() {
        let control = NativeControl::new(1).unwrap();
        let local = NativeFailure::file_quota(
            0,
            NativePhase::Context,
            NativeCounter::ContextDepth,
            2,
            1,
            2,
        );
        let primary = NativeFailure::cancelled(NativePhase::Semantic, Some(0));
        let cleanup = NativeFailure::invocation(
            NativeCause::InternalInvariant {
                site: InvariantSite::DirtyArena,
            },
            NativePhase::PostDrop,
            Some(0),
        );
        control.record(local);
        control.record(primary);
        control.record_cleanup(cleanup);
        control.record_cleanup(NativeFailure::cancelled(NativePhase::Final, Some(0)));
        assert_eq!(
            control.terminal(),
            Some(NativeTerminal {
                primary,
                cleanup: Some(cleanup),
            })
        );
        assert_eq!(control.local_failure(0), Some(local));
    }

    #[test]
    fn cleanup_uses_only_the_associated_files_local_quota() {
        for file in [Some(0), Some(1), None, Some(2)] {
            let control = NativeControl::new(2).unwrap();
            let local = NativeFailure::file_quota(
                1,
                NativePhase::Semantic,
                NativeCounter::SemanticWorking,
                usize::MAX,
                1,
                usize::MAX,
            );
            control.record(local);
            let cleanup = NativeFailure::invocation(
                NativeCause::InternalInvariant {
                    site: InvariantSite::DirtyArena,
                },
                NativePhase::PostDrop,
                file,
            );
            control.record_cleanup(cleanup);
            let expected = if file == Some(1) {
                NativeTerminal {
                    primary: local,
                    cleanup: Some(cleanup),
                }
            } else {
                NativeTerminal {
                    primary: cleanup.normalized(2),
                    cleanup: None,
                }
            };
            assert_eq!(control.terminal(), Some(expected), "file: {file:?}");
            assert_eq!(control.into_file_controls(), vec![None, Some(local)]);
        }
    }

    #[test]
    fn cleanup_file_quota_is_invocation_scoped_and_invalid_indices_are_terminal() {
        for index in [0, 1] {
            let control = NativeControl::new(1).unwrap();
            let cleanup = NativeFailure::file_quota(
                index,
                NativePhase::PostDrop,
                NativeCounter::SemanticWorking,
                2,
                1,
                2,
            );
            control.record_cleanup(cleanup);
            let cause = if index == 0 {
                cleanup.cause
            } else {
                NativeCause::InternalInvariant {
                    site: InvariantSite::InvalidScope,
                }
            };
            assert_eq!(
                control.terminal(),
                Some(NativeTerminal {
                    primary: NativeFailure::invocation(cause, NativePhase::PostDrop, Some(index)),
                    cleanup: None,
                })
            );
            assert_eq!(control.local_failure(0), None);
        }
    }

    #[test]
    fn debit_overflow_operands_and_control_admission_are_preserved() {
        let failure = NativeFailure::file_quota(
            0,
            NativePhase::Semantic,
            NativeCounter::SemanticWorking,
            usize::MAX,
            usize::MAX,
            usize::MAX,
        );
        let NativeCause::Quota { debit, .. } = failure.cause else {
            panic!("expected typed quota");
        };
        assert_eq!(debit.used.checked_add(debit.requested), None);
        let json = serde_json::to_value(debit).unwrap();
        assert_eq!(json["used"], serde_json::json!(usize::MAX));
        assert_eq!(json["requested"], serde_json::json!(usize::MAX));
        assert_eq!(json["limit"], serde_json::json!(usize::MAX));
        let terminal = NativeControl::new(usize::MAX).unwrap_err();
        assert_eq!(
            terminal.primary.cause,
            NativeCause::Quota {
                counter: NativeCounter::CaptureFiles,
                debit: CheckedDebit {
                    used: 0,
                    requested: usize::MAX,
                    limit: super::super::super::MAX_FILES,
                },
            }
        );
        assert_eq!(
            NativePhase::from_checkpoint(super::super::Checkpoint::PostDrop),
            NativePhase::PostDrop
        );
        assert!(NativeControl::new(0)
            .unwrap()
            .into_file_controls()
            .is_empty());
    }
}

const TARGET_ID: &str = "ideomancer-native-python-312-v1";
const REFERENCE_IMPLEMENTATION: &str = "CPython";
const REFERENCE_PYTHON: &str = "3.12.11";
const REFERENCE_UNICODE: &str = "15.0.0";
const CODEC_REVISION: &str = "cpython-3.12.11-codecs-stream-v2";
const UNICODE_REVISION: &str = "ucd-15.0.0-v1";
const RESOURCE_REVISION: &str = "ideomancer-native-python-resources-v1";

pub(super) const CONTRACT_BYTES: &[u8] =
    include_bytes!("../../../docs/python-native-target-312-v1.json");

#[derive(Debug, Serialize)]
pub(in crate::analysis) struct NativeTargetIdentity {
    pub(super) target_id: &'static str,
    pub(super) reference_implementation: &'static str,
    pub(super) reference_python: &'static str,
    pub(super) reference_unicode: &'static str,
    pub(super) codec_revision: &'static str,
    pub(super) unicode_revision: &'static str,
    pub(super) resource_revision: &'static str,
    pub(super) contract_sha256: String,
    pub(super) status: CompatibilityStatus,
}

/// Fixed reference versions, never a discovered runtime's Python version.
pub(super) fn identity() -> NativeTargetIdentity {
    NativeTargetIdentity {
        target_id: TARGET_ID,
        reference_implementation: REFERENCE_IMPLEMENTATION,
        reference_python: REFERENCE_PYTHON,
        reference_unicode: REFERENCE_UNICODE,
        codec_revision: CODEC_REVISION,
        unicode_revision: UNICODE_REVISION,
        resource_revision: RESOURCE_REVISION,
        contract_sha256: format!("{:x}", Sha256::digest(CONTRACT_BYTES)),
        status: CompatibilityStatus::Pending,
    }
}

/// Named inputs for the caller's length-framed conservative development hash.
/// The mutable obligation ledger is not part of the normative contract hash.
pub(super) fn identity_inputs() -> [(&'static str, &'static [u8]); 4] {
    [
        (
            "native_target.rs",
            include_bytes!("native_target.rs").as_slice(),
        ),
        ("docs/python-native-target-312-v1.json", CONTRACT_BYTES),
        (
            "scripts/check_python_native_target.py",
            include_bytes!("../../../scripts/check_python_native_target.py").as_slice(),
        ),
        (
            "scripts/test_python_native_target.py",
            include_bytes!("../../../scripts/test_python_native_target.py").as_slice(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::python_ruff::{self, Cancellation, Checkpoint};

    #[test]
    fn fixed_reference_fields_match_normative_manifest() {
        let manifest: serde_json::Value = serde_json::from_slice(CONTRACT_BYTES).unwrap();
        let target = identity();
        assert_eq!(target.target_id, "ideomancer-native-python-312-v1");
        assert_eq!(target.reference_implementation, "CPython");
        assert_eq!(target.reference_python, "3.12.11");
        assert_eq!(target.reference_unicode, "15.0.0");
        assert_eq!(manifest["targetId"], target.target_id);
        assert_eq!(
            manifest["reference"]["implementation"],
            target.reference_implementation
        );
        assert_eq!(manifest["reference"]["version"], target.reference_python);
        assert_eq!(
            manifest["reference"]["unicodeVersion"],
            target.reference_unicode
        );
        assert_eq!(manifest["revisions"]["codecs"], target.codec_revision);
        assert_eq!(manifest["revisions"]["unicode"], target.unicode_revision);
        assert_eq!(manifest["revisions"]["resources"], target.resource_revision);
    }

    #[test]
    fn contract_digest_is_exact_compiled_normative_bytes_only() {
        let digest = Sha256::digest(CONTRACT_BYTES);
        assert_eq!(digest.len(), 32);
        let target = identity();
        assert_eq!(target.contract_sha256, format!("{digest:x}"));
        assert_eq!(target.contract_sha256.len(), 64);
        assert!(target
            .contract_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit()));
        let json = serde_json::to_value(target).unwrap();
        assert!(json.get("pythonVersion").is_none());
        assert!(json.get("python_version").is_none());
        assert_eq!(json["reference_python"], "3.12.11");
    }

    #[test]
    fn only_byte_candidate_identity_carries_target_and_rehashes_it() {
        let syntax = python_ruff::parse_batch(&[]).unwrap();
        let text = python_ruff::extract_fact_candidates(&[]).unwrap();
        let bytes = python_ruff::extract_byte_fact_candidates(&[]).unwrap();
        for identity in [&syntax.identity, &text.identity] {
            assert!(identity.native_target.is_none());
            assert!(serde_json::to_value(identity)
                .unwrap()
                .get("native_target")
                .is_none());
        }
        assert_eq!(text.identity.policy, "python-ruff-private-facts-7");
        let mut identity = bytes.report.identity;
        assert_eq!(identity.policy, "python-ruff-private-byte-facts-22");
        assert_eq!(
            identity.native_target.as_ref().unwrap().target_id,
            TARGET_ID
        );
        let original = std::mem::take(&mut identity.sha256);
        assert_eq!(
            original,
            format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec(&identity).unwrap())
            )
        );
        identity.native_target = None;
        assert_ne!(
            original,
            format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec(&identity).unwrap())
            )
        );
    }

    #[test]
    fn normative_inputs_are_named_and_length_framed() {
        let inputs = identity_inputs();
        assert_eq!(
            inputs.map(|(name, _)| name),
            [
                "native_target.rs",
                "docs/python-native-target-312-v1.json",
                "scripts/check_python_native_target.py",
                "scripts/test_python_native_target.py",
            ]
        );
        assert_eq!(inputs[0].1, include_bytes!("native_target.rs"));
        assert_eq!(inputs[1].1, CONTRACT_BYTES);
        let mut actual = Sha256::new();
        let mut expected = Sha256::new();
        let mut cancel = Cancellation {
            expired: false,
            check: |_: Checkpoint| false,
        };
        for (name, bytes) in inputs {
            python_ruff::hash_frame(&mut actual, name, bytes, &mut cancel);
            expected.update((name.len() as u64).to_be_bytes());
            expected.update(name.as_bytes());
            expected.update((bytes.len() as u64).to_be_bytes());
            expected.update(bytes);
        }
        assert_eq!(actual.finalize(), expected.finalize());
        let mut left = Sha256::new();
        let mut right = Sha256::new();
        python_ruff::hash_frame(&mut left, "a", b"bc", &mut cancel);
        python_ruff::hash_frame(&mut right, "ab", b"c", &mut cancel);
        assert_ne!(left.finalize(), right.finalize());
    }

    #[test]
    fn target_metadata_leaves_implementation_and_g4_pending() {
        let report = python_ruff::extract_byte_fact_candidates(&[])
            .unwrap()
            .report;
        assert_eq!(report.cpython_compatibility, CompatibilityStatus::Pending);
        let target = report.identity.native_target.unwrap();
        assert_eq!(target.status, CompatibilityStatus::Pending);
        assert_eq!(serde_json::to_value(target).unwrap()["status"], "Pending");
        assert_eq!(
            python_ruff::Capabilities::default().cpython_compatibility,
            CompatibilityStatus::Pending
        );
    }
}
