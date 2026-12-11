# Local Source Explorer

## Overview

The normal workflow is **`extract SOURCE` → optional `interpret SAVED_INPUT` →
`explore INPUT`**. Run `ideomancer explore INPUT` with an existing current binary:
the Rust CLI starts the trusted Node launcher with `--no-build` and its own
executable. It never builds/rescans the target application or calls an agent.
The npm checkout launcher remains an advanced build-by-default entry point.

The Svelte 5 client reads the current default **`ideomancer.view-model.v4` /
`view-model-4`**, frozen **`ideomancer.view-model.v3` / `view-model-3`**,
**`ideomancer.view-model.v2` / `view-model-2`** and original
**`ideomancer.view-model.v1` / `view-model-1`**.
All retain the unchanged embedded `ideomancer.explorer.v1` structural bundle,
explicit producer presentation and optional draft interpretation. V2 adds a seventh
outer field, `relationshipObservations`, retained by v3/v4 with the same ten-field
rows; v1 keeps exactly its original six fields,
canonical hashes and legacy overlays. Raw explorer JSON is no
longer a browser input. Open an existing saved catalog through `explore` to use
the producer adapter, without source re-extraction. See the
[pipeline contract](../docs/pipeline-contract.md) and [explorer guide](../docs/explorer.md).

Show diagram lazily loads an attributed, modified renderer-component fork of
Mermaid Live Editor, not its whole editor/cloud services. Retain [NOTICE.md](NOTICE.md),
[LICENSE.upstream](LICENSE.upstream) and applicable dependency notices.

## API / Interfaces

### Guided presentation

Open `/presentation` (or the **Presentation** link in Explorer) for the public
[OrderDesk walkthrough](../demo/presentation/README.md). It embeds this same App
with managed-session startup disabled and loads the packaged native v4 baseline or
offline-curated draft only on explicit selection. This is not a second Explorer
implementation, a live AI job or a running Python app. Chapter navigation keeps the
embedded instance alive; explicit replacement/manual import uses the production
parser, clears source authority, and invalidates older pending loads.

The app, narrative, assets and trusted capture tools live in `demo/presentation/`.
Exact `/presentation-assets/` mappings expose only reviewed synthetic JSON/Python
source, never a directory or arbitrary filesystem path. External Vite source access
is limited to three presentation UI files, not the example's source or repository
root. Preview and development use the same bounded asset capture/MIME/URL rules.
Private demonstration sessions remain separate tabs; no private catalog, path or
capability URL belongs in the presentation manifest.

### Explorer commands

```text
ideomancer explore INPUT [--no-open] [--port UINT] [--source-root PATH | --no-source]
ideomancer explore INPUT --export
npm --prefix viewer run explore -- INPUT [--no-build] [--no-open] [--port UINT]
        [--source-root PATH | --no-source]
```

Node 24+ and existing trusted viewer dependencies are required. The default Rust
path uses the current executable; the advanced npm path builds only this checkout
offline/locked with two jobs, `RUSTUP_AUTO_INSTALL=0` and repository `target/`.
It validates Cargo's declared binary artifact; no toolchain/dependency installation
or target manifest/plugin/script execution is attempted. Its `--no-build` uses
prebuilt `target/debug/ideomancer` or explicit trusted `IDEOMANCER_EXPLORER_BIN`.
The default npm build ignores that override.

The launcher captures a verified saved catalog or portable view-model file, starts
an owned Vite loopback server, opens macOS/Linux browser and blocks until Ctrl-C.
`--no-open` prints the URL; port 0 (default) is OS-selected, range 0–65535.
Incomplete validated exit-1 export data can open with Partial snapshot/Issues;
arbitrary failures cannot. Existing servers are never reused/stopped.

`--export` prints `ideomancer.view-export.v1` with catalog/bundle/receipt paths,
`viewModel`, `viewReceipt`, snapshot/completeness/reuse/warnings. Catalog export
writes sibling `views/view-model-v4/model.json` and `receipt.json`, preserving the
old v1 `views/view-model/`, v2 `views/view-model-v2/` and v3 `views/view-model-v3/`
slots/canonical producers and retaining the
unchanged `views/explorer/bundle.json` and receipt. Portable-file export validates
the file and reports null catalog/legacy/receipt paths. It does not launch a UI.
The [legacy bundle schema](../docs/explorer.schema.json) describes the embedded
bundle only, not the outer document/report/receipt.

### Session and source interfaces

