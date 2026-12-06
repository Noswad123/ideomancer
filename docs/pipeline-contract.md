# Extraction, interpretation and exploration

## Overview

### Public workflow

The source-understanding workflow has three verbs:

- `extract SOURCE`: static parsing and saved facts; never invokes an agent.
- `interpret EXTRACTION`: agent-assisted semantic annotations of frozen saved input;
  never extracts or executes the source application.
- `explore INPUT`: verified saved-data projection/export and local viewing; never
  invokes an agent or extracts the source application.

```sh
ideomancer extract /path/to/app
ideomancer explore .ideomancer/extractions/APP
ideomancer interpret .ideomancer/extractions/APP --out .ideomancer/interpretations/app
ideomancer explore .ideomancer/interpretations/app/view-model.json --no-source
```

Use the actual reported extraction path. Prepare the interpretation output's
parent beforehand, outside the saved input and recorded source root. The
interpretation step is optional, explicit provider authorization, not a prerequisite
for static browsing. These examples describe behavior, not validation receipts.

### Breaking CLI migration

| Removed public verb | Current workflow (not an alias) |
| --- | --- |
| `discover` | `extract SOURCE`; default container is now `.ideomancer/extractions`. |
| `inspect` | `extract SOURCE` saves static evidence and baseline view; interpretation is separate. |
| `analyze` | Explicit `extract`, then optional saved-input `interpret`; no combined scan/model command. |
| `catalog` | `explore SAVEDDIR --list` with saved catalog filters. |
| `diagram` | `explore SAVEDDIR --kind class/api` or `--entry ID --view services/network`; always static. |
| `present` | Open the new composed document with `explore`; old proposal presentation is not a command alias. |
| `explorer` | `explore INPUT` for viewing, `explore INPUT --export` for a JSON export report. |

The superseded workflow verbs are removed, not deprecated aliases: `discover`,
`inspect`, `analyze`, `catalog`, `diagram`, `present`, and `explorer`. Manifest
utilities and the existing versioned Rust API are separate surfaces. Internal
module names and historical artifact discriminators are not command aliases.
`init`, `validate`, `emit`, `render` and hidden `plan` remain orthogonal utilities;
legacy `accept`, `status` and `skill` remain separate workflow utilities, not aliases
or an approval pipeline for the new naming manifest. Versioned Rust
`ideomancer_core::engine::v1` function/type/wire names are unchanged independent APIs.

## API / Interfaces

### Versioned presentation boundary

New portable documents use `ideomancer.view-model.v1`, producer policy `view-model-1`.
They contain the unchanged structural `ideomancer.explorer.v1` bundle and an explicit
producer-owned `presentation`. The old canonical bundle and receipts are not
silently extended. Saved catalogs remain valid input; absence of interpreted
meaning is not a request for the browser to infer it.

```text
ViewDocument {
  schemaVersion, producerVersion,
  input: { snapshotId, extractorVersion, catalogSha256, evidenceSha256, bundleSha256 },
  bundle: ExplorerBundleV1,
  presentation: {
    entities: [{ entityId, label, secondaryLabel, kindLabel, searchText,
                 pathExplanation, handlerId, callOwnerIds, description }],
    members: [{ entityId, memberIndex, label, callableId, relationshipIds }],
    groups: [{ id, kind, label, path, scopeLabel, entityIds, basis, evidenceIds,
               description }],
    navigation: { rootId, nodes: [{ id, label, kind, path, entityId, ownerCaveat,
                                  parentId }], warnings },
    relationships: [{ relationshipId, category, arrow, label, boundaryLabel }],
    classes: [{ entityId, inheritanceIds, relationshipIds, baseIds }]
  },
  interpretation: null | { manifest, requestSha256, packetSha256, status: "draft" }
}
```

