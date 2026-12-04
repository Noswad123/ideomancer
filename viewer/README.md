# Local Source Explorer

## Overview

A Svelte 5 app for the unchanged `ideomancer.explorer.v1` / `explorer-1` JSON export.
The normal launcher opens a saved catalog without manual export, file selection or
separate UI startup. Navigation and source details work without Mermaid. **Show diagram** loads a modified,
attributed renderer-component fork of Mermaid Live Editor, not the whole editor.
See [NOTICE.md](NOTICE.md) and [LICENSE.upstream](LICENSE.upstream).

## Example usage

From the checkout root, with Node **24+**, install dependencies once, then launch:

```sh
npm --prefix viewer ci --ignore-scripts --registry=https://registry.npmjs.org
npm --prefix viewer run explore -- .ideomancer/catalogs/PROJECT
```

Replace `PROJECT` with an existing saved catalog, not application source. Subsequent
sessions need only `run explore`. Dependencies are exact-pinned to the public registry;
there are no prepare/postinstall hooks. **`npm ci` replaces `viewer/node_modules`**:
check for user-owned data before setup; agents must not reinstall existing dependencies
for docs validation or kill an existing development server.

## API / Interfaces

`run explore -- CATALOG [--no-open] [--no-build] [--port UINT]` builds this trusted
checkout with `RUSTUP_AUTO_INSTALL=0 cargo build --locked --offline --jobs 2`, then
runs its saved-only `explorer` CLI. It uses the existing Rust toolchain/dependencies
without installation, source rescan, application execution, helper, agent or `mmdc`.
It accepts validated incomplete exit-1 data and opens the default browser via
macOS `open` or Linux `xdg-open`. It owns a new loopback server on an ephemeral port
and blocks in the foreground; Ctrl-C closes it gracefully.

- `--no-open` prints the session URL without opening it.
- `--no-build` selects prebuilt `target/debug/ideomancer` or an explicitly trusted
  `IDEOMANCER_EXPLORER_BIN` override. The default build ignores that override.
- `--port UINT` selects 0–65535; 0 (default) lets the OS choose a free port.

### Advanced: standalone JSON import

The existing CLI export and file picker/drop remain available. After generating
`CATALOG/views/explorer/bundle.json` with `ideomancer explorer CATALOG`, run
`npm --prefix viewer run dev` and open its printed loopback URL. Choose **Open
snapshot** (the explorer JSON picker) or drop one bundle. Manual imports and drafts
stay in memory and are forgotten on reload. Incomplete CLI export exits 1; do not
use `&&` to gate frontend startup if you want to inspect it.

