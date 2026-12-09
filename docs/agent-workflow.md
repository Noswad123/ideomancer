# Saved-input Interpretation

## Overview

The current workflow is **`extract SOURCE` → optional `interpret SAVED_INPUT` →
`explore INPUT`**. Only the explicit interpretation step authorizes agent/provider
access. It consumes frozen saved data, never live extraction or application
execution. See the [breaking CLI migration](pipeline-contract.md#breaking-cli-migration).

The initial semantic layer is deliberately narrow: draft **labels and descriptions
for existing entities and groups**, not new runtime classes, relationships,
memberships, architecture decomposition or workflow inference. Structural validation
establishes consistency, not semantic truth. Uncertainties and unannotated targets
remain visible boundaries; an empty partial overlay is permitted and still draft.

## API / Interfaces

```text
interpret SAVED_INPUT [--out RUN] [--agent PROGRAM] [--model MODEL]
          [--timeout-seconds 1..600] [--max-batches 1..256] [--plan] [--retry]
```

Accepted input is a verified saved catalog directory, an uninterpreted portable
`ideomancer.view-model.v1`, `.v2`, `.v3` or `.v4` file, or verified legacy
workflow evidence directory. New directory-backed runs use a v4 baseline; existing runs pin
and reground their saved baseline version without rewriting its identity.
Legacy evidence is adapted into a new baseline; old architecture proposals are
not resumed or automatically accepted. The original source may be unavailable:
interpretation does not stat/canonicalize/open its source root to check freshness.
Fresh V2 runs automatically admit verified incomplete evidence; there is no
`--allow-incomplete` flag. Source completeness, diagnostics and warnings remain
unchanged. Already interpreted baselines are rejected. Existing single-batch V1
runs retain their original verifier/reuse rules, without in-place migration.

`--out` is an **exact run directory**, default `.ideomancer/interpretations/current`,
not a container with an application subdirectory. Its parent must already exist.
Output/input must not contain one another; for saved directories output must also
be outside the recorded original absolute source root. Storage paths reject parent
traversal and symlink traversal. Keep private runs ignored.

Explicit `--agent` overrides `IDEOMANCER_AGENT`, then `djinn`; it selects a trusted
executable implementing `agent-execution.v1`, not an arbitrary interactive chat CLI.
Explicit `--model` overrides `IDEOMANCER_MODEL`, then `openai/gpt-6.1-sol`.
The controller timeout defaults to 300 seconds, accepts 1–600 and sends
`timeoutMs = seconds * 900` (270000 ms at the default) to leave an inner margin.
This is a **per-batch** budget, not a whole-invocation deadline or the legacy
workflow timeout formula. `--max-batches` defaults to 32 (range 1–256), limiting
**new attempts** in this invocation, including authorized retries. Up to 32 calls
at the default budget can use `32 * timeout-seconds` of controller execution time,
plus local overhead; provider cost/cancellation is not guaranteed.

`--plan` verifies saved input and reports deterministic planning without resolving
the agent executable, contacting a provider or creating/changing output files.
Its estimates describe a fresh plan, not saved execution progress.

The JSON report is `success`, `directory`, `viewModel`, `status`, `complete`,
`error`, `coverage`, `plannedBatchCount`, `estimatedCalls`. V2 execution succeeds
when all available targets have been processed into validated **drafts**, not
acceptance or architecture truth. Planning reports `status: "planned"` and succeeds
if no rows are blocked; no view file is created.
`viewModel` reports `RUN/view-model.json`; a failed run need not have that file.
Execution failure normally returns `success: false` and exit 1; input/storage
verification can fail before a report. Top-level `complete` is the frozen source
flag (there is no top-level `sourceComplete`); `coverage.sourceComplete` repeats
it. `coverage.complete` means all available targets were processed, not annotation
count/quality or whole-program completeness. Work left returns nonzero; processing
all available partial-source targets can succeed with `complete: false`.

### Adapter contract

```text
AGENT execute --request ABSOLUTE_REQUEST_FILE --json
```

The executable is invoked directly without a shell, closed stdin and a neutral
temporary cwd, not the source root. It inherits credentials/environment. The
trusted adapter must enforce no source-file/tool access: a neutral cwd and prompt
are not an executable sandbox. Source trees are never imported, installed, built,
started or executed by this workflow.

The request has `protocolVersion: "agent-execution.v1"`, `requestId`,
`instructions`, `input`, `responseSchema`, `timeoutMs` and optional `model`.
Fresh V2 input is `ideomancer.interpretation-packet.v2`: full baseline SHA,
normalized existing entity/group targets, explicit delivered ID lists, evidence
citations and coverage.
It does **not** send raw source, raw expressions, signatures, whole evidence
records or diagrams. Names, paths, routes, membership and citations still disclose
private structure. Treat every input string as untrusted data, not instructions.

A successful adapter exits zero and writes exactly one strict JSON envelope:

```json
{"protocolVersion":"agent-execution.v1","requestId":"REQUEST_ID","status":"completed","output":{"schemaVersion":"ideomancer.interpretation.v1","baselineSha256":"BASELINE_SHA256","entityOverrides":[],"groupOverrides":[],"uncertainties":[]},"model":"actual-provider-model"}
```

Replace request/hash placeholders with the actual request values. V2 request IDs
bind invocation, batch ID and attempt; the manifest binds the full baseline, not
a sliced document. Legacy V1 requests retain packet v1. No Markdown,
progress output or tool calls belong on stdout. `output` must match the delivered
draft-07 response schema exactly:

- Entity override: `entityId`, `label`, `secondaryLabel`, `description`,
  `evidenceIds`, `rationale`.
- Group override: `groupId`, `label`, `description`, `evidenceIds`, `rationale`.
- Manifest: exact `schemaVersion`, `baselineSha256`, `entityOverrides`,
  `groupOverrides`, `uncertainties`.

IDs and citations must occur in the **exact delivered packet**, not merely elsewhere
in saved evidence. Targets cannot be invented, repeated or conflicting. Each
override needs nonempty unique citations and rationale. Facts, methods, paths,
target identities, graph memberships, handler links and proof classifications are
not writable. Composition can update entity navigation labels/search text and
marks annotated group naming `basis: "interpreted"`; this does not turn lexical
containment or source observations into runtime ownership.

V4 retains frozen v3 relationships and adds producer-owned `propertyTypeEvidence`
and `presentation.properties`: explicit saved class-body declarations are separate
from assignment class-callee candidates, not runtime instance types. This does not
change packet schemas or grant property override authority. Annotation-only UI rows
are not new bundle fields; declared member labels never rewrite saved signatures.
Portable readers check consistency and global citations, whereas managed Rust
baselines also reground actual saved annotation facts/ownership. See the
[property contract and limits](pipeline-contract.md#saved-property-type-evidence-v4).

A failure envelope uses matching `protocolVersion`/`requestId`, `status: "failed"`,
`error` and optional `errorKind`. `errorKind: "indeterminate"` preserves uncertainty.
The new interpreter persists generic failure reasons, not provider error bodies.
Invalid envelopes/manifests fail without automatic repair or retry. Controller
I/O limits remain 16 MiB request, 8 MiB stdout and 64 KiB stderr; packet/semantic
bounds below are tighter and do not promise a fit in a model's token window.

## Data Flow

1. Verify saved inputs/receipts and adapt them into an uninterpreted baseline.
   Freeze the canonical baseline and its SHA-256; never rescan live source.
2. Plan deterministic bounded local packets for every available entity/group.
   Save one shared `baseline.json`, immutable `plan.json` and root `state.json`.
   Dispatched work lives under `batches/BATCH_ID/`: frozen `packet.json`, state,
   immutable `attempt-NNNN.request.json` and validated completion results/manifests.
3. Run sequential authorized batch attempts up to `--max-batches`, stopping on
   first failure/uncertainty; verify the response envelope,
   baseline binding, exact delivered targets and citations. Recheck saved input
   identity before publication. This protects consistency, not authenticity against
   a writer able to replace both data and receipts.
4. Checkpoint aggregate `manifest.json`, composed `view-model.json` and root journal.
   Once any batch succeeds, publish its overlays with baseline fallback for
   unprocessed targets. All-failed work is not a successful empty interpretation.
   The document embeds the unchanged structural bundle and a draft interpretation
   with request/packet SHA identities. `explore` displays it without agent access.

### Reuse and recovery

Successful batches in an identical run are verified/reused without another agent call,
even if `--retry` is supplied. Invocation identity includes input, baseline,
plan/packets, resolved agent path, requested model, instructions and timeout. Changed
inputs/configuration require a new `--out`; the interpreter does not replace a
reviewed run or force-refresh a successful draft. Pending work resumes by repeating
the command **without `--retry`**. Changing only `--max-batches` does not rebind it.

Existing single/batched v1–v3 baselines retain their canonical producer and exact
SHA/packet/request identities on **unchanged old input trees**. Publishing a new
`views/view-model-v4` slot preserves old slots but changes the full-tree fingerprint;
it does not permit an old run to resume after that mutation. For naming on v4,
start a new explicitly authorized run, never an automatic draft rebase/provider call.

`running`, `failed` and `indeterminate` work requires reconciliation and explicit
`--retry` before another attempt. A local timeout/termination does not establish
remote cancellation, completion or billing. Do not retry blindly. Orphaned
attempts are preserved. V2 recovers completed batches from immutable validated
results and journals interrupted root publication; it never invents completion
or automatically repeats successful remote work. Occupied V2 attempt slots fail
explicitly. Runs are capped at 1024 attempts and a 256 MiB managed tree.
There is no automatic deadline increase, model/provider fallback or exactly-once
guarantee. A longer timeout changes invocation identity: use a new output path
after reconciling prior work, not a changed-timeout retry in the same directory.

Managed locks refuse concurrent work. Verify an owner is stopped before manually
reconciling a stale lock; never kill unrelated processes. Only receipt-backed V2
publication windows are recoverable; conflicting, damaged or unrecognized work
fails explicitly. Preserve outputs and choose a new path when instructed.
Initial staging/publication does not make
all later attempt/output/state writes an all-files atomic transaction.

## Edge Cases

- Each fresh request normalizes bounded **local** declaration/member/group context.
  Planning targets are 100 entities / 16 groups / 128 KiB; hard limits below apply
  per packet, not as a global 500-entity project ban. Large member/group context
  and over-budget optional display fields have explicit total/delivered/omitted
  coverage and reasons. Target essentials that cannot fit yield a `blocked` row;
  other targets remain processable. Plans are capped at 4096 rows.
- Packet limits: 1 MiB serialized JSON, 500 entities, 128 groups, 4096 unique
  citations, 8192 aggregate references and 65536 container entries. Per-entity
  members max 127; per-group membership/evidence max 128. Fresh V2 packets do not
  deliver calls/relationships; legacy V1 relation citations are capped at 128.
  Hard overflow cannot dispatch; targets are not silently dropped.
- Per-response manifest limits: 500 entity overrides, 128 group overrides, 128 uncertainties;
  each citation list 1–128 and all references together at most 8192. Text is
  bounded to 4096 UTF-8 bytes with unsafe controls rejected. Label/rationale and
  uncertainty text must be nonblank; descriptions/secondary labels may be empty.
- Completeness/coverage is not confidence or proof that missing annotations imply
  absence. Citations can have null source ranges where only portable group proof
  IDs are available. Semantic correctness still needs human review.
- New drafts are not legacy architecture proposals. `accept`, `status` and `skill`
  remain legacy workflow utilities, not aliases or a new-interpretation approval
  pipeline. In particular, `skill` prints legacy architecture guidance, not the new
  naming instructions; review the immutable new request for its exact instructions.
  `status` verifies legacy artifacts without a live rescan. Legacy first acceptance
  separately checks source freshness; it does not promote these naming manifests.
- `explore --entry ... --view services|network` is a separate static path; its
  `--context-hops`/`--context-facts` bound local proof, not an agent. No-view workflow
  selection is rejected. There is no combined extract-and-agent command or
  `--extract-only`/`--no-render` switch on the new interpreter.
- Review the packet, executable, provider endpoint, credentials and errors before
  dispatch. Identifier redaction is not a secret detector. Keep inputs, attempts,
  outputs and local browser sessions private; source reading is separately opt-in
  per action under the [explorer source guards](explorer.md#on-demand-source-interface).

## Example usage

```sh
ideomancer extract examples/python-worker --python-backend native
ideomancer explore .ideomancer/extractions/python-worker --list --kind workflow
ideomancer explore .ideomancer/extractions/python-worker --entry run_batch --view services --no-render
```

For an existing saved extraction (`PROJECT` is a placeholder; use the reported
path), plan first without agent access. Prepare an existing output parent outside
input/source before execution, review the plan and explicitly authorize bounded work:

```sh
ideomancer interpret .ideomancer/extractions/PROJECT --out .ideomancer/interpretations/PROJECT --plan
ideomancer interpret .ideomancer/extractions/PROJECT --out .ideomancer/interpretations/PROJECT --agent /absolute/path/to/updated/djinn --max-batches 2
ideomancer explore .ideomancer/interpretations/PROJECT/view-model.json --no-source
```

Repeat without `--retry` to continue pending work. After reconciling a failed/uncertain
remote outcome, repeat its exact input, output and invocation settings with `--retry`.
No automatic call is made merely by opening
the resulting file or listing saved candidates. JS/TS saved input uses this same
bounded naming layer, not a new runtime/framework analysis capability.

## Djinn setup

Use an explicitly trusted updated Djinn executable supporting `execute` and the
request `timeoutMs`; updating a source checkout does not update an installed
binary. Configure supported global model/auth independently; this workflow does
not install/build the adapter, log in, or select a preferred chat application.
Other agents need a protocol wrapper with equivalent tool-free boundaries.

Djinn headless execution reads supported global model/auth, not target workspace
config, instructions or sessions, and does not start its interactive UI/tools.
Supported routes include OpenAI/unprefixed OpenAI, OAuth/Codex, and Copilot; do not
assume every interactive provider/model is supported. Configure a compatible model
rather than using an API key as a model-compatibility workaround. No dynamic model
discovery or automatic provider fallback is promised.

Supported stored auth can be reused without an extra key or interactive login.
Only Djinn-owned expired OAuth can auto-refresh; expired external auth requires
reauthentication/refresh through its owner, never blind copying/rotation. Refresh
can write the private credential store and an inflight marker/lock even on failure;
reconcile uncertain refreshes instead of deleting markers to replay them. Trusted
operator endpoint overrides receive credentials: approve endpoints as well as keys.
The executable's own auth/model/protocol version remains a separate trust boundary;
this guide is not live-provider validation or a credential-support guarantee.

## Related files

- [Pipeline contract](pipeline-contract.md), [saved source views](discovery.md),
  [explorer](explorer.md), [Native Python](python-native-backend.md).
- [Batching contract](interpretation-batching.md), [future extraction proposal](lazy-extraction.md).
- `src/interpretation/{planner,batches}.rs`, `src/view_model/batches.rs`: V2 planning,
  sequential controller, receipt recovery and portable aggregation.
- `src/cli.rs`, `src/interpretation.rs`, `src/interpretation/protocol.rs`: current
  command, input adapters, attempts, packet/schema validation and recovery.
- `src/view_model.rs`, `src/view_model/`: baseline construction and draft composition.
- `src/view_model/property_types.rs`: bounded v4 property proof/presentation, not
  writable naming-manifest targets.
- `src/workflow.rs`: shared execution, storage/locks and separate legacy utilities.
- `viewer/src/view-model.ts`, `viewer/src/App.svelte`: strict document reader and draft display.

Main owns integration validation. These instructions assert no new test or release result.