All nullable fields are explicit. `description` is a string. Structural group
bases are `source`; semantic group bases are `interpreted`. Initial group kinds
are `receiver` and `file` for endpoint inventory. Relationship categories are
`inheritance`, `relationship`, or `unsupported`; arrow values are `inheritance`,
`association`, `dependency`, or `none`. Unknown targets are boundaries, not guessed
classes. Group membership and all target IDs are supplied by the producer.

The producer supplies human labels, endpoint path explanations, handler bridges,
member links, property-related observations, lexical tree placement, endpoint
groups and class relationship classification. It follows grounded declaration
identities, not arbitrary display-name fragments. Receiver groups describe syntax
and lexical context, not runtime object ownership. Enclosing-class/function titles
come from the producer's validated ownership chain; receiver and file provenance
remain available as secondary context.

The UI owns only interaction and mechanical presentation: selection/history,
filtering/intersection with supplied memberships, collapse, pagination, bounded
graph traversal/layout, safe rendering and authenticated source-context display.
It does not resolve handlers/types, interpret relationship kinds, humanize missing
labels, choose lexical parents, or synthesize router groups. Invalid or incomplete
presentation contracts fail explicitly rather than invoke browser inference.

## Interpretation manifest

Each response's `ideomancer.interpretation.v1` is bound to the exact full baseline
document SHA-256.
It contains bounded `entityOverrides` (exact entity ID, label, secondary label,
description, evidence IDs, rationale), `groupOverrides` (exact group ID, label,
description, evidence IDs, rationale), and `uncertainties`. These annotations do
not rewrite facts, target identities, memberships, paths, methods or proof bases.
The first version deliberately makes naming/descriptive interpretation explicit;
it does not manufacture a runtime router/type resolver or an uncited architecture.

The request delivers bounded target identities and evidence citations. Manifest
targets and citations must be present in that exact recorded packet, not merely
somewhere in the larger snapshot. Empty partial overlays are permitted and remain
explicitly draft. Validation proves contract consistency, not semantic truth.

Fresh runs use V2 execution, `ideomancer.interpretation-packet.v2` local context
and version-dispatched `ideomancer.interpretation-batches.v1` aggregate manifests.
The outer `ideomancer.view-model.v1` interpretation envelope is unchanged; its
request/packet hashes identify ordered batch receipt lists, not a synthetic call.
Old single manifests remain readable and existing V1 runs retain their verifier/
reuse path without migration. See the [batching contract](interpretation-batching.md).

Agent execution is explicit and bounded through `agent-execution.v1`; attempts,
request/packet identities and errors are saved. Failed or indeterminate attempts
are not silently retried. Source trees are never imported, built, installed or
executed. Saved receipts detect consistency, not authenticity against a writer
able to replace both artifacts and receipts.

## Data Flow

### Storage and limits

Use a sibling managed view-model slot, not extra files inside `views/explorer`.
Presentation is tied to saved catalog/evidence and bundle hashes. Interpreted
documents preserve the baseline identity and carry their validated manifest.
Portable documents are bounded at 32 MiB; reject overflow rather than silently
drop the saved inventory. Bound aggregate records/references and ownership walks;
report limited graph/context projections explicitly.

`extract` publishes `views/view-model/model.json` and its separate
`ideomancer.view-receipt.v1` receipt alongside unchanged `views/explorer` artifacts.
Python helper remains the default; native Python is an explicit experimental
`--python-backend native` opt-in, and JS/TS requires explicit `--lang` selection.
`explore --export` emits `ideomancer.view-export.v1` with `catalogDirectory`,
`bundle`, `receipt`, `viewModel`, `viewReceipt`, `snapshotId`, `complete`, `reused`,
`warnings`. Portable-file inputs have null catalog/legacy/receipt paths. Incomplete
valid exports retain `complete: false` and exit 1; invalid storage fails explicitly.

