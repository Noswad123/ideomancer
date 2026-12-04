# Native Python Resource Gaps

## Scope

Planning notes for private Native v1, policy
`python-native-target-312-v1-private-controls-5` (vendor schema 21).
This is a partial source review, not a complete inventory or runtime proof.
G4 remains OPEN; resources IN_PROGRESS / NOT_ENUMERATED,
`fullCount=null`, `closureEvidence=[]`. Initialization is COMPLETE: stop substages.
These ten work items track bounded progress, not a full remaining-obligation count.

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
