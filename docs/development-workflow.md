# Resource-Bounded Development And Feature Closeout

Use focused validation during implementation, broaden it at a meaningful feature
boundary, then remove the disposable build cache. Reusing a target directory is
not sufficient: compiler variants, test binaries, debug data and incremental state
can accumulate even in one directory.

## Overview

Distribution is approved personal/company Git source, not registry publication.
Root `publish = false`; five local Ruff crates and their notices/maintained patches travel
in the checkout. No external fork, submodule or unpublished registry-version family
is needed. Private consumer material still stays outside generic source.

## Repository-local skills

Root `AGENTS.md` directs coding agents to these files, with direct-read fallback
when their harness does not discover project skills:

- `.agents/skills/ideomancer-development/SKILL.md`
- `.agents/skills/ideomancer-feature-closeout/SKILL.md`

They are Git-distributed developer guidance, intentionally excluded from the Cargo
source package. They do not alter the runtime prompts under `skills/`, global
harness configuration or tool permissions. Guidance is not an automatic scheduler;
an agent/operator must invoke the closeout command and report its outcome.

## Small development builds

The root manifest uses line-table-only debug information and disables incremental
compilation in both development and test profiles. This keeps source locations in
backtraces but reduces debugger detail and may slow rebuilds. Release settings are
unchanged. These are root-project profiles, not settings imposed on consumers.

Use one installed toolchain and `target/` per feature by default, with at most two
Cargo jobs/test threads. Do not introduce per-case build caches or arbitrary
`CARGO_TARGET_DIR` overrides. Changing profiles without first cleaning leaves old
artifacts behind; the transition should clean, validate the new settings, and clean
again at closeout. Do not rebuild just to prove that cleanup succeeded.

Set `RUSTUP_AUTO_INSTALL=0` for every Rust invocation, including version probes,
Cargo subcommands and delegated commands. Use the current installed active compiler
without a selector by default, for example `RUSTUP_AUTO_INSTALL=0 rustc --version`.
Before any explicit `+toolchain` selector, inspect the exact installed names with
`RUSTUP_AUTO_INSTALL=0 rustup toolchain list` (read-only). A reported compiler
version or the manifest MSRV does not prove that a matching alias is installed.
Missing toolchains must stop the command, never trigger automatic installation,
even for version probes. Tool installation/removal and global configuration changes
require separate explicit authorization.

| Work | During iteration | At closeout |
| --- | --- | --- |
| Rust behavior | Affected unit filter / integration target | Format, Clippy and broader affected regressions once |
| Python extraction | Focused parser/candidate tests | Explicit trusted Python oracle; ignored cases are not acceptance |
| Python Unicode data | Review pinned inputs, generator, tables, manifest and notices | `python3.12 -B scripts/check_python_unicode15.py` with exact CPython 3.12.11 / Unicode 15.0.0 |
| Scripts/guidance | Focused script tests; review-only for prose changes | All script tests for script behavior changes; applicable policy checks |
| Source paths | Review exact additions in `docs/source-files.txt` | `python3.12 -B scripts/check_checkout.py` |
| Vendored Ruff | Review pin, pristine source, policy diff, manifests and notices together | `python3.12 -B scripts/check_ruff_vendor.py` |
| Manifest/distribution | Focused policy tests | Independent checkout-consumer gate from the release guide, not a crate/archive build |
| Presentation | Focused HTML/model tests | Existing trusted renderer/browser checks where affected |

`make test` is a broad gate, not the edit loop. `make check` checks formatting and
all-target Clippy. Both default to two jobs; tests default to two test threads.
The makefile exports `RUSTUP_AUTO_INSTALL := 0` by default to child commands without
changing the global environment. Neither gate may install tools. Fetch reviewed
dependencies explicitly when offline input is unavailable instead of weakening
the test or silently changing versions.

## API / Interfaces

