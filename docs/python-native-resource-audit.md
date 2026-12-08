# Native Python Resource Gaps

## Scope

Planning notes for private Native v1, policy
`python-native-target-312-v1-private-controls-5` (vendor schema 22).
That schema reference describes the frozen strict-policy checkpoint; the current
practical implementation uses vendor schema 23, as described below. The normative
target JSON, strict/default controls and historical obligations remain unchanged.
This is a partial source review, not a complete inventory or runtime proof.
G4 remains OPEN; resources IN_PROGRESS / NOT_ENUMERATED,
`fullCount=null`, `closureEvidence=[]`. Initialization is COMPLETE: stop substages.
These ten work items track bounded progress, not a full remaining-obligation count.

## Practical public parser policy

### Overview

Public native extraction now selects `NativeLimits::practical()` with the distinct
`python-native-practical-controls-2` profile (vendor schema 23). The IDE0001
native-omission fix extends the earlier practical-controls-1 lexer/token-history
reuse and snapshot ownership with cohesive construction-path ownership and compact
fact finalization. It is not a cap raise or strict compatibility completion.

Practical snapshot ownership is capped at 64 leases / 4 MiB conservative retained
representation debits, separately from cumulative work/allocation. Snapshot values
are charged from their retained representation, including large integer/string/name
payloads, stacks and diagnostics, not inferred from the current token range.
Adopting a snapshot transfers its storage to the lexer; cumulative allocation
charges remain even after the snapshot lease is released. Journal arenas retain
capacity charges and reclaim their history only after the last checkpoint lease.

The practical parser-work ceiling remains 2,000,000 units, versus strict 200,000.
Depth remains 256; input quotas and all existing 32 MiB working quotas, including
sink working, are unchanged. Lookahead/copy elimination changes operation counts
and cancellation poll schedules. These are conservative policy bounds, not exact
live allocator/RSS measurements or hard deadlines. The helper remains default;
native is explicit opt-in with no helper fallback.

### API / Interfaces

- Practical construction regions own max-child fork/join accounting for whole
  compound AST fields/clauses, flat BoolOp/Compare operands, comma-separated
  subscript slices, string parts/whole f-string elements, type parameters,
  with-items and comprehensions, alongside the existing import-alias regions.
- The prospective adoption scope (`AdoptionScope`) captures baseline B before the
  primary/LHS. Parent credits must come from exclusive guard entries created
  **after** capture, not enclosing guards or absorbed old history.
- Practical `FactSink::finalize_compact` uses bounded, fallibly reserved index-sort
  and keep-vector scratch rather than HashSet scratch. Strict/default/helper paths
  retain the old finalizer.
- Hidden opt-in `parse_module_checked_profiled` observes the first **actual** depth
  guard: token range, `TokenKind`, guard site, active depth and construction-entry
  counts before the rejected debit. Ranges are parser-input byte coordinates, not
  raw-source offsets when encoding preparation transforms the input. Observation
  adds no polls/debits and does not change error priority; a later cancellation
  poll can still determine the returned error. No snippets, backtraces or unbounded
  logs are required or collected by the observer.

### Data Flow

1. Flat children fork from the paid parent/enclosing path and join by maximum,
   rather than accumulating sibling width as retained nesting.
2. Prospective adoption retains the old LHS plus each newly paid wrapper while
   parsing an independent child from B plus the new parent credits, then max-joins
   both paths. Dictionary key/value first children and comprehension heads retain
   separately paid wrappers; they do not receive an arbitrary reset.
3. Proven no-wrapper continuations (initial Pratt break or non-postfix token)
   perform a zero-debit control poll and max-join, returning the existing LHS without
   a 512-byte helper-entry debit. All real operator/postfix entries still charge
   the full 512 bytes; `Is`/`Not` retain compound lookahead and its fault path.
4. Compact finalization sorts indices by ID and original index, retaining the
   first-observed record even for conflicting equal IDs. It preserves canonical
   fact/warning order, cumulative work and control polls. The same sink-working cap
   and typed failure handling apply; temporary charges release only after both
   vectors drop, including error paths. Retained fact/warning capacity stays charged.

### Edge Cases

Repeated postfix operations are not comma-separated subscript siblings. Genuine
binary/postfix nesting still grows and fails at the depth/construction caps; paid
parents, enclosing paths and earlier child maxima survive joins. No-op helper
elision is practical-only and does not exempt a real AST wrapper from charging.

Strict/default controls-5 and helper behavior retain their defaults and policy
identities, apart from the expected pipeline hash change due to vendor provenance.
Older saved artifacts remain validated under their saved identities, not rewritten,
auto-upgraded or rescanned. Recovery of omitted facts requires a **new extraction**;
interpretation cannot invent them. Evidence consistency is agreement among captured
inputs, identity and saved facts, not runtime verification of the analyzed program.

