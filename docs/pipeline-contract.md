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

New default documents use `ideomancer.view-model.v3`, producer policy `view-model-3`.
They add top-level `relationshipObservations` outside the unchanged structural
`ideomancer.explorer.v1` / `explorer-1` bundle, with explicit producer-owned
`presentation`. This is not an upgrade of the frozen embedded bundle. Exact v1
(`ideomancer.view-model.v1` / `view-model-1`) and v2
(`ideomancer.view-model.v2` / `view-model-2`) portable and interpreted documents
remain readable, with their canonical producer paths preserved. V3 retains v2's
seven outer fields and ten-field observation shape. Saved catalogs remain valid input; absence of interpreted meaning
is not a request for the browser to infer it.

```text
ViewDocument {
  schemaVersion, producerVersion,
  input: { snapshotId, extractorVersion, catalogSha256, evidenceSha256, bundleSha256 },
  bundle: ExplorerBundleV1,
  relationshipObservations: [{ id, sourceId, targetId, kind, label, sources,
                              expression, targetSymbol, memberName, unresolvedReason }],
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

### Python relationship observations

V2 derives observations purely from saved evidence: imports, local declarations,
annotation type references, generic base heads and arguments, direct method
parameters/returns, class attributes, and simple constructor `self.field = param`
stores. A store requires the signature's parameter annotation and saved binding
proof. Only existing known class IDs can be endpoints; no class entity is fabricated.
Generic arguments are dependencies (`type_argument`), not inheritance from the
argument type. Method type arguments do not attach to coincidentally named fields.

Each observation has exactly the fields shown above. `id` is `pyref_` followed by
SHA-256 of the canonical record excluding `id` (recursively sorted object keys,
preserved array order). `sources` contains at most 32 actual saved-fact citations
(`factId`, `path`, `line`, `endLine`). Kinds are `parameter_type`, `return_type`,
`attribute_type`, `base_type`, `type_argument`, and `stores_parameter` in frozen v2;
v3 additionally accepts `class_callee` as specified below.
`sourceId` identifies a known class; `targetId` is a known class ID or null.
`unresolvedReason` is null if and only if resolved; otherwise it is one of:

- `missing_extraction`: only a matching target module/file has a whole-file failure
  diagnostic; an absent external module is not claimed to have failed parsing.
- `target_not_declared`
- `external_or_unscanned_module`
- `ambiguous_saved_binding`
- `unsupported_reference`

Unresolved observations retain `targetSymbol`. Resolution is conservative against
**saved bindings**, not full Python scope or runtime proof. Relative imports,
`__init__` modules and aliases are supported; recorded shadowing/rebinding,
ambiguity and wildcards prevent confident resolution. There is no re-export search,
quoted forward-reference content recovery (`<literal>` remains redacted), arbitrary
call mining in v2, runtime DI/composition inference or business-role classification.

The effective relationship inventory is mechanically `bundle.relationships` plus
`relationshipObservations`. The producer owns arrows, captions, boundary reasons,
class adjacency and member links for that inventory; embedded bundle coverage is
unchanged. The frontend adds no semantic inference.

### Static class-callee references (v3)

IDE-0007 adds `class_callee` only when a saved simple or dotted call head resolves
through local declarations/import bindings to a **real, already known class**.
`sourceId` is the uniquely established owning class; `targetId` is non-null,
`targetSymbol` matches that class, and `unresolvedReason` is null. There are no
presumed-class unresolved rows. The producer supplies label
**`static class-callee reference`**, category `relationship` and arrow `dependency`.
The same ten fields, canonical `pyref_` identity and saved citations apply.

`memberName` is nullable. A non-null value records only a saved direct
`self.field = ClassCall(...)` assignment shape, requiring an undecorated synchronous
direct method, one supported signature with first positional parameter `self`,
unambiguous receiver/scope evidence, exact RHS shape and matching saved ranges.
It links only an existing matching field; it does not change its type or create a
field. Unannotated field type **`UNKNOWN` stays unchanged**. Same-line competing
bindings or no exact multiline range match suppress the optional member link.
Saved facts have no columns and may be deduplicated: even an exact match is not
proof of a unique AST occurrence, constructed instance, runtime ownership or DI.

Derivation requires unique direct method/class ownership. Method-body name lookup
skips the class namespace and respects recorded whole-scope local shadowing,
including later writes. Class-body/header separation is conservative: where saved
header evidence cannot establish body context, a positive, completed earlier body
anchor is required; a candidate cannot anchor itself. Headers, defaults, decorators,
unsupported nested scopes, ambiguous ownership/bindings, opaque/clipped shapes and
dynamic/unknown targets abstain. Their raw saved calls remain available.

This is a new saved-data producer pass, not a new extractor or fact schema. No
re-extraction, source read, runtime execution or AI is required when existing saved
facts contain the necessary proof. Missing proof cannot be recovered by export.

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
The interpretation envelope is unchanged in outer view-model v1, v2 and v3; its
request/packet hashes identify ordered batch receipt lists, not a synthetic call.
Old single manifests remain readable. Existing directory-backed single or batched
runs with a v1/v2 baseline pin that version and reground it against verified catalog
or legacy workflow inputs, not against trusted saved output alone. Baseline SHAs,
packets and requests are not rewritten. Fresh directory-backed runs default to a
v3 baseline. Existing v1/v2 interpretations gain neither new edges nor rebased drafts;
draft labels on a new v3 baseline require a new explicit interpretation run.
Resume requires the unchanged old input tree. Publishing a new derived slot changes
the full input-tree fingerprint, even though old baseline files remain byte-preserved;
version compatibility is not permission to resume after input-tree mutation.
Provider execution remains explicit user authorization. See the
[batching contract](interpretation-batching.md).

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

`extract` publishes `views/view-model-v3/model.json` and its separate
`ideomancer.view-receipt.v1` receipt alongside unchanged `views/explorer` artifacts.
Existing `views/view-model/{model.json,receipt.json}` v1 artifacts,
`views/view-model-v2/{model.json,receipt.json}` and `views/explorer` are retained
and validated without rewrite. The new sibling slot is
`views/view-model-v3/{model.json,receipt.json}`; managed export creates this slot
only when absent and verifies matching existing output rather than repairing it.
Python helper remains the default; native Python is an explicit experimental
`--python-backend native` opt-in, and JS/TS requires explicit `--lang` selection.
`explore --export` emits `ideomancer.view-export.v1` with `catalogDirectory`,
`bundle`, `receipt`, `viewModel`, `viewModelSha256`, `viewReceipt`, `snapshotId`, `complete`, `reused`,
`warnings`. Portable-file inputs have null catalog/legacy/receipt paths. Incomplete
valid exports retain `complete: false` and exit 1; invalid storage fails explicitly.
The export report's v1 contract is unchanged; catalog exports now point to the v3
model path and hash.

Python derivation retains 32 MiB saved-string/input and 200,000 combined input
fact/entity/file/diagnostic record backstops. V3 runs the frozen v2 pass (8,000,000
charged visits) plus an independently bounded class-callee pass (8,000,000), for
at most 16,000,000 total visits. Combined output remains at most 65,536 observations
and 32 MiB serialized rows, with existing string/index backstops.
Expressions are at most 4096 UTF-8 bytes and 32 shape
levels; citations are at most 32 per observation. There is no 256-per-symbol
admission cap. All budget overflow is fatal, never silent truncation. Existing
32 MiB document / 16 MiB bundle, one-million container-entry and depth-64 bounds
remain, as do one-hop diagram limits (64 classes, 100 nodes, 200 edges) and render
warnings.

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

The browser accepts v1, v2 and v3 view documents (32 MiB, with the unchanged embedded
bundle capped at 16 MiB), with strict properties/references and optional draft
display. Raw legacy browser JSON is rejected; use the saved-catalog producer adapter
via `explore`. The managed session's existing `/__ideomancer/bundle` route returns
the whole document, including groups. There is no runtime API-context endpoint;
producer groups replace category-triggered metadata fetches and UI inference.

Partial saved data can export to v3 without re-extraction when its existing facts
contain the references. Omitted class implementation still requires new extraction:
an unresolved edge alone cannot recover members. Export does not rebase an existing
interpretation or authorize a provider call.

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

For an independently synthetic saved Python example, `Controller.__init__(self,
repository: Repository)` followed by `self.repository = repository` can yield
`parameter_type` and `stores_parameter` observations citing the saved signature,
annotation and binding proof. Both endpoints must already be known classes; this
does not establish runtime ownership or DI.

Independently synthetic v3 example (not an executed fixture):

```python
class Ledger:
    pass

