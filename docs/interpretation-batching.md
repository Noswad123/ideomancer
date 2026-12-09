# Bounded interpretation of partial and large snapshots

## Overview

Interpretation annotates the available verified saved inventory. An incomplete
source snapshot is admitted without changing its `bundle.complete`, diagnostics,
warnings, identity or facts. Every request states source completeness and the
limits of its delivered context. Missing extraction/annotations never prove absence.
This does not extract more source or remove native parser resource safeguards.

Fresh runs use `ideomancer.interpretation-run.v2` and immutable
`ideomancer.interpretation-batch-plan.v1` plans. Existing valid single-batch v1
runs retain their original verifier/reuse path and are not rewritten or migrated
in place. `agent-execution.v1` and each response's naming manifest
`ideomancer.interpretation.v1` remain unchanged.

Run versions and view-document versions are independent. New directory-backed runs
default to `ideomancer.view-model.v4` / `view-model-4` baselines, whose saved-evidence
`relationshipObservations` sit outside the unchanged `ideomancer.explorer.v1` /
`explorer-1` bundle. V4 inherits frozen v3 relationships and adds structured saved
class-body declarations separately from assignment class-callee candidates, not
instance inference; see the [v4 contract](pipeline-contract.md#saved-property-type-evidence-v4).
Exact v1–v3 portable/interpreted documents and canonical producers remain supported.
Existing directory-backed single or batched runs with a v1–v3 baseline pin that
baseline version and reground it against verified catalog or legacy workflow
inputs. They do not merely trust the saved baseline, nor rewrite baseline SHAs,
packets or requests to match the new default.

That resume guarantee requires the **unchanged old input tree**. Managed export
creates a separate `views/view-model-v4` slot, preserving old slots, but publishing
it changes the full input-tree fingerprint. Do not export new derived artifacts
into an old run's input and expect resume compatibility. Never move an old draft
onto a new baseline; use a new explicitly authorized run/output path instead.

Incomplete input is admitted automatically for fresh V2 runs: there is no
`--allow-incomplete` flag. Already interpreted input remains invalid. This is
current batched semantic interpretation, not incremental or on-demand parsing;
those are a separate [future extraction proposal](lazy-extraction.md).

## API / Interfaces

```text
interpret SAVED_INPUT [--out RUN] [--plan] [--max-batches 1..256]
          [--timeout-seconds 1..600] [--agent PROGRAM] [--model MODEL] [--retry]
```

`interpret SAVED_INPUT --plan` is read-only planning: no agent executable resolution,
provider call or output-directory mutation. Normal execution is sequential, at most
`--max-batches` new attempts per invocation (default 32, range 1–256), each bounded
by the existing `--timeout-seconds`. This bounds calls, not provider billing or
remote cancellation. A failed/uncertain attempt stops execution; pending work and
successful work remain saved. Repeating the command resumes pending work without
repeating successes or requiring `--retry`. `--retry` is required for
failed/indeterminate/running work, after reconciling its remote outcome; local
timeout is not remote cancellation. No actual provider call is needed for planning
or local contract validation. At the default, up to 32 calls may consume
`32 * timeout-seconds` plus local overhead, not one call/one timeout of cost.
Execution budgets do not rebind the frozen input/plan; agent/model/per-attempt
timeout/policy changes do. No automatic retry, fallback or concurrency is added.

The JSON report fields are `success`, `directory`, `viewModel`, `status`,
`complete`, `error`, `coverage`, `plannedBatchCount`, `estimatedCalls`.
Top-level `complete` is source completeness; `sourceComplete` exists inside
`coverage`, not at report root. Planning uses `status: "planned"`, succeeds if no
rows are blocked, and reports a fresh plan's estimates rather than saved progress.
Its `viewModel` path is prospective; no file is written. Execution status is
`draft`, `partial`, `failed` or `indeterminate` according to coverage.

## Data Flow

### Planning and packets

Plan targets deterministically by exact entity/group identities, assigning every
baseline target exactly once. Use small packets (100 entities / 16 groups and
128 KiB as planning targets) with the existing hard 500-entity, 128-group, 1 MiB,
reference, citation and text bounds enforced **per packet**. A large project is
partitioned, not rejected merely because its aggregate inventory exceeds a packet.

Select only local citation context for that packet, not all project calls and
relationships. Oversized member/group context may be explicitly abbreviated with
total/delivered counts and omission reasons, never silently described as complete.
An indivisible target that still cannot fit gets an explicit `blocked` plan row;
other targets remain processable. Bound planning by 4096 rows and the existing
portable-document limits; never silently drop identities. Source text, raw calls,
full signatures and whole evidence records are not model input.

Every fresh request uses `ideomancer.interpretation-packet.v2`, normalizing bounded
local declaration/member/group context. It does not deliver global calls or
relationships. Optional over-budget display fields are omitted whole with explicit
metadata; exact IDs and essential citations cannot be substituted or clipped.
Packet `coverage.complete` describes delivered local context only, whereas packet
`coverage.sourceComplete` is the extraction flag. Neither is run progress.

V4 property evidence does not change packet schemas or naming-only authority.
`propertyTypeEvidence` and `presentation.properties` remain producer-owned; no
property override, declaration rewrite, candidate selection or runtime-type claim
is authorized. Managed baselines reground saved annotation proof; portable readers
check consistency/global citations, not authenticity of omitted facts.

The plan binds baseline/policy, ordered batch identities, assigned IDs, packet
hashes and blocked reasons. Each executable batch retains its exact packet,
immutable request/result attempts and validated manifest. Target/citation checks
are **batch-local**, not against the union of other batches' evidence. Group
members supplied as context do not become authorized entity-override targets.

Save the full baseline once at run root alongside `plan.json` and V2 `state.json`.
Each dispatched `batches/BATCH_ID/` contains its frozen packet, child state,
immutable request/result attempts and validated response manifest. Requests bind
the full baseline hash; request IDs derive from invocation, batch ID and attempt.
Interpretation never reads the recorded `sourceRoot`: it verifies only saved frozen
input and storage identities, including before publication.

Immutable validated completion results recover successful batches even when child
state/manifest publication was interrupted. Root state journals previous/next
publication hashes before replacing root artifacts. Recovery recomposes from
receipts, never fabricates remote completion or repeats successful batches. An
orphan request remains running/uncertain; V2 occupied attempt slots fail explicitly.
Unknown/unreceipted/conflicting artifacts are not silently repaired.

### Portable aggregation

Outer view-model v1–v4 use the existing interpretation envelope,
dispatching the aggregate manifest version
`ideomancer.interpretation-batches.v1` with exactly:

```text
schemaVersion, baselineSha256, planSha256, coverage, batches
```

Each batch row has exactly:

```text
batchId, status, entityIds, groupIds, evidenceIds,
requestSha256, packetSha256, manifest, error
```

`status` is `pending | running | failed | indeterminate | draft | blocked`.
Only `draft` has a non-null v1 manifest. Blocked rows have no packet/request hash;
pending rows have a packet hash but no request hash. Running rows may not yet have
a recorded request hash. Failed/indeterminate/draft rows bind an actual request.
Failure/block reasons are fixed bounded controller messages, never provider bodies.

Coverage has exactly `sourceComplete`, `complete`, `totalEntityCount`,
`totalGroupCount`, `succeededEntityCount`, `succeededGroupCount`, `totalBatchCount`,
`succeededBatchCount`, `pendingBatchCount`, `runningBatchCount`, `failedBatchCount`,
`indeterminateBatchCount`, and `blockedBatchCount`. Counts are recomputed from exact
assignments and statuses. `complete` means all available targets were successfully
processed; `sourceComplete` remains the frozen extraction flag. A successful empty
batch overlay counts as processed, not as an annotation. Source completeness,
processed coverage, and annotation counts are different facts.

For aggregate envelopes, outer `requestSha256` hashes compact canonical JSON of
the ordered `[{batchId, requestSha256}]` rows with non-null request hashes; outer
`packetSha256` hashes ordered `[{batchId, packetSha256}]` rows with non-null packet
hashes. Individual receipts remain in the rows. Neither outer hash impersonates
one request. Compose successful overlays once from the same original baseline;
reject duplicate assignments, foreign/cross-batch targets/citations and conflicting
overrides. Legacy single-manifest documents remain readable.

Published partial drafts retain baseline presentation for unsuccessful targets.
Run reports expose coverage and return nonzero while work remains failed, pending,
blocked or uncertain. A fully processed available inventory may succeed while
`complete` (the report's legacy source flag) remains false. All-failed runs are
not successful empty interpretations. Portable views are checkpointed snapshots,
not live job status. UI renders supplied coverage; it does not invent missing
meaning or initiate extraction/agent work.

## Edge Cases

- Bound the entire run, not just one request: at most 4096 plan rows, 1024 attempts
  and a 256 MiB managed artifact tree (with storage reserved before dispatch).
  Portable views retain their existing 32 MiB cap. Resuming is not unlimited.
- Large context can be abbreviated explicitly without dropping target assignments;
  essential overflow is blocked, not a global ban on projects above 500 entities.
- Source completeness, successfully processed available targets and actual override
  counts are independent. Successful empty overlays count as processed, not annotated.
- Mixed partial drafts publish after some success, leaving baseline fallback for
  other targets. All-failed runs do not publish a successful empty view. A valid
  zero-target plan needs no provider call.
- A V1 run stays on its original compatibility path; `--plan` describes fresh V2
  planning, not migration or inspection of that run's progress.
- Existing v1–v3-baseline interpretations gain no new evidence or rebased
  drafts, whether single or batched. For draft labels on a new v4 baseline, start
  a new explicit interpretation run at a new output path. Exporting/viewing saved
  data never authorizes an automatic provider call. Fresh portable-input runs
  retain the input document's version rather than silently upgrading it.
- Saved partial evidence may produce a new v4 export without re-extraction when
  its facts contain references. This does not recover omitted implementation or
  members, change embedded coverage, or make an unresolved edge complete proof.
- Native per-file failures remain missing proof. Neither batching nor future lazy
  parsing alone repairs quota failures or establishes whole-architecture truth.

## Example usage

On an existing saved extraction, replace `PROJECT` with the reported saved name.
Prepare the output parent outside input/source before execution:

```sh
ideomancer interpret .ideomancer/extractions/PROJECT --out .ideomancer/interpretations/PROJECT --plan
ideomancer interpret .ideomancer/extractions/PROJECT --out .ideomancer/interpretations/PROJECT --max-batches 2
```

Repeat the execution command without `--retry` for pending work; add `--retry`
only after reconciling failed/running/indeterminate remote work. Open the reported
`viewModel` once a successful checkpoint exists. Viewing never resumes the job.

## Related files

- `src/interpretation.rs`: input adaptation, options/report and V1 dispatch.
- `src/interpretation/{planner,protocol,batches}.rs`: planning, normalization,
  batch-local validation, sequential dispatch and receipt recovery.
- `src/view_model/batches.rs`: portable aggregation/coverage validation.
- `src/view_model/property_types.rs`: v4 declaration/candidate evidence and bounded
  presentation, outside the naming override contract.
- `src/cli.rs`: `--plan`, `--max-batches` and exit behavior.
- `viewer/src/{view-model.ts,App.svelte}`: strict manifest dispatch and saved coverage.
- [Agent workflow](agent-workflow.md), [pipeline](pipeline-contract.md),
  [explorer](explorer.md), [future extraction proposal](lazy-extraction.md).

This is an implementation contract, not a validation receipt.
