# Native Python Backend

## Overview

Native Python is an explicitly approved, experimental opt-in for practical static
facts, catalogs, classes, and workflows. Embedded Ruff parses captured source in
Rust; it does not export CPython AST objects, import modules, or execute target code.
The selected Python >=3.12 helper remains the default and its legacy data is unchanged.

This practical milestone authorizes public opt-in integration independently of
strict replacement. Exact CPython compatibility (G4) remains **OPEN and DEFERRED**
as a separate compatibility project. The normative private target's G5/G6 and
default-replacement gates are unchanged and are not claimed passed.

## API / Interfaces

- `discover ROOT --python-backend native` saves a catalog locally.
- `inspect ROOT --out RUN --python-backend native` prepares an exact-path run;
  its parent must exist and the output is no-clobber.
- `analyze ROOT --extract-only --python-backend native [--focus SYMBOL] [--no-render]`
  prepares evidence without an agent or renderer. Without `--extract-only`, analysis
  can contact the configured agent; `--no-render` alone only skips SVG rendering.
- `--python-backend helper` is the default. Existing `--python PATH` selection
  remains unchanged. Native ignores the unused Python path without validating it:
  no interpreter discovery, Python subprocess, helper fallback, or tool download.
- Rust: `ideomancer_core::engine::v1::Toolchain::NativePython {}`.
  Wire form: `{"language":"python_native"}`; unknown fields, including `python`,
  are rejected. The language remains Python, not a new catalog language.

Native evidence uses `ideomancer.evidence.v2`, extractor
`python-native-ruff-experimental-1`, and a `language` metadata object:

| Field | Value |
| --- | --- |
| `name` | `python` |
| `parser` | `ruff` |
| `parserVersion` | `0.12.0` |
| `parserSha256` | Private pipeline fingerprint, not merely an upstream parser hash |
| `runtime` | `native` |
| `runtimeVersion` | Ideomancer package version |
| `scanPolicy` | `python-scope-2-nofollow` |

`pythonVersion` is omitted; the CPython reference is not a fabricated runtime version.

## Data Flow

1. Capture selected Python source using the existing Unix no-follow scanner and
   fixed scope/exclusions; prefer `ROOT/src` when present, otherwise `ROOT`.
2. Parse captured bytes with the embedded Ruff pipeline and lower admitted ASTs to
   generic facts. No application dependencies or configuration are executed.
3. Publish evidence with a distinct snapshot binding pipeline metadata/fingerprint,
   bridge and analysis source fingerprints, package context, and captured file hashes.
4. Save backend selection in catalogs/workflows. Workflow `diagram` inherits the
   catalog backend and checks a live rescan before model dispatch. First acceptance
   rescans native runs with native, never the helper.
5. Saved catalog browsing, local views, and source-only diagrams need neither Python
   nor a rescan. Optional SVG rendering and agent/provider access are separate tools.

## Edge Cases

- `complete` means the scan completed and every selected file yielded accepted
  facts, not exact CPython compatibility or complete application understanding.
- Published native evidence includes global warning `python_native_experimental`.
- Per-file rejections emit `python_native_file_status`, retain only the affected
  module/hash baseline, and allow siblings to continue. Inspect status diagnostics
  and completeness before relying on a catalog; incomplete evidence blocks agents.
- Terminal capacity, invariant, or cancellation errors publish no successful partial
  evidence. Existing bounds and cooperative cancellation are not hard timeout/RSS
  guarantees; full resource proof remains pending.
- Native and helper identities are distinct. Rediscovery can replace the current
  catalog and remove stale views; it does not upgrade legacy helper evidence in place.

## Example usage

Use a binary built from this checkout, not an older installed binary. Rebuild with
the normal Cargo development workflow in [development-workflow.md](development-workflow.md)
when needed; no new parser or Python installation is required for native extraction.
For a normal debug build, invoke `./target/debug/ideomancer` from the checkout:
```sh
./target/debug/ideomancer discover examples/python-worker --python-backend native
./target/debug/ideomancer catalog .ideomancer/catalogs/python-worker --kind class
./target/debug/ideomancer diagram .ideomancer/catalogs/python-worker --kind class --no-render
./target/debug/ideomancer analyze examples/python-worker --extract-only --python-backend native --focus run_batch --no-render
```

For engine discovery, set the explicit backend on the normal request:
```rust,ignore
use ideomancer_core::engine::v1::{self, DiscoverRequest, Toolchain};
let report = v1::discover(&DiscoverRequest {
    source_root: "examples/python-worker".into(),
    output_container: ".ideomancer/catalogs".into(),
    toolchain: Toolchain::NativePython {},
})?;
```

## Related files
- [Python analysis](python-analysis.md), [engine API](engine-api.md), [discovery](discovery.md), [agent workflow](agent-workflow.md).
- `src/analysis/python_ruff/public_native.rs`: evidence bridge and snapshot identity.
- `src/analysis.rs`, `src/engine.rs`, `src/cli.rs`: metadata, API, and CLI selection.
- `src/discovery.rs`, `src/analyze.rs`, `src/workflow.rs`: saved backend and freshness.
