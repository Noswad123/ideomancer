# Presentation Evidence Tooling

This directory contains trusted presentation tooling, not target application code.
The tool reads the nine explicitly named `app/orderdesk_demo/orderdesk/*.py` files
as UTF-8 bytes. It never imports, installs, builds, tests, starts or executes them.
No live AI provider is used or authorized by these commands.

## Commands

Run from the repository root with an existing trusted CPython 3.12 and an existing
current Ideomancer binary. The tool never builds or downloads either dependency.

```sh
python3.12 -B demo/presentation/scripts/assets.py --binary target/debug/ideomancer --write
python3.12 -B demo/presentation/scripts/assets.py --validate
python3.12 -B demo/presentation/scripts/assets.py --binary target/debug/ideomancer --validate
python3.12 -B demo/presentation/scripts/assets.py --binary target/debug/ideomancer --check
python3.12 -B -m unittest discover -s demo/presentation/scripts -p 'test_*.py'
```

`--write` captures real native extraction and an actual controller composition
using the deterministic offline fixture. It verifies everything before replacing
only the nine reviewed filenames. Existing foreign/partial asset directories and
symlink paths fail closed. File replacement is atomic individually, not as a set;
provenance publishes last. An interrupted partial publication must be reviewed
before manual recovery, not automatically discarded.

`--validate` is the default. Without `--binary`, it reads only retained assets,
source and tool hashes, checks references, and reconstructs focus/AST data. It
does not replace the Rust portable contract validator. With `--binary`, it also
invokes the Rust portable-file reader on both exact retained model files.

`--check` first validates retained assets, captures a fresh run in a different
owned parent directory, requires equal portable catalog semantics, then compares
the explicitly normalized hashes. It does not modify retained assets. Running
`--write` followed by `--check` exercises different source-root parents. It does
not prove byte-for-byte reproducibility of original model/catalog artifacts.

Successful stdout is bounded JSON with `status`, `mode`, `providerInvoked`,
`assetCount`, and `cleanup`. Errors are nonzero, with sanitized JSON diagnostics;
raw engine reports, requests, state files and stderr are never published as assets.
Subprocess output is capped at 2 MiB stdout / 64 KiB stderr; controller execution
is at most four batches with a 30-second per-batch budget. Each tool invocation
has a 180-second outer timeout. Only owned process groups are terminated.

Scratch data uses a unique directory below
`${XDG_CACHE_HOME:-$HOME/.cache}/agent-test-runs`, with a 128 MiB free-space
preflight and RAM-filesystem rejection on Linux. This cache parent must already
exist; the tool does not create or modify shared cache ancestors. On macOS the cache must share
the disk-backed checkout's filesystem device; an alternate-device XDG override
is conservatively rejected. `TMPDIR` is set for all engine
children. The fixture wrapper invokes this interpreter with `-I -S`. Framework
teardown removes only the owned run after verified child-group shutdown. An
unverified shutdown retains that exact run and reports its path on stderr for
explicit reconciliation. Cleanup failures are errors, not successful checks.
Within `main`, scoped SIGTERM/SIGINT handlers raise a typed interruption, allowing
owned child shutdown and scratch cleanup to unwind. Catchable signals received
during launch or teardown are deferred, including a first signal during cleanup;
repeated signals cannot interrupt process-group verification or scratch removal.
Shutdown reaps an exited leader before escalation. If macOS reports a permission
error while signalling a dead group, cleanup proceeds only after a fresh probe
confirms that group no longer exists; a live or unprobeable group still blocks
scratch deletion.
Previous handlers are restored only after cleanup. Interrupted stdout has
`status: "interrupted"`, `signal`, `exitCode`, `providerInvoked: false` and a
sanitized detail; exit status is `128 + signal`, even if cleanup is also blocked.
A retained run/uncertain shutdown is reported on stderr, never as successful
cleanup. The signal scope requires invocation on Python's main thread.

The tests include real SIGTERM/SIGINT delivery to an owned synthetic Python
parent running a synthetic sleeping/protocol child, plus first/repeated signals
during scratch teardown. They check group shutdown before deletion, signal exit
status and handler restoration. They use the same disk-cache parent and set
`TMPDIR`; they never import or execute OrderDesk or invoke its tests/commands.
If synthetic shutdown fails, the fixture captures its causal traceback on bounded
stderr and surfaces that stderr before its scratch assertion. These diagnostics
contain only trusted fixture/tool paths, never application source or asset data.

Cooperative tool bounds are not a filesystem quota, hostile-process sandbox or
hard guarantee against OS termination. SIGKILL, power loss, and children that
deliberately escape their owned process group cannot be made cleanup-safe by
these catchable-signal handlers. Interrupted publication can leave a partial
asset set that fails validation; it is not a set-wide atomic transaction.

## Public Asset Contract

The UI serves these names at `/presentation-assets/NAME`; all artifact locations
and source citations inside public assets are relative. Do not copy raw extraction
stdout or managed directory trees to the public directory.

