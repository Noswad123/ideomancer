# Native Python Backend

## Overview

Current workflow: **`extract SOURCE` → optional `interpret SAVED_INPUT` →
`explore INPUT`**. Native is selected only during extraction. Interpretation reads
frozen saved data, and exploration is saved-only (apart from explicitly requested,
hash-guarded source context). Neither silently rescans. See the
[breaking CLI migration](pipeline-contract.md#breaking-cli-migration).

Native Python is an explicitly approved, experimental opt-in for practical static
facts, catalogs, classes, and workflows. Embedded Ruff parses captured source in
Rust; it does not export CPython AST objects, import modules, or execute target code.
The selected Python >=3.12 helper remains the default and its legacy data is unchanged.

This practical milestone authorizes public opt-in integration independently of
strict replacement. Exact CPython compatibility (G4) remains **OPEN and DEFERRED**
as a separate compatibility project. The normative private target's G5/G6 and
default-replacement gates are unchanged and are not claimed passed.

## API / Interfaces

- `extract SOURCE --python-backend native [--out BASE]` saves static evidence,
  catalog and baseline `views/view-model-v4/model.json`, with no agent or renderer.
  The default output container is `.ideomancer/extractions` relative to invocation
  cwd; use the reported application-named `catalogDirectory` afterward.
- `explore SAVEDDIR --list`, `--kind class|api`, or `--entry ID --view services|network`
  verify saved evidence only. `--no-render` avoids the optional trusted SVG renderer.
- `interpret SAVED_INPUT --out RUN` is separate explicit provider authorization:
  exact run path, existing parent, no live extraction or Python process. The initial
  draft layer only labels/describes existing entities/groups, not new runtime
  classes, graph membership or inferred architecture.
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

The current outer view contract is `ideomancer.view-model.v4` / `view-model-4`;
the embedded `ideomancer.explorer.v1` / `explorer-1` stays frozen. V1–v3 portable
readers, canonical producers and managed slots remain preserved. This presentation
version does not change the native extractor or evidence identity.

## Data Flow

1. Capture selected Python source using the existing Unix no-follow scanner and
   fixed scope/exclusions; prefer `ROOT/src` when present, otherwise `ROOT`.
2. Parse captured bytes with the embedded Ruff pipeline and lower admitted ASTs to
   generic facts. No application dependencies or configuration are executed.
3. Publish evidence with a distinct snapshot binding pipeline metadata/fingerprint,
   bridge and analysis source fingerprints, package context, and captured file hashes.
4. Save backend identity in the catalog. New interpretation consumes this frozen
   evidence, not a backend-inherited live rescan. Legacy workflow first acceptance
   remains a separate utility and checks native runs with native, never the helper.
5. Saved catalog browsing, local views, and source-only diagrams need neither Python
    nor a rescan. Optional SVG rendering and agent/provider access are separate tools.

V3 layers a saved class-callee pass over frozen v2 relationship derivation. Supported
simple/dotted call heads must resolve to real known local/imported class targets
under unique direct method/class ownership. The ten-field `class_callee` observation
uses label **static class-callee reference** and a dependency arrow, not an inferred
instance type. Optional `memberName` records a strictly proven direct `self.field`
assignment shape, not a type upgrade: `UNKNOWN` is unchanged. Missing/ambiguous,
header/default/decorator, unsupported nested, opaque/clipped/dynamic proof abstains;
the raw calls remain. No new extractor, re-extraction, runtime or AI is required
when existing saved facts suffice. See the [full v3 proof rules, synthetic example,
check plan and limits](pipeline-contract.md#static-class-callee-references-v3).

V4 inherits the frozen v3 relationship inventory and adds `propertyTypeEvidence`
plus `presentation.properties`, derived only from saved class-body
`attribute_annotation` facts with exact unique class-only ownership proof. Primitive/
generic declarations need no class target. Declaration-only properties appear in
additional paginated UI, never as invented bundle fields. Unique existing-field
labels can show declared shapes in details/graph while bundle signatures remain
unchanged. Assignment class-callee candidates coexist separately and never infer
instance types; method-local/`self.field` annotations are not preserved or recovered,
and this slice adds no annotated-parameter/store propagation. Raw saved shapes,
opaque/clipped status and multiple declarations retain uncertainty. See the
[v4 architecture and synthetic cases](pipeline-contract.md#saved-property-type-evidence-v4).

The two relationship derivation passes each allow 8,000,000 visits (16,000,000 total); saved
input retains 32 MiB / 200,000 combined records, combined output 65,536 rows /
32 citations per row / 32 MiB, and the outer document 32 MiB. Overflow is fatal.
Property derivation separately allows 8M work units, 200K input records including
members / 32 MiB exact supplied strings, 65,536 properties plus declarations
combined, 32 citations/declaration, 32 MiB output and depth 64. Scan/copy charges
use fixed 64-byte blocks, with logarithmic ordered-key comparison charges; validation
and presentation are separately bounded. The 24M combined derivation allowances
are not a whole-pipeline, deadline or RSS bound. Managed production regrounds saved
facts; portable validation establishes consistency/global citation agreement only.
Interpretation protocols/envelopes and property override authority are unchanged
(naming only, no property overrides). Old v1–v3 runs retain their
baseline only on an unchanged input tree; publishing the new derived sibling slot
changes its full-tree fingerprint and never rebases an old draft.

## Edge Cases

### Practical parser reuse and resource policy

New public native extractions use `NativeLimits::practical()` and explicitly select
`python-native-practical-controls-2` (vendor schema 23). The IDE0001 native-omission
fix corrects practical construction ownership and finalization scratch accounting,
not the configured caps. The frozen private CPython-target
`python-native-target-312-v1-private-controls-5` / default profile remains separate;
its normative JSON and defaults are unchanged, and G4 remains OPEN and DEFERRED.

- Byte parsing avoids unnecessary operator lookahead. A bounded two-token future
  cache includes intervening trivia and owned lexical state, so repeated lookahead
  and subsequent consumption do not tokenize the same cached tokens again.
- Full parser checkpoints retain version markers into a flat append/remove journal
  instead of copying the entire preceding token list. Rewinds restore recovery
  removals and outstanding divergent branches, not just a saved token count.
- Practical checkpoint admission limits **simultaneously owned snapshots** to 64
  and conservative snapshot representation charges to 4 MiB. Cumulative checkpoint
  count remains observable but no longer rejects an ordinary file after 1,024
  sequential operations. Snapshot estimates inspect owned values, stacks and
  diagnostics rather than multiplying the current token's spelling length.
- Actual lexer work, token generation, cumulative allocation and parser work remain
  bounded. Practical parser work has an explicit 2,000,000-unit ceiling; the strict
  default remains 200,000. Existing input, depth, diagnostics, semantic and aggregate
  backstops remain. These are policy units, not measured CPU time or RSS.
- Practical parsing separates whole import aliases, compound AST fields/clauses,
  flat BoolOp/Compare operands, comma-separated subscript slices, string parts and
  whole f-string elements, type parameters, with-items and comprehension fields as
  owned max-child fork/join regions. Paid parents and the enclosing path remain
  charged. Comma-separated slices are siblings; repeated postfix operations are not.
- A prospective adoption scope (`AdoptionScope`) captures baseline B before parsing
  the primary/LHS. Only exclusive guard entries created after that capture can pay
  parent credits. It max-joins the old LHS plus the new wrapper against the independent
  child, retaining prior maxima. Dictionary key/value first children and comprehension
  heads keep separately paid wrappers; there is no arbitrary depth reset. Genuine
  binary/postfix nesting still grows and fails at the caps.
- A practical continuation helper proven to stop on its initial Pratt iteration,
  or to see a non-postfix token, builds no wrapper. It returns the existing LHS after
  a zero-debit control poll and max-join, without a 512-byte helper-entry debit.
  Real operator/postfix entries still pay the full 512-byte charge. `Is`/`Not` keep
  their compound-lookahead path; strict/default parsing is unchanged.
- Practical finalization uses `FactSink::finalize_compact`: fallible bounded index
  sorting plus a keep vector replaces HashSet scratch. Canonical fact/warning order
  and first-observed-ID deduplication, including conflicting records, are preserved.
  Cumulative work/control polling and the same 32 MiB sink-working cap still apply;
  failures retain typed causes, and temporary charges release only after the vectors
  drop. Strict/default/helper paths keep the old finalizer.
- Cache hits still poll cancellation. Recovery re-lex, full checkpoints/rewind and
  finish invalidate speculative futures. Rewind never refunds actual work or the
  cumulative allocation ledger, and cannot clear terminal resource/cancel failures.

Practical lexing no longer reserves diagnostic-payload storage for every successful
token. Actual diagnostics retain their count, allocation and fallible buffer guards.
The five heap-backed numeric diagnostic paths reserve their bounded payload envelope
before constructing messages; strict/default keeps its historical pre-token charge.
This avoids unused reservations, not refunds of allocations that actually occurred.

Depth remains 256; input quotas and all existing 32 MiB working quotas are unchanged.
This is bounded lexer/token-history reuse and construction ownership, not a cap
raise, whole-parser packrat cache or worker-process sandbox. Owned snapshots still
copy lexical diagnostic/state data; infallible allocations, wider AST coverage,
recursion/destruction and polling proofs remain open. A bounded root stack probe
does not prove universal stack safety or measured RSS bounds. See the
[resource audit](python-native-resource-audit.md).

Saved extractions and interpreted views are immutable inputs, not live scans.
Parser improvements require a **new extraction** to recover formerly omitted
classes; existing interpretation does not recover missing source facts. Use a new
output location when preserving the old extraction/interpretation for comparison.
Older artifacts remain validated under their saved identity; they are not rewritten,
auto-upgraded or rescanned. Strict/default policy identities remain unchanged apart
from the expected pipeline fingerprint change caused by updated vendor provenance.
Evidence-consistency checks establish agreement among captured inputs, identities
and saved facts, not runtime verification or completeness of application behavior.
Interpretation cannot invent facts omitted by the original extraction.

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
./target/debug/ideomancer extract examples/python-worker --python-backend native
./target/debug/ideomancer explore .ideomancer/extractions/python-worker --list --kind class
./target/debug/ideomancer explore .ideomancer/extractions/python-worker --kind class --no-render
./target/debug/ideomancer explore .ideomancer/extractions/python-worker --entry run_batch --view services --no-render
```

For engine discovery, set the explicit backend on the normal request. The
versioned Rust `engine::v1` names below are unchanged independent API names,
not aliases for removed CLI commands:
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
- `src/analysis/python_ruff/facts.rs`, `src/analysis/python_facts.rs`: practical
  limits selection and compact finalization.
- `vendor/ruff/crates/ruff_python_parser/src/byte.rs`, `parser/expression.rs`,
  `parser/statement.rs` beneath that crate's `src/`: construction scopes and parsing.
- `src/analysis.rs`, `src/engine.rs`, `src/cli.rs`: metadata, API, and CLI selection.
- `src/discovery.rs`, `src/view_model/`, `src/interpretation.rs`: saved backend,
  baseline producer and frozen-input interpretation; `src/workflow.rs`: legacy freshness.
- `src/view_model/property_types.rs`: v4 saved annotation grounding, independent
  budgets and property labels, not a native extractor change.
