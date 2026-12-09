# Extraction And Saved Source Views

## Overview

The current workflow is **`extract SOURCE` → optional `interpret SAVED_INPUT` →
`explore INPUT`**. Extraction is static and local. Interpretation annotates frozen
saved data through an explicitly authorized agent. Exploration never invokes an
agent or rescans an application. See the [breaking CLI migration](pipeline-contract.md#breaking-cli-migration).
Removed verbs are not aliases, and selecting a workflow without `--view` no longer
starts an agent or performs a freshness rescan.

Public callables are workflow **candidates**, not complete business workflows.
Classes, imports, calls and route registrations describe source observations, not
runtime activation, execution order, DI, deployment or whole-program coverage.
Python framework-aware support is FastAPI-only; ordinary Python callables remain
available. JS/TS supports bounded syntax-based navigation, not network/DI proof.

## API / Interfaces

```text
extract SOURCE [--out BASE] [--lang python|javascript-typescript]
        [--python-backend helper|native] [--python PROGRAM]
        [--kind api|workflow|class] [--query TEXT] [--path PREFIX]
        [--limit 1..100] [--offset N] [--json]
explore SAVEDDIR --list [--kind api|workflow|class] [--query TEXT]
        [--path PREFIX] [--limit 1..100] [--offset N] [--json]
explore INPUT [--no-open] [--port UINT] [--source-root PATH | --no-source]
explore INPUT --export
explore SAVEDDIR --kind class|api [--query TEXT] [--path PREFIX]
        [--limit 1..30] [--offset N] [--no-render] [--mmdc PROGRAM]
explore SAVEDDIR --entry ID --view services|network [--kind api|workflow]
        [--context-hops 0..5] [--context-facts 1..2000]
        [--openapi FILE] [--no-render] [--mmdc PROGRAM]
```

Python is the default. The trusted Python >=3.12 helper remains the default backend:
explicit `--python` overrides `IDEOMANCER_PYTHON`, then `python3.12`. Experimental
`--python-backend native` uses embedded Ruff, ignores the unused Python executable
and never discovers/launches Python or falls back. See [Native Python](python-native-backend.md).
JS/TS must be selected explicitly with `--lang js` (also `javascript`, `ts`,
`typescript`, or `javascript-typescript`; `--language` aliases `--lang`). Its native
Tree-sitter parser needs no Node/compiler or target dependencies. Retired `--node`,
`--typescript`, `IDEOMANCER_NODE` and `IDEOMANCER_TYPESCRIPT` settings are rejected
for JS/TS; remove/unset them. `--python-backend native` is Python-only.

`--out` on extraction is a container, default `.ideomancer/extractions` relative
to the invocation cwd. Parents and a readable application-named current directory
are created. Use the reported `catalogDirectory` as `SAVEDDIR`; do not guess its
name. Extraction saves catalog/evidence/receipts plus baseline
`views/view-model-v4/model.json` and its receipt. This default outer document is
`ideomancer.view-model.v4` / `view-model-4`, with saved-evidence relationship
observations outside the unchanged `ideomancer.explorer.v1` / `explorer-1` bundle.
Existing `views/view-model` v1, `views/view-model-v2`, `views/view-model-v3` and `views/explorer` artifacts
are retained and validated without rewrite, including old canonical producers and
portable readers. The unchanged v1 export report points to the v4 model
path/hash; see the [pipeline contract](pipeline-contract.md).

V3 adds `class_callee` to the six frozen v2 observation kinds, retaining the same
ten fields. A supported saved simple/dotted call head must resolve to a known local
or imported class under unique direct class/method ownership. The dependency is
labeled **static class-callee reference**, not an instance type or runtime creation
claim. Optional `memberName` needs strict direct `self.field` assignment proof;
unannotated fields remain `UNKNOWN`. Unsupported/ambiguous/unknown calls abstain
without presumed-class boundaries; raw calls remain. No new extractor,
re-extraction, runtime or AI is needed when saved evidence suffices. See
[proof rules, synthetic example, limits and check plan](pipeline-contract.md#static-class-callee-references-v3).

V4 inherits those frozen relationships unchanged and adds `propertyTypeEvidence`
and `presentation.properties`. Explicit saved class-body annotations (including
primitive/generic shapes without class targets) remain separate from **Assignment
class-callee candidates**. Declaration-only properties have null member indices
and a separate paginated UI section, not new bundle fields. A unique existing
field can display a producer `[declared]` label in details/graph while its saved
`UNKNOWN` signature remains unchanged. All-kind name collisions prevent member
relabeling/candidates. Method-local and `self.field` annotations are not saved and
cannot be reconstructed; no parameter/store propagation is added. Opaque/redacted/
clipped or multiple declarations retain uncertainty, not a guessed winning type.
JS/TS v4 property arrays are empty and preserve typed member metadata. See the
[v4 proof, status rules, budgets and check plan](pipeline-contract.md#saved-property-type-evidence-v4).

Extraction's first page and `--list` default to 20 items, maximum 100; offset
defaults to zero. `--query` is a literal case-insensitive substring over candidate
metadata, not regex/semantic search. `--path` is a case-sensitive root-relative
source prefix, not an HTTP path or absolute path; parent traversal is rejected.
Filters change the page, not extraction scope or saved inventory. JSON extraction
includes `catalogDirectory`, `snapshotId`, `complete`, `page`, `viewModel` and
`viewReceipt`. Saved listing retains the catalog page report and Markdown default.
Pages expose totals, matched counts, per-kind counts, items, next offset and warnings.

<a id="class-uml"></a>

### Class UML and API pages

Unfiltered `--kind class`, without entry/query/path or explicit limit/offset,
generates all saved catalog classes at `views/class/index.html`. Any such selector,
including `--limit 12` or `--offset 0`, instead selects independent
`views/class-focus` (default 12 entries, maximum 30). A class ID can select one
class. Full/focus bundles do not automatically generate each other.

Grouped Mermaid UML gives each selected class one home, with at most 12 home
classes, 8 context classes and 24 boundaries per diagram. Images cap fields at 8
and methods at 12; full observations remain in details/legend. Group titles use
source organization, not inferred runtime architecture. Generalization triangles
point to declared bases. Dependencies such as **stores argument**, **uses factory
binding** and **creates** are source candidates, not composition or DI. Storage-only
arguments may project as fields rather than invented service boxes; annotations
are not implementations. JS named-class/module proof rules are documented in
[JS/TS analysis](javascript-typescript-analysis.md).

Class reports use `diagrams[]` with group IDs, titles and Mermaid/optional SVG
paths; top-level `mermaid` and `svg` are null. `page` is null for full UML. The
`ideomancer.class-uml.v1` legend uses `modelVersion: class-uml-semantics-2`.
Coverage distinguishes catalog/selected/home classes and diagram counts:
`modeledRelations = relationsDrawn + relationsOmitted + relationsRepresentedAsFields`.
Visible/hidden field projections partition represented-as-fields; hidden fields
are not extra omitted relations. Indexed `sourceRefs` use the legend's declared
`fact-id-source-index-1` policy and `proofSources`, not necessarily inline objects.

`--kind api` draws saved route candidates to handlers, default 12/max 30 entries.
Unknown methods/paths stay unknown. Paths remain fragments, not deployed URLs.
Static reports include saved catalog/view paths, snapshot, page, legend and error;
singular views have Mermaid/optional SVG paths. They have no proposal or acceptance
state. `views/index.html` is a script-free index of verified current views.

<a id="callable-views"></a>

### Callable and endpoint views

`--entry` accepts a stable catalog ID, exact symbol or unique dot-suffix. `--kind`
can narrow symbol lookup; exact IDs remain exact. Missing/ambiguous selection and
explicit kind/ID mismatches fail locally. Do not combine entry selection with
query/path/paging. Classes cannot anchor services/network views. Callable entries
require explicit `--view services|network`; no-view workflow selection is rejected
for both languages, rather than re-extracted or sent to an agent.

Local proof expansion defaults to 3 context hops and 600 facts (maximum 5/2000),
including citations/context within 196608 bytes of compact JSON. Services retain
at most 20 callables and 40 calls; network retains at most 20 groups. Unresolved
and omitted candidates remain explicit. Callable legends use
`ideomancer.callable-view.v1`, code `STATIC_CALLABLE_CANDIDATES`, `contract: null`,
and `not-applicable` contract/router statuses: no fabricated HTTP inbound node.
An HTTP-handler workflow item still uses callable mode; select its API ID for API
enrichment. Callable mode does not inspect conventional OpenAPI files and rejects
explicit `--openapi` as API-only before contract access.

## Data Flow

1. `extract` captures selected source, parses it without importing/executing target
   code, and publishes saved facts/candidates and a producer-owned baseline view.
   Scope prefers `SOURCE/src` when present, otherwise `SOURCE`, not both. Fixed
   exclusions include scripts, tests, migrations, environments, caches and outputs;
   there are no include/exclude flags. Completeness concerns that selected scope.
2. `explore --list`, `--export` and static selections verify saved receipts and
   rebuild grounded claims from saved evidence, not live source. The browser reads
    default `ideomancer.view-model.v4` and retains exact v1–v3 readability, not raw
   legacy bundle JSON. Existing saved catalogs
   pass through the producer adapter; see [explorer](explorer.md).
3. Optional `interpret` consumes verified frozen saved input (including partial
   source automatically on fresh V2 runs, without an admission flag) and produces only
   draft entity/group labels and descriptions. It cannot add runtime classes,
   graph membership or relationships. Bounded batches process available targets,
   not missing source; `complete: false` and warnings remain. See
   [agent workflow](agent-workflow.md) and [batching](interpretation-batching.md).
4. Static `--no-render` writes Mermaid, legend and offline HTML without `mmdc`.
   Otherwise SVG requires a separately trusted Mermaid CLI/browser toolchain.
   A matching verified rendered bundle can be reused by `--no-render`; it neither
   calls the renderer nor promises to discard existing images.

### Endpoint views

API services/network views can join a local OpenAPI 3.0/3.1 or Swagger 2 JSON/YAML
export: regular non-symlink file, at most 4 MiB, no fetches or external references.
Local references stay explicitly unexpanded/unresolved. Without `--openapi`, one
conventional root `openapi.{json,yaml,yml}` or `swagger.{json,yaml,yml}` is detected;
none is source-only, multiple require an explicit file. Contract method/path,
security, parameters, request/response and server declarations are not runtime
enforcement, activation, deployment or execution-order proofs. Never run/import
an app or fetch a live spec to obtain a contract; ask for an export.

For Python, supported directly imported module-level FastAPI `APIRouter` literal
prefix and at most one same-module include mount can narrow method/composed-path
**suffix** candidates with complete cited proof. Outer mounts/activation remain
unknown and `fullPathProven` remains false. No class-name prefix inference or
generated operation-ID decoding is used. Supported context contradicting a contract
returns `context-mismatch`, not a handler-name fallback. Unsupported context uses
fragment/exact-name rules; insufficient proof gives `budget-unknown`/`unknown`.
JS/TS matching is literal method/path-fragment only: no FastAPI prefix/converter,
handler-name fallback or SDK inference. A `.get` spelling alone proves no network.

Eligible FastAPI context projects exactly `str`, `path`, `int`, `float` and `uuid`
converters from `{name:converter}` to `{name}` for matching only. The original
fragment/composed path is unchanged. The parser caps candidates at 2048 UTF-8 bytes
and 64 ASCII-named parameters, preserving names/order, literals and trailing slash.
Literal/projected matches are combined, retaining ambiguity. Unknown/mixed custom
converters, malformed placeholders or bounds reject the whole projection, not
literal matching. Observed or suspected `register_url_convertor` anywhere in saved
evidence, including supported alias/re-export chains, blocks projection globally;
redacted keys cannot exclude built-in overrides. Complete guards must fit the same
fact/byte budget; proof cannot be dropped to enable narrowing. Old
`python-static-6-router-context` evidence has unknown converter eligibility;
explicitly extract again to obtain current guard facts.

Legends retain `routerContext` candidates, citations, basis, warnings and
`converterProjection`, plus contract projection records and eligibility proof.
Native endpoint selection reserves complete context/guard facts before expansion,
16 KiB provenance, actual attachment/file bytes and a 2 KiB envelope margin within
the shared final cap. Budget failure means unknown, not a partially accepted claim.

Python factory return provenance can retain up to four direct named PEP 604 union
branches. A known SDK alternative is a **declared SDK return branch candidate**,
not classification of the entire receiver. Local wrappers and `__getattr__`,
runtime branch selection, URL, verb, occurrence and security remain unknown.
Signature-backed constructor forwarding and nested lexical `self` support bounded
source wiring, not general MRO, DI or arbitrary control flow.

## Edge Cases

- Incomplete scans can publish diagnostic catalogs/views and exit 1. Inspect
  warnings and saved `evidence.json`; a partial/empty page is not absence proof.
  Fresh V2 interpretation admits verified partial input but does not repair
  missing facts or per-file native quota failures. Fatal storage/extraction errors can
  prevent publication. Static-resolution limitations alone do not imply scan failure.
- Identical extraction reuses verified current artifacts; changed evidence replaces
  the current application directory and stale views, not a snapshot history.
  Until then, saved views describe old source even when live files have changed.
  Do not edit fingerprinted artifacts; hashes detect consistency, not authenticity
   against someone who can replace and rehash both data and receipts.
- All catalog classes is not all repository classes. Full UML bounds are 128 groups,
  8 MiB aggregate metadata, 8 MiB per SVG/64 MiB aggregate SVG and 180 seconds
  aggregate rendering. A separate 16 MiB estimated semantic-working allowance is
  not RSS. Over-limit requests fail; use smaller selections. Groups stage/validate
  before atomic publication, preserving the prior bundle on failure. V2 class
  receipts require `manifestHash`; valid v1 bundles can upgrade. Older-binary
  downgrade is unsupported; `class-overview` is legacy storage, not a public mode.
- Offline generated HTML uses inert SVG `<img>` elements and one trusted static
  CSP-hashed controller, not inline SVG/object/canvas. Source/model/spec content is
  escaped into details, never JavaScript. No CDN, fetch or network connection is
  used (`connect-src 'none'`); styles are inline. Without SVG/JS, details remain
  usable and controls disabled. Available SVGs scroll at original size without JS.
  This does not sanitize renderer output or sandbox `mmdc`; trust its browser and
  network policy. The separate Svelte viewer has its own stricter SVG sanitizer
  and same-origin session API; do not confuse these lifecycles.
- Offline image controls start at 100%, not automatic Fit. Buttons/keyboard support
  zoom, pan, Fit, Reset and capability-dependent Fullscreen; Ctrl/Meta+wheel zooms
  at the cursor, ordinary wheel/touch scrolls. Zoom is 0.1%–800%; no custom touch
  pinch. Resizing preserves zoom. See [browser viewer](explorer.md) for its distinct
  25%–800%-relative-to-Fit camera and source privacy rules.
- Route/import/dependency identifiers, paths, symbols and normalized expressions
  disclose proprietary structure. Ordinary values are redacted, but this is not
  a secret detector. Python deliberately retains bounded empty/slash-prefixed
  route literals, methods and router/include prefixes; JS retains bounded route
  and module identifiers. Keep catalog/run/view outputs private and ignored even
  when invocation and source repositories differ. Only explicit interpretation
  authorizes provider transfer; review its exact packet and trusted adapter first.

<a id="offline-diagram-viewer"></a>

### Offline diagram viewer

UI row/diagram laziness and explicit source reads do not defer parsing. Extraction
currently operates on its selected scope, not one file requested by browsing.
[File-incremental/on-demand extraction](lazy-extraction.md) is a future proposal;
it would publish new immutable revisions, not silently change this saved baseline.

The offline-image controls and privacy boundary are described above; the
[Svelte explorer](explorer.md) is a separate lazy-rendering/session lifecycle.
Neither browsing path authorizes an agent. Renderer failures preserve valid saved
inputs; repair the trusted renderer and repeat the same static `explore` selection,
not an interpretation `--retry`. Matching source-only/rendered bundles are verified
before reuse, and unrecorded/conflicting artifacts are refused, not silently repaired.

## Example usage

```sh
ideomancer extract examples/python-worker
ideomancer explore .ideomancer/extractions/python-worker --list --kind workflow
ideomancer explore .ideomancer/extractions/python-worker --entry run_batch --view services --no-render
ideomancer explore .ideomancer/extractions/python-worker --entry run_batch --view network --context-hops 2 --context-facts 400 --no-render
ideomancer explore .ideomancer/extractions/python-worker
ideomancer extract examples/javascript-worker --lang ts
ideomancer explore .ideomancer/extractions/javascript-worker --kind class --no-render
ideomancer explore .ideomancer/extractions/javascript-worker --entry prepareBatch --view services --no-render
```

Use reported paths/IDs when names differ. For optional naming, prepare an existing
output parent outside the input/source tree and explicitly authorize:

```sh
ideomancer interpret .ideomancer/extractions/python-worker --out .ideomancer/interpretations/worker
ideomancer explore .ideomancer/interpretations/worker/view-model.json --no-source
```

## Related files

- [Pipeline contract](pipeline-contract.md), [explorer](explorer.md),
  [agent workflow](agent-workflow.md), [Python analysis](python-analysis.md),
  [JS/TS analysis](javascript-typescript-analysis.md).
- `src/cli.rs`, `src/discovery.rs`, `src/catalog.rs`: dispatch, saved selection and receipts.
- `src/view_model.rs`, `src/view_model/`: producer labels, links, groups, tree and storage.
- `src/view_model/property_types.rs`: bounded v4 class-body declaration evidence
  and separate existing class-callee candidates; no extractor/schema change.
- `src/interpretation.rs`, `src/interpretation/protocol.rs`: frozen input and draft annotations.
- `src/render/class_uml.rs`, `src/render/endpoint.rs`, `src/openapi.rs`,
  `src/router_context.rs`: bounded static projections and contract/guard proof.
- `src/render/viewer.{rs,js,css}`: offline HTML/image shell; `viewer/`: local Svelte client.
- [Python worker](../examples/python-worker/README.md),
  [JavaScript worker](../examples/javascript-worker/README.md): public fixtures.