| Name | Origin and purpose |
| --- | --- |
| `baseline.json` | Unchanged actual generated `ideomancer.view-model.v4` / `view-model-4`, with null interpretation. |
| `interpreted.json` | Unchanged actual controller-composed portable v4; real draft protocol processing, deterministic curated fixture, not AI. |
| `evidence.json` | Unchanged actual native `ideomancer.evidence.v2`, including all warnings/diagnostics. |
| `catalog.portable.json` | `ideomancer.presentation-catalog.v1`: `{schemaVersion, origin, catalog}`. `catalog` retains every generated catalog field except `sourceRoot`. It is not a managed catalog. |
| `ast.json` | `ideomancer.presentation-ast.v1`: `{schemaVersion, parser, sourcePath, symbol, sourceSha256, scope, tree}`. CPython 3.12 `ast.parse` outline of `OrderService.place_order` (or first direct public method if renamed), with bounded `{kind, lineno?, end_lineno?, name?, children}` nodes. Literal values and operator/context nodes are omitted. Not a native AST export. |
| `interpretation-packet.json` | One unchanged actual v2 controller packet. Prefer a batch containing curated overrides; this is representative, not necessarily all delivered packets. |
| `interpretation-manifest.json` | Unchanged actual root `ideomancer.interpretation-batches.v1` aggregate, retaining every batch manifest. Equal to `interpreted.json`'s embedded interpretation manifest. |
| `focus.json` | `ideomancer.presentation-focus.v1`: `{schemaVersion, baselineSha256, entities, astFunction, assetBaseUrl}`. `entities` has `orderService`, `orderController`, `repository`, each `{entityId, symbol, source}`. IDs resolve uniquely by exact raw symbol only during generation, never by UI guessing. `astFunction` contains `{sourcePath, symbol}`. |
| `provenance.json` | `ideomancer.presentation-provenance.v1`: exact source/tool/artifact `{sha256, bytes}` maps, `providerInvoked: false`, fixture origin, original nondistributed catalog identity, representative packet scope, and separately named normalization policy/hashes. Not a managed receipt or authenticity attestation. |

No placeholder baseline or fake protocol/managed receipt is checked in. The
complete nine-file asset set exists only after a successful trusted capture.
All public JSON files must fit 2 MiB each / 8 MiB combined, matching the UI plugin.
Source selection is
the fixed nine-file package allowlist, capped at 256 KiB combined. Unknown package
files, including caches, fail closed instead of widening extraction scope.

## Integrity And Root Identity

Native extraction records a canonical absolute root in the original catalog.
The exact retained baseline still binds that original catalog SHA, even though
the absolute-root-containing original catalog is not distributed. The portable
catalog projection has its own independent artifact hash. It cannot be passed
off as the original `catalog.json`, and no receipts are rewritten or forged.

For path-independent comparison only, policy
`orderdesk-presentation-normalization-1` uses sorted-key compact ASCII JSON:

- Compare portable catalog projections exactly before permitting root-dependent
  baseline hash differences.
- For baseline model comparison, omit only `input.catalogSha256`.
- For interpreted model comparison, apply that input omission and replace the
  interpretation envelope with sorted flattened `entityOverrides`,
  `groupOverrides` and sorted unique `uncertainties` from actual draft batches.
- For aggregate manifest comparison, use the same flattened annotations. Plan,
  request, batch and baseline hashes are execution identities, not preserved
  semantic identities in this comparison.
- For representative packet and focus comparison, omit only `baselineSha256`.
- For other assets, compare their complete decoded JSON values canonically.
- Exclude provenance itself from normalized hashes; its exact artifact hashes
  and original catalog identity intentionally vary across root locations.

Source-relative names, package layout and the fixed staged `orderdesk_demo`
basename are preserved. Evidence/parser fingerprints are not waived. A producer,
source, fixture rule or tool change requires reviewed regeneration, not broader
normalization. Exact captured SHA values remain separate from normalized hashes.

## Interpretation And Privacy Boundaries

`offline_illustrative_agent.py` reads only the bounded controller request. It
uses exact delivered entity symbols and citations plus three fixed editorial
rules. It does not read app files, open a database, use a network client, call a
provider or infer architecture. The real controller validates/composes its
`agent-execution.v1` response. A successful fixture run proves protocol handling,
not semantic truth. Every description and uncertainty identifies the illustration.

Annotations change only existing entity naming/descriptions. Static bundles,
relationship/property evidence, memberships and proof bases remain unchanged.
`UNKNOWN` stays unknown; custom router syntax is not deployed HTTP proof.

Public checks reject known absolute filesystem prefixes, home/checkout paths,
`sourceRoot` keys, private-fixture identifiers and recognizable credential shapes.
HTTP routes such as `/orders` remain permitted. These are bounded synthetic-demo
guards, not a general secret detector or authenticity proof against an author who
can replace both assets and provenance. Rust portable validation establishes
consistency; managed source grounding happened during actual capture.

The repository source inventory owner must explicitly allowlist these scripts,
the nine app source paths and the nine generated JSON paths. Do not add a blanket
recursive `demo/` configuration/output exception.