Exact authenticated `GET /__ideomancer/bundle` returns the **whole view document**,
including groups and optional interpretation. No `/__ideomancer/api-context`
runtime endpoint or first-category metadata fetch is used anymore. Groups are
produced from saved evidence and work with `--no-source`.

Explicit source actions use only canonical
`GET /__ideomancer/source?file=INDEX&line=LINE&endLine=ENDLINE`, in that order,
canonical decimals and no extras. Index selects the captured embedded bundle's
file allowlist; ranges are positive/ordered up to 10,000,000. Successful
`ideomancer.source-context.v1` JSON has snapshot/path/hash, requested range,
`startLine`, `totalLines`, `lines`, `truncated`. The client validates against the
exact managed bundle. These are read-only source-context semantics, not raw source
in a persisted view document. All private requests use the same token/Host/Origin
guards. Source defaults to a catalog's verified source root; portable files need
explicit `--source-root`. `--no-source` disables reads, not saved-data navigation.
Absolute roots remain private; missing/unsafe roots disable source only.

## Data Flow

1. Rust verifies saved data and produces all meaning-bearing presentation:
   entity/member labels, search text, handler/call-owner bridges, member callable/
   property links, groups/membership, lexical tree/caveats, edge classification,
   arrows and class adjacency. Receiver groups reflect source syntax/lexical scope,
   not runtime ownership. API group titles use the producer's validated enclosing
   class/function chain, with receiver/file provenance secondary.
2. Node captures the immutable document after report/receipt/hash checks. The
    browser validates it and registers supplied presentation against exact bundle
   objects. Missing contracts fail; the UI does not humanize missing labels, guess
   lexical parents, resolve handlers/property types, classify relationships or
   invent router groups. Lexical containment, source relationship basis and
   interpreted naming are separate, not runtime proofs.
3. The browser owns interaction: Classes/API categories, source tree, scope,
   filtering/intersection with supplied membership, pagination, history, bounded
   graph traversal/layout and rendering. Functions/methods remain in the tree;
   module links open exact file scope. Member/Handler links use producer IDs.
4. The **Interpretation details** button opens a separate in-app page containing
   issues, saved coverage, draft warnings/uncertainties, provenance, batch statuses
   and entity/group annotation audits (including rationale and evidence IDs).
   Lists are independently paginated at 30 rows; nested references are disclosed
   on demand and paginated too. Nothing is silently truncated. Raw provider error
   bodies are never displayed. Back restores the explorer's selection, filters,
   pagination and disclosure state, and returns focus to the button. Opening the
   page closes source/diagrams under the same navigation rules as other selections;
   Back can restore a generated diagram, not edited draft text or source context.
   Snapshots without interpretation still expose Issues and an explicit empty state.
   No agent/source requests or browser-storage writes accompany this navigation.
5. Optional interpretation can rename/describe
   existing entities/groups only; it adds no classes, graph membership, relationships
   or runtime architecture inference. Diagram text edits are separate unverified
   in-memory drafts, not persisted interpretation edits.

The explorer uses the full window width with small outer gutters. Entity categories,
filters and results sit on the left; the source tree sits on the right of the main
detail view. Independent Hide/Show controls stay on their respective edges. Hiding
a sidebar releases its width without changing selection, filters, tree expansion,
pagination, source context or the current diagram. Sidebar visibility stays in
memory across navigation (including Interpretation details/Back) and resets when
opening another snapshot; it is not saved to browser storage. On narrow windows
the panels stack above/below the detail view and remain independently hideable.

The first class is selected, otherwise the first API; with neither, Folder overview
opens. Nothing renders automatically. API groups intersect the complete filtered
list before 10-group/30-route paging; collapsed groups retain their supplied
title and matching endpoint count. Provenance, path, scope, description and routes
appear inside the expanded body. The Collapse all / Expand all toggle applies to
all matching groups across pages, preserving groups excluded by active filters.
Collapse removes child DOM and Back restores state.
Source fragments distinguish `""` (empty), `"/"` (slash), and null (unknown,
dynamic or unsupported). Prefixes/outer mounts are not deployed URLs. Names and
receiver spellings do not establish business roles or runtime objects.