Format only root product code:
`RUSTUP_AUTO_INSTALL=0 cargo fmt --package ideomancer --check`.
Never use `cargo fmt --all`, which recursively touches local path dependencies.
Scope Clippy to product code with `--all-targets --no-deps -- -D warnings`.
The preserved Ruff sources are verified by hash and patch provenance instead of
product formatting/Clippy policy; upstream compiler warnings remain visible.
Current **F3e initialization failure-policy batch closure** follows the
[frozen five-item contract](python-analysis.md#f3e-initialization-failure-policy-batch-closure):
**ALL FIVE EXIT ITEMS PASS; FINITE F3e INITIALIZATION FAILURE-POLICY BATCH COMPLETE**.
**STOP INITIALIZATION SUBSTAGES**; no new features authorized by this closeout.
Initial library **1,156 PASS / 1 FAIL / 209 ignored, 946.60 s**: one old F3a test
still expected two NUL fixtures to be globally uncertified. Main changed only those
expectations to the strong initialization helper + exact NotParsed(NULL_BYTE), not
the strict rejection helper or grammar/version None controls. Runtime unchanged
since first focused compile. Final affected **byte_fact_tests 21 PASS / 6 ignored,
24.12 s** includes the whole corrected function and version controls; full library
was **not repeated**. **1,157 unique ordinary library PASS across broad + focused**
is coverage, not a single full green run. One broad run plus this proportional
test-only rerun satisfies preservation; do not demand another 14-minute full run.
After fix: **18 adapter_api (16.15 s) + 8 engine_api (1.05 s) PASS**; **203 explicit
PASS = 165 reference (225.43 s) + 3 native (1.13 s) + 35 Ruff (464.66 s)**, known
limits not all parity. Final fmt/all-target Clippy **PASS, 13.03 s**; pre-fix
integrated Clippy **PASS, 12.92 s**. Exact complete receipt centrally.
Main reports **39 ordinary focus PASS = 20 byte initialization (8 new / 12 old) +
5 private byte_facts (3 new / 2 old) + 14 byte-codec controls**. First format check/
all-target Clippy PASS. Independent oracle **PASS FIRST, 6.84 s**: all **16,128
positions**, **U=292**, **1,503 comparisons = 3 × U + 627**; prior +727 was an
arithmetic error. Final **U=292/C=1503** pins/all legacy oracles PASS; fixture inventory
**62 = 60 reviewed + 2 F3a NUL occurrences**, not unique bytes. Deduplicated output
**598 Ruff successes = 563 ordinary + 35 opt-ins**, not new cases. Source **301 PASS**;
vendor **99/67/2,392,196 bytes PASS**, schema 13/no patch 14. Priority review no
P0–P3 (reviewer ran no tests), Git diff check PASS. **Fresh consumer PASS**:
105 fresh-lock packages, one native TypeScript public-API test, five contained Ruff
crates, ABI 0.1.5/source-hash recheck. Exact SOURCE snapshot/limits centrally; not a
Git commit or later-prose attestation. Helper child/owned parent cleaned, none retained.
**Guarded cleanup PASS**: zero blockers/protected outputs; `cleaned`, Cargo code 0,
**1,491,353,600 estimated allocated bytes (~1.39 GiB)** removed, not exact APFS delta.
HEAD remains `d33a541` (`f3 d6`), dirty completed uncommitted D7 + E1 baseline;
closure unstaged/uncommitted, not clean/committed. Target **absent**, follow-up
`already_clean` / Git diff check PASS; **no Cargo after cleanup**, no owned artifacts.
no inherited consumer/cache PASS or fresh 501 script / 249 vendor-script claim.
Protected JS `.ideomancer/`, global caches/toolchains/other projects untouched.
Docs frozen for final **read-only source/vendor/Git/helper checks without rebuilding**.
Byte-facts-21 only; schema 13/no patch 14, vendor/parser/
codec data/resolver/scripts/helper/manifests/limits unchanged. No G4/public/default/
production/version narrowing. Docs-only editor runs no commands/gates/cleanup/Git writes.

**Historical completed, uncommitted E1 receipt follows**, not current closure validation.
At **F3e1**, changes private source-selection provenance and pre-parser eager
UTF-8 validation, not the public API or vendor. The
[E1 ledger](python-analysis.md#f3e1-initialization-provenance-and-eager-utf8)
records two logical checkpoints (not separate commits/intermediate-build claims),
strict bounded-window validation and retained cumulative compatibility charges.
Actual initial focus **24 PASS / 1 FAIL / 1 ignored** was corrected only for a
wrong guard-charge assertion; rerun **25 PASS / 1 ignored, 27.01 s** includes
23 new + 2 unrelated old tests. Source **27 PASS / 1 ignored** includes 11 new +
16 old. Initial oracle failed after 168 certificates on an existing reason mapping;
test-only correction then **PASS, 108.66 s**. Final matrix/pin revisions came later.
Final bounded **IMPLEMENTATION + DELIVERY PASS** after final valid-grammar matrix/outside pins:
full-project library **1,145 PASS / 208 ignored, 910.37 s ONCE** for shared selection,
not just Ruff; **18 adapter_api PASS, 15.97 s / 8 engine_api PASS, 1.08 s**.
All **202 explicit PASS = 165 reference (225.15 s) + 3 native (1.15 s) +
34 Ruff (465.37 s)**, known limits not all parity. Actual full-output count:
**585 Ruff ok = 551 ordinary + 34 opt-ins** across commands. All **784 negative
matrix / 88 outside / 364 normal / 639 byte positives PASS**, including exact old
codec/resource membership `[]`. Formatting/final all-target Clippy
**`--no-deps -- -D warnings` PASS, 12.31 s**; initial Clippy **PASS, 26.94 s** before
test pins, no lint failure. Core initialization/provenance unchanged since first
compile; test-only corrections above are not a first-try-all-validation claim.
Source **301 PASS (298 D7 + 3 E1 test/oracle paths)**, runtime files already
fingerprinted; unchanged vendor **99 files / 67 Rust / 2,392,196 bytes PASS**,
65 pristine / 14 modified / 51 unchanged upstream / 2 authored. Priority scoped-diff
and pinned-CPython review found no P0–P3, ran no tests. All scratch owned runs removed;
unchanged 501 script / 249 vendor-script suites not rerun, no fresh claims.
**Fresh consumer and guarded cleanup PASS** with exact snapshot/cleanup receipts
in the E1 ledger: 105 fresh-lock packages, one native TypeScript API test, five
contained Ruff crates, ABI 0.1.5 and source-hash recheck. SOURCE snapshot is not a
Git commit or later-prose attestation. Cleanup removed **1,475,084,288 estimated
allocated bytes (~1.37 GiB)**, not an exact APFS delta; helper child/owned parent
cleaned, no owned artifacts retained. **Docs frozen for main's final read-only
source/vendor/Git/helper checks, without rebuilding.** Byte-facts-20,
schema 13/no patch 14, vendor/scripts/data/helper/manifests/limits unchanged.
Actual HEAD **`d33a541` (`f3 d6`)** still; baseline **dirty completed uncommitted
D7**, current D7 + E1 unstaged/uncommitted, not clean or committed. Target absent,
follow-up `already_clean`, Git diff whitespace check PASS, no Cargo after cleanup;
protected JS `.ideomancer/`, global caches/toolchains/other projects untouched.
No inherited D7 consumer/cache PASS. This eight-file docs-only editor runs no
commands/gates/cleanup/Git writes.

**Historical completed, uncommitted D7 checkpoint follows**, not rebased; its
clean-tree/cache/receipt statements are not E1 validation.
At **F3d7**, a separate whole-module comment-sequence inspector in the
existing ignore module, after singleton/before D3. The
[D7 ledger](python-analysis.md#f3d7-comment-sequence-type-ignore-certificate)
owns exact proof, cumulative precharge/decline-timing caveat and receipts.
Actual focus **39 PASS / 2 harness FAIL**, corrected negative helper only, then
**41 PASS**; initial new/standalone oracles passed before the 64-line revision.
Final bounded **IMPLEMENTATION + DELIVERY PASS**: **528 ordinary Ruff / 33 ignored**, **26 API**,
all **201 explicit gates**, first fmt/Clippy, source/vendor; revised pins/64-line
cases and **616 matrices / 364 normal / 607 byte positives** verified. **561 unique
Ruff tests** across commands; known limits are not all parity. No full-project 1,122-library
claim; unchanged 501 script / 249 vendor-script tests not rerun.
Git-observed HEAD `d33a541` (`f3 d6`) contains complete D6; initially clean, new D7
unstaged/uncommitted. Byte-facts-19; source **298 (+1) PASS**,
schema 13/no patch 14. Fresh consumer/guarded cleanup **PASS** with snapshot limits
centrally; target absent, follow-up `already_clean`, no Cargo after cleanup.
No historical delivery/cache PASS inherited or owned artifacts retained.
This eight-file docs-only editor runs no commands/gates/cleanup/Git writes;
**docs frozen for main's final read-only source/vendor/Git/helper checks, without
rebuilding**. All owned TMP scratch removed. See the [obligation map](python-native-replacement-feasibility.md#central-obligation-map).

**Historical D6, now committed at `d33a541` (`f3 d6`):** following receipts/status
are D6 only, not D7. Preserve hashes/WORKTREE inputs.
At **F3d6**, the root-only single-sign shared assignment witness;
[D6 ledger](python-analysis.md#f3d6-single-sign-assignment-comment-witness) owns
independent D1/D3 proof/accounting and final bounded **implementation/delivery PASS** receipts:
**516 Ruff ordinary PASS / 32 ignored**, **26 API**, all **200 explicit gates**,
first formatting/Clippy and source/vendor PASS. **364 normal / 591 byte positives**
and **532 matrices/cross-pins PASS**; known limits are not all parity.
**548 unique Ruff tests** across commands, not the full-project **1,110** library
suite, which was not run. Unchanged historical 501 script / 249 vendor-script
tests not rerun. Fresh consumer/guarded cleanup **PASS** with snapshot limits
centrally; target absent, follow-up `already_clean`, no Cargo after cleanup; no
owned artifacts retained or historical consumer/cache PASS inherited. **Docs frozen
for main's final read-only source/vendor/Git/helper checks, without rebuilding.**
Git-observed HEAD `590faab` (`f3 d5`) contains complete D5;
initially clean, D6 unstaged/uncommitted. Byte-facts-18; 297 paths/schema 13 unchanged,
no patch 14. This docs-only editor runs no commands, gates, cleanup or Git writes.

**Historical D5, now committed at `590faab`:** following receipts/status are D5
only, not D6; preserve old hashes and WORKTREE inputs.
At **F3d5**, root-only standalone SP/TAB-prefix coverage; byte-facts-17.
[D5 ledger](python-analysis.md#f3d5-standalone-type-ignore-leading-sptab-prefix):
Final bounded implementation/delivery PASS: 504 ordinary Ruff / all 200 explicit gates,
26 API, lint/source/vendor. Full-project library suite not run; unchanged 501 script /
249 vendor-script tests not rerun. Fresh consumer/guarded cleanup PASS with snapshot
limits centrally; target absent, follow-up `already_clean`, no Cargo after cleanup.
Docs frozen for main's final read-only source/vendor/Git/helper checks, without
rebuilding; no new broader/public/production approval. Editor runs no gates.

**Historical D4, now committed at Git-observed HEAD `411c448` (`f3 d4`):**
following receipts/status are D4 only; preserve hashes/WORKTREE inputs. Initially
clean before new unstaged/uncommitted D5. No historical delivery PASS inherited.
At **F3d4**, root-only, independent closed pass-attached TYPE_IGNORE.
The [central ledger](python-analysis.md#f3d4-closed-pass-attached-type-ignore-certificate)
records final bounded **implementation/delivery PASS**: 1,089 Rust / 206 ignored, 18 adapter
/ 8 engine, 200 explicit gates, first actual fmt/Clippy and source/vendor checks.
Source **297 (+2 tests) PASS**; historical 501 Python / 249 vendor-script tests were
not rerun for D4. Fresh consumer/guarded cleanup **PASS** with snapshot limits
centrally; target absent, follow-up `already_clean`, no Cargo after cleanup, no owned
artifacts retained. Docs frozen for final read-only source/vendor/Git/helper checks,
without rebuilding; no broader/public/version/production approval. Git-observed HEAD `bc59087`
(`f3 complete`) contains complete D3; initially clean, D4 unstaged/uncommitted.
Byte-facts-16; schema 13 unchanged, no vendor/parser/limit/source-API change or
patch 14. Editor runs no commands/gates/cleanup; main supplies receipts.

**Historical D3, now committed at `bc59087`:** following status/cache/authorization
statements and receipts are preserved D3 history, not current D4 validation.
At **F3d3**, root-only: closed simple-assignment attached TYPE_IGNORE with
structural-only sharing in existing runtime files. **Schema 13 unchanged, no
fourteenth patch**; no vendor/scripts/data/parser/limits/source-API changes.
Preserve old hashes/maps/pristine/F2/WORKTREE inputs. The
[central F3d3 ledger](python-analysis.md#f3d3-closed-simple-assignment-attached-type-ignore-certificate)
owns exact interfaces/no-cookie proof and actual final bounded implementation/
delivery **PASS** receipts, including source **295 verified** and fresh unchanged
**501-test Python / 249 vendor-test** preservation. Post-lint full library was not
repeated; focused 60/all explicit reruns passed as detailed centrally. HEAD `7a3d02a`, subject
**`f3 d3`**, contains completed **F3d2**, not new F3d3. Initial F3d3 tree clean,
new F3d3 uncommitted/unstaged. Fresh consumer/guarded cleanup PASS with snapshot
limits centrally; target absent, follow-up `already_clean`, no Cargo after cleanup.
No inherited F3d2 consumer/cache PASS.
Byte-facts-15 leaves normal facts-7/frontend-5, production static-8 / selected
Python >=3.12 helper, API/schema/evidence/default/versions unchanged. No further
certificate/source-cookie API/public/version work/cutover or Git writes. **Docs frozen**
for main's final read-only Python/source, Git and helper checks, without rebuilding.
Editor runs no commands/gates/cleanup.

**Historical F3d2:** completed receipts remain centrally, now committed at `7a3d02a`;
subject text is not an attached-F3d3 commit. Prior HEAD/uncommitted/cache statements
and thirteenth WORKTREE input history stay historical, not rebased.

**Historical F3d1:** exact completed receipts remain centrally, now committed at
`3e3e638`; prior HEAD/uncommitted/cache statements are historical only. Preserve
old WORKTREE patch inputs/hashes, not rebased by later commits.

**Historical F3c10:** exact completed receipts remain centrally, now committed with
F3c9 at `ec4ae2c`; prior dirty/uncommitted/cache statements are historical only.
The thirteenth patch still starts from frozen F3c9 WORKTREE, not rebased by that commit.

**Historical F3c9 WORKTREE:** exact completed receipts remain centrally, still
uncommitted; clean pre-F3c9/absent-target statements are historical only. Preserve
all working bytes and patch input histories; later commits must not rebase them.

**Historical F3c8:** exact completed receipts remain centrally, now committed with
F3c7 at `be61383`; prior dirty/uncommitted/cache statements are historical only.

**Historical F3c7 WORKTREE:** exact completed receipts remain centrally, still
uncommitted. Earlier clean pre-F3c7/absent-target statements are historical only;
preserve all working bytes and patch history, not an inherited F3c8 PASS.

**Historical F3c6:** exact completed receipts remain centrally, now committed at
`bd6d0a4`; former HEAD/uncommitted/cache statements are historical only.

**Historical F3c5:** exact completed receipts remain centrally, now committed with
F3c4 at `7f1fc11`; earlier handoff/cache statements below are historical only.

**Historical completed, uncommitted F3c4 WORKTREE provenance/delivery follows.**
Its policy, authorization and validation/cache receipts are not current F3c5
validation or a Git commit.

At F3c4, **schema 7**: reverse the seventh sequence-construction delta
to exact F3c3 hashes/bytes first, then the six old layers. Keep six old patches/maps,
65 pristine anchors and historical F2 authored predecessors frozen. The
[central F3c4 ledger](python-analysis.md#f3c4-narrow-plain-listtupleset-expression-element-continuations)
owns exact three-path closure/hashes, architecture/proof and final bounded
implementation/domain-pin PASS receipts, plus fresh post-freeze consumer and
guarded-cleanup PASS with snapshot limits. All bounded F3c4 implementation/delivery
gates pass; target absent, follow-up `already_clean`, no Cargo afterward. No
historical F3c3 delivery PASS is inherited. Docs frozen for main's final read-only
Python/source, Git and helper checks, without rebuilding.
This docs-only task runs no commands,
scripts, Cargo, builds, tests or cleanup. Only plain list/tuple/set expression
continuations are newly approved, including open tuples/destructuring ASTs,
retaining arguments/parameters/decorators; no other families/generic resets or
profile/public/production/version work. Byte-facts-6 leaves normal frontend-5/
facts-7, production static-8 / selected Python >=3.12 helper, public API/schema/
evidence/default/versions unchanged. User-reported HEAD `85e9b40` (`decorator list
accounting`) is complete committed F3c3; F3c4 is uncommitted/
unstaged, no commit/push.

**Historical F3c3 provenance/delivery follows.** All policy, authorization,
HEAD/uncommitted, validation/domain/source/consumer/cache and future-work statements
below describe that checkpoint only, now committed at `85e9b40`; not F3c4 validation.
At F3c3, **schema 6**: reverse the sixth decorator-construction delta to
exact F3c2 hashes/byte counts first, then the five old layers. All five old
patches/maps, 65 pristine anchors and historical F2 authored predecessor stay
frozen. The [central F3c3 ledger](python-analysis.md#f3c3-narrow-decorator-list-construction-accounting)
owns exact three-path membership, hashes and actual final bounded validation/
domain-pin PASS receipts, including verified source closure, plus fresh post-freeze
consumer and guarded-cleanup PASS with snapshot limits. All bounded F3c3
implementation/delivery gates pass. Target absent, follow-up `already_clean`, no
Cargo afterward; no historical delivery PASS is inherited. Docs frozen for main's
final read-only Python/source, Git and helper checks, without rebuilding.
User-reported HEAD `25964d5` (`f3 c2`) is complete committed F3c2, initially clean;
F3c3 is uncommitted/unstaged, no commit/push. Only decorators are newly authorized,
retaining arguments/parameters; no other family/generic reset/profile/public/
production/version work. Byte-facts-5 changes no normal frontend-5/facts-7 or
production static-8 / selected Python >=3.12 helper, API/schema/evidence/default/
version contract. This docs-only task runs no commands/scripts/Cargo/builds/tests
or cleanup; main-reported final receipts are centralized in the ledger.

**Historical F3c2 provenance/delivery follows.** Its policy, authorization,
HEAD/uncommitted, tests/domain/source/consumer/cache and future-work statements
describe that checkpoint only, now committed at `25964d5`; not F3c3 validation.
At F3c2, **schema 5**: reverse the fifth parameter-construction delta to
exact F3c1 hashes/bytes first, then the four old layers. All four old patches,
historical maps (including F2 `local_sources.previous_sha256`) and 65 pristine
anchors stay frozen. The [F3c2 ledger](python-analysis.md#f3c2-narrow-functionlambda-parameter-construction-accounting)
owns exact three-path membership, hashes and actual final bounded validation PASS
receipts, including fresh post-freeze consumer and guarded-cleanup PASS with
snapshot limits. Do not inherit F3c1 PASS.

**Historical F3c1 provenance/delivery receipt follows; not F3c2 validation.**
F3c1 uses schema 4 and a fourth ordered argument-construction delta;
reverse it to exact F2 before the three old layers. The old patches and 65-source
pristine map stay frozen. Exact three-file membership, authored evolution,
checker results and hashes belong in the [F3c1 ledger](python-analysis.md#f3c1-narrow-call-argument-construction-accounting).
All bounded F3c1 implementation/delivery gates passed, including fresh consumer
and guarded cleanup. Do not inherit old PASS labels.
Historical F2 schema 3 passed integrity checks: three patches, with the third nine-file
parser/source/debug patch layered **after** the old policy patch, not three
disjoint patches. Preserve the old two patches and 65-source pristine map. Verified
closure is 89 files / 67 Rust sources / 2,219,373 bytes (65 upstream + two authored),
14 modified / 51 unchanged upstream; 264 source paths verified at F2.
All 84 vendor tests passed after the final fix. Exact implementation hashes and
ordered-reversal/checker receipts are in the F2 ledger; review both authored hashes
and layer order. Vendor bytes remain unchanged for F3b; source/vendor checks passed
with 267 source paths. F3a's 266-path check and
F3a/F2 consumer/cleanup receipts are historical only; current F3b receipts belong
in the central ledger below, not inherited PASS labels.
The following is the **historical F1 schema-2** layout,
not current-tree integrity evidence: two disjoint reviewed four-file patches, the unchanged
policy patch (`options.rs`, `expression.rs`, `pattern.rs`, `statement.rs`) and F1's
lexer patch (`lexer.rs`, `lexer/{cursor,indentation,interpolated_string}.rs`). A
separately hashed original MIT `lexer/byte.rs` is authored code, not pristine
upstream or an upstream rewrite. The unchanged 65-source pristine map covers
eight modified and 57 unchanged upstream files; total Rust sources are 66.
The policy patch adds the
default-false duplicate-keyword/AST-only f-string pattern-start policy and completes
the TypeVarTuple/ParamSpec default version guards independently of AST-only mode.
The sequence-separator correction requires an actual comma before a closing-token
lookahead in both modes: it intentionally rejects malformed inputs previously
accepted erroneously in default mode, while preserving valid default-mode forms.
Adapted manifests disable optional features and upstream tests.

## Data Flow

The active source inventory selects the reviewed export, including `vendor/ruff`,
not private `.ideomancer/` data, `.git`, `.agents` or build outputs. The independent
consumer resolves a fresh lockfile, checks all local dependency paths remain inside
the exported vendor tree, then performs locked public-API validation and compares
source hashes before/after. The receipt is a working-tree content snapshot, not a
Git-commit attestation. Pin a full actual authorized Git revision only once available.

The source closure also retains pinned Unicode-15 inputs, generated tables,
manifest and `src/analysis/python_ruff/unicode15/PROVENANCE.md`, including
`inputs/LICENSE.txt`. Keep those permission notices with the data and derived
tables; they are not relicensed as product code. Review their independent hash
anchors together, not by blindly regenerating the inventory or manifest.

## Example usage

For source/distribution changes, before final cache cleanup:

```sh
python3.12 -B scripts/check_checkout.py --source-dir .
python3.12 -B scripts/check_ruff_vendor.py
python3.12 -B scripts/check_python_unicode15.py
RUSTUP_AUTO_INSTALL=0 python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline
```

The Unicode checker requires installed trusted exact **CPython 3.12.11 / Unicode
15.0.0**, also pinned in CI. Offline table reproduction is
`python3.12 -B scripts/generate_python_unicode15.py` without `--fetch`; do not
silently refresh pinned inputs/notices. This oracle/data gate does not narrow
production's trusted Python >=3.12 prerequisite or authorize tool installation.

Use a verified disk-backed, unique owned run under
`${XDG_CACHE_HOME:-$HOME/.cache}/agent-test-runs` for `TMPDIR`, check free space
before substantial work and establish cleanup first. The helper uses that cache
parent by default, reuses the trusted root target with low-disk profiles and rejects
conflicting build overrides. It verifies owned process-group shutdown even after
parent success before deleting temporary data. If shutdown or cleanup is unverified,
it retains the owned run and reports its path and cleanup plan on stderr. Never
delete another session's data or silently claim cleanup succeeded.

## Edge Cases

### Current direction: narrow private F3c4 expression continuations

Use the [central F3c4 ledger](python-analysis.md#f3c4-narrow-plain-listtupleset-expression-element-continuations)
for boundaries, conservative first-child overcharge, unchanged target-validation
limits and final bounded implementation/delivery/domain-pin PASS receipts,
including fresh consumer and guarded cleanup with snapshot limits. Do not infer universal width
admission or current cache cleanup from these results or historical passes.
No further implementation family is authorized.

### Historical F3c2 parameter accounting

All statements in this subsection describe F3c2 handoff only, not F3c4 validation.

User “continue” approves function/lambda parameters only, retaining call arguments;
no decorators, suites, type parameters or containers. User-reported HEAD `39275cf`
(`more f3 c1`) contains complete committed F3c1, initially clean; F3c2 is
uncommitted/unstaged, no commit/push. Byte-facts-4 leaves normal frontend-5/facts-7,
production helper/Python >=3.12, public API/schema/evidence/default/versions unchanged.
Use the [central F3c2 ledger](python-analysis.md#f3c2-narrow-functionlambda-parameter-construction-accounting)
for typed-scope API/data flow, unchanged bounds/conditional proof, cases and receipts.
Bounded implementation validation PASS includes final pins, broad Rust/API/oracles,
Python/Clippy and source/vendor checks; actual counts/caveats are centralized.
Fresh post-freeze consumer and guarded cleanup also passed: all bounded F3c2
implementation/delivery gates PASS. Target absent, follow-up `already_clean`, no
Cargo afterward. Exact receipts and snapshot limits are centralized; the snapshot
attests neither later receipt prose nor a Git revision. No historical PASS is
inherited. This docs-only task runs no commands/scripts/Cargo/builds or cleanup.
Docs are frozen for main's final read-only Python/source, Git and helper checks,
without rebuilding. No further family/profile/production/version work or cutover
is authorized.

### Historical F3c1 call-argument accounting handoff

All policy, HEAD/uncommitted, authorization, test/consumer/cache and future-work
statements below describe F3c1 only, now committed at `39275cf`. They do not
validate F3c2 or attest its cache state.

User “continue” after F3c design authorized this narrow slice; all bounded
implementation/delivery gates PASS. User-reported HEAD `cefd157` (message `f3c1`) contains
user-committed F3b plus design, **not** the new accounting; initially clean.
Main owns the uncommitted/unstaged implementation, commit only if asked. Byte
policy is `python-ruff-private-byte-facts-3`; normal frontend-5/facts-7, production
helper/Python >=3.12, API/schema, saved evidence, versions and default remain.
Use the [central F3c1 ledger](python-analysis.md#f3c1-narrow-call-argument-construction-accounting)
for whole-item baseline/max-join, conditional proof and actual final receipts.
Both default active/construction ceilings stay 256. No generic-list reset/flag;
parameters, decorators, suites and general containers are unchanged.

Full preservation/API/oracles, Python/reference/checkers, formatting/Clippy and
final source validation passed. Exact byte-domain membership was finalized before
the broad explicit gate and passed; it is no longer a probe. Fresh consumer after
docs freeze and guarded cleanup also passed. Target absent, follow-up
`already_clean`, no Cargo afterward. Exact snapshot/cleanup receipts and limits
are centralized; the snapshot is not a Git revision or later-prose attestation.
F3b's domain/consumer/cleanup passes and design's clean-cache receipt are historical.
Full F3/G4/version/cutover remain open; no further family/profile/product/version
work is authorized. This docs-only slice runs no commands/scripts/Cargo/builds or
cleanup. Final documentation is frozen for main's read-only Python/source, Git
and helper checks, without rebuilding.

### Historical F3a: bounded implementation/delivery gates passed

All policy/source/authorization/validation/cache statements in this subsection
describe F3a handoff only (byte-facts-1; 266 paths), not current F3b status.

Bounded private captured-byte fact integration is validated after the user's explicit
proposal/“continue” authorization. User-reported HEAD `1ef1f0c` contains complete
F2, initially clean; F3a is uncommitted and unstaged, no commit/push. The central
[F3a ledger](python-analysis.md#f3a-captured-byte-fact-integration) owns architecture,
completed Rust/API/oracle, Clippy/Python and source/vendor results, with exact byte
classifications. Final domain-membership pin validation passed; independent
consumer after docs freeze and guarded cleanup **passed**. Target is absent,
follow-up `already_clean`, no Cargo afterward; no owned artifacts retained. The
ledger records the exact consumer snapshot and cleanup estimate; that snapshot
does not attest later receipt prose. F2 consumer/cache PASS is historical only.

All **364 normal-text positives passed**. Keep byte groups **117 / 71 / 44 /
112 / 20** separate as matched/resource/codec/other outcomes; exact results are
centralized in the ledger. Construction-limit `ResourceLimit` is non-parity. Do not raise/waive
F2's 256-entry construction quota. Direct original-byte CPython comparisons, not
repaired text controls or shared-implementation comparisons alone, establish the
malformed-comment evidence. Full F3/G4/version approval remains open.

Private byte policy is `python-ruff-private-byte-facts-1`; normal frontend-5/facts-7
names stay fixed, fingerprints change. Production helper/Python >=3.12, public
API/schema, saved evidence and default are unchanged. This documentation-only task
runs no commands, scripts, builds or Cargo and performs no cache cleanup; main's
F3a receipts are centralized above. Post-cleanup final checks are read-only
Python/Git, never a rebuild. This closeout authorizes no future implementation.

### Historical F1: lexer goal proved, all delivery gates passed

The following F1 counts, hashes, authorization and cache receipts describe that
handoff only; the F3a status above supersedes its future-work statements.

F1 implements one shared fallible byte core behind legacy `Lexer(&str)` and the
doc-hidden experimental byte facade, not a separate lexer or byte parser. Original
borrowed bytes/ranges remain unchanged. Metered `source_text(&mut self, range)`
returns checked zero-copy text; invalid UTF-8 does not poison the stream, but
resource/cancellation failures latch. Checkpoints restore lexical state, not
cumulative budgets or terminal control failures. Default bounds are cooperative;
the final safe UTF-8 validation remains linear/uninterruptible (at most 2 MiB with
defaults), not a hard timeout/RSS guarantee. Malformed-byte guarantees are Module
only; all four modes have valid-UTF-8 preservation coverage.

Coordinator-reported current result: **all 131 private Ruff tests passed** after
fixes, including **23 F1 ordinary + 17 existing opt-ins**. All **364** complete
positive facts/IDs/diagnostics/raw replay matched on the unchanged normal `&str`
path. Both facades passed all thirteen frozen pre-core hashes (298 tokens/all four
modes); legacy `Send + Sync` compiled/passed in the baseline test. Product
formatting/all-target Clippy (`--no-deps -- -D warnings`), **58 vendor script
tests**, schema-2 checker and **261-path** source check passed. Scripts: **310
discovered, 297 passed / 13 isolation skips**; isolated byte/visitor/codec
**23 / 43 / 24 passed**, no skips, covering all 310 unique tests across lanes. Existing
ordinary root tests select both new modules in CI; no new public backend is added.
Use the [F1 ledger](python-analysis.md#f1-shared-byte-lexer-experiment) for frozen
traces, exact acceptance matrix and provenance. Current inventory is **261 paths**;
vendor closure is **87 files / 66 Rust sources / 1,972,891 bytes**. No manifests,
dependencies, engine API, codec/type-comment semantics or production dispatch changed.
Frontend-5/facts-7 names remain; implementation identity changes transitively.

Current preservation passed **708 library tests (191 ignored), 18 adapter + 8
engine** and explicit **165 reference + 3 native** tests. With the 17 Ruff opt-ins,
**all 185 explicit gates passed**, including known-limit assertions—not 185 parity
matches. The bounded F1 lexer goal is **COMPLETE / PROVED by compiled tests**.
P2 source-view accounting is closed and its root regression passed; final read-only
review found no material P1/P2/P3 findings and new schema-2 guards passed. No
additional core changes are planned and provenance anchors are stable.

**F1 delivery complete:** offline checkout consumer passed with a fresh
**105-package** lock, **one native TypeScript public-API test**, five contained
Ruff crates, ABI **0.1.5** and source-hash rechecks. Its tested snapshot is
`2cea3f996bf4a0e0cbbfd242b681331fb2208a3f0e6ac1fba2e4e81472869c6e`,
not an actual Git revision or final-docs attestation. Its owned cache `TMPDIR` was
cleaned, none left. Guarded preflight: zero blockers/protected outputs, normal
`debug`/`tmp` only. Cleanup removed **1,360,498,688 estimated allocated bytes
(~1.27 GiB)**; target absent, follow-up `already_clean`, **no Cargo afterward**.
No owned debug/test artifacts remain; root cache parent empty, `.ideomancer/` JS
artifacts/global caches untouched. Final source/Git/helper checks are read-only,
without rebuilding. F1 does not prove byte parser input, AST/debug construction,
CPython admission, F2 or full G4, and does not authorize further implementation.
Earlier cache receipts remain historical. Actual pre-F1 HEAD was user-reported
`fdf4e58` (facts-6 commit, initially clean/ahead one), not `523cd7b`; F1 work was then
uncommitted and unstaged; no agent commits or pushes were made. Bounded F2 is now
authorized, but full admission/lazy-failure precedence remains open and version/
product policy still requires approval; no source repair, unchecked UTF-8, public
selector or cutover is approved.

### Historical F0 feasibility checkpoint

The user explicitly selected contract-preserving full replacement and authorized
bounded byte-aware Ruff feasibility/version research. Read the main-owned
[ADR](python-native-replacement-feasibility.md) and [F0 ledger](python-analysis.md#f0-byte-input-and-version-feasibility).
At F0 handoff, the source audit conditionally supported separately approved F1/F2
prototypes; no byte-aware Ruff had then been implemented or compiled.
Byte-backed lexical input plus checked source views retains Ruff grammar, but is
not a thin adapter: concrete lexer lookahead/rewind/re-lex, `Chars`/`&str` and spanning
debug strings imply an expanded maintained fork and possible AST/API changes.
The current four-file production vendor policy is not expanded by F0 authorization.

Proposed immutable full-bundle profiles need exact patch membership, a release
support window and product approval before narrowing policy or native wire/default
changes. Production follows the selected >=3.12 interpreter, not only CPython;
fixed profiles cannot preserve arbitrary future grammar/stdlib/version behavior.
Legacy `Python { python }` keeps the helper; no native probe/fallback, fabricated
`pythonVersion` or old-save upgrade. No source repair, tool installation, public
selector or cutover is authorized. G2/G3 remain privately closed; G4 byte proof,
version policy and other compatibility gates remain open.

F0 passed the **219-input** reference gate (219 AST calls, 107 accepted / 112 errors,
53 AST-attribute controls, 20 debug cases) and **23 isolated byte tests**, no skips.
Discovery: **286 tests, 273 passed / 13 isolation-required skips**; isolated
byte/visitor/codec **23 / 43 / 24 passed**, no skips, together covering all **286
unique tests**. Source **256 paths**, unchanged vendor **85/65/1,882,473 bytes** and
Git whitespace checks passed. Independent review found no blocking correction;
the ADR assigned scalar/error/EOF/lookahead/rewind proof to F1 and BOM-coordinate
anchors to F2. See the current F2 ledger for progress beyond that audit.

This scripts/docs/CI-only slice needed no Rust build or consumer rerun and made no
native-engine/vendor change. Helper **`already_clean`**; no fresh cache removal
needed. The unique owned `TMPDIR` run was cleaned with none left. Prior facts-7
Rust tests and cleanup below remain historical. Post-doc verification is limited
to pure-Python source/helper and Git checks, without rebuilding. Production policy,
profile names, datasets and prior uncommitted implementation remain unchanged.

### Historical completed visitor gate: frontend-5 / facts-7

Policies are `python-ruff-private-5-py312-visitor-patterns` and
`python-ruff-private-facts-7`. Review the executable
[class/field inventory](python-visitor-contract.json) and
[witnesses](python-visitor-witnesses.json) with the checker, its tamper tests and
`src/analysis/python_parity/ruff_visitor_batch.rs`. The checker establishes inventory
and observable inputs, not output ordering: 111 classes (108 Module-domain), 188
fields, 147 in-domain node fields (130 case-unique call-input obligations and 17
structural population/neutral witnesses), and ten field-order obligations. This is
not 130 independent proofs. The Rust oracle must compare complete facts, IDs,
diagnostics and raw unsorted replay, including hidden metadata beyond caps.

Use installed trusted exact CPython 3.12.11; no installation is implied:

```sh
python3.12 -I -S -B scripts/check_python_visitor_contract.py
python3.12 -I -S -B scripts/test_python_visitor_contract.py
```

CI adds these two isolated gates. The existing explicit Ruff oracle command in the
development skill selects the visitor oracle as well as codec/failure/metadata
preservation; retain reference/native gates too. After both parser fixes, **108 Ruff
tests passed, including 17 opt-in tests**. **344 preserved + 20 new = 364** positives
matched complete arrays/IDs/diagnostics/raw replay; prior failure/Unicode/codec and
787-outcome contextual oracles passed. Checker, three visitor tests, both-mode/
both-constructor pattern controls and **34 vendor script tests** passed. Product
formatting and all-target Clippy (`--no-deps -- -D warnings`) passed, as did source
integrity at **253 paths** and vendor integrity at **85 files / 65 sources /
1,882,473 bytes**. Scripts: **263 discovered, 257 passed, six isolation-required
skips**; isolated visitor **43** and codec **24** passed without skips. Combined
lanes cover **all 263 unique tests**, not 263 discovery-lane passes.

Preservation passed **685 library tests (191 ignored)**, **18 adapter + 8 engine**
and **165 reference + 3 native** opt-ins. With the **17 Ruff opt-ins**, **185
explicit gates passed**, including known-limit assertions—not all parity matches.
**G2/G3 PRIVATE IMPLEMENTATION COMPLETE/CLOSED for current admitted Python 3.12
Module-AST lane: closed class/field inventory + full-output/raw-replay coverage;
not complete Python compatibility, G4 bytes/admission/failure/resource/version
equivalence, or production cutover.** G5/G6 remain open. Local macOS / Rust 1.89
delivery closeout passed: offline consumer fresh **105-package** lock, **one native
TypeScript public-API test**, five-Ruff-crate containment, ABI **0.1.5** and source-hash
rechecks. The configured unique owned cache `TMPDIR` was cleaned with none left.
No further code changes are planned. Actual changes are narrow
parser-start/separator fixes and proof files, not a visitor/normalizer rewrite;
data, dependencies and licenses are unchanged. Singleton-sequence controls honor
pre-existing singleton-first acceptance in both modes/constructors. The AST-only
predicate adds class-first/later-sequence children, not singleton-first admission;
real missing-separator controls
now pass in both modes/constructors, not by weakening tests.
Guarded preflight found **zero blockers / zero protected outputs**, only normal
`debug`/`tmp`. Cleanup removed **1,374,564,352 estimated allocated bytes (~1.28 GiB)**;
`target/` was absent, follow-up `already_clean`, with no Cargo afterward. No owned
debug/test artifacts remain; `.ideomancer/` JS artifacts/global caches were untouched.
Source **253**, vendor **85/65/1,882,473 bytes** and Git diff checks passed before
final documentation edits. The current consumer snapshot (hash in the ledger) is
not an actual Git revision or later-docs byte attestation. Final source/Git/helper
checks are read-only, without rebuilding. Nothing is staged, committed or pushed;
HEAD remains `523cd7b`. Historical facts-6 ~1.28 GiB receipts are separate; these
local results do not establish hosted/platform or full production approval.

**Historical prior checkpoint STOP (subsequently superseded for F0 and bounded F1):** “STOP parity
expansion.” Full replacement and bounded feasibility/version research are now
explicitly authorized as recorded above and in the ADR; prototype/production
expansion still needs separate approval. No silent narrowing or public cutover.
Contextual for/with/class suite type-comment errors
can be `IndentationError`; legacy syntax fields still intentionally carry
`failure: None`, not placeholder certificates. Another PEG parser alone does not
close arbitrary type-comment failure locations/classes. See the
[current ledger](python-analysis.md#ruff-visitor-contract-batch-frontend-5--private-facts-7).

### Historical codec batch: frontend-4 / facts-6

That checkpoint's policies were `python-ruff-private-4-py312-single-byte-codecs` and
`python-ruff-private-facts-6`. Native Rust decoding needs no Python runtime.
The finite profile admits 62 ASCII-identity tables out of 70 audited literal
tables, plus strict ASCII and existing UTF-8/Latin-1 fast paths. Cookie history
precedes the BOM gate and pinned registry lookup; dot fallback is alias-only.
UTF-8-SIG equivalence applies only after that source-context gate. Raw NUL rejects
at the root before decoding/cookies; generic `source::decode` preserves data NUL.
Source certificates use a closed SyntaxError-at-0 whitelist, not arbitrary syntax
errors or physical UTF-8 failure lines. All ranges use one unchanged decoded UTF-8
view with original hashes/caps unchanged; three-byte expansion can exhaust decoded
limits before parsing.

The Git source inventory is 248 paths (11 additions to 237). Codec implementation,
data, scripts, manifest, provenance, NOTICES and full PSF/historical LICENSE are
fingerprinted; retain those notices, not an MIT replacement. No dependency or
vendor-patch change accompanies this batch.

For codec-data changes, use exact installed trusted CPython 3.12.11 / Unicode
15.0.0 with isolated/no-site mode (`-I -S -B`) and matching installed-source hashes. The scripts
`generate_python_codecs312.py --check`, `check_python_codecs312.py` and
`test_python_codecs312.py` under `scripts/` provide reproduction/profile gates.
Generation is offline; no package installation/download is required or authorized.
CI runs the isolated generator check, independent checker and codec suite, all
with `-I -S -B`. These exact oracle pins do not narrow production Python >=3.12.
The structural audit and
123-file stdlib source closure do not attest native binaries or independently
prove installed sources byte-identical to upstream.

The isolated codec suite is a separate required lane; default script discovery
skips five profile-dependent cases. Use the installed trusted interpreter:

```sh
python3.12 -I -S -B scripts/generate_python_codecs312.py --check
python3.12 -I -S -B scripts/check_python_codecs312.py
python3.12 -I -S -B scripts/test_python_codecs312.py
```

All **104 Ruff tests passed, including 16 opt-in tests**, after the initial 17
focused codec passes. Codec oracles cover 15,872 table positions + 256 ASCII positions, 63 mixed streams,
112 AST-location comparisons, 112 complete encoded positive fact/raw-order cases,
84 certified helper negatives and 10 uncertified controls (eight helper errors,
two helper admissions). The **232 preserved + 112 new = 344** complete positive
fact/raw-order cases passed, alongside 32 prior negatives, 64 actual-helper cases
(53 certified, six ambiguous, five parser-only), 356 module failure outcomes,
787 type-comment outcomes and Unicode/source/HTTP gates. Product package formatting
and all-target Clippy (`--no-deps -- -D warnings`) passed. Source integrity passed
at 248 paths; vendor integrity passed at 85 files / 65 source files / 1,881,065 bytes.
Script discovery reported **216 tests: 211 passed, five skipped**; the explicit
isolated codec suite passed **24, none skipped**. Combined lanes cover all 216
unique script tests, not 216 default passes. Generator check and independent
checker (`license_verified: true`) passed using `-I -S -B`, also used in CI.

The test `Result` alias was fixed before the 17 focused passes. The root-NUL test
now explicitly asserts `InvalidSource` / `NotParsed`, a SyntaxError-at-0
certificate and zero validated callbacks instead of expecting Ruff
`StructuredSyntax`: the intended earlier check, not a weakened assertion. The
stale facts-5 policy assertion is now facts-6; both full 104-Ruff and 682-library
suites passed after corrections, with no engine/codec bug found. Broader results:
**682 library passed / 190 ignored**, **18 adapter + 8 engine** passed, and
**165 reference + 3 native** explicit opt-in tests passed. With 16 Ruff opt-ins,
**184 explicit tests** passed, including known-limit assertions—not all parity
matches. Source guards and original-hash module baselines remain checked.
No further code changes are planned. Validation is local macOS / Rust 1.89, not a
hosted matrix result. Product formatting passed before the current offline
consumer, which passed fresh 105-package lock resolution and one native TypeScript
public-API test, five Ruff crates contained, ABI 0.1.5 and source-hash rechecks.
Its unique owned cache `TMPDIR` was cleaned, with no retained scratch. Guarded
preflight found zero active blockers/protected outputs and only normal
`debug`/`tmp` entries. Apply removed **1,372,758,016 estimated allocated bytes
(~1.28 GiB)**; `target/` was absent and follow-up reported `already_clean`.
No Cargo ran afterward. The owned cache parent was empty, no debugging/test
artifacts were retained, and `.ideomancer/` JS artifacts/global caches were untouched.

The 248-path source check matched the consumer snapshot before final documentation
edits; Git whitespace checks passed. The tested snapshot (hash in the ledger) is
not an actual Git revision or attestation of later documentation bytes. Final
source/Git/cache verification is read-only, without rebuilding. All codec-family
and prior facts-5 work remains uncommitted at actual HEAD `523cd7b`. See the current codec batch in
[the Python ledger](python-analysis.md#ruff-single-byte-codec-batch-frontend-4--private-facts-6).

### Historical prior checkpoint and standing boundaries

The facts-5 policies, results and cleanup receipts below describe the prior
uncommitted checkpoint only, not the current batch or current cache state.

`check_package.py`, `check_package_archive.py`, `check_package_consumer.py` and
`docs/package-files.txt` remain historical registry-archive tooling and test coverage,
not active distribution acceptance. Current unpublished path dependencies cannot
produce a usable registry crate via `cargo package`. See [releasing.md](releasing.md).
The Linux/macOS × Rust 1.89.0/stable CI configuration is not a hosted result; current
results remain unknown. No compiler/toolchain installation is implied by any gate.

Private Ruff parsing uses explicit PY312 and AST-only options on captured bytes
and checks both parse/version error channels. At the prior checkpoint policies were
`python-ruff-private-3-py312-failure-certificates` and
`python-ruff-private-facts-5`. After one Ruff parse, a shared token-only failure
inspector runs before any validated-AST callback. It never accesses recovery ASTs,
waives diagnostics, reparses or rewrites source. Check `Admission`, not only
`RuffSyntax::AcceptedByRuff`: compatibility can reject Ruff-accepted input.
Inspector frames are bounded to 256 and temporary storage is precharged under a
32 MiB cap with `Checkpoint::Compatibility` cancellation; cumulative original and
decoded caps remain unchanged. `parse_batch` is classification-only;
the separate `extract_fact_candidates` implements bounded private generic fact
lowering, helper-order metadata and finite Unicode/type-comment/UTF-8/Latin-1
compatibility. It is not public Evidence or production dispatch. Full CPython
compatibility remains Pending, including finite contextual exclusions, strict-UTF-8
differences and complete failure/resource closure. Finite private exception/line
certificates include format-spec `UnicodeDecodeError` at line zero, not general
CPython failure coverage. Optional `CandidateFile.failure` is authoritative only
when certified; legacy `failure_line` alone is not a certificate. Diagnostics still
contain semantic warnings, not public helper `parse_failure` records.
Contextual type-comment `Error::Syntax` retains legacy status/line but leaves
`failure: None`: placement/line oracles do not prove all concrete CPython exception
subclasses. Only the shared inspector supplies exception certificates.
Passing known-difference assertions is not parity. Python production remains the
trusted >=3.12 AST helper. Preparse byte/token/depth limits and cooperative
before/after deadlines are not hard timeout/RSS or complete recursion guarantees.
See the [current Python validation ledger](python-analysis.md#ruff-failure-certificate-batch-frontend-3--private-facts-5)
for historical facts-5 validation and cache-cleanup evidence only. The broad run passed **670 library
tests / 186 ignored**, **18 adapter + 8 engine**, and the corrected policy assertion.
The initial 88-test focused run had 87 passes and one stale facts-4 assertion,
subsequently fixed to facts-5. All **165 reference + 3 native + 12 Ruff = 180** explicit
opt-in gates passed across initial/final runs, including known-difference/limit
assertions—not an all-parity count. Passing checks include
356 module outcomes (312 exact, 39 ambiguous, five parser-only), 64 actual-helper
failure cases (53 certified, six ambiguous, five parser-only), 232 complete positive
fact/ID/diagnostic/raw-order cases, 32 prior negatives, the 787-case contextual
oracle and exhaustive Unicode/source/HTTP checks. Scripts passed **192 tests**;
vendor integrity passed at **85 files / 65 source files / 1,881,065 bytes** and
source integrity at **237 paths**, including two new failure modules. Broad product
formatting and all-target Clippy passed.

After the conservative contextual-certificate fix, final validation passed **eight
failure-batch tests**, including the new ordinary
`contextual_locations_do_not_fabricate_exception_certificates` regression and
64-helper/44-positive oracles, **eight type-comment tests** including 787 outcomes,
and final product formatting/all-target Clippy. Record 670 broader library passes
plus one added regression passed focused, not a full 671-test library or single
full 89-test Ruff run. Final read-only review found no material P0–P3 findings after
the earlier precedence fix. Dependencies, vendor patches and notice data are unchanged.

That checkpoint's offline consumer passed fresh 105-package lock resolution and
one native TypeScript public-API test, including all five contained Ruff crates,
ABI 0.1.5 and source-hash rechecks. Its unique owned cache `TMPDIR` was automatically
cleaned. Guarded preflight found zero active blockers/protected outputs and only
normal `debug`/`tmp` entries. Cleanup removed **1,363,083,264 estimated allocated
bytes (~1.27 GiB)**; `target/` was absent and follow-up reported `already_clean`.
No Cargo ran afterward. No debugging/test artifacts were retained; the owned cache
parent was empty. Existing `.ideomancer/` JS outputs and global caches were untouched.

Changes remain uncommitted at HEAD `523cd7b`. The consumer receipt identifies a
tested content snapshot, not a Git revision or later documentation bytes; its hash
is in the Python ledger. That checkpoint's final 237-path source and Git whitespace
checks passed, with read-only helper status `already_clean`. These are historical
results, not current frontend-4/facts-6 verification or cache status.

The [historical facts-4 ledger](python-analysis.md#current-ruff-compatibility-batch-frontend-2--private-facts-4)
records completed gates and its **1.41 GiB** cleanup, not current cache status.
At that checkpoint, final product
formatting, all eight type-comment tests (including the 787-case oracle) and
all-target product Clippy passed after the equivalent boolean simplification.
The offline exported-checkout consumer passed fresh 105-package resolution and its
one independent native TypeScript public-API test, including Ruff containment,
ABI 0.1.5 and source-hash rechecks. Its explicitly configured owned cache scratch
was cleaned. These results attest a tested content snapshot, not an actual Git
commit or later documentation bytes; workflow commands themselves are not evidence
of completion.

**Historical architecture stop; standing constraint:** unchanged Ruff requires `&str`; CPython-admitted
malformed non-ASCII UTF-8 comment bytes cannot pass that interface unchanged.
No rewriting workaround is permitted. The [authorized F0 audit](python-native-replacement-feasibility.md)
was not a compiled byte frontend. F1 supplies lexical evidence and authorized F2
now implements the private parser/source/debug seam. Production compatibility
boundaries still need separate acceptance, not
permission to narrow production's Python >=3.12 contract. Codec/type-comment and
platform/resource gaps remain; passing the current validation does not close these
compatibility gates or approve production cutover.

## Cleanup commands

```sh
make cache-status
make cache-clean
```

Equivalent direct commands:

```sh
python3.12 -B scripts/feature_cache.py
python3.12 -B scripts/feature_cache.py --apply
```

The default is dry-run. Apply validates the Git/manifest identity and fixed local
target, checks process activity and filesystem boundaries, then invokes only
`RUSTUP_AUTO_INSTALL=0 cargo --config 'build.build-dir="<project>/target"' clean
--manifest-path <project>/Cargo.toml --target-dir <project>/target`.
The highest-precedence build-directory override prevents newer Cargo versions from
also deleting an independently configured external/shared intermediate directory.
The helper copies the parent environment and pins `RUSTUP_AUTO_INSTALL=0` for the
Cargo subprocess regardless of the parent's value. It preserves other environment
variables without serializing the environment into the JSON receipt.
There is no external-path or force option. Unknown process state, active Rust
processes, target executables, symlinks/special files, mounts and external target
environment overrides fail closed. Conservative process checks can block for a
Rust build in another project; wait or coordinate rather than bypassing them.

Known saved-study filenames such as `catalog.json`, `evidence.json`, `claims.json`
and `receipt.json` stop cleanup. This is not an exhaustive retention scanner.
Review non-Cargo artifacts and requested deliverables before applying. Move or
discard retained data only after an authorized decision; do not fabricate receipts
or alter evidence just to make cleanup pass.

Keep saved studies, acceptance pages and requested release artifacts outside
`target/`. Project-local retained material may use the ignored `.ideomancer/`
directory when authorized. External private reports remain external. Cache cleanup
does not remove these, `bin/`, installed executables, other checkouts, global Cargo
registry caches or compiler toolchains. It also does not make temporary report
directories durable or give them a retention/cleanup schedule.

JSON reports include before/after cache allocation estimates, disk free space,
process guards and the cleanup outcome. Hard-linked files are counted once for
allocated bytes; APFS/COW sharing and unrelated activity prevent exact attribution
of reclaimed space. A successful apply verifies that `target/` is absent or empty.

## Ordering is mandatory

Run all required validation, including checkout-consumer builds, **before** cleanup. At handoff, use only the
Python status helper and Git inspection to verify the result. If a later action
rebuilds artifacts, repeat cleanup. A completed feature must either report a clean
cache or an explicit user retention waiver/blocker; do not silently carry the cache
into the next feature.

Legacy `make clean` also removes the copied `bin/ideomancer` executable and accepts
operator path overrides. Use the guarded cache-only command for routine feature
closeout instead.

## Related files

- [Release review](releasing.md), [third-party notices](third-party-notices.md).
- [Ruff snapshot maintenance](../vendor/ruff/README.md), `scripts/check_ruff_vendor.py`.
- `scripts/check_python_unicode15.py`, `scripts/generate_python_unicode15.py`,
  `src/analysis/python_ruff/unicode15/PROVENANCE.md`: static data, notices and oracle.
- `scripts/check_checkout.py`, `scripts/check_checkout_consumer.py`, `docs/source-files.txt`.
- `AGENTS.md`, `.agents/skills/ideomancer-development/SKILL.md`,
  `.agents/skills/ideomancer-feature-closeout/SKILL.md`, `scripts/feature_cache.py`.
