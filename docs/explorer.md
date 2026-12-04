# Local Source Explorer

## Overview

Open a saved catalog from the trusted checkout with
`npm --prefix viewer run explore -- .ideomancer/catalogs/PROJECT`. After one-time
dependency setup, this handles the build, saved export, private server and browser;
no manual export, file picker or separate UI startup is needed. Browse classes,
callables, API handlers and modules; **Show diagram** lazily renders only the
selected diagram. This is a modified renderer-component fork of
Mermaid Live Editor at `a55881ce9261ee714bce1aeb47f2eb1d13e9ba6b`, not the full
editor or its cloud services. Existing catalog/source views and the native Python
opt-in remain separate and unchanged; this adds no G4 compatibility claim.

## API / Interfaces

`npm --prefix viewer run explore -- CATALOG [--no-open] [--no-build] [--port UINT]`
requires Node 24+ and existing viewer dependencies. By default it builds **this
trusted checkout** with `RUSTUP_AUTO_INSTALL=0 cargo build --locked --offline --jobs 2`
using the existing toolchain; no toolchain is installed. It then runs the saved-only
CLI export, validates/captures its output in memory and starts its own Vite server
on `127.0.0.1` with an ephemeral port. It opens the default browser using macOS
`open` or Linux `xdg-open` and stays in the foreground until Ctrl-C closes it.

- `--no-open`: print the local session URL without opening a browser.
- `--no-build`: use an already-built `target/debug/ideomancer`, or the explicitly
  trusted `IDEOMANCER_EXPLORER_BIN` override. The override is not used by default.
- `--port UINT`: choose 0–65535; 0 (default) asks the OS for a free port.

### Standalone export contract (advanced)

`ideomancer explorer CATALOG` reads only saved catalog/evidence. It performs no
live-source access, extraction, helper/agent dispatch or `mmdc` invocation. It writes:

- `CATALOG/views/explorer/bundle.json`: portable navigation data and embedded Mermaid.
- `CATALOG/views/explorer/receipt.json`: saved input/exporter identity and SHA-256 hashes.

Stdout is JSON with `schemaVersion: "ideomancer.explorer-export.v1"`,
`catalogDirectory`, `bundle`, `receipt`, `snapshotId`, `complete`, `reused` and
`warnings`. A valid incomplete saved catalog can still export: the report and
bundle retain `complete: false`, and the command returns exit 1, not false success.
Invalid storage or failed export is an error, not an incomplete success report.
Identical validated output is reused. Existing catalog views remain available;
the saved views index links to explorer data, not a running frontend server.

The [Draft 2020-12 schema](explorer.schema.json) describes **bundle.json**, not the
report or receipt. Its root is `schemaVersion: "ideomancer.explorer.v1"` and
`exporterVersion: "explorer-1"`, with project/snapshot/extractor identity,
`language` (`python` or `javascript-typescript`), completeness, warnings, files,
entities, calls, relationships, diagrams, diagnostics and coverage counts.

Entities have kind `class`, `callable`, `api` or `module`, source provenance,
nullable role/owner/catalog/API metadata, member details and diagram IDs.
Members have nullable `source`. Source records contain `factId`, `path`, positive
`line` and ordered `endLine`; even legacy module markers use line 1, not line 0.
Relationships retain source citations and a nullable target for unresolved boundaries.
Source IDs, paths and hashes refer to saved facts, not live availability or freshness.

## Data Flow

1. The CLI verifies saved receipts and grounds the catalog against saved evidence.
   The exporter includes all saved catalog classes and all saved callable/module
   declarations, not just a catalog page or public workflow candidates. It reuses
   the existing bounded class-group model and embeds each group's Mermaid text;
   it neither fetches `.mmd` files nor prerenders SVG.
2. The launcher captures one immutable bundle. The browser reads it from a fixed
   same-origin private API, not a catalog static folder. The project name/counts,
   compact **Partial snapshot** pill and collapsed **Issues** drawer summarize scope.
   Search human labels or exact symbols; natural alphabetic ordering, path filters
   and 30-row pagination do not truncate the inventory. Full symbols, hashes and
   proof IDs remain in collapsed **Source & technical details**. API titles show
   method plus the exact declared route (including converters); humanized handler
   and proven owner class or filename are secondary. Static mount/prefix caveats
   belong in details, not diagram titles. Labels do not change raw API data,
   canonical catalogs, IDs or the v1 wire/schema; no re-export is needed for labels.
3. Select a class for its home group, with other attached groups
   selectable. Callable/API diagrams show the root and at most 40 observed call
   shapes, with the shown/total count. They do not resolve callees or show runtime
    execution order. Modules have details but no synthesized diagram. Names do
    not establish business-service roles or runtime DI.
4. Only **Show diagram** lazily loads Mermaid. Selection/group changes and Close hide and
   invalidate old rendering. Optional source edits are explicitly unverified display
   drafts; they cannot alter imported facts, provenance or navigation.

## Edge Cases

- The aggregate JSON cap is 16 MiB; oversized export fails rather than silently
  dropping classes. Existing class-group/model bounds still apply. Browser import
  additionally requires fatal UTF-8 decoding, nesting at most 64, exact object
  fields, bounded text/arrays, unique identities, valid references and exact counts.
  See the schema for per-field bounds and the [reader guide](../viewer/README.md)
  for aggregate limits. Schema validity alone is insufficient: cross-record
  references, `endLine >= line`, total members (100,000), coverage equality and
  serialized byte size require reader checks. Schema string lengths count Unicode
  code points; browser bounds use UTF-16 code units and reject unpaired surrogates.
