# Local Source Explorer

## Overview

Start with **`extract SOURCE` → optional `interpret SAVED_INPUT` → `explore INPUT`**.
The normal viewer entry point is now **`ideomancer explore INPUT`**. It uses the
current Rust executable and a trusted Node launcher with `--no-build`; it does not
build the checkout, rescan source or invoke an agent. See the
[breaking CLI migration](pipeline-contract.md#breaking-cli-migration).

The browser consumes producer-owned view documents: the default is
`ideomancer.view-model.v4` / `view-model-4`; exact v1–v3 portable and interpreted
documents remain readable. It does not accept raw legacy browser JSON.
Existing saved catalogs remain usable through the producer
adapter: open the catalog directory with `explore`. Catalog and structural
`ideomancer.explorer.v1` artifacts/receipts retain their wire contracts. The new
v4 document retains frozen v3 `relationshipObservations` and adds separate
`propertyTypeEvidence` / `presentation.properties`, not an extension or upgrade
of that bundle.

Browse Classes and API endpoints, plus functions and owned methods in the source
tree. **Show diagram** loads the renderer only on demand. This is an attributed
renderer-component fork of Mermaid Live Editor at
`a55881ce9261ee714bce1aeb47f2eb1d13e9ba6b`, not its full editor or cloud services.
See the [viewer notices](../viewer/NOTICE.md) and [upstream license](../viewer/LICENSE.upstream).

The separate [guided team presentation](../demo/presentation/README.md) at
`/presentation` introduces a synthetic application before walking through extraction,
AST/raw evidence, optional interpretation and this same Explorer. It needs no private
snapshot or provider. Its bundled interpretation is an explicit offline curated
fixture, not an AI result. Packaged source previews are public teaching assets, not
managed local-source access. Existing sessions stay separate; opening a guide never
starts the example application, extracts source or dispatches a provider job.

## API / Interfaces

```text
ideomancer explore INPUT [--no-open] [--port UINT] [--source-root PATH | --no-source]
ideomancer explore INPUT --export
ideomancer explore SAVEDDIR --list [--kind api|workflow|class] [--json]
```

`INPUT` is a verified saved catalog directory or portable view-model file.
`--list` and static class/API/services/network selection require a saved catalog;
see [source views](discovery.md). Legacy workflow evidence can instead be passed
to `interpret`; it is not a default viewer input.

Node **24+**, the trusted checkout's viewer files and existing viewer dependencies
are required for the browser launcher. It starts its own Vite server on `127.0.0.1`
with an ephemeral port, opens a browser via macOS `open` or Linux `xdg-open`, and
stays in the foreground. Ctrl-C closes its owned server. `--no-open` prints the
secret URL without opening it; `--port 0..65535` selects a port (0 lets the OS choose).
No existing server is reused/stopped. Browser-opening failure leaves the printed
local URL usable. The launcher never installs packages or runs target commands.

Source defaults to the saved catalog's receipt-bound source root. `--source-root`
selects a relocated matching checkout; `--no-source` disables access. They are
mutually exclusive and the absolute root stays server-private. Portable documents
have no default source root: an explicit matching `--source-root` is required.
Missing/unsafe roots disable source only, not saved browsing.

### Export and storage

`explore INPUT --export` prints only an `ideomancer.view-export.v1` JSON report:
`catalogDirectory`, `bundle`, `receipt`, `viewModel`, `viewModelSha256`, `viewReceipt`, `snapshotId`,
`complete`, `reused`, `warnings`. It does not launch a server, read live source,
extract, dispatch an agent or invoke `mmdc`.

For a saved catalog, paths identify:

- `SAVEDDIR/views/view-model-v4/model.json` and `receipt.json`: default v4 baseline document
  and `ideomancer.view-receipt.v1` identity/hashes.
- `SAVEDDIR/views/view-model-v3/model.json` and `receipt.json`: frozen v3 slot,
  retained with its canonical producer.
- `SAVEDDIR/views/view-model-v2/model.json` and `receipt.json`: existing frozen v2 slot,
  retained and validated with its original canonical producer.
- `SAVEDDIR/views/view-model/model.json` and `receipt.json`: existing v1 slot,
  retained and validated without rewrite.
- `SAVEDDIR/views/explorer/bundle.json` and `receipt.json`: retained unchanged
  `ideomancer.explorer.v1` / `explorer-1` structural bundle and legacy receipt.

The v4 document embeds that unchanged structural bundle and explicit presentation
records, with separate Python relationship and property evidence. The v1 export-report
contract is unchanged; its catalog model path/hash now identify v4.
The launcher verifies/captures reported artifacts against saved catalog/evidence hashes.
Matching output is verified/reused, not silently repaired. For a portable file,
`viewModel` is its canonical path, `reused` is true and catalog/bundle/receipt paths
are null; the file is strictly validated rather than copied into a catalog.

Incomplete saved data can still export with `complete: false` and exit 1; the
launcher accepts that validated report and displays Partial snapshot/Issues.
Invalid/damaged data is an error, not an incomplete success. Do not use `&&` to
gate manual UI startup if you intend to inspect a valid incomplete export.

### On-demand source interface

Only explicit **View source** (including property, call and relationship buttons)
requests raw source. Canonical runtime route:

```text
GET /__ideomancer/source?file=INDEX&line=LINE&endLine=ENDLINE
```

Parameters must appear in that order with canonical unsigned decimals, no extras,
aliases or traversal. `file` indexes the captured embedded bundle's allowlist,
never an arbitrary path. Lines are positive ordered integers at most 10,000,000.
Bearer token, Host/Origin and same-origin checks are the same as for the document.

`ideomancer.source-context.v1` returns `snapshotId`, `path`, `sha256`, requested
`line`/`endLine`, `startLine`, `totalLines`, `lines`, `truncated`. The client checks
identity/range against the exact managed document's embedded bundle. Raw source
is never persisted in extraction/view documents, exports or server artifacts.

### Whole-document session interface

Exact authenticated `GET /__ideomancer/bundle` now returns the **whole view-model
document**, including producer groups, labels, tree and optional interpretation,
not just the legacy structural bundle. There is **no runtime API-context endpoint**
or category-triggered API-context fetch. Router grouping is produced from saved
evidence before viewing and works independently of `--no-source`. Old guidance
about `/__ideomancer/api-context` and browser grouping inference no longer applies.

## Data Flow

1. `extract` saves static facts and a baseline view. `explore` can adapt an existing
   verified catalog without re-extraction. The Rust producer supplies entity/member
   labels, handler/call-owner bridges, member callable/property links, relationship
   classification/arrow labels, class adjacency, lexical tree and endpoint groups.
2. The Node launcher validates saved report/artifact identities and captures one
   immutable document in server memory. The browser fetches it through the private
   session API; this is not a live watch or a static catalog folder.
3. The browser validates exact fields, identities, references and bounds. Missing
   presentation is an error, not a cue to humanize labels, infer owners, resolve
   handlers/types, classify edges or synthesize routers in the UI. The browser owns
   selection/history, filtering, intersection with supplied memberships, paging,
   bounded graph traversal/layout and safe rendering.
4. An optional interpretation displays as a draft naming/descriptive overlay with
   uncertainties. It is baseline-SHA-bound and cannot add entities, graph membership
   or runtime meaning. Source lexical containment, source relationship basis and
    interpreted naming remain separate, not interchangeable proofs.

### Saved Python relationships

The producer derives v2 observations only from saved imports/local declarations,
annotation references, generic base heads/arguments, direct method parameters and
returns, class attributes, and simple typed-parameter constructor stores. Only
already known class entities can resolve as endpoints. Generic arguments are
dependencies, not inheritance from the argument type. A constructor store needs
saved signature/parameter-annotation/binding proof; a method type argument does
not link a coincidentally named field.

V3 additionally derives resolved `class_callee` observations for supported saved
simple/dotted call heads with unique direct class/method ownership and known local
or imported class targets. They are labeled **static class-callee reference** with
a dependency arrow, not construction/instance-type proof. Optional `memberName`
links a saved direct `self.field` assignment shape only with strict signature,
receiver, exact RHS, range and scope proof; the field's `UNKNOWN` type is unchanged.
Same-line competing bindings or mismatched multiline ranges suppress that link.

Method-body lookup skips class scope and honors recorded local shadowing even from
later writes. Conservative class-body identification requires a completed earlier
body anchor when header evidence is insufficient. Headers/defaults/decorators,
unsupported nesting, ambiguity, opaque/clipped/dynamic/unknown shapes abstain;
raw calls remain, with no presumed-class unresolved rows. Saved facts lack columns
and may be deduplicated, so they cannot establish AST-occurrence uniqueness.

The browser mechanically combines legacy relationships and v2/v3 observations, using
producer-owned arrows, captions, boundary reasons, adjacency and member links.
Relationship details show the saved expression, target symbol, unresolved reason
and citations. Embedded bundle coverage is unchanged. See the
[record fields, reasons and derivation bounds](pipeline-contract.md#python-relationship-observations).

This is conservative saved-binding resolution, not full Python scope/runtime proof:
relative imports, `__init__` modules and aliases are supported, while recorded
shadowing/rebinding, ambiguity and wildcards prevent confident resolution. No
re-export search, quoted-forward-reference recovery (`<literal>` stays redacted),
arbitrary runtime call resolution, runtime DI/composition or business-role inference occurs.
`missing_extraction` requires a matching module/file whole-file failure diagnostic;
an absent external module is not a parse-failure claim. Unresolved target symbols
remain visible boundaries, not fabricated classes.

Existing partial evidence can export to v4 without re-extraction if it already
contains the references. Missing class implementation/members still require new
extraction; an unresolved edge cannot recover them. Export reads no live files,
performs no scan and invokes no provider. Explicit View source retains its separate
hash-checked private capability boundary.

### Structured property evidence (v4)

The producer unions existing direct fields and saved class-body annotation names,
sorted by owner ID/name. Each root evidence row has `entityId`, nullable
`memberIndex`, `memberName`, `declarations` and `candidateRelationshipIds`.
Declarations retain `annotationFactId`, raw saved `expression`, `status` and
`sources`; they are not recovered source or resolved runtime types.
`presentation.properties` supplies `evidenceIndex`, matching identity fields,
`label`, `typeLabel`, `basis`, `explanation` and `candidateLabel`.

The UI renders saved declarations/citations separately from **Assignment class-callee
candidates**. Primitive/generic annotations need no class link. Declaration-only
rows appear under **Additional declared properties**, with 30-row paging, without
inventing embedded fields. Only an exact field name unique across all member kinds
gets a member index; collisions cannot relabel members or receive candidates.
Unique existing-field labels, including declared labels, also drive the existing
graph; the saved signature (possibly `UNKNOWN`) remains available and unchanged.

One distinct usable shape is `declared`; distinct usable shapes or usable plus
opaque is `multiple` without a winner; all opaque is `opaque`. Without declarations,
eligible candidates give `candidate`, otherwise `unknown`. Identical repeated shapes
retain every declaration/citation. Shapes >=509 UTF-8 bytes or containing `<`, `>`
or `...` are opaque/clipped; `<literal>` and `BitOr <literal>` reveal no hidden
literal/None branch. Method-local and `self.field` annotations are not preserved
by the saved extractor and are not reconstructed. There is no parameter/store
annotation propagation here. JS/TS v4 property arrays are empty and typed metadata
is preserved. Old v1–v3 previews remain version-frozen.

The reader/Node gates validate portable consistency and global citations, not actual
saved fact kinds/values/owner chains. Managed Rust output additionally regrounds
those claims against saved evidence. Neither is runtime proof. See the
[v4 architecture, bounds and synthetic example](pipeline-contract.md#saved-property-type-evidence-v4).

### Interpretation details page

Choose **Interpretation details** in the header to leave the explorer for a
dedicated in-app page: Issues, extraction/interpretation coverage, draft warnings
and uncertainties, provenance, batch statuses, and entity/group annotation audits.
Audits include supplied IDs, labels, descriptions, rationales and evidence
references. Lists have independent 30-row pagination, including lazily disclosed
nested references; warnings are not limited to the first page. Raw provider error
bodies are not displayed. Snapshots without interpretation still show Issues and
an explicit no-interpretation state.

Back restores selection, filters, paging and disclosure state and focuses the
entry button. As with other navigation, source context is closed/cancelled and a
previously visible generated diagram can be restored, not edited draft text.
The page uses only the loaded snapshot: no interpretation, source request,
browser-storage write or live job polling is triggered.

Fresh V2 interpretation checkpoints carry `ideomancer.interpretation-batches.v1`
inside the default outer view-model v4; v1–v3-baseline checkpoints remain readable.
The interpretation envelope is unchanged. The reader validates exact assignments,
batch-local citations, coverage and receipt-list hashes; old single manifests
remain readable, with batch coverage explicitly unavailable rather than invented.

Existing single/batched runs on a v1–v3 baseline stay pinned and reground that version
against verified directory inputs without SHA, packet or request rewrites. Their
drafts do not gain new evidence or rebase onto v4. To obtain draft labels on a new v4
baseline, start a new explicit interpretation run; viewing/export never calls a provider.
This resume compatibility requires the unchanged old input tree: creating the new
derived slot changes its full-tree fingerprint despite preserving old slots.

The details page distinguishes **source extraction** (`sourceComplete`),
**available inventory processed** (`coverage.complete`, entity/group totals and
batch statuses), and **annotation counts**. A successful empty overlay is processed,
not annotated. Partial source stays partial even when all available targets succeed;
unprocessed targets retain baseline presentation. Pending/running/failed/
indeterminate/blocked counts describe a saved checkpoint, not live job status.
Resume explicitly with the original CLI command; pending work needs no `--retry`,
while failed/uncertain work needs remote reconciliation and explicit `--retry`.
The viewer neither resumes agents nor extracts missing facts. See [batching](interpretation-batching.md).

UI row paging/collapse, lazy diagram loading and explicit hash-checked source reads
are current display behavior, not incremental parsing. [Lazy extraction](lazy-extraction.md)
is a **future proposal**, with explicit producer jobs/new revisions, not an action
implicitly triggered by browsing. In-progress or missing proof is not absence.

### Navigation and endpoint groups

The explorer fills the window with small outer gutters: entity navigation on the
left, details in the center, and the source tree on the right. Each sidebar has its
own Hide/Show button on the corresponding edge. Collapsing either sidebar gives
its space to the detail view without changing the selection, filters, pagination,
tree expansion, source panel or diagram. Visibility is an in-memory layout setting
retained across navigation and reset for a new snapshot, not browser storage.
On narrow screens the panels stack while retaining their independent controls.

The first class in display order is selected, otherwise the first API endpoint;
with neither, the project opens in Folder mode, never auto-selecting a function
or module. Functions appear under files, methods under classes, and modules are
represented by their files rather than duplicate module rows. Producer-supplied
lexical parents/caveats determine placement, not name matching. Explicit links use
exact IDs; module links open file scope. Callable/handler selection preserves the
current Classes/API category. Full symbols/hashes/proof IDs stay in technical details.

Endpoint groups are supplied for the whole inventory and filtered/intersected
before paging: 10 groups per page, 30 routes per group. Disclosures start open;
collapse removes child DOM, child pages clamp and no filtered routes are dropped.
Search/path filters do not mutate saved membership. Back restores collapse/pages;
a new document resets them. Receiver identity is source syntax/lexical context,
not runtime object identity. Same spellings in different files/scopes stay distinct.
Missing/ambiguous receiver proof yields producer file-fallback groups, not guessed
routers. Enclosing-class/function titles come from the producer's validated owner
chain; receiver/file provenance remains secondary context, not a naming heuristic.

| Saved route fragment | GET label | Meaning |
| --- | --- | --- |
| `""` | `GET "" (empty fragment)` | Deliberate relative fragment; may denote a router prefix. |
| `"/"` | `GET /` | Literal slash, distinct from empty. |
| `null` | `GET Unknown path` | Dynamic or unsupported; no resolved static fragment. |

Prefixes/mounts are not composed into a deployed URL here. A source router prefix
`/items` plus empty route can yield candidate `/items`, not application `/` or an
activation guarantee. No empty/unknown path is silently replaced by `/`.

### Views and rendering lifecycle

| Mode | Bounded projection |
| --- | --- |
| Class | Selected class and direct observed members, not attached home group. |
| Inheritance | Direct incoming/outgoing producer-classified inheritance, not transitive hierarchy. |
| Relationships | Supported direct non-inheritance observations, not runtime ownership/composition. |
| Folder | Immediate containers/descendant class counts, or exact-file declarations; internal relationships counted, not drawn. |

Members on known bases stays separate from declared/observed-here members. Traversal
groups by declaring class, not MRO flattening/override merging or complete inherited
API. Unknown bases/cycles stop with caveats. Property evidence and related-class
links use producer-supplied exact references; they are not a resolved property type.
Direct-member rows expose a **Related evidence** preview even while their evidence
disclosure is closed. Up to three observations retain the producer's supplied order,
caption, exact class target or unresolved-boundary label; a count and **Show all**
action expose the remaining observations through the existing 30-row detail pages.
An `UNKNOWN` signature can therefore sit beside a navigable static class-callee
reference or declared-type evidence without being rewritten into an inferred type.
No links means only that no member links were supplied, not that the property lacks
a type. In v4, structured property display supersedes these legacy previews for
property typing; the generic preview excludes supplied candidate IDs to avoid
duplicating the separate candidate region. Expanded relationship proof remains available.
Preview computation shares immutable-document lookup indexes, never reads source
or changes saved documents, and performs no signature/name/kind inference. Evidence
buttons are separate from the disclosure toggle and support keyboard navigation.
Observed calls group identical expressions only in the same path, with source-site
disclosures and 30-row pages, not resolved execution order. Callable/API diagrams
show a root and at most 40 observed call boundaries using producer call-owner links.

Ordinary selection closes/invalidates the previous diagram. Show diagram lazily
imports Mermaid. Known-class graph activation uses generated exact-ID bindings,
switches to Class mode and reveals that class; no label resolution is performed.
Accessible class buttons are a fallback when SVG identity mapping is unavailable.
Mode changes regenerate an open diagram, otherwise remain lazy. Draft diagram
edits are unverified text, cannot change facts/provenance, and lose navigation
bindings when different from generated source. Reset restores generated bindings.
These display drafts are distinct from persisted agent interpretation manifests.

Back retains up to 60 in-memory locations (selection, scope, mode, filters/pages,
expanded tree, member state and reveal state), not source text, diagram draft text
or camera position. Reload/new document clears it. The viewer camera supports
25%–800% relative to Fit, drag/touch pan, buttons and focused arrow/+/-/Home keys;
wheel/pinch zoom is not implemented. Selection/code change/Close resets camera.
See [renderer boundaries](../viewer/README.md#reader-and-renderer-boundaries).

### Source context lifecycle

Each explicit source request reads live bytes and verifies the **whole file SHA-256**
against the captured allowlist. Hash verified means matching at read time, not
continuing freshness. The panel numbers lines/highlights citations; Previous/Next
context and Retry reread/recheck. No watch/background refresh or source fallback
is performed. For a mismatch, restore matching bytes or explicitly extract again
and open updated saved data; reopening unchanged saved input cannot fix it.

Closing/replacing the panel, changing entity/scope/category, Back or accepting a
new document discards source and cancels pending work. Late responses cannot
repopulate it. Paging/Retry replaces excerpts; Back never restores source. There
is no browser source cache or browser-storage persistence.

## Edge Cases

- Document cap: **32 MiB**, with unchanged embedded legacy bundle cap **16 MiB**,
  fatal UTF-8 decoding, depth at most 64, one million aggregate container entries,
  strict object properties/enums, bounded records/references, valid IDs/counts,
  safe paths and ordered ranges. Overflow fails rather than dropping inventory.
  The [legacy bundle schema](explorer.schema.json) describes only the embedded
  structural bundle, not the whole document, report or receipt. Browser string
  bounds use UTF-16 where applicable and reject unpaired surrogates; schema
  code-point lengths alone are not the complete reader contract.
- Raw `ideomancer.explorer.v1` JSON is no longer accepted by file picker/drop.
  Use the saved-catalog producer adapter via `explore SAVEDDIR --export`, then import
   its reported `viewModel` file. No browser legacy inference/fallback is provided.
- Python derivation is fatal on overflow: at most 65,536 combined observations,
  32 MiB saved-string/input and 200,000 combined input fact/entity/file/diagnostic
  record backstops. V3 uses the frozen v2 pass plus a separate class-callee pass,
  each capped at 8,000,000 charged visits (16,000,000 total); combined serialized
  rows remain capped at 32 MiB. Existing string/index backstops remain, with
  4096 UTF-8 bytes / 32 shape levels per expression and 32 citations per observation.
  No 256-per-symbol admission cap
  applies; inventory is never silently truncated. V4 property derivation adds a
  separate 8M work-unit allowance, 200K input records including members / 32 MiB
  exact supplied strings, 65,536 properties plus declarations combined, 32 citations
  per declaration, 32 MiB output and depth 64. Scans/copies charge 64-byte blocks;
  ordered comparisons include logarithmic index cost. Validation/presentation are
  separately bounded; 24M combined derivation allowances is not a whole-pipeline,
  RSS or deadline guarantee. See [exact accounting](pipeline-contract.md#storage-and-limits).
- Structural import is separate from diagram grammar validation. Unsupported
  saved Mermaid does not block navigation; Reveal has its own safe subset/budgets.
  One-hop class-neighbor projections retain selected class within 64 classes and
  diagrams remain bounded at 100 nodes / 200 edges with render warnings; fields/methods
  show 8/12 with 120-code-point labels. Exact-file views refuse >64 classes; folder
  views refuse >100 immediate containers. Known-base walks stop at 64 ancestors/
  256 edges with warnings. Tree paging is 60 visible rows; deep/excess folders
  collapse/flatten with caveats while exact records remain.
- Diagnostic messages are replaced by a fixed redaction notice; codes/paths and
  partial status remain. Full quota/diagnostic detail stays in saved evidence.
  Names, paths, route fragments and call shapes still disclose private structure.
  Redaction is not a secret detector. Keep snapshots/interpretations private.
- Source file cap: 1 MiB; excerpt cap: 100 lines/128 KiB JSON; four in-flight reads
  per session (429 when busy). Windows extend up to eight lines before/after within
  that cap, marking omitted tails truncated. Client timeout is 15 seconds.
  Fatal UTF-8 only: Python non-UTF-8 coding cookies in the first two lines reject
  viewing even if bytes decode. CRLF/CR/LF work; JS/TS additionally splits U+2028/
  U+2029, Python does not. Missing/changed/unsafe/oversized/unsupported files return
  no fallback source.

### Session privacy and lifecycle

The startup URL is a **secret local capability**; never publish it or logs containing
it. The client takes a random token from the URL fragment, clears the fragment and
uses `Authorization: Bearer TOKEN` only for same-origin document/source requests.
Only that ephemeral capability remains in tab `history.state` for reload, not bulk
JSON/source data. No localStorage/sessionStorage is used. Manual import clears
managed authority; even identical manually imported data cannot query source.
Authority binds to the token, origin and exact managed bundle object. Stopping the
launcher ends the capability, although already loaded data can remain in the tab.

Host/Origin checks, disabled CORS and `no-store` protect private routes. Only the
canonical source query is accepted. Reads reject symlinks and check root/directory/
file identities around reading. Portable Node checks are **not an `openat` sandbox**:
parent renames can race them; mandatory byte hashing guards disclosure. This is
not a sandbox against other same-account processes. Vite's filesystem allowlist
stays viewer-only, never includes catalog/source roots; its editor-launch endpoint
is blocked. CSP permits `connect-src 'self'` for local APIs, not remote services.

**Privacy:** requested raw source is sent to the local browser and may contain
secrets. It is transient display data, not written to artifacts/browser storage;
`no-store` does not guarantee zero retention in browser/OS memory, caches or swap.
Keep the tab private. There are no automatic uploads, sharing, analytics, remote
fonts/CDNs or remote rendering. No target application code is executed.

## Example usage

From the trusted checkout with an up-to-date existing binary and Node 24+:

```sh
ideomancer extract /path/to/app
ideomancer explore .ideomancer/extractions/APP
ideomancer explore .ideomancer/extractions/APP --source-root /absolute/path/to/matching-checkout
ideomancer explore .ideomancer/extractions/APP --export
```

Use the actual reported saved path. One-time viewer setup, only when dependencies
are not already available (this replaces `viewer/node_modules`; protect user work):

```sh
npm --prefix viewer ci --ignore-scripts --registry=https://registry.npmjs.org
```

### Advanced checkout launcher and manual import

```sh
npm --prefix viewer run explore -- .ideomancer/extractions/APP
```

Unlike the normal Rust command, this advanced npm launcher **builds this trusted
checkout by default**, offline/locked, with `RUSTUP_AUTO_INSTALL=0`, two Cargo jobs
and the repository `target/`. It parses Cargo's declared executable and validates
its location/type; missing offline dependencies/toolchain block startup, never
trigger installation. It does not build the target application. `--no-build` uses
prebuilt `target/debug/ideomancer` or explicit trusted `IDEOMANCER_EXPLORER_BIN`;
the default build ignores that override. Rust `explore` uses this no-build path
with its own current executable, regardless of an older installed debug binary.

For manual import, first use `explore SAVEDDIR --export`, then
`npm --prefix viewer run dev` and choose Open snapshot/drop the reported
`viewModel` JSON, not `bundle.json`. Imports stay in memory and disappear on reload;
they have no source capability. Dev defaults to `127.0.0.1:5173`; production
build/preview uses port 4173 by default. Use printed URLs and keep hosting private/
loopback. Neither advanced static mode auto-opens a browser or exposes a prior
server. See [viewer validation ownership](../viewer/README.md#validation-ownership)
before any build/test work. These instructions are not a validation receipt.

## Related files

- [Pipeline contract](pipeline-contract.md), [source views](discovery.md),
  [interpretation](agent-workflow.md), [viewer README](../viewer/README.md).
- `src/cli.rs`, `src/view_model.rs`, `src/view_model/{presentation,validation,storage}.rs`:
  current command, producer decisions, strict portable document and separate slot.
- `src/explorer.rs`, `src/explorer/model.rs`: unchanged structural bundle/receipts.
- `src/view_model/property_types.rs`, `viewer/src/{property-types.js,property-type-view.ts,PropertyTypeEvidence.svelte}`:
  saved annotation grounding, portable consistency and structured property display.
- `viewer/explore.js`, `viewer/session-server.js`, `viewer/source-server.js`:
  trusted launcher, whole-document API and bounded on-demand source reader.
- `viewer/src/view-model.ts`, `viewer/src/view-registry.ts`, `viewer/src/session.ts`:
  strict document reader, supplied presentation access and managed authority.
- `viewer/src/App.svelte`, `viewer/src/NavigationTree.svelte`,
  `viewer/src/EndpointGroups.svelte`, `viewer/src/SourcePanel.svelte`: interactions.
- `viewer/src/class-view.ts`, `viewer/src/diagram.ts`,
  `viewer/src/upstream/DiagramCanvas.svelte`: bounded mechanical projections/rendering.
- [Third-party notices](third-party-notices.md#local-svelte-explorer).