Class mode shows direct members only. Inheritance/Relationships show supported
direct supplied neighbors, not transitive runtime ownership. Folder mode shows
containers/counts or exact-file declarations, not architecture. Known-base members
remain grouped by declaring class, without MRO flattening/override merging.
Property-related observations are exact supplied links, not resolved property types.
Collapsed direct-member rows preview at most three producer-labelled observations,
including exact related-class navigation or explicit unresolved-boundary labels.
The count includes every supplied link; **Show all** opens the full paginated
evidence and focuses the disclosure summary. Target buttons are outside that toggle.
Saved signatures, including `UNKNOWN`, are not replaced with inferred types. Both
declared-type evidence and class-callee evidence retain their supplied captions;
multiple targets are not reconciled into a guessed best type or union. No linked
evidence is not a claim of no type. Previews share document-scoped mechanical lookup
indexes and map only the first three links while closed; source actions stay explicit.
This works with existing v1/v2/v3 documents without regeneration or a schema change.
V2/v3 relationship views use the effective inventory: legacy `bundle.relationships`
plus outer `relationshipObservations`. The frozen embedded bundle is never extended
or mutated, and `bundle.coverage.relationships` remains the legacy count. Static
parameter, return, attribute, base and type-argument observations use supplied
dependency arrows; stored parameters use supplied association arrows. Captions and
unresolved boundaries are producer labels, not browser interpretations. Resolved
targets must be existing class IDs with matching `targetSymbol`; missing targets
stay nonclickable even when an unrelated class has a matching display name.
Expression, target symbol, unresolved reason and source citations remain visible
in relationship metadata. The browser does not parse annotations, resolve imports,
derive class IDs or add missing entities. No observation is inferred when the
producer inventory is empty. Source citations trigger reads only on explicit action.
V3 additionally accepts `class_callee` only with a real known class target and null
unresolved reason, using the supplied **static class-callee reference** caption and
dependency arrow. There are no presumed-class unresolved rows. Optional
`memberName` links an existing matching field through producer-supplied assignment
shape evidence, not inferred type; unannotated fields remain `UNKNOWN`.

V4 adds the closed top-level `propertyTypeEvidence` array and
`presentation.properties`. Evidence is one row per Python class/property name,
ordered by owner ID/name. Each row has exactly `entityId`, nullable `memberIndex`,
`memberName`, `declarations` and `candidateRelationshipIds`. Each declaration has
`annotationFactId`, raw saved `expression`, producer `status` (`saved_shape` or
`opaque_or_clipped`) and `sources`. Annotation-only properties have a null member
index and appear in a separate paginated **Additional declared properties** section;
the embedded member/entity inventory is never extended.

Each property presentation has exactly `evidenceIndex`, `entityId`, `memberIndex`,
`memberName`, `label`, `typeLabel`, `basis`, `explanation` and `candidateLabel`.
The UI renders these supplied fields, saved declarations and explicit citation
buttons separately from **Assignment class-callee candidates** class buttons.
Declared primitive annotations need no related class target. Multiple saved
declarations and candidates remain distinct; no best type, union, instance type or
runtime guarantee is inferred. The saved signature remains available in the property
disclosure even when its `UNKNOWN` differs from the producer label. Unique field
member labels also drive the existing graph; no fields are added to member
presentation. JavaScript/TypeScript v4 documents have empty property arrays and
retain generic typed member display. V1-v3 keep their existing property previews and
reject the new root/presentation fields.

The TypeScript reader, Node capture gate and source-capability gate share portable
property consistency checks, not saved-fact grounding or annotation classification.
They check closed keys, exhaustive presentation indices/field mappings, owner/index
identity, producer label consistency, exact member-linked candidate IDs, safe
citations and global citation consistency. All declaration citations must use the
owner's file. The closed clipping-status policy is checked using UTF-8 byte length
and the producer's `<`, `>`, `...` markers, not annotation syntax or type inference.
Limits are 65,536 property rows and declarations combined, 32 sources per declaration, 65,536 candidates per property,
4,096 UTF-8 bytes per saved expression/annotation fact ID, with the existing
1,000,000 aggregate-entry and 32 MiB document bounds. Rust alone re-grounds saved
facts. Property UI lookups use installed bundle/member identity, never names.

The **Property type evidence for LABEL** region stays separate from the generic
**Related evidence for LABEL** preview. The latter mechanically excludes supplied
candidate IDs in v4 while retaining other links and unresolved boundaries. Expanded
property details retain every linked relationship, including class-callee proofs,
with 30-row paging and explicit source buttons. Type evidence remains visible when
the generic disclosure is closed.