class Worker:
    def __init__(self):
        self.ledger = Ledger()
```

With saved declarations, method/signature/receiver, call and exact binding/range
proof, `Worker` can have a `class_callee` dependency to known class `Ledger`,
optionally linked as `memberName: "ledger"`. The field still displays `UNKNOWN`.
Replacing `Ledger()` with an unknown factory yields no `class_callee`, not an
unresolved presumed-class edge; the raw call remains.

### Check plan (not a validation receipt)

Main's integration checks should cover local/imported/aliased simple and dotted
heads; direct ownership and class-body anchors; method lookup skipping class scope;
later local writes; header/default/decorator/nested/ambiguous/opaque/clipped/dynamic
abstention; exact receiver/RHS/range checks, same-line competitors and multiline
mismatches; unchanged `UNKNOWN`; deterministic IDs, strict v3-only resolved rows,
producer dependency captions and existing-field links. Preservation checks should
cover v1/v2 canonical bytes/portable reads/slots, frozen explorer-v1, old single and
batched baselines on unchanged trees, mutation rejection, and shared output/pass
budget failures. Viewer checks should exercise supplied links/metadata without
inference. No tests or builds are claimed run by this documentation update;
IDE-0007 implementation/integration validation is still under development.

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
- `src/view_model/python_references.rs`: bounded saved-binding derivation and
  canonical observation identities.
- `src/view_model/python_references/class_callees.rs`: v3 call-head, ownership and
  optional assignment-shape proof, layered over frozen v2 derivation.
- `src/interpretation.rs`, `src/interpretation/protocol.rs`: saved input adaptation,
  exact delivered-packet validation and explicit attempt lifecycle.
- `src/interpretation/{planner,batches}.rs`, `src/view_model/batches.rs`: bounded
  planning, V2 controller/recovery and aggregate composition.
- `viewer/explore.js`, `viewer/session-server.js`, `viewer/src/view-model.ts`:
  trusted capture, whole-document session and strict browser reader.
- [Source views](discovery.md), [interpretation](agent-workflow.md),
  [explorer](explorer.md), [viewer boundaries](../viewer/README.md).
