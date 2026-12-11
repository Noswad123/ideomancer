# Evidence to architecture: team presentation

Everything specific to this public, independently synthetic walkthrough lives here:
the OrderDesk Python application, explanatory pages, packaged source/evidence,
syntax illustration, offline interpretation fixture and regeneration tooling.
The guide embeds the **actual Explorer**, not a copied interface.

## Open the presentation

With Node 24+ and this checkout's existing trusted viewer dependencies:

```sh
npm --prefix viewer run dev
```

Open the printed local URL with `/presentation` appended (normally
`http://127.0.0.1:5173/presentation`). An existing Explorer also has a
**Presentation** link that opens the guide in a separate tab. No Python app,
Rust executable, provider, extraction or private catalog is needed to present the
checked-in assets. This command starts only Ideomancer's UI, not OrderDesk.

The static build supports the same route. Production assets are bounded and
manifest-selected; Vite is not granted access to the application or repository
directories. This checkout's existing dependency/CSP/renderer-notice boundaries
remain in effect. Do not add a private snapshot to `assets.json`.

## Story and presenter flow

1. **What Ideomancer is:** source-grounded exploration and architecture assessment;
   human judgment, not an automated architecture verdict.
2. **Meet OrderDesk:** understand an order-processing example and ask where a fraud
   check would fit before adding it.
3. **Extract:** explain static observation and the saved snapshot.
4. **AST:** inspect a real, pruned CPython syntax illustration beside packaged
   source. It is not native Ruff AST export or runtime evidence.
5. **Raw output:** inspect actual facts, the separately identified portable catalog
   projection, and the producer's real v4 model.
6. **Interpret:** inspect a delivered protocol packet and composed naming draft.
   The bundled example is **locally curated, deterministic and offline**, not an
   AI result. `providerInvoked: false` is explicit. A separately authorized live AI
   invocation may use the same protocol; presentation navigation never dispatches it.
7. **Explore:** explicitly choose the extracted or curated snapshot and investigate
   it with the real Explorer. Selection/filter/diagram state survives chapter
   navigation; explicitly replacing the snapshot resets its navigation.
8. **Future workbench:** discuss proposed feature design, visual/WYSIWYG changes,
   integration between systems and timestamp/trace overlays. These are clearly
   labelled concepts, not implemented controls or AST-derived runtime data.
9. **Live codebase handoff:** finish with **Open configured local snapshot** to load
   the locally configured saved snapshot in a separate normal Explorer tab. Keep
   its configuration, source and secret capability URL out of this folder and the
   public assets. The synthetic presentation works without it.

The file tree is the navigation story; Folder is not advertised as a separate main
presentation view. Existing Explorer behavior is otherwise preserved.

Every chapter title has two short sentences with an explicit line break between
them. Each sentence occupies its own line on presentation-width screens and may
wrap naturally on narrow screens rather than causing horizontal overflow.

Use chapter buttons or Previous/Next. Left/Right advances only when the narrative
heading/content has focus, never while editing/navigating the Explorer. Artifacts
are grouped by chapter in the selector. JSON has one formatted, bounded structural
preview rather than duplicate raw and formatted outputs; source stays readable as
escaped text. Complete downloads remain available. Packaged public source appears
in the Evidence desk; Explorer's **View source** remains a managed-session capability
and is not silently granted to portable demo files.

## Configured local handoff

The local presentation server reads repository-local
`.ideomancer/presentation-handoff.json` as an ignored, operator-owned configuration.
Configure the saved portable file there using the server's configuration contract,
then restart the presentation server. Actual absolute paths belong only in that
local file, never tracked source, assets, examples or browser inputs. A configured
portable file provides source context only through an explicit server grant.
Static hosting without these local routes can still show the full public guide.

The configuration has only these fields (placeholder paths shown):

```json
{
  "snapshot": "/absolute/path/to/saved/model.json",
  "sourceRoot": "/absolute/path/to/analyzed/source"
}
```

`snapshot` must name an existing portable v1–v4 view-model JSON file, not a catalog
directory. `sourceRoot` is optional: omit it for snapshot-only exploration. When
provided, the existing managed reader still allows only indexed, hash-matching
source files on explicit source actions. Paths/configuration must be outside every
served filesystem root; symlink paths are rejected. An absolute server-only
`IDEOMANCER_PRESENTATION_CONFIG` may select a different private config file. Never
use a `VITE_*` variable, public manifest, URL parameter or browser form for paths.