The producer requires known local/imported simple/dotted call heads and unique
direct class/method ownership. Method-body lookup skips class namespace and honors
recorded whole-scope local shadowing, including later writes. Conservative body
anchors separate class headers; headers/defaults/decorators, unsupported nesting,
ambiguity, opaque/clipped/dynamic/unknown calls abstain while raw calls remain.
Optional member proof requires the strict receiver/signature, exact direct
`self.field` RHS, ranges and scope; same-line competing bindings or no exact
multiline match suppress the member link. Saved facts lack columns and may be
deduplicated, so this never establishes unique AST occurrences or instance types.
The browser validates/uses supplied records, never re-derives that proof.
Observed-call groups retain source sites (30-row paging), not execution order;
callable/API diagrams show at most 40 observed call boundaries.

Selections invalidate/close diagrams; Show diagram lazy-loads Mermaid. Generated
known-class navigation uses exact ID bindings and accessible class-button fallbacks,
never label lookup. Edited source loses bindings when different from generated
source; Reset restores them. Back retains at most 60 in-memory locations and reveal
state, not source, draft text or camera. Reload/new document clears it.

The camera changes only owned SVG viewBox: 25%–800% relative to Fit, drag/touch pan,
buttons or focused arrows/+/-/Home keys. No wheel/pinch zoom. Selection/code/Close
resets it. Source/model data cannot install Mermaid callbacks or links.

### Saved interpretation coverage

All three outer view-model versions accept version-dispatched
`ideomancer.interpretation-batches.v1` and older single manifests. Batch metadata
separates source `sourceComplete`, available-target processing `coverage.complete`
(entity/group and batch totals/statuses), and actual annotation counts. Successful
empty overlays count as processed, not annotated. A fully processed inventory may
still have partial source; unsuccessful targets retain baseline presentation.
Pending/running/failed/indeterminate/blocked counts are saved checkpoint data, not
live jobs. Older single manifests report batch coverage unavailable, not inferred.

Only the explicit CLI resumes work: pending batches need no `--retry`; failed or
uncertain work needs remote-outcome reconciliation and explicit `--retry`. The UI
does not dispatch agents, parse source or infer missing meaning. See
[current batching](../docs/interpretation-batching.md).

Old single/batched v1/v2 runs pin and reground their old baseline without changing
SHAs, packets, requests or drafts. Resume requires the unchanged old input tree:
publishing the new derived slot changes its full-tree fingerprint even though old
files are preserved. A new v3 draft requires a new explicit interpretation run;
the protocol/envelopes are unchanged and the viewer never rebases old drafts.

Lazy rows/diagrams and explicit source-context reads are **not lazy extraction**.
[File-incremental and on-demand producer extraction](../docs/lazy-extraction.md)
is a **future, not implemented proposal** for explicit scoped jobs and new immutable
revisions. Default exploration stays saved-only; browsing must not authorize parsing
or semantic inference. Missing/in-progress proof is not evidence of absence.

## Edge Cases

### Reader And Renderer Boundaries

- Outer document maximum **32 MiB**, unchanged embedded legacy bundle **16 MiB**.
  Fatal UTF-8, string-aware preparse depth 64, exact properties/enums, safe integer/
  path/range validation, unique IDs, exhaustive presentation, valid references,
  exact coverage and one million aggregate container entries are enforced. Overflow
  fails rather than dropping inventory. Browser text rejects unpaired surrogates;
  JSON Schema alone does not express all cross-record or serialized-byte checks.
- V2/v3 have at most **65,536 combined relationship observations**, with **1 to 32** unique,
  consistent old-format source citations per observation. IDs are unique across
  both inventories. Each `pyref_` ID binds SHA-256 of the canonical row excluding
  `id`; the async byte parser verifies these digests before registration. Expression
  and target symbol are nonempty and at most 4096 UTF-8 bytes; optional member names
  are at most 4096 bytes. Resolved targets require a null reason; boundaries require
  a known unresolved reason. Presentation and class adjacency must exhaust the
  effective inventory. These remain static observations, not runtime ownership or
  business-composition proof. The existing one-hop rendering limits still apply.
- Producer derivation retains 32 MiB saved-string/input and 200,000 combined input
  record backstops. V3 runs frozen v2 plus a separate class-callee pass, each capped
  at 8,000,000 visits (16,000,000 total), sharing the 65,536-row and 32 MiB row-output
  limits. This is separate from the outer 32 MiB document cap; no truncation is allowed.