For a production build/preview, from `viewer/` after setting the owned disk-backed
environment under [Validation Ownership](#validation-ownership):

```sh
npm run build
npm run preview
```

Use the printed URL; these advanced modes do not automatically open a browser.

## Data Flow

The launcher verifies/captures one immutable saved export in server memory; the
client fetches it from a fixed same-origin private API. It is not a live watch or
source scanner. Rerun the launcher to change catalogs or capture updated saved data.

Browse Classes, Callables, API handlers or Modules. Human-label and exact-symbol
search, natural alphabetic ordering and source-path filters affect the inventory,
with 30 rows per page. API primary labels preserve method and exact declared route,
including converters; the humanized handler and proven owner class or filename
are secondary. Static mount/prefix caveats stay in details, not diagram titles.
These are presentation changes: raw data, canonical catalogs, v1 schema and IDs
are unchanged; existing bundles need no re-export just for labels. Names do not establish
business-service roles. Read the selected source, members, relationships and call
observations before revealing a diagram. Source paths are plain text, not links.
The project heading/counts, **Partial snapshot** pill and collapsed **Issues** drawer
preserve incomplete/native-quota information without dominating navigation. Full
symbols, hashes and proof identities remain under **Source & technical details**.
Static observations never establish runtime wiring.

For classes, the first attached diagram is the default home group; the group
chooser exposes additional attachments. For callable/API selections, diagrams
show the selected root and at most 40 observed call-site boundaries. API calls
are mapped via shared source fact identity to callable entities. These diagrams
do not resolve targets, establish execution order, or claim a runtime call graph.
Module details have no synthesized diagram.

Only **Show diagram** imports the renderer. Selection changes, group changes,
draft edits and Close invalidate old rendering. Drafts are explicitly unverified,
limited to the safe grammar and cannot alter the imported facts or source bindings.
Use **Reset to generated source** to discard edits.

Revealed diagrams have **Zoom +**, **Zoom -**, a scale readout and **Fit diagram**.
Zoom ranges from 25% to 800% relative to Fit. Drag inside the viewport to pan
(including touch); outside it the page scrolls normally. Keyboard users can
activate the buttons with Enter/Space, or focus the viewport and use arrow keys
to pan, + / - to zoom and Home to fit. Selection, code changes and closing the
diagram discard its camera state. The camera changes only the owned SVG viewBox,
not diagram source, facts or Mermaid interaction bindings. Wheel/pinch zoom is
not implemented.

## Edge Cases

### Reader And Renderer Boundaries

- Maximum import: 16 MiB, fatal UTF-8 decoding, pre-parse string-aware nesting cap
  of 64, exact object fields/enums and integer bounds, bounded arrays/strings,
  duplicate identity/reference rejection, file/entity/call-owner/diagram reference
  checks and exact coverage counts. Maps are used for untrusted identities.
- Per-kind arrays and all members combined have a 100,000-item cap. There are at
  most 128 class diagrams with 44 class references each. Plain display text can
  use the aggregate byte budget; IDs, paths and root metadata remain narrowly bounded.
  Source ranges must be positive ordered integers and reference declared files.
- Imported diagram source is inert text, bounded by the 16 MiB reader limit and
  checked for valid text, not parsed as Mermaid during import. Its header, syntax
  and render budgets cannot block entity navigation. Unsupported or oversized
  diagrams remain available as data while all source details remain navigable.
- On Reveal and draft rendering, Mermaid is restricted to a local class/flowchart subset: declarations, bounded
  members, directions, notes, plain class dependencies/generalizations, and plain
  flowchart edges. No frontmatter, init/config directives, styles, links, callbacks,
  raw HTML, external assets or alternate diagram types. This is intentionally not
  an unrestricted Mermaid editor. Unsupported diagram source is refused before
  the lazy renderer import, with a clear error, rather than rejecting the bundle.
  Render caps: 128,000 code units, 2,000 lines, 100 declared nodes, 200 edges.
  These are work bounds, not hard CPU/memory guarantees.
- Application-owned strict Mermaid configuration disables automatic rendering and
  HTML labels. Global rendering is serialized across component lifetimes; owned
  staging is removed in finally, including error paths. A request validity check
  precedes visible SVG placement. No `bindFunctions` calls are retained.
- DOMPurify `3.4.17` is direct-pinned from the upstream lockfile. SVG styles,
  scripts, foreign objects, images, links, animation and hrefs are removed; URL
  references must target IDs inside the SVG. Viewer-owned CSS supplies presentation.
  This intentionally trades exact upstream theme fidelity for a narrower boundary.

The JSON format is an observation container, not an authenticity mechanism. File
hashes are syntax-validated, not verified against local source files. The browser
does not have or read those files. Validation does not prove source completeness.
JSON duplicate object keys follow `JSON.parse` last-key semantics; duplicate entity,
call, relationship, diagram and file identities are rejected after parsing.

### Session security, CSP And Hosting

The printed startup URL is a **secret local capability**; do not share it or logs
containing it. The client reads its random token from the URL fragment, clears the
address-bar fragment and fetches only `/__ideomancer/bundle` with
`Authorization: Bearer TOKEN`. Only the ephemeral capability stays in tab
`history.state` for page reload—not a JSON snapshot or bulk data. No localStorage
or sessionStorage is used. Explicit manual file choice clears the managed history
capability. Reload refetches while the launcher runs; the capability expires when
the process stops, though an already-loaded tab may still display data.

Host/Origin checks and disabled CORS constrain the private endpoint; no query/path
can select source files. Vite serves assets from the viewer root, **not the catalog
as a static folder**. This is not an authentication sandbox against same-account
processes. There are no automatic uploads, remote rendering, analytics, CDN or
remote fonts.

The production HTML has a restrictive meta CSP: self scripts, `connect-src 'self'`
for the private API (not `connect-src 'none'`), no
objects, base URLs or forms, and self-only images/fonts. Inline styles are permitted
because Mermaid performs DOM style writes during its staging/layout pass. No
`unsafe-eval` is permitted. Exercise this policy through the production browser
gate after changes; passing selected browser cases is not an exhaustive CSP audit.

Preview adds `frame-ancestors 'none'` as a response header and `X-Frame-Options:
DENY`. A deployment must preserve these headers; meta CSP cannot enforce frame
ancestors. Serve on loopback or a trusted static host, never expose private bundles
through a shared server. Dev and preview bind 127.0.0.1. Dev HMR is disabled to avoid
requiring websocket connections. Vite's filesystem allow-list is the viewer root.
Use the production build for renderer security/browser verification; the managed
Vite launcher/session also needs its own integration coverage.
Builds emit `NOTICE.md`, `LICENSE.upstream` and collected `THIRD_PARTY_LICENSES.txt`
alongside application assets. Missing upstream root license files are explicitly
warned about, with package metadata and source URLs retained for distribution review.

## Validation Ownership

Main owns server/core/browser/end-to-end integration validation, which remains
pending until reported. These usage instructions are not a final PASS receipt.
Use existing dependencies; do not remove user-owned `node_modules`, terminate an
existing server or run `npm ci` merely to validate documentation.

Unit tests use Vitest with at most two workers; browser tests use the built app
under preview, independently synthetic inline bundles and Playwright. The optional
actual Rust-exported synthetic bundle case uses `VIEWER_RUST_BUNDLE`.

Test temporary files and output must use an owned unique disk-backed directory
under `${XDG_CACHE_HOME:-$HOME/.cache}/agent-test-runs`, not `/tmp`. Establish a
cleanup trap for that exact directory, check space first, then export:

```sh
export TMPDIR="$OWNED_RUN/tmp"
export VIEWER_CACHE_DIR="$OWNED_RUN/vite-cache"
export VIEWER_DIST_DIR="$OWNED_RUN/dist"
export VIEWER_TEST_OUTPUT="$OWNED_RUN/browser-results"
export PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1
export VIEWER_CHROMIUM_PATH="/absolute/path/to/existing/chromium"
npm run check
npm test
npm run build
npm run test:browser
```

The owner must create the verified directories before these commands. Vitest
requires explicit `TMPDIR` and `VIEWER_CACHE_DIR`. Playwright configuration requires
explicit `TMPDIR` and output location; it writes no traces,
screenshots or videos by default and never provisions browsers. Its automatic
preview subprocess inherits these variables. Do not use `npx` with implicit installs
or `playwright install`. Chromium cache revision 1248 differs from Playwright
1.65.1's expected revision 1255. Browser validation worked with the
explicit executable path; this is not a general supported-pairing guarantee.

Browser cases cover lazy loading, actual SVG, selection teardown, navigation,
search/pagination, API call projection, draft/reset, invalid imports, plaintext
labels, desktop/mobile overflow, no snapshot persistence and external requests.
Added boundary cases require style/init directives and over-budget edge lists to
remain inert on import, preserve navigation, and fail Reveal without loading the
renderer or issuing external requests.
Unit cases cover schema/reference/count/encoding/depth failures, hostile diagram
syntax and bounded label encoding/projection. Browser rendering cannot establish a
hard resource guarantee or exhaustive SVG/security compatibility.

## Related files

- [Explorer guide](../docs/explorer.md) and [v1 bundle schema](../docs/explorer.schema.json).
- `explore.js`, `session-server.js`: trusted launcher and private snapshot endpoint.
- `src/session.ts`, `src/model.ts`: capability client and shared bundle validation.
- `src/App.svelte`, `src/presentation.ts`, `src/diagram.ts`: navigation, labels and lazy diagrams.
- `vite.config.js`, `index.html`: viewer-root hosting and CSP.