Diagnostic-prefix copying, infallible allocations, other AST coverage, recursive
destruction and broader resource proofs remain OPEN. The root 50-case stack probe
is only a bounded test, not universal stack safety or a hard RSS bound. G4 remains
**OPEN and DEFERRED**. No worker process or full packrat parser is implemented.

### Example usage

Normal extraction uses the explicit native backend described in the
[backend examples](python-native-backend.md#example-usage); no profiling interface
is needed. A separate generic ignored census requires an explicit trusted path
list, at most 5,000 files, 1 MiB per file and 16 MiB aggregate. It accepts UTF-8
only and never imports or executes the selected code. This is bounded diagnostic
tooling, not a production fallback or a promise of a new user-facing interface.

### Related files

- `src/analysis/python_ruff/public_native.rs`, `src/analysis/python_ruff/facts.rs`:
  public practical selection and native failure routing.
- `src/analysis/python_facts.rs`: compact and legacy finalizers.
- `vendor/ruff/crates/ruff_python_parser/src/byte.rs`: construction ownership and
  hidden depth observation; `parser/expression.rs` and `parser/statement.rs` under
  the same `src/`: adopting wrappers and whole-field/child regions.
- `src/analysis/python_ruff/byte_construction_tests.rs`: bounded stack probe and
  opt-in trusted-list census; their existence is not a resource-proof closure.

## Existing Boundary

Actual file-local lexer/parser/context quota debits, like known prepared-file,
compatibility and semantic debits, preserve module baselines and may continue
siblings. Capture/raw/aggregate quotas, invocation capacities, allocation/invariant
failures and sticky cancellation remain invocation-terminal.
Opaque bounds remain terminal; do not infer a quota from a lowered knob or peak.
Semantic working uses an independent live reservation ledger, not sink storage
or cumulative work. Owner release permits reuse, not exact allocator accounting.

## Resource Work

| Gap | Required Work |
| --- | --- |
| VENDOR_RESOURCE_ORIGINS | PARTIAL: observed lexer/parser/source-view origins retained before legacy lowering; generic Unclassified bounds remain terminal. |
| CONTEXT_RESOURCE_ORIGINS | IMPLEMENTED: node/depth, checked allocation and overflow origins retained; known semantic-working debits preserved. |
| COMPATIBILITY_RESOURCE_ORIGINS | IMPLEMENTED for token/source/frame guards and closed byte-comment helpers: sites, operands, checked reserves and overflow survive lowering; proof declines and actual caller quota errors stay distinct. |
| PROJECTION_BOUND_ORIGINS | IMPLEMENTED for shared Projection/HeaderSchedule guards: sites, bounds, checked reservations, overflow and state failures survive legacy lowering; wider projection/capacity proofs remain open. |
| LEXER_DIAGNOSTIC_MODEL | Decide live/restorable versus cumulative diagnostic accounting; observation alone is not a normative defect. |
| CONSTRUCTION_ORIGIN_AND_BOUND_PROOF | Active-depth and construction origins separated; composition, recursive/drop and closed-family proofs remain OPEN. |
| RECOVERABLE_ALLOCATION_COVERAGE | Enumerate fallible/infallible allocations; distinguish checked failures from allocator/process abort. |
| ALLOCATION_CAPACITY_ACCOUNTING | Review precharges, actual capacity, growth/transient ownership, release and storage high-water behavior. |
| ARITHMETIC_REPRESENTATION_ORIGINS | Enumerate arithmetic, coordinate bounds and identity exhaustion; retain distinct origins and operands. |
| POLL_AND_LIBRARY_COVERAGE | Inventory polls and bounded unpolled/library/destruction work; do not claim hard deadlines. |

## Important Distinctions

Lexer diagnostics currently guard a live vector restored by rewind.
Parser active depth and construction entries are different measurements with
equal defaults of 256; equality is not a defect or universal stack/drop proof.
Codec/name membership, certificate shapes, display clipping, metadata retention
and signature truncation are not automatically resource quotas.
Conservative charges are not exact capacity/RSS or CPython MemoryError parity.

## Next Code Priority

Address parser-owned type comments, diagnostics and full G4 compatibility blockers;
retain the implemented helper/projection origins while extending resource coverage.
Preserve guard order, cumulative charging, construction joins, sticky cancellation
and defaults. Broader allocation, bound and polling proofs remain open.

The original 787 contextual controls, including all 45 former exclusions, now
compare without original exclusions. Broader unproved contexts, competing malformed
payloads, grammar/action coverage and exact diagnostics still block G4; these are
compatibility obligations, not waivers. Current validation is summarized in the
[central overview](python-analysis.md#overview).

## References

- [Normative target](python-native-target-312-v1.json)
- [G4 progress](python-native-g4-obligations.json)
- [Semantic-working implementation](python-analysis.md#native-v1-independent-semantic-working-budget)