- Raw legacy explorer bundles are rejected; use `explore SAVEDDIR --export` and
  import its `viewModel`. Manual file-picker/drop imports stay memory-only and have
  no managed source authority. Embedded bundle per-kind arrays/total members remain
  capped at 100,000; class diagram inventory at 128, with 44 references each.
- Class neighbor views retain selected class within 64 known classes, boxes at
  8 fields/12 methods and labels at 120 code points. Unknowns are unbound boundaries.
  Exact-file views refuse >64 classes, folder views >100 containers; known-base
  walks warn/stop at 64 ancestors/256 edges. Tree paging is 60 visible rows; paths
  beyond 32 segments and excess folders beyond 65,536 collapse/flatten with warnings,
  retaining exact files. These are bounds, not permission to infer missing meaning.
- Imported diagram source is inert text. Unsupported grammar does not block
  navigation. Reveal validates before lazy import: local class/flowchart subset,
  max 128,000 code units, 2,000 lines, 100 nodes, 200 edges. No frontmatter/init,
  author config, raw HTML, styles, links, callbacks, external assets or arbitrary
  diagram types. These work limits are not hard CPU/RSS guarantees.
- Application-owned strict Mermaid disables automatic rendering/HTML labels.
  Global rendering is serialized across component lifetimes; owned staging is
  removed in finally and request validity checked before SVG placement. No
  `bindFunctions` callbacks are retained. DOMPurify 3.4.17 is direct-pinned; placed
  SVG loses styles/scripts, foreign objects, images, links, animations and hrefs;
  URL references must target internal SVG IDs. Viewer-owned CSS supplies styling.
  This trades upstream theme fidelity for a narrower renderer boundary.

Source facts/receipts detect consistency, not authenticity against a writer who
can rehash. Browser import does not establish live freshness. Full diagnostic
messages stay outside the bundle; redacted notices/codes/paths and incomplete
status remain. Metadata still reveals identifiers, paths, routes and call shapes.

### Source read boundaries

Only explicit source buttons request bytes; disclosure/selection alone does not.
Each request verifies the entire file hash. Hash verified means matching at read
time, not continuing freshness. Context paging/Retry rereads/rechecks. Changed
files require restored bytes or new extraction/saved input, not a viewer restart
on unchanged data. There is no live watch, background refresh or source fallback.

- Files max 1 MiB, response max 128 KiB/100 lines, four reads in flight (429 when
  busy). Windows extend up to eight lines before/after within the cap; truncation
  is explicit. Client timeout is 15 seconds.
- Fatal UTF-8 only; Python non-UTF-8 cookies in first two lines reject source view
  even when bytes decode. CRLF/CR/LF work; JS/TS additionally splits U+2028/U+2029,
  Python keeps them within a line. Invalid/changed/missing/oversized/unsupported
  files return no fallback bytes.
- Allowlisted paths/hashes, no symlinks, root/parent/file identity checks before/
  after reading. Portable Node is **not an `openat` sandbox**: parent renames can
  race checks, so mandatory raw-byte hashing is the disclosure guard. This is not
  a hostile same-account process sandbox or authenticity guarantee.
- Closing/replacing source, entity/scope/category changes, Back and new documents
  discard it and cancel pending work. Late responses cannot repopulate the panel;
  Back never restores it. No browser source cache/storage is used.

### Session security, CSP And Hosting

The printed URL is a **secret capability**. The client removes its token fragment
and sends Bearer auth only to same-origin document/source endpoints. Only the
ephemeral token stays in tab `history.state` for reload, never bulk JSON/source;
no localStorage/sessionStorage. Manual import clears managed authority, even for
identical content. Authority binds token/origin/exact managed bundle object.
Stopping the process ends capability access; loaded data can remain visible.

Host/Origin checks, disabled CORS and canonical private routes apply. Vite serves
only the viewer root, never catalog/source directories, and editor-launch routes
are blocked. No uploads, remote rendering, analytics, CDN or remote fonts. Dev/
preview bind 127.0.0.1; dev HMR is disabled. Do not expose private snapshots on a
shared host or extend the filesystem allowlist to the source root.

**Privacy:** raw source is sent to the local browser on request and may contain
secrets. It is transient read/display data, not written to bundles, exports, server
artifacts or browser storage. `no-store` is not zero retention in browser/OS memory,
caches or swap. Keep tabs, outputs and capability URLs private.