- Structural import validation is separate from Reveal grammar/graph validation.
   One unsupported diagram does not block navigation. Show diagram accepts only the local
  class/flowchart subset, capped at 128,000 code units, 2,000 lines, 100 declared
  nodes and 200 edges. These are work bounds, not hard CPU/RSS guarantees.
- Author configuration, HTML, styles, links and callbacks are disallowed. The
  application owns strict Mermaid configuration and DOMPurify sanitizes placed SVG.
   No automatic uploads, sharing, analytics, CDN, remote fonts or remote rendering
   are provided. Rendering is not unrestricted Mermaid editing.
- Incomplete snapshots remain visibly incomplete. Warnings and diagnostic codes/
  paths are visible, but diagnostic messages are deliberately replaced with a
  fixed redaction notice to avoid exporting source literals. Full native per-file
  diagnostic/quota detail stays in the original saved evidence outside this bundle.
- Receipts/hashes detect integrity mismatches, not authenticity against someone who
  can rewrite and rehash. The browser does not verify files against live source or
  load the CLI receipt. Bundles still disclose identifiers, paths, route fragments
  and normalized call shapes; keep them private. Raw source/payload values are not
   an export feature. Never check private fixtures or generated evidence into source.

### Session privacy and lifecycle

The startup URL is a **secret local capability**: do not share it or publish logs
containing it. The client takes the random token from the URL fragment, clears the
fragment from the address bar and sends `Authorization: Bearer TOKEN` only to
`/__ideomancer/bundle` on the same origin. Only the ephemeral capability is retained
in the tab's `history.state` for reload; no JSON snapshot/bulk data, localStorage or
sessionStorage is persisted. Explicit manual file choice clears that managed
history capability. Reload can refetch while the launcher runs; stopping it ends
the capability, though data already loaded in a tab may remain visible.

The server checks Host/Origin, disables CORS and accepts no query/path-based source
access. Local assets come from the viewer root, never the catalog directory.
The viewer CSP permits `connect-src 'self'` for the private API, not remote data
services. This local capability is not an authentication sandbox against another
process running as the same account. No target application code is executed.
There is no live watch: rerun the launcher to change data sources or capture a new
saved snapshot. Existing servers are not reused or stopped.

## Example usage

From the checkout root, use Node **24+**. Install dependencies once (this replaces
`viewer/node_modules`; check for existing user-owned work before doing so):

```sh
npm --prefix viewer ci --ignore-scripts --registry=https://registry.npmjs.org
npm --prefix viewer run explore -- .ideomancer/catalogs/PROJECT
```

Replace `PROJECT` with an **existing saved catalog**, not an application source
directory. Subsequent sessions need only the second command. Missing offline Rust
dependencies/toolchain block the default build; nothing is installed implicitly.
The launcher accepts valid incomplete exit-1 export data, not arbitrary failures.
If browser opening fails, use its printed secret URL locally. Ctrl-C closes the
owned server gracefully. Public-registry installation downloads dependencies, not bundles.

### Advanced: standalone export and manual import

```sh
RUSTUP_AUTO_INSTALL=0 cargo build --locked --offline --jobs 2
./target/debug/ideomancer explorer .ideomancer/catalogs/PROJECT
npm --prefix viewer run dev
```

Open the printed loopback URL (normally `http://127.0.0.1:5173`), then use **Open
snapshot** (the explorer JSON picker) or drop the reported `bundle.json`. Manual
imports stay in memory and are forgotten on reload. Do not chain export/startup
with `&&` when inspecting an incomplete export: its exit 1 is intentional.

For a production build and local preview instead:

```sh
npm --prefix viewer run build
npm --prefix viewer run preview
```

Preview uses `http://127.0.0.1:4173`; use its printed URL. Neither fallback automatically
opens a browser or exposes an existing server. Keep servers on loopback; do not
override the host or serve private bundles from a shared directory. For check/test
commands, required owned disk-backed `TMPDIR` setup and validation ownership, follow
the [viewer README](../viewer/README.md#validation-ownership). Integration validation
remains main-owned and pending; these instructions are not a test receipt.

## Related files

- [Discovery and existing views](discovery.md); [schema](explorer.schema.json).
- `src/cli.rs`, `src/explorer.rs`: command/report, saved-only verification and publication.
- `src/explorer/model.rs`: authoritative Rust DTOs and saved-evidence projection.
- `src/render/class_uml.rs`: existing bounded grouped class model.
- `viewer/src/model.ts`, `viewer/src/diagram.ts`, `viewer/src/App.svelte`: browser
   interfaces/validation, Reveal grammar and selection lifecycle.
- `viewer/explore.js`, `viewer/session-server.js`, `viewer/src/session.ts`: launcher,
  private immutable snapshot endpoint and capability client.
- `viewer/src/presentation.ts`: display labels, exact-symbol search and natural sort.
- [Viewer README](../viewer/README.md), [NOTICE](../viewer/NOTICE.md),
  [full upstream MIT license](../viewer/LICENSE.upstream), and
  [third-party notices](third-party-notices.md#local-svelte-explorer).
