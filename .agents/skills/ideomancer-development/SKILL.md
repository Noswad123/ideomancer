---
name: ideomancer-development
description: Develop Ideomancer with focused validation, bounded resource use and generic source-analysis contracts.
---

# Ideomancer development

## When to use

Read this skill before implementing or debugging this project. This is project
guidance for coding agents, not an interpretation prompt for analyzed applications.

## Start with the contract

For a read-only or docs-only delegation, honor its explicit command and ownership
limits instead of executing the implementation/closeout commands below.

1. Inspect `git status --short --branch` and relevant existing work; preserve it.
2. Read `ROADMAP.md` and the affected contract. Use `docs/python-analysis.md` for
   Python candidates, `docs/javascript-typescript-analysis.md` for JS/TS, and
   `docs/engine-api.md` / `docs/adapter-contract.md` for the public seam.
3. Define the smallest observable acceptance case. Use independently synthetic
   fixtures. Never move private source, identifiers or context into this repository.
4. Check `RUSTUP_AUTO_INSTALL=0 rustc --version` using the existing active compiler;
   honor `Cargo.toml`'s MSRV. Use one installed toolchain and the default project
   `target/`. Set `RUSTUP_AUTO_INSTALL=0` for every Rust invocation, including probes,
   Cargo subcommands and delegated commands. Before any explicit `+toolchain`
   selector, inspect `RUSTUP_AUTO_INSTALL=0 rustup toolchain list` (read-only) and
   use only an exact installed name. Never infer an installed alias from the
   reported compiler version or MSRV. A missing toolchain is a blocker: do not
   install or update tools implicitly, even to probe a version.

## Low-disk implementation loop

- Preserve `[profile.dev]` and `[profile.test]`: line-table-only debug information,
  no incremental compilation. Backtraces retain locations; full variable/type
  debugging and incremental speed are deliberately traded for lower disk use.
- Use `--locked --offline --jobs 2`; run test binaries with `--test-threads=2`.
  When changing dependencies, explicitly review/fetch the selected pins first.
- Choose the affected test filter or integration target rather than the entire
  suite on each edit. Example:

  ```sh
  RUSTUP_AUTO_INSTALL=0 cargo test --locked --offline --jobs 2 --lib analysis::python_native -- --test-threads=2
  RUSTUP_AUTO_INSTALL=0 cargo test --locked --offline --jobs 2 --test engine_api -- --test-threads=2
   ```

- Do not run concurrent Cargo commands against the shared target directory. Delegate
  read-only reviews or disjoint edits, but coordinate builds and tests serially.
- Never add per-fixture target directories. Test data uses automatically cleaned
  temporary directories; retained human-review outputs need an explicit location
  and retention decision outside the build cache.
- Do not repeatedly rebuild release binaries or verify packages merely because a
  focused test changed. Do not switch compiler versions during normal iteration.

## Choose the right verification gate

- All Rust changes: `RUSTUP_AUTO_INSTALL=0 cargo fmt --package ideomancer --check`, focused tests,
  and root all-target Clippy with `--no-deps -- -D warnings`. Vendored upstream
  code is hash-checked rather than reformatted or subjected to product Clippy policy;
  compiler diagnostics from that preserved source remain visible. At feature
  closeout, broaden to the relevant
  integration targets or full suite once when the affected surface warrants it.
- Python extraction/candidate changes: explicitly run the oracle gate; ignored or
  unavailable oracle cases do not establish parity:

  ```sh
  RUSTUP_AUTO_INSTALL=0 IDEOMANCER_TEST_PYTHON="$(command -v python3.12)" \
    cargo test --locked --offline --jobs 2 --lib analysis::python_parity \
      -- --ignored --nocapture --test-threads=2
  RUSTUP_AUTO_INSTALL=0 IDEOMANCER_TEST_PYTHON="$(command -v python3.12)" \
    cargo test --locked --offline --jobs 2 --lib analysis::python_native \
      -- --ignored --nocapture --test-threads=2
  RUSTUP_AUTO_INSTALL=0 IDEOMANCER_TEST_PYTHON="$(command -v python3.12)" \
    cargo test --locked --offline --jobs 2 --lib analysis::python_ruff \
      -- --ignored --nocapture --test-threads=2
   ```

  The Ruff filter selects the ignored
  `analysis::python_ruff::facts::ruff_facts_batch`, acceptance, Unicode/source/
  contextual-type-comment and
  `literals::tests::method_preimages_match_exhaustive_trusted_stdlib` oracles, not selected by
  `analysis::python_parity`. All existing native/Tree-sitter reference gates remain
  required; the three existing native ignored gates remain under
  `analysis::python_native`. Shared ordinary unit tests now live under
  `analysis::python_facts`, `analysis::python_projection` and
  `analysis::python_scalars`; the old native filter does not select them.

- Script changes: `python3.12 -B -m unittest discover -s scripts -p 'test_*.py'`.
- Unicode-data changes: use installed trusted exact CPython 3.12.11 / Unicode
  15.0.0 for `python3.12 -B scripts/generate_python_unicode15.py` (offline without
  `--fetch`) and `python3.12 -B scripts/check_python_unicode15.py`. Review independent
  hard-coded input/table anchors, manifest, notices and fingerprint inputs together.
  Do not refresh/download inputs implicitly. The generator/check and CI interpreter
  pin are oracle requirements, not a narrowing of production's Python >=3.12 contract.
- New source paths: review and update `docs/source-files.txt`, then run
  `python3.12 -B scripts/check_checkout.py` before cleanup.