Production meta CSP uses self scripts/connect/images/fonts, no objects/base/forms,
no unsafe-eval; inline styles permit Mermaid's staging/layout DOM writes. Preview
adds `frame-ancestors 'none'` and `X-Frame-Options: DENY` response headers, which
deployments must retain (meta CSP cannot enforce frame ancestors). Security
validation belongs to the production app plus managed-session integration, not
merely dev rendering. Build output includes `NOTICE.md`, `LICENSE.upstream` and
collected `THIRD_PARTY_LICENSES.txt`; missing upstream root licenses are warned
about with metadata/source URLs retained for distribution review.

## Example usage

With an existing current binary, Node 24+ and viewer dependencies:

```sh
ideomancer extract /path/to/app
ideomancer explore .ideomancer/extractions/APP
ideomancer explore .ideomancer/extractions/APP --source-root /absolute/path/to/matching-checkout
ideomancer explore .ideomancer/extractions/APP --no-source
```

Use the actual reported saved path. One-time dependency setup downloads packages,
not snapshots, and **replaces `viewer/node_modules`**; check for user work first:

```sh
npm --prefix viewer ci --ignore-scripts --registry=https://registry.npmjs.org
```

Advanced checkout build/launch: `npm --prefix viewer run explore -- INPUT`.
For manual import, use `ideomancer explore SAVEDDIR --export`, then
`npm --prefix viewer run dev` and choose/drop the reported view-model file, not raw
legacy `bundle.json`. Valid incomplete export intentionally exits 1; do not gate
manual startup with `&&`. Manual data disappears on reload and cannot read source.
Production build/preview is `npm --prefix viewer run build` then
`npm --prefix viewer run preview`; follow validation storage guidance first.

## Validation Ownership

For IDE-0007, see the [synthetic example and check plan](../docs/pipeline-contract.md#check-plan-not-a-validation-receipt).
Check v3-only resolved rows, caption/dependency rendering, exact existing-field
links with `UNKNOWN` unchanged, abstention/raw-call preservation, and v1/v2 portable,
canonical and unchanged-tree interpretation compatibility. This documentation
records the contract while implementation is under development, not test results.
Saved-evidence export needs no new extractor, re-extraction, runtime or AI.

Main owns core/server/browser/end-to-end validation. These usage instructions are
not a new PASS receipt. Documentation work runs no tests/builds/installations or
cleanup. Do not reinstall user dependencies, terminate existing servers or
provision browsers merely to validate docs.

For separately authorized validation, use existing dependencies and verified
disk-backed unique owned directories under
`${XDG_CACHE_HOME:-$HOME/.cache}/agent-test-runs`, not `/tmp`. Check space and
establish cleanup before running. Configure `TMPDIR`, `VIEWER_CACHE_DIR`,
`VIEWER_DIST_DIR`, `VIEWER_TEST_OUTPUT`, `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1` and
an explicit existing `VIEWER_CHROMIUM_PATH`. Vitest uses at most two workers;
Playwright/preview inherit these locations. No default traces/screenshots/videos
or browser provisioning is intended. Never use implicit `npx` installs or
`playwright install`. Use the project [development workflow](../docs/development-workflow.md)
for authorized gates and cleanup ownership; browser checks do not prove hard
resource guarantees, exhaustive security or arbitrary browser/version compatibility.

## Related files

- [Explorer guide](../docs/explorer.md), [pipeline contract](../docs/pipeline-contract.md).
- `explore.js`, `session-server.js`, `source-server.js`: launcher, whole-document
  session route and guarded source reads.
- `src/view-model.ts`, `src/view-registry.ts`, `src/model.ts`: outer document,
  supplied presentation access and unchanged embedded bundle validation.
- `src/property-types.js` / `.d.ts`, `src/property-type-view.ts`,
  `src/PropertyTypeEvidence.svelte`: shared portable property checks, exact-identity
  lookups and separately rendered saved declarations/assignment candidates.
- `src/session.ts`, `src/source-context.ts`, `src/SourcePanel.svelte`: capability,
  range validation and cancellable source display.
- `src/App.svelte`, `src/navigation.ts`, `src/endpoint-groups.ts`,
  `src/presentation.ts`, `src/observations.ts`: interaction with producer records.
- `src/class-view.ts`, `src/diagram.ts`, `src/node-navigation.ts`,
  `src/upstream/DiagramCanvas.svelte`: mechanical bounded traversal and safe rendering.
- `../src/view_model/`, `../src/interpretation/`: authoritative producer/protocol.
- `vite.config.js`, `index.html`, [NOTICE.md](NOTICE.md): hosting/CSP and attribution.