This shortcut is available from the local Vite dev/preview presentation server.
It is intentionally unavailable inside an already managed Explorer server, so
independent source capabilities are not mixed. Start with
`npm --prefix viewer run dev` and open `/presentation`; restart that server after
configuration changes.

No handoff status or private snapshot request occurs on mount, reload or chapter
navigation. The final button synchronously opens a generic loading tab and detaches
its opener. If popups are blocked, allow them for the local page and click again;
no handoff request is made in that case. The button stays disabled while pending.
A fixed 30-second total deadline covers status, open and all response-body reads;
expiry aborts the request, closes the loading tab and re-enables the button.
Closing the loading tab cancels the pending request without opening another tab;
destroying the presentation also aborts and closes any pending placeholder.

The click fetches same-origin `GET /__presentation/handoff/status` and requires
`{available: true, nonce: <64 hexadecimal characters>}` before submitting
`POST /__presentation/handoff/open` with `X-Ideomancer-Presentation-Nonce`, JSON
content type and body `{}`. Both requests omit credentials, reject redirects and
disable caching. Responses require JSON objects and are bounded to 4 KiB each.
The only accepted open response is `{url: <loopback session URL>}`: HTTP,
`127.0.0.1`, the current viewer port, root pathname, no query or credentials, and
exactly one session fragment containing 64 lowercase hexadecimal characters.
That secret is used only to replace the placeholder's location, not displayed or
stored by the parent presentation. The browser supplies Origin and fetch metadata;
the server owns Host/Origin/metadata protection and nonce validation.

Only an approved POST may capture the configured saved file, once per server
lifetime. This is not extraction, export, target execution or a provider call.
Missing configuration, malformed replies and network failures close the placeholder
and show a generic message, never a server diagnostic or private path. Check local
configuration/server state before retrying. An **Optional manual CLI fallback**
disclosure retains the separately authorized managed-session workflow; it is not
required for the configured one-click handoff.

The server captures one immutable snapshot per server lifetime and reuses its own
session on repeated clicks. Restart to load changed bytes or revoke that session.
Opening validates portable-document consistency; it does not run the Rust exporter,
reground a managed catalog, verify runtime behavior or update an old document version.
The nonce is browser CSRF protection, not authentication against local programs or
same-origin script compromise. This feature assumes a trusted workstation and UI.

## The runnable example

See [OrderDesk instructions](app/orderdesk_demo/README.md). It is a standard-library
Python 3.12 application with a loopback JSON API, inventory reservations, sandbox
payments, SQLite order/idempotency storage and failure compensation. No external
dependencies or payment/network services are required.

Human operator command, from `app/orderdesk_demo`:

```sh
python3.12 -B -m orderdesk --port 8765 --database ./orders.sqlite3
```

The application and operator-only test suite are authored and statically reviewed.
**They have not been run or imported by the authoring agent.** Static parsing and
Ideomancer extraction do not prove that the app starts or its runtime behavior is
correct. No application installation, test, startup or migration is performed by
the presentation tooling. The app is deliberately nonproduction; review its limits
before a live runtime demonstration.

## Assets and regeneration

`assets.json` is the exact public URL allowlist. `assets/` contains unchanged actual
native-extracted baseline/evidence and controller-composed interpreted output,
plus distinctly identified projection, syntax and provenance material. The original
absolute-root-containing catalog is not distributed. Baseline hashes still bind
that original capture; the portable projection is **not** a managed catalog or
replacement receipt.

See [tooling and normalization details](scripts/README.md). From the repository root,
using the current existing trusted binary:

```sh
python3.12 -B demo/presentation/scripts/assets.py --binary target/debug/ideomancer --validate
python3.12 -B demo/presentation/scripts/assets.py --binary target/debug/ideomancer --check
```

Only explicit `--write` replaces the nine reviewed generated assets. `--check`
regenerates in an automatically cleaned, disk-backed run and compares documented
normalized semantics across staging roots; it does not promise root-independent
original model bytes. The tooling never runs/imports OrderDesk or contacts a
provider. Controller protocol work uses the separate trusted offline fixture tool.

Do not hand-edit generated models, hashes or manifests to make them appear valid.
Source/tool changes require an explicit reviewed regeneration and validation.