- Vendored Ruff changes: run `python3.12 -B scripts/check_ruff_vendor.py`; review
  immutable pin, checker anchors, provenance, patch reversal, manifests and notices
  together. Never use `cargo fmt --all`: recursive formatting touches path dependencies.
    Current F3e initialization failure-policy batch closure: use the frozen five-item
    contract at docs/python-analysis.md#f3e-initialization-failure-policy-batch-closure.
    ALL FIVE EXIT ITEMS PASS; FINITE F3e INITIALIZATION FAILURE-POLICY BATCH COMPLETE.
    STOP INITIALIZATION SUBSTAGES; no new-feature authorization. Initial library
    1156 PASS/1 FAIL/209 ignored (946.60s): old
    F3a test used strict globally uncertified rejection for two NUL fixtures.
    Main changed only those expectations to strong initialization helper/exact
    NotParsed(NULL_BYTE); strict helper and grammar/version None controls retained.
    Runtime unchanged since first focused compile. Final byte_fact_tests 21 PASS/
    6 ignored (24.12s) executes full corrected function/all version controls.
    Full library NOT repeated: 1157 unique ordinary library PASS across broad +
    focused, NOT one full green 1157 run. This proportional test-only rerun satisfies
    preservation; do not demand another full run. Final 26 API/203 explicit PASS
    (165 reference + 3 native + 35 Ruff), final fmt/Clippy PASS (13.03s; pre-fix
    integrated 12.92s PASS). Exact timings/caveats centrally; not first-try-all-green.
    First focus 39 ordinary PASS=20 initialization (8 new/12 old)+5 private byte_facts
    (3 new/2 old)+14 byte-codec controls; first fmt/all-target Clippy PASS.
    Independent oracle PASS FIRST 6.84s: all 16128 positions, U=292, C=1503 comparisons.
    Correct formula C=3*U+627; prior +727 arithmetic error, not a historical receipt.
    Final U=292/C=1503 pins/all legacy oracles/ten promotion pins PASS; 62 promoted
    fixture occurrences=60 reviewed+2 F3a NUL, not unique bytes. Deduplicated Ruff
    output 598 successes=563 ordinary+35 opt-ins, not new cases. Priority review
    no P0–P3/no tests by reviewer; Git diff check PASS. Fresh consumer PASS: 105 fresh
    lock packages, one native TypeScript API test, five contained Ruff crates,
    ABI 0.1.5/source-hash recheck. SOURCE snapshot/limits centrally, not a Git commit
    or later-prose attestation. Owned helper child/parent cleaned, none retained.
    Guarded cleanup PASS: zero blockers/protected outputs, cleaned/Cargo code 0,
    1491353600 estimated allocated bytes (~1.39 GiB), not exact APFS delta.
    Docs frozen for final READ-ONLY source/vendor/Git/helper checks WITHOUT REBUILDING.
    No F3e2, full codec-success/G4/version/public cutover completion claim.
    Byte-facts-21 only; normal facts-7/frontend-5, production static-8/selected
    Python >=3.12, public API/schema/evidence/default/versions unchanged.
    HEAD still d33a541 (f3 d6), dirty completed uncommitted D7 + E1 baseline;
    Closure unstaged/uncommitted, not clean/committed. Target ABSENT, follow-up
    already_clean/Git diff check PASS, NO Cargo after cleanup; no owned artifacts.
    Protected JS .ideomancer/global caches/toolchains/other projects untouched.
    No inherited consumer/cache PASS.
    Source inventory 301 unchanged PASS; vendor 99/67/2392196 bytes PASS,
    65 pristine/14 modified/51 unchanged/2 authored; schema 13/no patch 14,
    vendor/parser/codec data/resolver/scripts/helper/manifests/limits unchanged.
    No fresh 501 script/249 vendor-script claim. Preserve historical hashes/WORKTREE
    inputs without rebasing. This eight-file docs-only editor runs no commands,
    scripts/tests/builds/Cargo/cleanup/Git writes; main supplies the final receipts.
    Historical completed uncommitted E1 checkpoint follows, not closure validation.
    At F3e1: private source-selection provenance and eager finite UTF-8
    initialization; byte-facts-20. See central E1 ledger for two logical checkpoints
    (not separate commits/standalone intermediate build), API/flow/proof and receipts.
    Finite category bounded IMPLEMENTATION + DELIVERY PASS, not full source/version/
    cutover closure. Docs frozen for final read-only source/vendor/Git/helper checks,
    without rebuilding.
    Actual HEAD still d33a541 (f3 d6); baseline DIRTY completed uncommitted D7,
    E1 unstaged/uncommitted on it. Preserve D7 source/history/receipts, not rebased.
    Focus rerun 25 PASS/1 ignored; source 27 PASS/1 ignored; corrected initial
    oracle PASS preceded final revisions; final matrix/valid-grammar/outside pins
    now PASS. Initial failures were test-only corrections, not first-try-all-validation.
    Core init/provenance unchanged since first compile. Full-project library ONCE
    1145 PASS/208 ignored (910.37s), 26 API, all 202 explicit, fmt/final Clippy,
    source/vendor PASS. 585 Ruff ok=551 ordinary+34 opt-ins across commands,
    known limits not all parity. All 784 negatives/88 outside/364 normal/639 byte
    positives PASS. Initial/final Clippy PASS (26.94s/12.31s), no lint failure.
    301 paths PASS (+3 test/oracle); runtime files already fingerprinted. Fresh
    consumer/guarded cleanup PASS with exact snapshot limits/receipts centrally;
    target absent, follow-up already_clean, no Cargo after cleanup. No owned artifacts
    retained or inherited D7 cache PASS. Current D7 + E1 unstaged/uncommitted.
    Scoped E1/inherited D7 diff + pinned CPython review no P0–P3, no tests run by
    review. All scratch owned runs removed. Exact receipts centrally.
    Private source API/pre-parser flow intentionally changed; public/production/
    schema/default/version unchanged; vendor/scripts/data/helper/manifests/limits
    unchanged, schema 13/no patch 14. No fresh 501 script/249 vendor-script claim.
    This docs-only editor runs no commands/gates/cleanup/Git writes.
    Historical completed uncommitted D7 checkpoint follows: old clean-tree/cache
    statements describe D7 only, not E1. No rebasing or D7 commit claim.
    At F3d7: separate whole-module comment-sequence certificate, byte-facts-19.
    See central D7 ledger and feasibility obligation map: exact 2..=64-line/all-comment
    cookie/deferred ordered-decode proof, cumulative charge/decline-timing caveat.
    Focused 41 PASS after negative-helper-only correction; initial oracles PASS.
    Final bounded IMPLEMENTATION + DELIVERY PASS: 528 ordinary Ruff / 201 explicit gates,
    26 API/lint/source/vendor; 616 matrices/pins and 364 normal / 607 byte positives,
    including revised 64-line cases. Fresh consumer/guarded cleanup PASS with snapshot
    limits centrally; target absent, follow-up already_clean, no Cargo after cleanup.
    Docs frozen for main's final read-only source/vendor/Git/helper checks without
    rebuilding; no owned artifacts retained or inherited D6 delivery/cache PASS.
    298 paths (+1 oracle) PASS; schema 13, no patch 14.
    Git-observed HEAD d33a541 (f3 d6) contains complete D6; initially clean,
    new D7 unstaged/uncommitted. This docs-only editor runs no commands or cleanup.
    Historical D6, now committed at d33a541: following receipts/status are D6 only,
    not D7; preserve exact hashes/WORKTREE inputs.
    At F3d6: shared assignment witness gains one optional sign, byte-facts-18.
    See central D6 ledger for exact raw/token bounds, separate D1/D3 proofs and
    cumulative precharge/callback-timing caveat. Final bounded implementation/delivery PASS:
    516 ordinary Ruff / all 200 explicit gates, 26 API, lint/source/vendor;
    364 normal / 591 byte positives and 532 matrices/cross-pins verified.
    Fresh consumer/guarded cleanup PASS with snapshot limits centrally; target absent,
    follow-up already_clean, no Cargo after cleanup, no owned artifacts retained.
    Docs frozen for main's final read-only source/vendor/Git/helper checks, without
    rebuilding. 297 paths/schema 13 unchanged, no patch 14.
    Git-observed HEAD 590faab (f3 d5) contains complete D5; initially clean,
    D6 unstaged/uncommitted. No inherited historical PASS. This docs-only editor
    runs no commands/gates/cleanup/Git writes. Preserve receipts/hashes/WORKTREE inputs.
    Historical D5, now committed at 590faab: standalone SP/TAB-prefix extension,
    byte-facts-17; following receipts/cache statements describe D5 only, not D6. See central
    D5 ledger for final bounded implementation/delivery PASS, including fresh consumer/
    guarded cleanup with snapshot limits. Target absent, follow-up already_clean,
    no Cargo after cleanup. Docs frozen for final read-only source/vendor/Git/helper
    checks, without rebuilding. No commands or
    cleanup in this docs-only edit. Historical D4 below is now committed at
    Git-observed HEAD 411c448 (f3 d4); preserve receipts/hashes/WORKTREE inputs.
    At F3d4, root-only, closed pass-attached TYPE_IGNORE; byte-facts-16,
    schema 13 unchanged, no patch 14/vendor/parser/limit/source-API expansion.
    Central F3d4 ledger owns final implementation/delivery PASS: Rust/API, 200 explicit
    gates, lint, source 297 and unchanged vendor checker. Historical 501 Python /
    249 vendor-script tests not rerun for D4. Fresh consumer/guarded cleanup PASS
    with snapshot limits centrally; target absent, follow-up already_clean, no
    Cargo after cleanup, no owned artifacts retained. Docs frozen for final
    read-only source/vendor/Git/helper checks, without rebuilding. This editor
    runs no commands or cleanup; no historical consumer/cache PASS inherited.
    Historical D3 follows, now committed at bc59087; old status/cache/receipts
    are not D4 validation. Preserve old hashes and WORKTREE inputs.
    At F3d3, root-only: closed simple-assignment attached TYPE_IGNORE entry
    point and structural-only witness, no vendor/parser/numeric-limit/source-API
    expansion or fourteenth patch. Schema 13 and old patches/maps/65 pristine/F2/
    WORKTREE inputs stay frozen. See central F3d3 ledger for exact interfaces/
    cookie proof and actual final bounded implementation/delivery PASS receipts,
    including source 295 verified, exact pins/cross-family accounting, fresh unchanged
    501-test Python/249 vendor-test preservation and proportional post-lint rerun
    limits, plus fresh consumer/guarded cleanup with snapshot limits. Docs frozen for
    main's final read-only Python/source, Git and helper checks, without rebuilding.
    Target absent, follow-up `already_clean`, no Cargo after cleanup; no inherited F3d2
    consumer/cache PASS. HEAD `7a3d02a`, subject `f3 d3`, actually contains F3d2,
    not new F3d3; preserve exact historical receipts and old WORKTREE inputs.
    Historical completed, uncommitted F3c4 WORKTREE receipts follow; their policy,
    authorization and cache state do not validate F3c5 or attest a Git commit.
    At F3c4, schema 7: reverse the seventh sequence-construction delta to
    exact F3c3 hashes/byte counts first, then six old layers. Keep six old patches/
    maps, 65 pristine anchors and historical F2 authored predecessors frozen.
    Exact closure/hashes, architecture/proof and final bounded implementation/
    domain-pin PASS receipts live in the central F3c4 ledger, including fresh
    post-freeze consumer/guarded-cleanup PASS with snapshot limits. All bounded
    implementation/delivery gates pass; target absent, follow-up `already_clean`,
    no Cargo afterward. No historical F3c3 delivery PASS is inherited. Docs frozen
    for main's final read-only checks, without rebuilding.
    Historical F3c3 uses schema 6: reverse the sixth decorator-construction delta to
    exact F3c2 hashes/byte counts first, then the five old layers. All five old
    patches/maps, 65 pristine anchors and historical F2 authored predecessor stay
    frozen. Exact closure/hashes and actual final bounded validation/domain-pin
    PASS receipts live in the central F3c3 ledger, including fresh post-freeze
    consumer and guarded-cleanup PASS with snapshot limits. No historical
    consumer/cache PASS is inherited.
    Historical F3c2 uses schema 5: reverse the fifth parameter-construction delta to
    exact F3c1 hashes/bytes first, then the four older layers. All four old patches,
    historical maps (including F2 `local_sources.previous_sha256`) and 65 pristine
    anchors stay frozen. Exact membership/hashes and actual final bounded validation
    PASS receipts live in the F3c2 ledger, including fresh post-freeze consumer and
    guarded-cleanup PASS with snapshot limits.
    Historical F3c1 uses schema 4: reverse the fourth argument-construction delta to
    exact F2 first (including authored `byte.rs`), then the three old layers.
    All old patches and 65 pristine anchors stay frozen. Exact three-file closure,
    hashes, checker/test results and pending final receipts live in the F3c1 ledger.
    Historical F2 schema 3 passed: 89 vendor files / 67 Rust sources / 2,219,373 bytes
    (65 upstream + two authored), 14 modified / 51 unchanged upstream;
    264 source paths verified at F2; 84 vendor tests passed after
    the final fix. The third nine-file parser/source/debug
    patch layers after the old policy patch; old two patches and pristine 65-source
    map remain unchanged. Review ordered reversals and both authored hashes, not
    three disjoint patches. Exact hashes/results are in the F2 ledger;
    historical F2 consumer/cleanup receipts are recorded there too. F3a leaves
     vendor bytes unchanged; its 266-path inventory passed the checker historically.
     F3b keeps vendor/scripts/data/manifests unchanged; main updated the source
     inventory to 267 paths (+`byte_codec_tests.rs`); source/vendor checks passed.
     Never inherit F3a/F2 source/consumer/cache PASS as F3b validation.
    Historical F1 schema 2 tracked two disjoint four-file patches: unchanged AST-only policy
   (`options.rs`, `expression.rs`, `pattern.rs`, `statement.rs`) and F1 lexer
   (`lexer.rs`, `lexer/{cursor,indentation,interpolated_string}.rs`). Eight modified
   upstream files and 57 unchanged retain the original 65-source pristine map;
   original MIT `lexer/byte.rs` is separately hashed authored code, not pristine
   upstream. Review both exact reversals and the authored hash. Format root product
   code only; do not rewrite upstream through recursive formatting.
- Manifest/distribution changes: use `docs/releasing.md`. Approved personal/company
  delivery is Git source (`publish = false`), with all five local Ruff crates and
  notices in `vendor/ruff`, not registry publication or a separate fork/submodule.
  Run `RUSTUP_AUTO_INSTALL=0 python3.12 -B scripts/check_checkout_consumer.py
  --source-dir . --target-dir target --offline` before cleanup. It exports reviewed
  source, resolves a fresh consumer lockfile, checks local dependency containment,
  performs locked API validation and rechecks hashes. A working-tree snapshot is
  not an attested Git commit; eventual consumers pin a full actual approved revision.
  Legacy `check_package*` helpers and `docs/package-files.txt` remain historical
  archive tooling/tests, not active gates; `cargo package` cannot supply a usable
  registry crate with these unpublished path dependencies.
- Temporary source/test data must use verified disk-backed owned unique runs under
  `${XDG_CACHE_HOME:-$HOME/.cache}/agent-test-runs`, not `/tmp` or `/dev/shm`.
  Check free space, configure `TMPDIR` and establish cleanup before substantial work.
  The checkout consumer defaults to this cache parent and only the trusted project
  target with low-disk profiles. It stops/verifies owned process groups even after
  parent success before deleting temps; on unverified shutdown/cleanup failure it
  retains the owned run and reports the path and cleanup plan on stderr.
- Browser/SVG checks use only existing trusted tools when presentation is affected;
  never provision a browser or invoke a target application to make a test pass.

## Python frontend boundary

**Current directive:** the user explicitly approved the practical experimental
native Python public opt-in independently of strict replacement. Read
[Native Python](../../../docs/python-native-backend.md) for CLI/API, evidence identity,
and saved-backend behavior. Preserve the helper default/legacy data; native must not
discover or launch Python or fall back. Generic facts/catalogs/classes/workflows are
the practical deliverable, not CPython AST export or target execution. Strict exact
CPython G4 remains OPEN and DEFERRED as a separate compatibility project; do not make
another G4 microfix the default priority. Normative private target G5/G6/default gates
stay unchanged, not claimed passed. Full resource proof remains pending, not hard
timeout/RSS guarantees. Main owns integration validation; no new PASS is asserted here.

The following checkpoint overviews/receipts are historical, not current public
integration status, authorization, validation, or cache state. Preserve their hashes.