`interpret SAVED_INPUT --out RUN` consumes a verified saved catalog, uninterpreted
new document or verified legacy workflow evidence, never a live scan. `--out` is
the exact run path (parent must exist), default `.ideomancer/interpretations/current`.
Fresh V2 runs automatically admit incomplete source (no `--allow-incomplete`),
preserving `bundle.complete: false`, diagnostics and warnings. They persist one
shared baseline, a frozen plan, per-batch packets/states/immutable attempts/results,
and root aggregate/composed `view-model.json`. Failed, indeterminate or interrupted running work
requires reconciliation and explicit `--retry`; successful drafts reuse without a
new call. Pending work resumes without `--retry`; execution stops at first failure.
`--max-batches` limits new attempts (default 32, range 1–256); `--timeout-seconds`
is per batch, not per invocation. `--plan` validates/plans without agent resolution,
provider calls or output writes. Plans have at most 4096 rows; runs at most 1024
attempts / 256 MiB managed artifacts. Changed invocation identities require a new
output path. The semantic layer only annotates existing entity/group naming/
descriptions; it does not add
runtime classes, groups, graph membership or relationships.

Successful batches compose against the original baseline, retaining baseline
presentation for unprocessed targets. V2 root state journals publication; immutable
validated results recover completed batches without another call. Partial work
returns nonzero. Report `complete` and `coverage.sourceComplete` are source flags;
`coverage.complete` is available-target processing, distinct from annotation count.
Fully processed partial source may succeed. Unknown/missing proof is not architecture truth.

Default Rust `explore` starts the trusted Node launcher with `--no-build` and the
current executable. The advanced npm launcher builds only the trusted checkout
offline/locked with the existing toolchain and guarded Cargo artifact selection.
`--list` browses saved catalogs. `--kind class|api` and `--entry --view services|network`
are static projections with optional trusted rendering; `--context-hops` and
`--context-facts` bound local proof, not agent work. No-view workflow selection is
rejected, never rescanned or dispatched to an agent.

## Edge Cases

The browser accepts only the new document (32 MiB, with the unchanged embedded
bundle capped at 16 MiB), with strict properties/references and optional draft
display. Raw legacy browser JSON is rejected; use the saved-catalog producer adapter
via `explore`. The managed session's existing `/__ideomancer/bundle` route returns
the whole document, including groups. There is no runtime API-context endpoint;
producer groups replace category-triggered metadata fetches and UI inference.

Local source access remains a separate on-demand capability, constrained to known
files and matching raw-byte hashes. Neither extraction/view documents nor
interpretation annotations persist raw source excerpts. Existing session token,
Host/Origin, no-store, stale-response and safe-rendering boundaries remain required.

UI row/diagram laziness and source-context reads are not lazy parsing. File-incremental
and producer on-demand extraction are [future proposals](lazy-extraction.md), not
implicit behavior of `explore`, `--plan` or batched interpretation.

This file defines the implementation contract, not a test receipt or release claim.

## Example usage

Static saved selection never authorizes an agent:

```sh
ideomancer explore .ideomancer/extractions/APP --list --kind workflow
ideomancer explore .ideomancer/extractions/APP --entry WORKFLOW_ID --view services --context-hops 2 --context-facts 400 --no-render
ideomancer explore .ideomancer/extractions/APP --export
```

Use actual reported paths/IDs. Optional interpretation and default viewer startup
are shown above; source/privacy and renderer boundaries are detailed in the guides.

## Related files

- `src/cli.rs`, `src/view_model.rs`, `src/view_model/`: dispatch, producer records,
  strict validation and sibling storage; unchanged structural types in `src/explorer/model.rs`.
- `src/interpretation.rs`, `src/interpretation/protocol.rs`: saved input adaptation,
  exact delivered-packet validation and explicit attempt lifecycle.
- `src/interpretation/{planner,batches}.rs`, `src/view_model/batches.rs`: bounded
  planning, V2 controller/recovery and aggregate composition.
- `viewer/explore.js`, `viewer/session-server.js`, `viewer/src/view-model.ts`:
  trusted capture, whole-document session and strict browser reader.
- [Source views](discovery.md), [interpretation](agent-workflow.md),
  [explorer](explorer.md), [viewer boundaries](../viewer/README.md).
