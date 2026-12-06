# Lazy and incremental extraction — design proposal

## Overview

**FUTURE / NOT IMPLEMENTED.** This proposal separates four different capabilities;
it does not introduce a command, endpoint, scheduler or automatic extraction.

| Capability | Status | Boundary |
| --- | --- | --- |
| Lazy UI rows/diagrams and explicit source-context reads | Current | Paging/collapse bound DOM; Show diagram loads rendering; View source reads hash-checked bytes. No parsing or agent work. |
| Batched semantic interpretation | Current, fresh V2 runs | Explicitly authorized bounded agent calls annotate available frozen facts, including verified partial source. No extraction. |
| File-incremental extraction | Future | Reuse unchanged file facts, extract changed files and invalidate dependent derived proof into a new revision. |
| True on-demand producer extraction | Future | Index known scope first; an explicit producer job extracts requested source scope under budgets and publishes a new revision. |

Implement in that order: finish batched interpretation delivery, then establish
file-incremental revision/proof correctness, then add explicit on-demand producer
jobs. Do not make another exact-G4 microfix a prerequisite or claim G4 closure.
Default `explore` remains saved-data-only; ordinary browsing never authorizes an agent.

## API / Interfaces

The following are proposed contracts, **not existing CLI flags or wire schemas**:

- **Scope index:** root-relative known file paths and raw-byte hashes, selection/
  exclusion policy and extractor identity. Indexing may read bytes to hash them,
  but must not persist raw source. Known selected scope is not the entire repository.
- **File state:** `indexed` (known/hash recorded, no facts yet), `pending` (explicit
  job queued/in progress), `extracted` (facts for the recorded hash/policy), `failed`
  (attempt did not yield usable facts, with diagnostics), `stale` (prior facts no
  longer match current indexed input or dependency proof). None means “no declarations.”
- **Producer job:** explicit requested source scope, input revision, policy and
  budgets, with progress/failure/cancellation records. UI requests an authorized
  producer action; it does not parse files or infer missing semantics itself.
- **Immutable revision:** exact index/fact/derived-proof identities, parent revision
  and coverage. Publish a new revision atomically after verification; never mutate
  an existing saved baseline or silently rewrite a reviewed interpretation.
- **Interpretation binding:** exact baseline revision/hash and delivered evidence.
  Annotation reuse across revisions requires explicit revalidation/rebinding, not
  blind carryover because a symbol name or file path stayed the same.

Keep source display and extraction separate capabilities. A future “Extract this
scope” action must name the producer job/scope and require explicit authorization;
“View source,” row disclosure, search, selection and Show diagram must not acquire
parsing or semantic-inference side effects. Existing viewer routes do not provide
this job API. An interpretation action remains a separate provider authorization.

## Data Flow

1. Index selected known scope, paths, hashes and policy without persisting raw source.
   Publish coverage that distinguishes indexed files from extracted facts.
2. For incremental work, compare file hashes and extractor/policy identity. Reuse
   only matching per-file results; record additions, removals and renames explicitly.
   For on-demand work, queue only explicitly requested producer scope.
3. Recheck the expected input hash when reading deferred source. Changed bytes must
   become stale/conflict/new-index work, never facts falsely bound to the old hash.
   Preserve source-path/symlink/privacy guards around reads.
4. Extract without installing, building, testing, starting or importing the target
   application, executing its scripts or resolving runtime behavior. Failures remain
   explicit; jobs do not weaken parser safeguards to complete a requested scope.
5. Invalidate cross-file derived dependencies: imports/selected call targets,
   ownership/type relationships, groups and other proof consumers must be recomputed
   when their premises change. If the dependency set cannot be proved complete,
   invalidate conservatively or report unknown rather than retaining stale proof.
6. Validate and publish a new immutable revision, retaining older baseline/evidence
   identities. Users explicitly open the new saved revision; an existing managed
   viewer session is not silently rebound. Interpret that exact revision separately.

## Edge Cases

- **In progress is not absence:** pending, unextracted, failed and stale files must
  remain visible coverage gaps. An empty extracted file and a file not extracted
  are different outcomes. Unknown/missing proof is not whole-architecture truth.
- **Budgets have different scopes:** per-file input/parser/semantic limits protect
  one extraction; project indexing/fact storage and per-job file/time/byte budgets
  protect operations. Incrementality can reduce repeated whole-project work; lazy
  parsing alone does **not** fix the reported 66 native quota failures. Those files
  can still hit the same per-file limits when requested. This is problem context,
  not a new validation receipt or permission to raise quotas.
- **Global size is still bounded:** indexing, dependency tracking, saved revisions
  and job retention need explicit limits/backpressure. Deferring files is not an
  infinite-memory/disk strategy or a hard RSS/deadline guarantee.
- **Failures/restarts:** preserve completed file receipts, reconcile uncertain jobs
  and never label missing work complete. Concurrent writers must not publish a
  mixed revision. No automatic provider retry or agent-on-browse behavior is implied.
- **Compatibility:** existing V1 catalogs/view documents and V1 interpretation runs
  remain readable under their current contracts. Future revision formats need
  explicit versioning/adapters, not reinterpretation of old receipts or mutation of
  old source-completeness flags. Current extraction replaces its current application
  slot; it does not already implement this immutable revision history.

### Proposed acceptance cases (not executed or implemented here)

1. Index a multi-file scope without persisting source; browsing it starts no parse
   or provider job and labels unextracted files explicitly.
2. Incrementally change one file; unchanged eligible file receipts are reused, all
   dependent proof is invalidated/recomputed, and the old revision remains identical.
3. Change deferred bytes after indexing; reject old-hash publication and report
   stale/conflict rather than claiming facts for the indexed bytes.
4. Request one producer scope; show pending/failed/extracted distinctly, enforce
   job/per-file limits, and publish a new revision without touching the open baseline.
5. Remove/rename a referenced file or change policy; do not retain dangling/stale
   derived claims or silently transplant annotations into the new revision.
6. Hit a native quota, cancel or restart; preserve diagnostics/coverage and reconcile
   receipts, without target execution, safeguard bypass or fake successful completion.
7. Open old V1 data and a partially interpreted V2 checkpoint; saved-only viewing
   and the three current coverage distinctions remain intact.

## Example usage

Current commands only, against an **existing** saved extraction (`PROJECT` is a
placeholder):

```sh
ideomancer interpret .ideomancer/extractions/PROJECT --out .ideomancer/interpretations/PROJECT --plan
ideomancer explore .ideomancer/extractions/PROJECT --no-source
```

The first plans semantic batches without agent resolution/provider calls/output
writes; the second browses saved facts without source access. Neither command
implements this proposal. A future interaction would be: choose source scope →
explicitly authorize producer job → review coverage → open newly published revision
→ optionally authorize interpretation. No executable future syntax is specified.

## Related files

- [Batching](interpretation-batching.md), [agent workflow](agent-workflow.md): current
  partial-input admission, bounded local context, attempts and recovery.
- [Pipeline contract](pipeline-contract.md), [extraction](discovery.md): current
  storage/identity and source-scope boundaries.
- [Explorer](explorer.md), [viewer README](../viewer/README.md): current display
  laziness, hash-checked source reads and producer/UI separation.
- `src/interpretation.rs`, `src/interpretation/{planner,protocol,batches}.rs` and
  `src/view_model/batches.rs`: current semantic batching, not future extraction.
- `src/discovery.rs`, `src/catalog.rs`, `src/view_model/`: current saved-data producer
  seams to consider in a separately authorized design/implementation.

Documentation-only proposal; no implementation, tests or release validation is claimed.