**Historical: independent Native v1 semantic-working bounded IMPLEMENTATION + DELIVERY
PASS, not resource-audit closure.** Read the
[current contract](../../../docs/python-analysis.md#native-v1-independent-semantic-working-budget)
for Design Decision/Architecture/API/Data Flow/Edge Cases/Example/Tests/Limits.
Private `extract_native_v1_fact_candidates` still returns
`NativeResult<NativeCandidateReport>`; policy is now
`python-native-target-312-v1-private-controls-2`. Legacy byte-facts-22 / text facts-7 /
frontend-5 / production static-8 remain unchanged. `NativeLimits.semantic_working`
defaults to 32 MiB; each accepted AST callback owns an independent `NativeWorking`
Cell live ledger (no added Rc/heap owner/Drop). Route Driver precharges, projection/
header work closures, context and direct-copy paths through it; releases, regions
and plan checks must not use shared sink accounting for Native. Preserve existing
conservative formulas and ownership: legitimate owner release enables reuse, not
exact allocator/RSS measurement or a new cumulative work quota. Cumulative lexer/
parser/compatibility no-refund accounting is unchanged. Drop Driver before explicit
residual settlement; Native success no longer releases semantic delta from sink.
Known Semantic/Context `SemanticWorking` debits are typed/local, baseline-only with
sibling continuation; actual sink capacity/invariant/sticky cancel stay terminal.
Preserve primary+cleanup and context origins across generic WorkingLimit lowering;
opaque bounds stay terminal UnclassifiedNativeBound. Full audit NOT_ENUMERATED;
only this bounded adapter gap implemented. G4: six OPEN / resources IN_PROGRESS /
initialization CLOSED (`openObligations=7`); target ADOPTED/PRIVATE, implementation
Pending / G4 OPEN and nativeTargetPending unchanged. Initialization COMPLETE/STOPS.
No normative JSON/vendor/parser/default limits/public schema/G5/G6 changes.
Main-reported current controls 31 PASS (71.23s; 11 new + 20 old), ledger 6 PASS
(0.00s), all-target no-deps -D warnings Clippy PASS (27.23s). First compile PASS,
initial filter 12 PASS/3 FAIL of 15: oversized list/line fixtures hit existing parser
limits and whole warning parse was not admitted; tests-only correction, no quota/
parser-limit raise or runtime change since first compile. Follow-up 120s timeout
during compile supplies NO test/lint PASS; main verified no process before retry.
Initial source-only review no P0–P3; suggested same-scope alias/header and
post-consume-cancel coverage added. Re-review no P0–P2/one P3 stale script claim,
corrected: Python checker changed after draft, fresh Python receipts apply.
Reviewers ran no commands/tests. Final Ruff ordinary 639 PASS/36 ignored (867.58s)
ONCE, not full-project 1239 library or inherited previous 1222 validation.
18 adapter PASS (15.71s), 8 engine PASS (1.07s); all 204 explicit PASS:
165 reference (226.43s) + 3 native (1.23s) + 36 Ruff (491.77s), including known
nonparity, not all parity. Five 117/71/44/112/20 resource/codec [] and 364 normal/
677 byte positives preserved; init1503/old784/88 outside/long38 positive16cert4
unresolved preserved (overlapping inventories, not summed unique cases).
Final fmt/all-target Clippy PASS (12.43s); first Clippy 27.23s PASS too.
Runtime unchanged from first compile; Rust corrections only test fixtures, no
parser/quota-limit raise. Focus31+ledger6 include17 new ordinary since baseline.
Target tests25 PASS (0.061s; +2); Python526 discovered513 PASS/13 isolation-required
skips (5.174s), isolated byte23/visitor43/codec24 PASS without skips:526 unique
across lanes, not discovery-only passes or an added sum. Source308 PASS,
vendor99/67/2392196 bytes unchanged PASS. Static target G4 OPEN/impl Pending,
6 OPEN/1 IN_PROGRESS/1 CLOSED, resources audit NOT_ENUMERATED/closureEvidence=[].
Fresh consumer/guarded cleanup PASS (main-observed):105 fresh-lock packages,
native_typescript_public_api_offline 1 PASS (0.42s; build20.62s), five contained
local Ruff crates, ABI0.1.5/offline/source-hash recheck. SOURCE snapshot
9ebaf9513b737f1beae21e462805991a9f6c53f45a4ea990c6c3f6a7212d4c29,
308 paths/13,984,165 bytes, NOT a Git commit or later receipt-prose attestation.
Helper verified child shutdown/copy cleanup and empty owned parent rmdir PASS;
scratch parent verified EMPTY, no owned run retained, nonowned fixtures never deleted.
Guarded dry-run clear/zero blockers/protected outputs; main reviewed target/debug
ordinary Cargo outputs/target/tmp empty, no requested retained deliverables.
Apply PASS cleaned/Cargo return0, estimated allocated1,576,148,992 bytes (~1.47GiB),
not exact APFS delta. Target ABSENT, follow-up already_clean/Git diff check PASS;
NO Cargo after cleanup. Docs FROZEN for final READ-ONLY source/vendor/target/helper/
Git checks WITHOUT REBUILDING; no new-feature authorization. G4/resource statuses
unchanged; only bounded semantic-working IMPLEMENTATION + DELIVERY PASS.
Initial clean user-committed HEAD 88551e5 ('Native v1 typed resource/control slice');
current changes unstaged/uncommitted, not an initial dirty baseline. Historical hashes/full
receipts/HEAD/WORKTREE inputs remain unaltered, not current validation/cache state.
Nonowned pre-existing user fixtures stay untouched, with no inspection needed.
This six-file docs-only delegate uses reads/search/apply_patch
only, no commands/builds/tests/Cargo/Git/cleanup. Final actual receipts supplied by main.

**HISTORICAL typed-boundary checkpoint at user-committed `88551e5` follows.**
See the current contract above; old HEAD/WORKTREE/receipt/cache statements below are
preserved history, not controls-2 validation.
**At that checkpoint: bounded typed Native resource/control IMPLEMENTATION + DELIVERY PASS,
not G4/resources closure.** Read the
[central boundary](../../../docs/python-analysis.md#native-v1-typed-resourcecontrol-boundary)
for Architecture/API/Data Flow/Edge Cases/Example/Tests/Limits and delivery receipt.
Private root `extract_native_v1_fact_candidates` returns
`NativeResult<NativeCandidateReport>` under
`python-native-target-312-v1-private-controls-1`; historical byte-facts-22/text
facts-7/frontend-5/helper static-8 remain unchanged. Known preparation/compatibility/
semantic node/edge/depth debits isolate the file to its module baseline and continue
siblings. Capture/raw/aggregate/report/sink/output/allocation/invariant/cancel are
terminal Err: no successful partial result, replay or Evidence. SourceResource and
SinkFailureDetail are typed at origin, never string-guessed; report capacity
retains actual operands before generic ReportLimit. Fixed Copy terminal <=128 bytes
retains primary+cleanup (including an associated earlier local quota); do not box
OOM reporting. Narrow function-scoped result_large_err exceptions are intentional,
with allocation-free rationale and a bound test, not a module-wide lint waiver.
Opaque vendor parser/context/projection bounds stay terminal UnclassifiedNativeBound.
Full counter/debit/poll audit NOT_ENUMERATED; independent semantic file-working
adapter OPEN, no ineffective test override. No forced real allocator OOM coverage
or recovery from allocator abort/OS termination is claimed.
G4: six OPEN, resources IN_PROGRESS, initialization CLOSED; openObligations=7.
Target ADOPTED/PRIVATE, implementation Pending/G4 OPEN and nativeTargetPending
unchanged. Initialization COMPLETE/STOPS; generic witness NO-GO. No normative JSON,
vendor/parser/default/public schema/G5/G6 changes in this batch. Broad Rust/API/
oracles/Python PASS: full library ONCE 1222 PASS/210 ignored, 26 API, all 204 explicit
gates (includes known nonparity, not all parity), 524 unique Python across discovery/
isolation lanes. Final lint/source308/vendor/target checks PASS; full library covers
the added bounded-carrier test. Earlier test-only compile and fixed-error lint
iterations are documented centrally: not first-try-all-validation. Runtime unchanged
after review fixes; carrier test/lint allowances preceded successful final Clippy,
and the test is covered by final Clippy/full library, not initial focused counts.
Fresh consumer/guarded cleanup PASS with exact SOURCE snapshot limits centrally:
105 fresh-lock packages, one native TypeScript API test, five contained Ruff crates,
ABI 0.1.5/offline source-hash recheck. Snapshot is not Git or later-prose attestation.
Cleanup removed 1,583,030,272 estimated allocated bytes (~1.47 GiB), not exact APFS
delta; target ABSENT, already_clean/Git diff check PASS, no Cargo after cleanup.
Helper children/copy and empty owned parent cleaned; scratch parent EMPTY; no
artifacts retained. Protected `.ideomancer/`, `dev-artifacts/javascript-worker`, global
caches/toolchains/other projects untouched. Docs FROZEN for final read-only source/
target/vendor/helper/Git checks WITHOUT REBUILDING; no new-feature authorization.
Initial HEAD dea9b0c dirty from completed uncommitted admission docs+target adoption;
all current changes unstaged/uncommitted. Current consumer/cleanup PASS is fresh,
main-supplied, not inherited from historical target adoption.
This six-file docs-only delegate uses reads/search/apply_patch only, no commands,
builds/tests/Cargo/Git/cleanup. Do not perform closeout commands on its behalf.

**HISTORICAL target-adoption validation follows, not current validation.** At that
checkpoint the user explicitly approved finite private Native v1, distinct from the
unchanged legacy selected Python >=3.12 helper. Read the
[canonical contract](../../../docs/python-native-target-312-v1.json),
[central approval/implementation ledger](../../../docs/python-analysis.md#approved-finite-native-v1-target),
and separate [G4 progress](../../../docs/python-native-g4-obligations.json).
ADOPTED/PRIVATE targets full Python 3.12 file grammar, exact observable class/line,
CPython 3.12.11 / UCD15 reference, frozen codecs and native quotas. No syntax or
malformed-payload waivers; unproved in-target behavior BLOCKS G4. The 72 unresolved
outside controls are regression, not requirements; 45 contextual exclusions are
implementation blockers. Generic ModuleGrammarWitness remains NO-GO without
independent production/action proof; target/profile metadata is not that proof.
Byte-only Pending identity and stream-v2 normalized-key lookup are implemented;
Pending is not admission/support/resource compliance. Adopted typed quota/hard-error/
terminal-cancel requirements are not fully enforced; G4-RESOURCES remains OPEN.
Byte-facts-22/facts-7/frontend-5/production static-8; no G5/G6/public schema/evidence/
default/toolchain/actual `pythonVersion` change. Wider future profiles remain proposed.
Eight progress categories, seven OPEN, only frozen F3e initialization failure policy
CLOSED; initialization COMPLETE/STOPS. Next: typed resource/control batch, then
production grammar/action/rejection-diagnostic proof, not new init substages.
Main reports **target-adoption + streaming-resolver implementation + DELIVERY PASS**:
1,172 library / 210 ignored once, 26 API, all 204 explicit (165 reference + 3 native +
36 Ruff), fmt/Clippy/source 307/vendor PASS. Python 521 unique covered by discovery
508 PASS/13 isolation-required skips plus isolated byte23/visitor43/codec24 PASS
without skips; not 521 discovery-lane passes. Initial Python 2 errors/2 failures
were stale provenance-anchor checks, corrected by main without runtime changes;
exact receipts centrally, not first-try-all-validation. Private identity/stream
runtime unchanged since first focus. No source.rs/D1–D7/parser/vendor/payload/
manifest/legacy helper/public changes. Proper PY312 reference failures for invalid
grammar/3.13 syntax remain required, never unsupported-syntax waivers.
Fresh consumer/guarded cleanup PASS, exact SOURCE snapshot/limits centrally:
105 fresh-lock packages, one native TypeScript API test, five contained Ruff crates,
tree_sitter_language 0.1.5/source-hash recheck. SOURCE hash is not a Git commit or
later-prose attestation. Owned helper child/parent cleaned, no artifacts retained.
Guarded cleanup clear/zero blockers/protected outputs; cleaned/Cargo code 0,
1,486,258,176 estimated allocated bytes (~1.38 GiB), not exact APFS delta.
Target ABSENT, follow-up already_clean/Git diff check PASS, NO Cargo afterward;
protected JS .ideomancer/global caches/toolchains/other projects untouched.
HEAD `dea9b0c`, initial
dirty docs-only consolidation plus current work unstaged/uncommitted. Docs frozen
for main's final read-only source/target/vendor/helper verification without rebuilding;
no G4/resource closure. Historical clean/absent-target/
HEAD/WORKTREE receipts below do not validate current work. This six-file docs-only
delegate runs no commands/builds/tests/Cargo/cleanup/Git writes; only apply_patch,
and never edits owner-held normative JSON/checker/Rust/provenance files.

### Overview

The maintained Ruff 0.12.0 snapshot at
`87f0feb21a1af67195bebf94d811770393f9f447` is a private syntax frontend, not a
production fact backend. It now also has private generic fact candidate policy
`python-ruff-private-facts-7`, with syntax policy
`python-ruff-private-5-py312-visitor-patterns`; facts-1 through facts-6 remain
historical cross-family checkpoints, not the current exclusion list. CPython compatibility remains Pending. Production
`python-static-8-generic-facts`, the trusted Python >=3.12 AST helper, public API,
evidence, CLI and default are unchanged. The same five local crates, dependency
pins and Git delivery with `publish = false` remain; F1 extends the reviewed
vendor patch closure. No public migration is approved.

**Historical F3e initialization failure-policy batch closure:** see the
[frozen contract](../../../../docs/python-analysis.md#f3e-initialization-failure-policy-batch-closure).
**ALL FIVE EXIT ITEMS PASS; FINITE F3e BATCH COMPLETE. STOP INITIALIZATION SUBSTAGES.**
Fresh consumer/guarded cleanup PASS; target absent, already_clean, no Cargo afterward.
Docs frozen for final read-only source/vendor/Git/helper checks without rebuilding;
inventory/scope frozen, no feature additions authorized. Typed
`publish_source_failure(error, file, cancel)` retains line/reason, polls Decode
before metadata and consults only unchanged `source::certified_syntax`; never
reconstruct line zero from a reason. Root NUL is typed Syntax@0 before selection;
preparation and E1 errors share publication. No parser stats/AST callback/semantic
records; original-hash module baseline only. Preserve source preparation, selection,
reservations, coordinate domains, NUL-before-BOM-before-lookup and E1 n+n ledger.
Final error polling changes private timing, not deadline/resource equivalence.
The five-item integrated receipt is complete; **batch COMPLETE, stop initialization
substages**. Unknown/unadmitted codecs, physical
default/canonical UTF-8 faults, general grammar/payload precedence, resource/version
equality and public G5/G6 stay excluded. No parser/vendor or production narrowing.

**Historical completed, uncommitted F3e1:** fixed-size private `SourceSelection` retains encoding/origin;
eager strict UTF-8 applies only to effective `FiniteRegistryCookie` UTF-8, before
PreParse. Preparation still does not strictly validate aliases. Validator no-op
for default/canonical/non-UTF-8 adds no poll/charge; eager category precharges n,
validates <=256-byte windows without copying/whole-source str, and finally polls.
Compatibility baseline n + eager scan n carries into `parse_prepared` without reset;
source reservations remain once-only/cumulative even on negative outcomes. Some
alias timing/resource results intentionally change; no hard-deadline/RSS claim.
Pinned CPython bytes/ONLY_AST proof yields **SyntaxError@0 before Parser_New**,
not payload UDE: zero AST callback, module/hash baseline only, NotParsed with no
invented parser stats. OriginalBytes is coordinates, not no cookie/initialization.
No D1–D7 predicate expansion; no-cookie proofs remain necessary. BOM conflicts,
NUL and other preparation errors remain earlier uncertified byte-path outcomes.
See [E1 ledger](../../../../docs/python-analysis.md#f3e1-initialization-provenance-and-eager-utf8)
for exact spellings/canonical controls, initial failures/test-only corrections and
actual focus/source/initial oracle receipts and honest test-only corrections.
Final bounded **IMPLEMENTATION + DELIVERY PASS** after revised valid-grammar matrix/outside pins:
full-project library **1,145 PASS / 208 ignored, 910.37 s ONCE**, 26 API, all 202
explicit gates, fmt/final Clippy/source/vendor PASS. **585 Ruff ok = 551 ordinary +
34 opt-ins** across commands; known limits not all parity. All **784 negative matrix**
split **616 post-parse UDE@0 + 168 pre-parse SyntaxError@0**, **88 outside / 364 normal /
639 byte positives PASS**; all five old groups retain exact codec/resource `[]`.
**301 source paths PASS**; vendor 99 files/67 Rust/2,392,196 bytes unchanged PASS.
Initial/final Clippy PASS (26.94 s / 12.31 s), no lint failure; core init/provenance
unchanged since first compile, not a first-try-all-validation claim. Priority scoped
E1/inherited D7 diff and pinned-CPython review no P0–P3, ran no tests. All scratch
owned runs removed. **Fresh consumer/guarded cleanup PASS** with snapshot limits
centrally: 105 fresh-lock packages, one native TypeScript API test, five contained
Ruff crates, ABI 0.1.5, source-hash recheck; SOURCE snapshot is not a Git commit or
later-prose attestation. Cleanup removed **1,475,084,288 estimated allocated bytes
(~1.37 GiB)**, not an exact APFS delta; helper child/owned parent cleaned, no owned
artifacts retained. **Docs frozen for main's final read-only source/vendor/Git/helper
checks, without rebuilding.** Full source/version/cutover stays open.
Actual HEAD **`d33a541` (`f3 d6`)**; baseline **dirty completed uncommitted D7**,
E1 added unstaged/uncommitted. Two logical checkpoints are not separate commits
or a standalone intermediate-build claim. Current D7 + E1 unstaged/uncommitted,
not clean or committed. Target absent, follow-up `already_clean`, Git diff whitespace
check PASS, no Cargo after cleanup; protected JS `.ideomancer/`, global caches,
toolchains/other projects untouched. No inherited D7 delivery/cache PASS.
Byte-facts-20; private source API/pre-parser flow intentionally
change, public/production/helper/schema/default/version unchanged. Schema 13/no
patch 14; vendor/scripts/data/manifests/limits unchanged. No fresh script-suite
claims. This eight-file docs-only editor runs no commands/gates/cleanup/Git writes.

**Historical completed, uncommitted D7 checkpoint follows**, not rebased. Its
clean-tree/cache/receipt statements describe D7 only, not E1 validation.
**At F3d7:** separate existing-style `inspect_comment_sequence` in the old
ignore module, after singleton/before D3; old singleton/D3/D4 runtime unchanged.
The [D7 ledger](../../../../docs/python-analysis.md#f3d7-comment-sequence-type-ignore-certificate)
owns exact 2..=64 physical comment-only lines, full raw coverage, all-comment cookie
exclusions, whole-module validation after bad tags and ordered deferred UDE@0 proof.
No AST walk/reparse/payload copy/cache/refund. Cumulative precharge and token/256-byte
polling remain; some declined comment-prefixed files now pay a new charge, so do not
promise identical private resource/callback timing. Safe UTF-8 validation remains
uninterruptible/bounded 2 MiB, not a hard deadline. The
[central obligation map](../../../../docs/python-native-replacement-feasibility.md#central-obligation-map)
separates closed bounded families from open regions/next proofs; outside vectors
are regression witnesses, not a requirements inventory. No scheduler/profiles approved.
Actual first focus **39 PASS / 2 harness FAIL**, negative-helper-only correction,
then **41 PASS**, no runtime fix; initial sequence/standalone oracles PASS before
the 64-line revision. Final bounded **IMPLEMENTATION + DELIVERY PASS**: **528 ordinary Ruff /
33 ignored**, **26 API**, all **201 explicit gates**, first fmt/Clippy, source/vendor;
all **616 matrices/pins / 364 normal / 607 byte positives** verified, including revised
64-line cases. **561 unique Ruff tests** across commands, known limits not all parity.
No full-project **1,122 library** claim;
unchanged historical **501 script / 249 vendor-script** suites not rerun.
Git-observed HEAD **`d33a541`** (`f3 d6`) contains complete D6; initially clean,
new D7 unstaged/uncommitted. Fresh consumer/guarded cleanup **PASS** with snapshot
limits centrally; target absent, follow-up `already_clean`, no Cargo after cleanup.
No owned artifacts retained or inherited D6 delivery/cache PASS.
Byte-facts-19; normal facts-7/frontend-5, production static-8/selected Python >=3.12
helper, public/API/schema/evidence/default/versions unchanged. **298 (+1)** source
paths PASS; schema 13 unchanged/no patch 14. No vendor/parser/
limits/source-API/scripts/data/helper/manifests changes. **Docs frozen for main's
final read-only source/vendor/Git/helper checks, without rebuilding**; all owned TMP scratch removed;
this eight-file docs-only editor runs no commands/gates/cleanup/Git writes.

**Historical D6, now committed at `d33a541` (`f3 d6`):** following receipts/status
are D6 only, not D7. Preserve hashes/WORKTREE inputs.
**At F3d6:** direct shared structural-witness extension to one optional sign,
not numeric-value computation or general expressions. The
[D6 ledger](../../../../docs/python-analysis.md#f3d6-single-sign-assignment-comment-witness)
owns exact five/six-token/raw-byte bounds, independent D1 actual-comment and D3
deferred-ignore proofs, unchanged cookie premises and cumulative metering caveat.
Signed shapes newly recognized, even eventually declined ones, can pay previously
avoided charges; do not promise identical resource/callback timing.
Final bounded **implementation/delivery PASS**: **516 ordinary Ruff / 32 ignored**, **26 API**,
all **200 explicit gates**, first fmt/Clippy, source/vendor. **364 normal / 591 byte
positives** and **532 matrices/cross-pins PASS**; known limits are not all parity.
**548 unique Ruff tests** across commands, not the full-project **1,110** library
suite, which was not run. Unchanged historical 501 script / 249 vendor-script tests
not rerun. Fresh consumer/guarded cleanup **PASS** with snapshot limits centrally;
target absent, follow-up `already_clean`, no Cargo after cleanup; no owned artifacts
retained or historical consumer/cache PASS inherited. **Docs frozen for main's final
read-only source/vendor/Git/helper checks, without rebuilding.**
Git-observed HEAD `590faab`
(`f3 d5`) contains complete D5; initially clean, D6 unstaged/uncommitted.
Byte-facts-18; normal facts-7/frontend-5, production/helper/API/evidence/default/
versions unchanged. 297 paths/schema 13 unchanged, no patch 14; no broader approval.
This eight-file docs-only editor runs no commands/gates/cleanup/Git writes.

**Historical D5, now committed at `590faab`:** following receipts/status are D5
only, not D6; preserve old hashes and WORKTREE inputs.
**At F3d5:** existing standalone ignore inspector gains SP/TAB-only prefix.
[D5 ledger](../../../../docs/python-analysis.md#f3d5-standalone-type-ignore-leading-sptab-prefix)
owns proof/accounting caveat and final bounded implementation/delivery PASS: 504 ordinary
Ruff / all 200 explicit gates, API/lint/source/vendor; not a full library-suite run.
Fresh consumer/guarded cleanup PASS with snapshot limits centrally; target absent,
follow-up `already_clean`, no Cargo after cleanup; no owned artifacts retained.
Docs frozen for main's final read-only source/vendor/Git/helper checks, without rebuilding.
Git-observed HEAD `411c448` (`f3 d4`) contains completed D4; initially clean,
D5 unstaged/uncommitted. Byte-facts-17; no new source paths or
production/public/schema/default/version change, no broader approval.
Editor runs no commands/cleanup.

**Historical D4, now committed at `411c448`:** following receipts/status are D4
only, not D5 validation; preserve old hashes and WORKTREE inputs.
**At F3d4: closed pass-attached TYPE_IGNORE certificate.** User “continue”
authorizes this family only. The [central ledger](../../../../docs/python-analysis.md#f3d4-closed-pass-attached-type-ignore-certificate)
owns independent API/predicate/proof, cumulative metering and final bounded
**implementation/delivery PASS**: 1,089 Rust / 206 ignored, 18 adapter / 8 engine, 200 explicit
gates (not all parity), formatting/Clippy, source 297 and unchanged vendor checks.
Fresh consumer/guarded cleanup **PASS** with snapshot limits centrally; target absent,
follow-up `already_clean`, no Cargo after cleanup, no owned artifacts retained.
Docs frozen for final read-only source/vendor/Git/helper checks, without rebuilding.
No broader/public/version/production approval. Git-observed HEAD `bc59087` (`f3 complete`) contains
complete D3; initially clean, new D4 unstaged/uncommitted. Byte-facts-16; no normal
facts-7/frontend-5, production static-8/helper/public/default/version change.
Schema 13 unchanged, no patch 14/vendor/parser/limit/source-API expansion.
No historical PASS inherited; docs editor runs no commands/gates/cleanup/Git writes.

**Historical D3, now committed at `bc59087`:** following status/cache/authorization
statements and receipts are preserved D3 history, not current D4 validation.
**At F3d3: closed simple-assignment attached TYPE_IGNORE certificate.** The
[central F3d3 ledger](../../../../docs/python-analysis.md#f3d3-closed-simple-assignment-attached-type-ignore-certificate)
owns structural-only witness/interfaces, separate cookie/authority premises,
actual final bounded implementation/delivery **PASS** receipts, including exact
pins/cross-family accounting, post-lint rerun limits and fresh consumer/guarded
cleanup with snapshot limits.
HEAD `7a3d02a`, subject **`f3 d3`**, contains completed **F3d2**, not new F3d3;
initial F3d3 tree clean, new work uncommitted/unstaged. Byte-facts-15 leaves normal
facts-7/frontend-5, production static-8 / selected Python >=3.12 helper, API/schema/
evidence/default/versions unchanged. No vendor/parser/limits/source-API changes;
schema 13 unchanged, no fourteenth patch. Target absent, follow-up `already_clean`,
no Cargo after cleanup; no inherited F3d2 consumer/
cache PASS. No broader certificate/public/version work, Git writes or full F3/G4
cutover. **Docs frozen** for main's final read-only Python/source, Git and helper
checks, without rebuilding. Editor runs no commands/gates/cleanup.

**Historical F3d2:** exact completed receipts remain centrally, now committed at
`7a3d02a`; subject text is not an attached-F3d3 commit. Prior HEAD/uncommitted/cache
statements and old WORKTREE inputs/hashes are historical, not rebased.

**Historical F3d1:** exact completed receipts remain centrally, now committed at
`3e3e638`; prior HEAD/uncommitted/cache statements are historical only. Preserve
old hashes and WORKTREE inputs, not rebased by later commits.

**Historical F3c10:** completed receipts remain centrally, now committed with F3c9
at `ec4ae2c`; dirty/uncommitted/cache statements below are historical only. Old
hashes/thirteenth WORKTREE input are not rebased by the later commit.

**Historical F3c9 WORKTREE:** exact completed receipts remain centrally, still
uncommitted. Earlier clean pre-F3c9/absent-target statements are historical only;
preserve all working bytes/hashes and WORKTREE patch input history without rebasing.

**Historical F3c8:** exact completed receipts remain centrally, now committed with
F3c7 at `be61383`; prior dirty/uncommitted/cache statements are historical only.
Preserve old hashes and eighth/eleventh WORKTREE predecessor history without rebasing.

**Historical F3c7 WORKTREE:** exact completed receipts remain centrally, still
uncommitted. Preserve all working bytes/old patch history; earlier clean pre-F3c7/
absent-target statements describe that handoff, not current F3c8.

**Historical F3c6:** exact completed receipts remain centrally, now committed at
`bd6d0a4`; former HEAD/uncommitted/cache statements and patch history remain historical.

**Historical F3c5:** exact completed receipts remain centrally, now committed with
F3c4 at `7f1fc11`; earlier handoff/cache statements below are historical only.
The eighth patch's F3c4 WORKTREE predecessor history remains unchanged.

**Historical completed, uncommitted F3c4 WORKTREE checkpoint follows.** Preserve
its receipts; policy, authorization and absent-target state below are historical,
not current F3c5 validation/cache state or a new Git commit.

**At F3c4: narrow private plain list/tuple/set expression-element
continuations; all bounded implementation/delivery gates PASS.** User “continue” approves
this boundary, including open tuples/destructuring expression ASTs, retaining
arguments/parameters/decorators—not comprehensions/dicts/generators/patterns/suites/
type parameters/cases or generic resets. User-reported HEAD `85e9b40` (`decorator
list accounting`) is complete committed F3c3; F3c4 is uncommitted/
unstaged, no commit/push. Byte policy `python-ruff-private-byte-facts-6` changes no
normal frontend-5/facts-7, production static-8 / selected Python >=3.12 helper,
public API/schema/evidence/default/version contract. The
[central F3c4 ledger](../../../../docs/python-analysis.md#f3c4-narrow-plain-listtupleset-expression-element-continuations)
owns exact typed API/data flow, full-first-child baseline, conditional proof,
schema-7 closure and final bounded implementation/domain-pin PASS receipts, plus
fresh post-freeze consumer and guarded-cleanup PASS with snapshot limits. Target
absent, follow-up `already_clean`, no Cargo afterward; no historical F3c3 delivery
PASS is inherited. Docs frozen for main's final read-only Python/source, Git and
helper checks, without rebuilding.
No further family/profile/public/production/version work or cutover is
authorized. This eight-file docs-only task runs no commands/scripts/Cargo/builds/
tests or cleanup; main owns validation and receipt updates.

**Historical F3c3 handoff follows.** All policy, authorization, HEAD/uncommitted,
validation/domain/source/consumer/cache and future-work statements below describe
that checkpoint only, now committed at `85e9b40`; they do not validate F3c4.

**At F3c3: all bounded private implementation/delivery gates PASS.**
User “continue” authorizes this family only, retaining
arguments/parameters—not suites/type parameters/containers/cases, generic resets,
profiles or public/production/version work. User-reported HEAD `25964d5` (`f3 c2`)
contains complete committed F3c2, initially clean; F3c3 is uncommitted/unstaged,
no commit/push. Byte policy is `python-ruff-private-byte-facts-5`; normal
frontend-5/facts-7, production static-8 / selected Python >=3.12 helper, public
API/schema, saved evidence, default and versions remain unchanged. The
[central F3c3 ledger](../../../../docs/python-analysis.md#f3c3-narrow-decorator-list-construction-accounting)
owns typed decorator/shared-engine API, direct D-depth loop versus retained D+1
arguments/parameters, data flow, conditional proof, schema-6 closure and actual
final bounded validation/domain-pin PASS receipts, including verified source
closure, plus fresh post-freeze consumer and guarded-cleanup PASS with snapshot
limits. Target absent, follow-up `already_clean`, no Cargo afterward; no inherited
F3c2 consumer/cache PASS. Docs frozen for main's final read-only Python/source,
Git and helper checks, without rebuilding.
No further family/profile/public/production/version implementation or
cutover is authorized. This docs-only task runs no commands/scripts/Cargo/builds/
tests or cleanup; main-reported final receipts are centralized in the ledger.

**Historical F3c2 handoff follows.** Policy, authorization, HEAD/uncommitted,
tests/domain/source/consumer/cache and future-work statements below describe that
checkpoint only, now committed at `25964d5`; they do not validate F3c3.

**At F3c2: all bounded private implementation/delivery gates PASS.**
User “continue” authorizes function/lambda parameters only,
retaining call arguments—not decorators, suites, type parameters or containers.
User-reported HEAD `39275cf` (`more f3 c1`) contains complete committed F3c1,
initially clean; new F3c2 is uncommitted/unstaged, no commit/push. Byte policy is
`python-ruff-private-byte-facts-4`; normal frontend-5/facts-7, production
`python-static-8-generic-facts` / selected Python >=3.12 helper, public API/schema,
saved evidence, default and versions remain unchanged. Use the
[central F3c2 ledger](../../../../docs/python-analysis.md#f3c2-narrow-functionlambda-parameter-construction-accounting)
for shared `SiblingConstructionScope` / distinct typed guards, API/data flow,
unchanged 256 bounds/512-byte owner, conditional proof, cases and schema-5 closure.
Final bounded Rust/API/oracles, exact domain pins, Python/Clippy and source/vendor
checks passed; actual counts/caveats live centrally. Fresh post-freeze consumer
and guarded cleanup also passed. Target absent, follow-up `already_clean`, no
Cargo afterward. Exact receipts/snapshot limits are centralized; the snapshot
attests neither later receipt prose nor a Git revision. Do not inherit F3c1 PASS.
Docs are frozen for main's final read-only Python/source, Git and helper checks,
without rebuilding. No further family/profile/
production/version work or cutover is authorized. This docs-only task runs no
commands/scripts/Cargo/builds/tests or cleanup.

**Historical F3c1 handoff follows.** All policy, HEAD/uncommitted, authorization,
test/consumer/cache and future-work statements below describe that checkpoint
only, now committed at `39275cf`; they do not validate F3c2 or its cache state.

**At F3c1 handoff: narrow call-argument accounting authorized and implemented
privately; all bounded implementation/delivery gates PASS.** “Continue” after F3c design approved this slice
only. User-reported HEAD `cefd157` (message `f3c1`) contains user-committed F3b plus
design, **not** new accounting; initially clean. Main owns the uncommitted/unstaged
implementation, commit only if asked. Read the central
[F3c1 ledger](../../../../docs/python-analysis.md#f3c1-narrow-call-argument-construction-accounting)
for Architecture/API/Data Flow/proof/limits/Edge Cases/Example/tests/related paths
and completed receipts. Byte policy is `python-ruff-private-byte-facts-3`; normal
frontend-5/facts-7, production `python-static-8-generic-facts` / selected Python
>=3.12 helper, API/schema, saved evidence, versions and default remain unchanged.

- Scope only concrete `Parser::parse_arguments`: whole items from one charged
  baseline, completed maximum saved, max-join before closer/parent continuation.
  No generic-list reset/flag; parameters/decorators/suites/containers unchanged.
- During a fork use max(current, all active saved maxima), not the scalar alone,
  as the retained-path bound. The 1025 envelope is conditional on the existing
  four-wrappers-per-entry proof, not measured height or hard stack/RSS/deadline.
- Preserve 256 active/construction defaults, OR-recovery precharges, monotonic
  cumulative quotas/peaks, sticky failure/cancellation and rollback. Checkpoints
  never restore construction; no source repair or guessed exception certificates.
- Full Rust/API/oracles, Python/reference/checkers, formatting/Clippy and final
  source validation passed; exact domain pins were finalized before the broad
  explicit gate and passed. Actual receipts are centralized; no probe/pin rerun
  remains pending. Fresh consumer after docs freeze and guarded cleanup also
  passed. Target absent, follow-up `already_clean`, no Cargo afterward. Exact
  receipts/snapshot limits are centralized; the snapshot attests neither later
  receipt prose nor a Git revision. No historical consumer/cache PASS is inherited.
- Full F3/G4/version/public cutover stays open. No further family/profile/product/
  version work is authorized. This docs-only task runs no commands/scripts/Cargo/
  builds or cleanup. Docs are frozen for main's final read-only Python/source,
  Git and helper checks, without rebuilding.

**Historical F3a handoff follows:** byte-facts-1, 266-path source, authorization,
HEAD/uncommitted, test and cache statements describe F3a only, not current F3b.
**At F3a handoff: all bounded private implementation/delivery gates PASS.**
The user authorized this slice via
“continue” after an explicit proposal. User-reported HEAD `1ef1f0c` contains complete
F2, initially clean; F3a is uncommitted and unstaged, no commit/push. Use the central
[F3a ledger](../../../../docs/python-analysis.md#f3a-captured-byte-fact-integration)
for Architecture/API/Data Flow/Edge Cases/Examples/related paths and completed
Rust/API/oracle, Clippy/Python and source/vendor receipts. Final domain-pin validation
passed; independent consumer and guarded cleanup passed. F2 consumer/cache results
are historical only, never F3a passes.

- Private root `extract_byte_fact_candidates` returns a `ByteCandidateReport`
  (`report`, `outcomes`) with policy `python-ruff-private-byte-facts-1`.
  `ByteOutcome::Parsed` is parser acceptance, not `AcceptedFacts` or CPython parity.
- Keep one checked F2 byte parse and unchanged defaults; no lexical preflight,
  whole-source UTF-8 validation/transcoding/repair, AST clone/reparse or vendor API
  change. Shared source selection excludes non-UTF-8; ordinary comments stay bytes.
  Malformed type/ignore payloads are explicitly unsupported, not certified failures.
- Only string-token spellings are staged through the accepted owner's metered
  views before the AST callback; metadata cannot acquire arbitrary source text.
  Shared Driver/projection/sink preserve IDs/order/ownership/rollback/redaction.
  Cancellation stays sticky through finalization; `DebugText::Source` identity is not
  semantic equality and debug constants are not computed.
- All **364 normal positive comparisons passed**; preserve them separately
  from byte groups **117 / 71 / 44 / 112 / 20**. The ledger records exact matched,
  resource, codec and other outcomes, not one all-parity count. Never raise/waive
  F2's **256 construction-entry** bound: wide-positive resource rejection is
  explicit non-parity. Direct original-byte trusted CPython oracles are required;
  repaired/shared-implementation controls alone do not prove byte facts.
- Exact byte-domain membership is pinned inline to detect silent resource-domain
  shrink; the final focused ignored-facts rerun and formatting/Clippy **passed**,
  without increasing unique gate totals. Main's independent-consumer snapshot
  and guarded cleanup receipts are in the central ledger. The snapshot does not
  attest later receipt prose. Target absent, follow-up `already_clean`, no Cargo
  afterward; no owned artifacts retained. Do not rebuild after cleanup.
  This docs-only task runs no commands/scripts/builds/Cargo and
  performs no cleanup. Final Python/Git checks are read-only; this closeout grants
  no future implementation authorization.

Production helper/Python >=3.12, public schema/API, saved evidence and default
remain unchanged. Normal frontend-5/facts-7 names remain; fingerprints change.
CPython compatibility stays Pending; full F3/G4, version/product approval and cutover
remain open. No fallback, Python probe, fake version or old-save upgrade is approved.

**Historical F1 handoff receipts follow.** Counts, hashes, authorization, HEAD and
cache statements describe F1 only, not current F3a validation or authorization.

**Historical direction:** contract-preserving full replacement selected; bounded
private F1 lexer goal **COMPLETE / PROVED by compiled tests; all delivery gates PASS**,
including checkout consumer and guarded cache cleanup.
Read the F1 ledger in `docs/python-analysis.md` and the
main-owned `docs/python-native-replacement-feasibility.md`. One shared fallible
`CoreLexer(&[u8], byte cursor)` serves legacy `Lexer(&str)` and doc-hidden
experimental `pub lexer::byte::ByteLexer`, not `engine::v1`. Legacy signatures,
defaults and four modes remain. No independent lexer, source repair/masking,
unchecked UTF-8, parser/AST/debug construction, source-codec/type-comment semantic,
facts dispatch or public profile change. Frontend-5/facts-7 names stay unchanged;
implementation identity changes transitively through new vendor provenance.

`source_text(&mut self, range)` is metered/cancellable, range-checked and zero-copy.
Invalid UTF-8 views do not poison lexing; resource/cancellation failures latch.
Session-owned checkpoints restore lexical/value/taken/diagnostic/stack state even
non-LIFO, not monotonic work/token/allocation/checkpoint charges or terminal control
failures. A prior owned checkpoint can clear a source fault. EOF, malformed input
and scalars (including NUL) are distinct. Only existing `lex_comment` consumes
opaque bytes; Module-only malformed-byte guarantees are lexical, not semantic
type/ignore/debug admission or Python exception certificates. Re-lex offsets must
be consumed newlines strictly before the current cursor.

Default bounds: 2 MiB input, 32M work units, 200000 tokens, depth 256, 32 MiB
cumulative conservative allocation charges, 1024 checkpoints, 10000 diagnostics.
Legacy control remains unlimited/no callback. Safe final UTF-8 validation is
precharged but linear/uninterruptible (at most 2 MiB under defaults); no hard
deadline or live-RSS claim. At F1 handoff F2 needed approval; bounded parser/source/
debug work is now authorized above. Admission/lazy precedence remains open;
version/product policy and cutover still require separate approval.

Immutable full-bundle profiles, exact patch membership and a release support window
are **proposed**, requiring product approval before finite-policy narrowing or
native wire/default changes. Production follows the selected interpreter's grammar,
stdlib, actual version token and snapshot, dynamically >=3.12 and not CPython-only;
fixed profiles cannot preserve all future/arbitrary behavior. Legacy
`Toolchain::Python { python }` keeps the helper; no native probe/fallback, fake
`pythonVersion`, nearest profile or old-save upgrade. G2/G3 remain privately closed;
G4 byte proof, version policy and other compatibility gates remain open.

**Current results (coordinator-reported): all 131 private Ruff tests passed** after
fixes, including **23 F1 ordinary** (22 acceptance + one independent baseline) and
**17 existing opt-ins**. All **364** complete positive facts/IDs/diagnostics/raw
replay matched on the unchanged normal `&str` path. Both facades passed all thirteen
frozen pre-core hashes (298 tokens including EOF/all four modes); legacy
`Send + Sync` compiled/passed in the baseline. The 48 shared-core UTF-8 differentials
remain supplementary. P2 source-view metering and the added root repeated-view/
cancellation/chunk-boundary regression passed; the 23 F1 count includes that extra
regression beyond the agent's earlier 21 acceptance tests. No additional core
changes are planned; provenance anchors remain stable.

Product formatting/all-target Clippy (`--no-deps -- -D warnings`), 58 vendor script
tests, schema-2 vendor checker (87 files / 66 Rust sources / 1,972,891 bytes;
65 upstream + one local, eight modified / 57 unchanged upstream) and source
inventory (261 paths, +5 from F0) passed. Scripts: **310 discovered, 297 passed /
13 isolation skips**; explicit byte/visitor/codec **23 / 43 / 24 passed**, no skips,
covering all 310 unique tests across lanes. Current preservation passed **708
library tests (191 ignored), 18 adapter + 8 engine** and explicit **165 reference +
3 native** tests. With the 17 Ruff opt-ins, **all 185 explicit gates passed**,
including known-limit assertions—not 185 parity matches. P2 source-view accounting
is closed; final read-only review found no material P1/P2/P3 findings and new
schema-2 guards passed. No compilation or source-fault proof concern remains for
the bounded lexer goal. Offline checkout consumer passed with fresh **105-package**
lock resolution, **one native TypeScript public-API test**, five contained Ruff
crates, ABI **0.1.5** and source-hash rechecks. Its tested snapshot is
`2cea3f996bf4a0e0cbbfd242b681331fb2208a3f0e6ac1fba2e4e81472869c6e`,
not a Git revision or final-docs attestation. Its owned cache `TMPDIR` was cleaned,
none left. Guarded preflight found zero blockers/protected outputs, normal
`debug`/`tmp` only; cleanup removed **1,360,498,688 estimated allocated bytes
(~1.27 GiB)**. Target absent, follow-up **`already_clean`**, **no Cargo afterward**.
No owned debug/test artifacts remain; root cache parent empty, `.ideomancer/` JS
artifacts/global caches untouched. Final source/Git/helper checks are read-only,
without rebuilding. F1 does not prove byte parser
input, AST/debug construction, CPython admission, F2 or full G4; it grants no
approval for further implementation or version/product-policy changes.
Existing CI ordinary root tests
select the new test modules; no new public backend/runtime Python path.
Actual pre-F1 HEAD was user-reported `fdf4e58` (facts-6 commit, initially clean/ahead
one), not `523cd7b`; F1 work was then uncommitted and unstaged, with no agent commits or
pushes. Earlier
HEAD/uncommitted/cache receipts below are historical.

**Historical F0 evidence:** the read-only reference checker has 219 named inputs (107 accepted / 112 failures)
and 53 AST-attribute control relationships, including admitted debug f-strings with
malformed comment bytes and comment-free debug constants. This is not native parity.
F0 validation passed: 219 expected outcomes/AST calls, 20 debug cases; isolated
byte **23 passed**, no skips. Discovery **286 tests: 273 passed / 13 isolation
skips**; isolated byte/visitor/codec **23 / 43 / 24 passed**, no skips, covering all
286 unique tests across lanes. Source **256 paths**, unchanged vendor
**85/65/1,882,473 bytes** and Git whitespace checks passed. Independent architecture
review found no blocking correction; at F0 handoff, F1 typed scalar/error/EOF and
lookahead/rewind were future obligations. F2 BOM-coordinate anchors remain open.
No Rust/consumer rerun was needed for scripts/docs/CI-only F0; no native-engine or
vendor change. Helper **`already_clean`**, no fresh cache removal needed; the unique
owned `TMPDIR` run was cleaned with none left. Final post-doc verification uses only
pure-Python source/helper and Git checks, no rebuild. Facts-7 validation/cleanup
below is historical, including its uncommitted-work/HEAD `523cd7b` observation.
Preserve current work, profiles, code/data and runtime policy.

### API / Interfaces

`parse_batch` remains classification-only. `extract_fact_candidates` returns bounded
generic facts/IDs/diagnostics and per-file status with a module baseline, not an AST
or source-excerpt dump. Literal retention is limited to existing bounded API
path/prefix/method metadata; tags, options, descriptions and all other literal
payloads remain redacted. `analysis/python_facts.rs` supplies
common Fact/Warning records, IDs, signature/import/warning helpers and a transactional
bounded sink. Projection/scalars are declared once in `analysis.rs`. Tree-sitter
private policy 15 uses common records/IDs/signatures but retains its CST-specific
collector, finalization and import encoder; this is not complete backend unification.
Generic `CallObservation` owns an optional preceding fact with an ASCII payload;
shared `Projection` has no framework fields. The old CST collector still supplies
`None` and retains its original admission rules.

Private optional `Failure` certificates carry an exception enum and helper line;
their formatter is exactly `<Class> at line <N>; source not analyzed`.
`CandidateFile.failure` is present only when certified; legacy `failure_line` may
instead be a physical decoder/parser location and is not itself a certificate.
`FactStatus::ParseFailure` covers certified `UnicodeDecodeError`, `SyntaxError`
covers syntax certificates but also legacy uncertified contextual errors.
Contextual type-comment `Error::Syntax` keeps its status/line and `failure: None`:
placement/line oracles do not prove every concrete CPython exception subclass.
The shared inspector and closed source-failure whitelist supply certificates;
arbitrary syntax errors and physical UTF-8 lines do not. `IndentationError`, `TabError` and `ValueError` enum
variants are vocabulary only, not implemented parity. The report's diagnostics
remain semantic warnings; there is no new public `parse_failure` emission.

### Data Flow

Captured bytes pass existing input/lexical gates, then one Ruff parse with explicit
PY312 and `with_ast_only(true)`. After that parse, shared `failures::inspect` uses
tokens/source spellings/diagnostic ranges only, never AST access, including recovery
ASTs. Both diagnostic channels must be empty **and** shared compatibility admission
must succeed before a callback consumes the validated borrowed AST. Classification
must inspect `Admission`, not only `RuffSyntax::AcceptedByRuff`. No diagnostic waiver,
reparse, source rewrite or AST escape is allowed. Hash original bytes (including
BOM/cookies); all lexer/parser/
literal/span operations use the same decoded UTF-8 view. Original limits remain
1 MiB/file and 16 MiB/run; decoded limits are 2 MiB/file and 32 MiB/run. Shared
frontend admission gates raw identifiers against static Unicode-15 XID membership
before using
Ruff's whole-name NFKC, never compiler/latest-Unicode properties. A separately
accounted contextual type-comment token/statement prepass corrects ranges before
fact lines/IDs, without parsing payloads or rewalking expressions. Bounded
normalization separates render and visit edges, preserving
descendant calls even through opaque/clipped shapes and helper-order alias effects:
decorator calls replay after the body, before return annotations/type-parameter
bounds, while decorator metadata emits early, before function signatures/class
bases. Return-annotation calls follow body imports, not source order. Function type-parameter
bound calls replay after body/return annotations; class bounds replay after the body.
Observations stay unresolved until replay, so body imports affect resolution;
constraints use tuple bounds. The observation-only header helper avoids rendering
an unused root shape. Match traversal is subject, pattern, guard, body; mapping
  patterns visit all keys before all patterns. Type aliases visit name, type parameters,
value under the same owner; reusing an import alias name does not invalidate it.
No pattern/capture/type-alias/type-parameter facts, bindings, scopes or alias-map
mutations are invented. File emission is
transactional. Source working regions are scoped per statement/expression; persistent
projection maps charge retained aliases, including overwrite-shrink adjustments.
Existing node/edge accounting, including class-pattern wrappers, remains in force.
An `include_router` preceding fact emits at replay immediately before its call,
using the replay owner; captured scopes/nodes are not retained. A token keyword
index corrects Ruff's decorator-inclusive declaration ranges, including async defs.
The raw Unicode-15, decimal-4300 and named-escape guards now live in the shared
frontend rather than fact indexing. Inspector frame stacks are capped at 256;
temporary storage is precharged under a 32 MiB compatibility cap and cancellation
uses `Checkpoint::Compatibility`. Cumulative original/decoded reservations remain
unchanged. Unproved mixed-family/actual-type-comment precedence rejects as
`UnsupportedSyntax` without a certificate and with zero validated callbacks;
arbitrary Ruff errors and unsupported versions remain uncertified rejections.

### Edge Cases

- Admitted: functions/async functions/classes/nested owners, full signatures,
  annotations/defaults/bases/class keywords and header/decorator calls; relative,
  star and future imports; Assign/AnnAssign/class attributes/chained/destructured
  writes; ordinary control flow, try, async for/with, raise/assert/augmented writes/
  deletion; all Python 3.12 generic expression families, including lambdas,
  comprehensions/generators, await/yield/walrus and f-strings; all eight match pattern
  forms with case guards/bodies, type aliases and function/async-function/class type
  parameters. AST-only top-level return/jumps are allowed when the parser accepts
  them, not executed or compile-validated.
- G3: helper-compatible decorator facts and function/async-function CLI/job/API
  route metadata/diagnostics; class decorators emit facts/calls only, no discovery.
  FastAPI host/APIRouter prefix assignments, `include_router` preludes and
  multi-target mutations are supported. Unknown/dynamic properties emit helper-null,
  `supported: false` and diagnostics as applicable, not whole-file exclusions.
- Admitted compatibility profile: raw Unicode-15 identifiers, active named text
  escapes and contextual type comments including ignores. Static name lookup uses
  canonical names, all 473 official aliases and algorithmic CJK/Hangul names;
  explicit names/aliases fold ASCII case, algorithmic names are case-sensitive.
  Named sequences are not single-code-point escapes. Raw/bytes/escaped-backslash
  text remains distinct from active escapes. Actual type comments inside f-string
  replacement fields remain explicitly unsupported pending exact error locations;
  proven ignore markers there remain admitted. A separate finite category is
  `actual type comment in parameter expression with unresolved complex prefix`:
  internal annotation/default comments with active lambda/if/else/for/async/yield
  prefixes. The constant-space cancellable token scan clears complex state when
  its containing delimiter closes and does not carry completed annotations into
  defaults; opaque f-strings do not contaminate the prefix. Closed complex
  subexpressions, trailing type-comment attachment and ignores are not excluded by
  that rule; misplaced actual type comments still fail contextual syntax checks.
  Nonzero decimal integers over 4300 digits exclude underscores
  from the count; all-zero, base-prefixed, float and imaginary forms are exempt.
  Exceeding this bound now has a proved syntax failure, not an unsupported outcome.
  The 4300 limit follows the bounded CPython 3.12.11 oracle, not a narrowing of
  production's Python >=3.12 contract.
- Source-backed `TextPart` decoding admits ordinary/u/raw/triple/adjacent text,
  escapes and newline normalization, preserving surrogates as Python code points.
  Do not use Ruff's decoded strings: they replace lone surrogates. Routes retain at
  most 2048 Python code points; prefixes at most 128, with the exact nonempty
  `(?:/[a-z0-9_{}-]+){1,8}` grammar (empty/root handling remains caller policy).
  Bytes, f-strings and non-direct constants produce dynamic metadata, not file
  exclusions. `AsciiJson.points` encodes inner JSON; existing ID outer escaping
  remains intact, with no global Fact/String change. Router host/prefix assignment
  targets are limited to 128 normalized Python characters, not UTF-8 bytes.
- HTTP methods use a fixed seven-byte buffer and ASCII plus Unicode 15's four
  preimages: dotless i, long s and the two ST ligatures. Exhaustive trusted CPython
  3.12.11/Unicode 15 checks cover all `0x110000` code points, including no empty
  uppercase mappings; method recognition does not need general uppercase tables.
- The historical frontend-3 profile decoded UTF-8 by default, BOM/eligible cookies and finite Latin-1 aliases;
  code on the first line blocks a second-line cookie, and a BOM/non-UTF-8 cookie
  conflict is syntax failure. Known other codecs remain unsupported, unknown
  registry membership unresolved, not a fabricated syntax error. Strict UTF-8
  reports the offending physical byte line (sentinel zero for BOM conflicts and
  registry-alias decode failures), not generally CPython's PEG/opening-token line.
  Four explicit known differences cover two multiline locations and two malformed
  comment-byte cases CPython admits. Original-byte hashes never use the decoded
  Latin-1 buffer. Full encoding/failure closure remains open.
- Malformed active hex, `\u`, `\U` and named escapes in ordinary strings report
  that token's opening line,
  including adjacent literals. F-string text errors are deferred to the matching
  closing token, so nested ordinary/f-string failures take precedence over outer
  invalid text. Format-spec decoding failures certify `UnicodeDecodeError` at line
  zero even in raw formats. Format-field depth is three (the fourth nested
  replacement rejects); nested f-strings reset depth. These finite checks are not
  a compiler-semantic validator or complete failure parity.
- Class patterns such as `Record()`, `FastAPI()` and `APIRouter()` are syntax, not
  constructor calls. The vendor pattern patch adds bare f-string mapping and
  pattern-start admission only with `ast_only=true`; both constructors still
  default to false. Preserve valid default forms, including upstream singleton
  f-string first-element acceptance. An independent mandatory-comma correction
  rejects malformed sequences previously accepted erroneously in **both modes**,
  including default mode. State this exception honestly; do not claim all default
  behavior is unchanged. This is grammar policy, not recovery, a diagnostic waiver
  or source rewrite. Malformed controls require zero validated callbacks.
- The vendor statement patch adds TypeVarTuple/ParamSpec default version guards
  matching TypeVar: all three produce PY312 version errors independently of
  `ast_only`; PY313 accepts defaults. Classification-only `parse_batch` remains
  Pending, not proof of full target-version parity.
- Semantic bounds: 200000 nodes, depth 256, 400000 edges, 100000 facts, 100000
  warnings, 32 MiB working and 32 MiB output, in addition to existing input/lexical
  bounds. Parsing and AST destruction are uninterruptible; cooperative accounting
  is not an RSS/stack sandbox or hard deadline. Complete Unicode/encoding/failure,
  resource and full G2–G6 closure remain open; PY312 alone proves no compatibility.
- Standing architecture constraint for unchanged text input: malformed non-ASCII UTF-8 comment bytes admitted by CPython
   cannot reach unchanged Ruff's `&str` interface without rewriting. Do not repair
  source to force admission. Bounded F2 now authorizes private parser/source/debug
  experimentation; production expansion still needs separate approval. It does not authorize
  narrowing production. Existing codec, type-comment and platform/resource gaps stay open.

### Example usage

**Current frontend-5/facts-7 finite visitor gate:** review
`docs/python-visitor-contract.json` and `docs/python-visitor-witnesses.json` with
`scripts/check_python_visitor_contract.py`, `scripts/test_python_visitor_contract.py`
and `src/analysis/python_parity/ruff_visitor_batch.rs`. The closed inventory has
111 modern classes (108 Module-domain; three other roots outside scope), 188
fields and 147 in-domain node-bearing fields: 130 obligations with case-unique
observable call inputs and 17 structural population/neutral witnesses, **not 130
independent proofs**. Ten field-order obligations establish distinguishable inputs,
not output order. Require the separate complete helper/Ruff facts/IDs/diagnostics
and raw unsorted replay oracle; sorted facts alone cannot prove order.

Use installed trusted exact CPython 3.12.11, without provisioning:

```sh
python3.12 -I -S -B scripts/check_python_visitor_contract.py
python3.12 -I -S -B scripts/test_python_visitor_contract.py
```

CI adds these isolated gates. The existing explicit Ruff gate selects the visitor
oracle as well as all prior Ruff oracles; retain the reference/native gates too.
Twenty cross-family witnesses cover markers, every argument annotation/default
group, async/class/decorator/type-bound alias replay, multi-generator comprehensions,
interleaved callee/star/keyword groups, optional children, f-strings and labelled
hidden metadata beyond rendering caps. No visitor/normalizer rewrite, framework
semantics, dependency or public API/default change is part of this batch.

After both parser fixes, **108 Ruff tests passed, including 17 opt-in tests**.
**344 prior + 20 new = 364** positives matched complete arrays/IDs/diagnostics/raw
replay; all prior failure/Unicode/codec and **787-outcome contextual** oracles
passed. Checker, all three visitor tests, both-constructor/both-mode pattern
controls and **34 vendor script tests** passed. Product formatting and all-target
Clippy **`--no-deps -- -D warnings`** passed. Scripts: **263 discovered, 257 passed,
six isolation-required skips**; isolated visitor **43** and codec **24** passed
without skips. Combined lanes cover **all 263 unique tests**, not 263
discovery-lane passes. Updated vendor integrity and the **253-path** source check
passed; data, dependencies and license terms are unchanged.

The earlier singleton-sequence control now expects pre-existing singleton-first
acceptance for false/true AST-only settings in both constructors. The predicate
patch adds AST-only class-first/later-sequence admission, not singleton-first
elements. The real missing-separator bug
was fixed and controls pass in both modes/constructors with malformed zero-callback
checks, not by weakening tests. Actual differences are narrow parser predicates/
separators and proof files, **not a visitor/normalizer rewrite**. No further code
changes are planned. Preservation passed **685 library tests / 191 ignored**, **18
adapter + 8 engine**, and **165 reference + 3 native** opt-ins. With **17 Ruff
opt-ins**, **185 explicit gates passed**, including known-limit assertions—not all
parity matches. **G2/G3 PRIVATE IMPLEMENTATION COMPLETE/CLOSED** for the current
admitted Python 3.12 Module-AST lane. Current local macOS / Rust 1.89 delivery
closeout passed: offline consumer fresh **105-package** lock, **one native TypeScript
public-API test**, five contained Ruff crates, ABI **0.1.5** and source-hash rechecks.
Its snapshot is
`0e71afaa639a38f3ca0022726dc24bb24257eee8a01845ac7f36900fe4471f60`,
not an actual Git revision or later-documentation byte attestation. Configured
unique owned cache `TMPDIR` cleaned, none left. Guarded preflight: **zero blockers /
zero protected outputs**, normal `debug`/`tmp` only. Cleanup removed
**1,374,564,352 estimated allocated bytes (~1.28 GiB)**; target absent, follow-up
`already_clean`, no Cargo afterward. No owned debug/test artifacts remain;
`.ideomancer/` JS artifacts/global caches were untouched. Source **253**, vendor
**85/65/1,882,473 bytes** and Git diff checks passed before final docs. Final
source/Git/helper checks are read-only, no rebuild. Nothing staged, committed or
pushed; HEAD is `523cd7b`. Local delivery passes are not hosted/platform or full
production approval; facts-6 ~1.28 GiB cleanup receipts remain historical.

Visitor-checkpoint source inventory: **253 paths** (+5); F0 adds three paths for
**256**, verified by the F0 source gate. Vendor: **85 files / 65 sources /
1,882,473 bytes**, same four patched files and 65-source pristine closure. Patch
SHA-256: `e79a66530f58f63371c0423f5f0469ff82f9b0193f57b6ba8672c3c33aa4e90e`;
provenance anchor: `b8246ec2c0911719ddd715f80dac504795c97f70ab828bd4375d18538c237ee0`.
All facts-5/6 and current work remains uncommitted at actual HEAD `523cd7b`.

The completed preservation checkpoint supports the bounded conclusion: “Private implementation
complete for current admitted Python 3.12 Module-AST lane: closed class/field
inventory + full-output/raw-replay coverage; not complete Python compatibility,
G4 bytes/admission/failure/resource equivalence, or production cutover.” G4 version
parity is also open; G5/G6 public integration/cutover is not approved. Do not label
the named G2 visitor inventory or G3 metadata implementation in progress; local
consumer/cleanup delivery closeout is also complete.

**Historical prior checkpoint STOP (superseded for F0 and bounded F1 only):** “STOP parity
expansion after this bounded gate.” The user explicitly selected full replacement
and authorized the recommended bounded feasibility/version investigation; read the
ADR and current direction above. F1 and bounded F2 are now authorized; production
changes still need separate approval. Contextual for/with/class suite
type-comment errors can be `IndentationError`; legacy `Error::Syntax` fields
intentionally keep `failure: None`. Never invent placeholder exception certificates.
Another PEG parser alone cannot close arbitrary type-comment locations/classes;
this is G4, not new visitor work. Never silently narrow
production or infer G4 implementation/G5/cutover approval from F0. See the visitor and F0 ledgers in
`docs/python-analysis.md` for completed local closeout and open G4–G6 decisions.

**Historical frontend-4/facts-6 contract and validation follow.** These receipts do
not establish current acceptance or cache state. That batch decodes natively without a Python
runtime. The pinned exact CPython 3.12.11 / Unicode 15 profile has 70 literal
256-code-point tables (17,920 positions); 62 ASCII-identity tables, including the
Latin-1 family table, are admitted alongside strict ASCII and existing UTF-8/
Latin-1 fast paths. Seven EBCDIC tables and cp864 are excluded. Of 23 tables with
undefined bytes, 21 are admitted; undefined positions still fail strict decoding.
Maximum defined UTF-8 expansion is three. The 445 combined names preserve all
326 exact stdlib aliases, including the unreachable `csHPRoman8` typo.

Keep historical `normal_name` before the BOM gate before pinned registry lookup;
dot fallback is alias-only. UTF-8-SIG equivalence is source-context-only after
that gate, not general codec identity. Unknown names remain unresolved; known
unsupported multibyte/stateful codecs and eight excluded tables have no exact
failure certificate. Non-text/undefined codecs, ASCII high bytes, undefined table
positions, BOM conflicts and registry-alias UTF-8 decode failures use the closed
SyntaxError-at-0 whitelist. Root raw-NUL rejection precedes decoding/cookies;
generic `source::decode` preserves NUL for data-oracle use.

Validate/count before exact once-only successful reservation and allocation;
ASCII may borrow for any admitted encoding. Test borrowing via `Cow::Borrowed`,
not encoding identity. All ranges use the same unchanged decoded UTF-8 view;
hash original bytes, never rewrite newlines or grammar. Existing original
1 MiB/file / 16 MiB/run and decoded 2 MiB/file / 32 MiB/run caps remain;
three-byte expansion can reach ResourceLimit before parsing. The UTF-8-comment/
`&str` architecture stop, contextual type-comment exclusions and complete failure/
resource gaps remain open. Public production Python >=3.12 is unchanged.

For data maintenance, inspect `codecs312/PROVENANCE.md`, structural stateless
decode/stream/incremental/getregentry audit and 123 installed stdlib source-file
hashes together. These do not attest native binaries or prove byte-identical
upstream source. Use exact trusted installed 3.12.11 / UCD 15 with `-I -S -B` for scripts
`generate_python_codecs312.py --check`, `check_python_codecs312.py` and
`test_python_codecs312.py`; generation is offline, without package installation/
downloads. CI runs the isolated generator check, independent checker and codec
suite with `-I -S -B`. These tool/oracle pins do not narrow production Python >=3.12.
Code/data/scripts/manifest/
provenance/NOTICES/LICENSE are fingerprinted. The Git source closure is 248 paths
(11 additions to 237). Preserve the full PSF/historical license and all 71 module
headers/legal mapping comments in NOTICES, alongside existing Unicode notices;
raw stdlib modules are not embedded and derived data are not MIT-relicensed.

**Historical facts-6 validation:** all **104 Ruff tests passed, including 16 opt-in tests**,
after the initial 17 focused codec passes. Codec oracles cover 15,872 table positions + 256 ASCII,
63 mixed streams, 112 AST-location comparisons, 112 complete encoded positive
fact/raw-order cases, 84 certified helper SyntaxError-at-0 negatives and 10
uncertified controls (eight helper errors, two helper admissions). All **232
preserved + 112 new = 344** complete positive fact/raw-order cases passed, plus
32 prior negatives, 64 actual-helper cases (53 certified, six ambiguous, five
parser-only), 356 module failure outcomes, 787 type-comment outcomes and Unicode/
source/HTTP gates. Product package formatting, all-target Clippy
(`--no-deps -- -D warnings`), source integrity at 248 paths and vendor integrity
at 85 files / 65 source files / 1,881,065 bytes passed.

Global script discovery: **216 tests, 211 passed, five skipped** for isolated
profile requirements. Explicit `-I -S -B` codec suite: **24 passed, none skipped**;
generator check and independent checker (`license_verified: true`) passed with
those flags, also used in CI. Combined lanes cover all 216 unique script tests,
not 216 default-lane passes.

The test `Result` alias compile issue was fixed before the 17 focused passes.
A later root-NUL assertion was corrected from Ruff `StructuredSyntax` to explicit
`InvalidSource` / `NotParsed`, a SyntaxError-at-0 certificate and zero validated
callbacks: this checks intended earlier rejection, not a weakened test. Review
found only a stale facts-5 policy assertion, now facts-6; both full 104-Ruff and
682-library suites passed after corrections with no engine/codec bug or blocker.
Broader gates passed **682 library tests / 190 ignored**, **18 adapter + 8
engine**, and **165 reference + 3 native** explicit opt-in tests. With 16 Ruff
opt-ins, **184 explicit tests** passed, including known-limit assertions—not all
parity matches. Original-hash module baselines, source guards and baseline counts
remain checked. No further code changes are planned.
Local macOS / Rust 1.89 results are not hosted validation, which remains unknown.
Product formatting passed before the current offline consumer, which passed
fresh 105-package lock resolution and one native TypeScript public-API test,
with five Ruff crates contained, ABI 0.1.5 and source hashes rechecked. The tested
content snapshot is
`74e8525de0cb80679435734c0c0ab6f374c2c6818f2008bd67a0fb5064799dc1`,
not an actual Git revision or later-documentation attestation. The 248-path source
check matched that snapshot before final documentation edits; Git whitespace
checks passed.

Its unique owned cache `TMPDIR` was cleaned with no retained scratch. Guarded
preflight found zero active blockers/protected outputs, normal `debug`/`tmp` only;
apply removed **1,372,758,016 estimated allocated bytes (~1.28 GiB)**. `target/`
was absent and follow-up reported `already_clean`; no Cargo ran afterward. The
owned cache parent was empty, no debugging/test artifacts were retained, and
`.ideomancer/` JS artifacts/global caches were untouched. Final source/Git/cache
verification is read-only, without rebuilding. All codec-family and prior facts-5
work remains uncommitted at actual HEAD `523cd7b`; the facts-5 ~1.27 GiB cleanup
is historical only, separate from the current ~1.28 GiB removal.

**Historical checkpoint examples and evidence follow.** Their results and cache
receipts do not establish frontend-4/facts-6 acceptance or current cache state.

For developer validation, use the existing `--lib analysis::python_ruff -- --ignored`
oracle command above with a trusted Python 3.12 interpreter. Keep the existing active
Rust 1.89 compiler, `RUSTUP_AUTO_INSTALL=0`, two jobs/threads and package-only formatting.
There is no new public CLI/backend selector. The historical facts-2 focused checkpoint
was 31 Ruff tests, including 77 complete-array/raw-order cases on trusted Python
3.12.11: 75 base fixtures plus two metadata/BOM cases, preserving the old 51 and
adding 26 structured cases. At that checkpoint the 18-case acceptance oracle
(previously 16) checked both new CPython/Ruff admission disagreements against the
fact guard; the then-open bare mapping-key gap separately asserted zero callbacks
and was not a matching case. Facts-4's vendor patch supersedes that gap.
The historical facts-3 checkpoint passed 117 complete facts/IDs/diagnostics/raw-trace
cases (all previous 77 plus 40 G3 cases). The corrected count fixture explicitly
passed with 603 final deduplicated facts versus 604 raw observations. Literal-decoder
unit checks and the exhaustive HTTP-method oracle passed. Product package formatting
and Clippy `-D warnings` passed after the `StringLiteralFlags` API fix; the 19
unmodified vendor compiler warnings remain outside product `--no-deps` Clippy policy.
These results describe facts-3 only, not the current batch's validation.

**Historical facts-4 evidence:** all **75 Ruff tests**, including **nine opt-in tests**,
passed. All **117 preserved + 71 new = 188** complete positive facts/IDs/diagnostics/
raw-order cases and **32 negative matching-line cases** passed (16 new multiline
named-escape cases). The **787-case contextual oracle** passed its asserted
outcomes, including finite exclusions—not 787 parity matches. Four known UTF-8
differences are tested separately. Exhaustive Unicode (1,114,112 membership points,
190,293 name probes), source and HTTP-method oracles passed.

Broader results: **660** library tests passed (**183 ignored**, not counted as
passes), **18 adapter + 8 engine**, **165 reference + 3 native** explicit tests,
**192 script tests**, exhaustive data checker, vendor/source integrity and product
formatting passed. The **177 explicit tests** (165 + 3 + 9) include known-difference
assertions; do not call them all parity matches. The first broad command timed out
at 200 seconds; processes were checked stopped and exact owned temporary data
removed. Its ten-minute rerun completed all tests before a single Clippy
`nonminimal_bool` finding in the parameter lookahead; no test failed.

**Historical facts-4 final reruns passed:** after the equivalent boolean simplification,
product formatting, all eight type-comment tests (including the 787-case oracle)
and all-target product Clippy with `--no-deps -- -D warnings` passed. The offline
exported-checkout consumer passed fresh 105-package resolution and one full
independent native TypeScript public-API test, including five-crate containment,
ABI 0.1.5 and source-hash rechecks. Its explicitly configured unique owned scratch
was cleaned. The tested snapshot is not an actual Git commit and predates final
documentation edits; see the Python ledger for its hash and guarded cache-cleanup
record. These historical facts-4 results cannot satisfy current-tree gates and
are not production cutover approval.

**Historical prior facts-5 validation:** the broad run passed **670 library tests / 186
ignored**, **18 adapter + 8 engine** tests and the corrected policy assertion.
The initial focused run had 87 passes and one stale facts-4 assertion among 88 tests;
that assertion was corrected to facts-5. Explicit opt-in gates passed
**165 reference + 3 native + 12 Ruff = 180** across initial/final runs, including known-difference
assertions, not 180 parity matches. Scripts passed **192** tests; vendor integrity
passed at **85 files / 65 source files / 1,881,065 bytes** and source integrity at
**237 paths**. Broad product formatting and all-target Clippy passed.

After the broad run, the conservative metadata fix stopped synthesizing syntax
certificates for contextual type-comment errors. Final gates passed all **eight
failure-batch tests** (including the new ordinary
`contextual_locations_do_not_fabricate_exception_certificates` regression and
64-helper/44-positive oracles), all **eight type-comment tests** (including 787
outcomes), product formatting and all-target product Clippy. The broader count
remains 670 plus one added regression passed focused, not a full 671-test run or
a single full 89-test Ruff run. Final read-only review found no material P0–P3
findings after the earlier precedence fix.

Passing oracles cover 356 module outcomes (312 exact admission/certificates, 39
ambiguous, five parser-only), 64 actual-helper failure cases (53 certified, six
ambiguous, five parser-only), and 44 new + 188 preserved = 232 complete positive
facts/IDs/diagnostics/raw-order cases. The 32 prior negatives, 787-case contextual
oracle and exhaustive Unicode/source/HTTP checks passed. Original-hash module
baselines, rollback without failed warnings and siblings in both orders passed.
Do not call ambiguous/parser-only assertions parity. The facts-4 checkpoint was
user-committed at `523cd7b`, observed clean before this batch; its 1.41 GiB cleanup
is historical. That checkpoint's offline consumer passed fresh 105-package lock
resolution and one native TypeScript public-API test, with all five Ruff crates
contained, ABI 0.1.5 and source hashes rechecked. Its unique owned cache `TMPDIR`
was automatically cleaned. Guarded helper preflight found zero active blockers
and zero protected outputs, with only normal `debug`/`tmp` entries. Cleanup removed
**1,363,083,264 estimated allocated bytes (~1.27 GiB)**; `target/` was absent and
follow-up reported `already_clean`. No Cargo ran after cleanup. No debugging/test
artifacts were retained; the owned cache parent was empty, and existing
`.ideomancer/` JS outputs and global caches were untouched.

Changes remain uncommitted at HEAD `523cd7b`. The tested consumer snapshot (hash in
the Python ledger) is not a Git revision and does not attest later documentation
bytes. Final 237-path inventory and Git whitespace checks passed; read-only helper
verification reported `already_clean`, without running Cargo or rebuilding.

That checkpoint's source inventory was **237 paths** (two new failure modules). Vendor
provenance is **85 files / 65 source files / 1,881,065 bytes**, with the four-source-file patch and reversal
anchors. The five local crates, manifests/dependency pins and Git-source delivery
are unchanged. Unicode data/notices, generator/check scripts and manifest belong
to the implementation fingerprint/source closure; never silently regenerate them
using a different Python/Unicode version.

### Related files

- `src/analysis/python_ruff/{codecs312,source}.rs` and
  `codecs312/{PROVENANCE.md,manifest.json,NOTICES.md,LICENSE.txt}`: codec boundary.
- `scripts/{generate,check,test}_python_codecs312.py`,
  `src/analysis/python_parity/ruff_codec_batch.rs`: isolated profile and encoded oracles.

See `docs/python-analysis.md` for the completion ledger and historical Tree-sitter/
Ruff probes; `src/analysis/python_ruff/{failures,facts,expressions,metadata,literals,source,type_comments,unicode15}.rs`
and `python_ruff/unicode15/PROVENANCE.md` for the candidate/data contract;
`src/analysis/python_facts.rs` and `src/analysis/python_native/{projection,scalars}.rs`
for shared primitives. Keep fixtures generic; consumer-private source/paths stay out.
`src/analysis/python_parity/ruff_failure_batch.rs` checks actual-helper failure
records, module baselines and sibling isolation; the separate ignored Ruff gate
above selects it as well as the existing compatibility oracles.

## Finish the feature

Read `.agents/skills/ideomancer-feature-closeout/SKILL.md` from the repository root.
Validation results and cache cleanup
must be recorded before a completed feature is handed off. Never claim passing
checks that were ignored, unavailable or not executed.
