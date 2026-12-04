# Python Source Analysis

Start with [local discovery and diagram chunks](discovery.md): `discover ROOT`,
`catalog SAVEDDIR`, and bounded API/class/callable source views require no agent. Select
one workflow without `--view` for focused agent interpretation. These are source-syntax
candidates, not complete business-workflow discovery. Direct `analyze --focus`
remains an advanced fallback.

Agent interpretation is **partially implemented**. `analyze` automatically extracts
static evidence, requests and validates a responsibility-level proposal, and generates a DRAFT
manifest, readable HTML viewer, JSON legend, Mermaid source, and SVG. A human
reviews the draft before explicitly
accepting its fingerprint; generation does not imply acceptance. See the practical
[agent workflow](agent-workflow.md).
The first [JavaScript/TypeScript slice](javascript-typescript-analysis.md) now
supports local syntax-only discovery and saved views; Rust remains future work.

## Overview

The explicitly approved [practical native Python backend](python-native-backend.md)
is available through `--python-backend native` on `discover`, `inspect`, and
`analyze`, and `engine::v1::Toolchain::NativePython {}`. Embedded Ruff statically
parses captured source and produces generic facts, catalogs, classes, and workflows;
it neither exports CPython AST objects nor executes analyzed code. The helper stays
the default with unchanged `--python PATH` behavior and legacy data. Native ignores
the unused Python path: no interpreter discovery, subprocess, or helper fallback.

This is a separately approved practical public-integration milestone, independent
of strict replacement. Exact CPython G4 remains **OPEN and DEFERRED** as a separate
compatibility project. The normative private target's G5/G6/default gates remain
unchanged and are not claimed passed. Full bounds/resource proof is pending;
cooperative limits are not a hard timeout or RSS guarantee.

Native evidence v2 uses extractor `python-native-ruff-experimental-1`, Ruff/native
language metadata, and omits `pythonVersion`. `complete` means a complete scan and
accepted facts for every selected file, not CPython equivalence. Global diagnostic
`python_native_experimental` identifies the lane; per-file
`python_native_file_status` rejections retain module/hash baselines and continue
siblings. Terminal capacity/cancellation errors publish no successful partial evidence.
The [guide](python-native-backend.md) covers metadata, snapshot inputs, CLI/API
examples, and saved-backend freshness. No new validation is asserted here.

The checkpoint overviews and detailed receipts below are historical. Preserve
their hashes and original claims as checkpoint evidence, not current public
integration status, authorization, or validation.

**Historical grammar correction: direct nested-star operands.** AST-only parsing now
rejects a starred expression whose immediate operand is another starred expression,
including call and class-base arguments such as `f(* *items)`. This is not a
recursive descendant ban: tuple/list/set-mediated nesting, generators, broader
call operands and compiler-only-invalid AST controls remain accepted. Default-false
parsing, tokens/bytes, quotas, policy names and certificate authority are unchanged.
Rejected files keep module/hash baselines without semantic records; G4 remains OPEN.
The regression failed before the fix. Pinned CPython agrees on 115 sources checked
as str and bytes (230 rows): 64 accepted with matching expression edges, contexts
and spans, 51 rejected. Complete facts/raw replay match on 101 inputs, preserving
the prior 97 and empty codec/resource exclusions. Validation: 198 ordinary
regressions, 26 API tests, all 215 explicit gates (including known differences),
587 unique script tests across discovery/isolation lanes, formatting, Clippy and
source/vendor checks pass. Read-only review found no material issues. Schema 21
adds one reversible source patch above all 20 frozen layers. Production/public
defaults stay unchanged; fingerprints change. No full-project/full construction-suite
run or rejection class/line certification is claimed.

**Previous grammar correction: grouping provenance after operator reduction.**
AST-only parsing now clears left-operand grouping when a binary, comparison or
Boolean operator constructs a new expression. This rejects display unpacking such
as `[*(a) < b]` and `{**(a) or b}` without rejecting whole-expression grouping
(`[*(a < b)]`), valid arithmetic operands or the broader call-argument grammar.
No tokens, source bytes, default-false behavior, quotas or certificate authority
change. Rejected files keep module/hash baselines without semantic records.
The regression failed before the fix. Pinned CPython agrees on 220 sources checked
as str and bytes (440 rows): 126 accepted with matching structure/contexts/spans,
94 rejected. Complete facts/raw replay match on 97 inputs, preserving the prior 93
and empty codec/resource exclusions. Validation: 193 ordinary regressions, 26 API
tests, all 214 explicit gates (including known differences), 579 unique script tests
across discovery/isolation lanes, formatting, Clippy and source/vendor checks pass.
Read-only review found no material issues. Schema 20 adds one reversible source
patch above all 19 frozen layers; private policy names and production/public
defaults stay unchanged, fingerprints change. G4 remains OPEN; no full-project or
full construction-suite run or rejection class/line certification is claimed.

**Previous grammar correction: statement-production invariants.** Two independent
AST-only checks reject impossible productions: `try` may not have `else` without
an `except`/`except*` handler, and a starred assignment target may not immediately
contain another starred target. Existing recovery and bounded target recursion
remain. Tuple/list-mediated nesting, root stars, multiple starred siblings and
compiler-only-invalid AST controls remain accepted; attribute/subscript load
children are not revalidated as targets. Original bytes/tokens, default-false
parsing and production/public defaults stay unchanged. Rejected files retain
module/hash baselines, no semantic records and no exception certificate.
Pinned CPython agrees on 1,845 source cases checked as str and bytes (3,690 rows):
999 accepted with matching clauses/targets/contexts/spans, 846 rejected. Complete
facts/raw replay match on 93 inputs, preserving the prior 89 with four positives
and no codec/resource exclusions. Validation: 180 ordinary regressions, 26 API tests,
all 213 explicit gates (including known differences), 571 script tests across
discovery/isolation lanes, formatting, Clippy and source/vendor checks pass.
Schema 19 adds one reversible source patch above all 18 frozen layers. Quotas and
private policy names remain unchanged; fingerprints change. G4 remains OPEN,
including general failure precedence; no full-project or full construction-suite
run is claimed.

**Previous compatibility correction: bounded f-string comment diagnostics.**
The first field-comment trigger retains a separate CPython report mark for safe
primaries, interrupted groups/suffixes and nested format fields. Earlier unknowns
remain guarded; proof never crosses CPython's three-active-field lexical limit.
Arithmetic, conversion/debug and other unproved prefix paths still decline.
The original 787 contextual controls are now compared without original exclusions;
the expanded 2,330-case matrix and 549-case integration oracle pass. This clears
the historical catalogue, not broader grammar/action or certificate obligations.
Validation: 196 affected ordinary regressions, 26 API tests, all 208 explicit
reference gates, formatting, Clippy and source/vendor checks pass. Unchanged ordinary
construction/certificate stress suites were not rerun. Existing text/byte guard
differences and malformed-byte admission remain; no certificate authority, public
default or vendor change. G4 remains OPEN. Guarded cleanup removed about 1.22 GiB;
`target/` is absent, no scratch retained and no Cargo afterward.

**Historical controls-3 resource-origin checkpoint:**
Observed lexer/parser/source-view and context origins survive legacy error lowering;
actual file-local quotas preserve module baselines and may continue siblings.
Invocation capacities, allocation/invariant failures and cancellation stay terminal;
semantic working remains independently live-reserved, unclassified bounds terminal.
See [Native Python Resource Gaps](python-native-resource-audit.md) for remaining work.
G4 OPEN; resources IN_PROGRESS / NOT_ENUMERATED.
Legacy production is unchanged; initialization COMPLETE/STOPS, generic witness NO-GO.

Controls-3 validation: 1,249 library tests, 26 API tests and all 204 explicit
reference gates pass. Python covers 532 unique tests across discovery/isolation
lanes; formatting, Clippy, source inventory and vendor checks pass. Initial lexer
auto-trait regression, depth-zero fixture assumptions and a stale ledger-text test
were corrected. Fresh offline consumer validation passes. Guarded cleanup removed
about 1.49 GiB of disposable cache; `target/` is absent, with no Cargo afterward.
These are uncommitted controls-3 results, not full G4 acceptance.

**Historical semantic-working validation follows, not controls-3 validation.**
Main reports **bounded semantic-working IMPLEMENTATION + DELIVERY PASS**: Ruff ordinary
**639 PASS / 36 ignored**, 26 API, all 204 explicit gates, 526 unique Python tests
across discovery/isolation lanes, final fmt/Clippy/source/vendor/target checks PASS.
This is not a full-project library run or inherited historical validation.
Fresh consumer and guarded cleanup **PASS**, with exact SOURCE snapshot and limits
in the delivery receipt below. Target ABSENT, follow-up already_clean/Git diff check
PASS; no Cargo after cleanup. Docs **FROZEN for final read-only source/vendor/target/
helper/Git checks without rebuilding**; no new-feature authorization.
Initial tree was clean at user-committed `88551e5` (`Native v1 typed resource/control
slice`); current semantic-working changes are unstaged/uncommitted, not a new commit.
This docs-only delegate runs no commands or cleanup.

**HISTORICAL typed-boundary overview at `88551e5` follows, not current validation.**
Its original HEAD/WORKTREE statements and receipts remain historical inputs.
At that checkpoint: [explicitly approved finite private Native v1 target](#approved-finite-native-v1-target).
The [Native v1 typed resource/control boundary](#native-v1-typed-resourcecontrol-boundary)
has **bounded IMPLEMENTATION + DELIVERY PASS**, not G4/resources closure.
Its separate private policy is `python-native-target-312-v1-private-controls-1`;
historical byte-facts-22 / text facts-7 / frontend-5 / production static-8 and selected
Python >=3.12 remain unchanged. Target-adoption validation/consumer/cleanup receipts
below are **HISTORICAL**, not current validation or cache-state claims.
G4 OPEN: six OPEN categories, resources IN_PROGRESS, initialization CLOSED;
`openObligations=7`. Generic witness NO-GO; initialization COMPLETE/STOPS.
Initial HEAD `dea9b0c` was dirty from completed uncommitted admission docs and target
adoption; all current changes remain unstaged/uncommitted. Broad Rust/API/oracles/
Python gates, fresh consumer and guarded cleanup PASS with snapshot limits below.
Target ABSENT, follow-up already_clean; no Cargo after cleanup. Docs **FROZEN for
final read-only source/target/vendor/helper/Git checks, without rebuilding**;
no new-feature authorization.
The following overview/receipts describe historical F3e/D3 checkpoints;
their HEAD/uncommitted/WORKTREE statements are not current status or new validation.

Python framework-aware scope is **FastAPI-only**. This is not a promise of Django
or Flask support and does not remove basic non-web Python callable discovery,
local service/network candidate views, or the existing Python agent path.

Production remains `python-static-8-generic-facts` with the selected trusted
Python >=3.12 helper. The historical completed work is the finite
[F3e initialization failure-policy batch closure](#f3e-initialization-failure-policy-batch-closure),
byte-facts-21: **finite F3e initialization failure-policy batch COMPLETE; all five exit items PASS**.
**STOP initialization substages.** Technical validation used a broad run plus a
focused test-only correction rerun, **not a single full 1,157-PASS run**.
Fresh consumer/guarded cleanup PASS; target absent, follow-up `already_clean`, no
Cargo afterward. Docs frozen for final read-only source/vendor/Git/helper checks,
without rebuilding. Full G4/source-success/version/public cutover remain open.
The five frozen exit items below end with one integrated receipt, then **mark the
batch complete and stop**, not another initialization microstage. HEAD remains
`d33a541` (`f3 d6`); closure builds unstaged/uncommitted on dirty, completed,
uncommitted D7 + E1. Historical receipts/hashes/WORKTREE inputs are not rebased or
inherited as current validation. See the
[central obligation map](python-native-replacement-feasibility.md#central-obligation-map)
for closed bounded families versus remaining proof obligations.
The following D3 overview is historical, now committed at `bc59087`; its old
HEAD/cache/authorization statements and receipts are preserved, not current status.

At the D3 checkpoint, production remained `python-static-8-generic-facts` with the selected trusted
Python >=3.12 helper. User “continue” authorizes private F3d3's closed simple-assignment
attached TYPE_IGNORE certificate, retaining separate D1/D2 authorities.
Start with the [current F3d3 ledger](#f3d3-closed-simple-assignment-attached-type-ignore-certificate)
and [feasibility ADR](python-native-replacement-feasibility.md). Normal
frontend-5/facts-7 and private G2/G3 closure are unchanged. User-reported HEAD
**`7a3d02a`**, subject **`f3 d3`**, actually contains completed user-committed **F3d2**,
not new attached-ignore logic. Initial F3d3 tree **clean**; new F3d3 uncommitted/
unstaged. All bounded implementation/delivery gates **PASS**; actual receipts and
snapshot limits are centralized below, not inherited from F3d2. Target absent,
follow-up `already_clean`, no Cargo after cleanup. **Docs frozen** for main's final
read-only Python/source, Git and helper checks, without rebuilding.
Old receipts/hashes and thirteenth WORKTREE history remain frozen, not rebased.
No staging, commit or push is authorized. This docs-only update runs
no commands, scripts, Cargo, builds, tests or cleanup.

Explicit `network`/`services` views stay local for one API or callable workflow
entry plus saved evidence. Only API entries can be enriched by a local
OpenAPI/Swagger export; non-web callables need no contract. See
[endpoint interfaces and examples](discovery.md#endpoint-views).

## Evidence And Interpretation

Local catalog/API/class/callable views project saved observed syntax directly, with no
proposal or acceptance state. API paths are fragments, not full URLs; runtime
activation remains unresolved; native endpoint views separately derive bounded
source-prefix context, not full runtime paths. Public module functions and
direct class methods are workflow candidates, not a whole-program graph.

1. **Observed syntax:** modules, classes, functions (including nested/async
   definitions), imports, decorators, bases, parameter annotations/defaults,
   return annotations, parameters, assignment bindings/invalidation, and call
   expression shapes, with source references.
2. **Interpretation:** agent-proposed components and relationships with supporting
   fact IDs, rationales, `observed`/`inferred` basis, and explicit uncertainties.
   Draft views are visibly marked DRAFT in the manifest name and Mermaid
   frontmatter title, including the rendered SVG.
3. **Accepted views:** the exact human-reviewed proposal projected to a `0.1.0`
   graph. Replacing a completed current analysis resets acceptance; old decisions
   and outputs are not retained as snapshot history.

`self.service.method()` is observed syntax, not proof of the receiver's concrete
binding or an executed network request. Imports, containment, dependency injection,
calls, and runtime effects must not be conflated. A module/import graph is evidence,
not the architecture itself. Agent grouping is a proposal, not exact reproduction
of a manually curated responsibility-level diagram.

## Native v1 independent semantic-working budget

### Overview

The private Native lane now has an independent per-file **live reservation** budget
for semantic lowering and contextual-comment storage. This implements the bounded
adapter gap left by the [historical typed boundary](#native-v1-typed-resourcecontrol-boundary)
at user-committed `88551e5`, not G4-RESOURCES completion. Current policy:
`python-native-target-312-v1-private-controls-2`.

### Design Decision

Separate semantic reservations from shared sink capacity while preserving the
existing conservative charge formulas and ownership boundaries. Legitimate owner
release enables reuse: this is **not a new cumulative work quota**. Lexer/parser/
compatibility cumulative accounting and its no-refund policy are unchanged.
Reservations are not exact allocator bytes, measured heap usage or RSS.

### Architecture

Each accepted AST callback creates `NativeWorking` in `facts.rs`, borrowing the
controller and holding a file index, `Cell<usize>` live usage and a limit. The ledger
adds no `Rc`, heap owner or `Drop` implementation; cleanup is explicit. Driver
precharges, projection/header `work` closures, contextual budgets and direct-copy
paths route through this ledger for Native. Driver releases, region accounting and
comment-plan checks use the same ledger, independently of shared `FactSink` storage.
Legacy text/byte candidates retain their existing sink-backed path.

### API / Interfaces

- Private `extract_native_v1_fact_candidates(&[Source]) ->
  NativeResult<NativeCandidateReport>` is unchanged; its policy advances to controls-2.
  `extract_native_v1_with` remains the private deterministic limit/checkpoint seam.
- `NativeLimits.semantic_working` defaults to **33,554,432 bytes (32 MiB)**,
  independently of `NativeLimits.sink.working`. It feeds `SemanticLimits.working`.
- `charge_semantic` checks terminal state, polls cancellation, rechecks terminal
  state, then checks live `used + requested` before allocation. Overflow or a value
  above the limit records actual `CheckedDebit { used, requested, limit }` as
  `Quota { counter: SemanticWorking, .. }`, with file scope and `Semantic` or
  `Context` phase. Rejected debits do not increase live usage.
- `NativeWorking::release` checks subtraction; underflow records an invocation
  `InternalInvariant(AccountingUnderflow)` cleanup cause at `PostConsume`.
  Existing fixed-size primary/cleanup reporting and sticky cancellation remain.

### Data Flow

1. Capture, original-byte hashing, preparation, one accepted byte parse and
   compatibility admission retain their existing owners and budgets.
2. Start a fresh zero-used ledger for that file's accepted AST callback. Charge
   source indexes, context plans, normalized arenas, scopes/aliases, header
   schedules, rendering, signatures and metadata through the semantic route.
3. Release at existing owner boundaries (including alias replacement, arena and
   retained-literal cleanup). Keep persistent storage charged while its owner lives;
   region calculations must not refund outer headers or other still-live data.
4. Record sink/error detail before cleanup, copy file statistics, then **drop the
   Driver before explicitly settling residual reservations**. On success Native
   settles the semantic ledger, no longer releasing a semantic delta from the sink.
   On failure, checked sink rollback precedes ledger reset after owners unwind;
   this reset never permits more work in that failed callback.
5. A known semantic-working quota leaves that file's original-hash module baseline
   only, discards its facts/warnings/replay, marks it incomplete and continues
   siblings. Genuine sink capacity remains independent and invocation-terminal:
   no successful partial output, replay or Evidence on terminal failure.

### Edge Cases

- Exact live capacity accepts; one byte below the required reservation rejects.
  Sequential statements may reuse released capacity even when summed debits exceed
  the limit. Every accepted callback starts fresh, including after local denial.
- A known contextual semantic-working debit remains a local `Context` quota through
  generic `WorkingLimit` lowering. Opaque context/node/depth, projection and vendor
  parser limits still terminate as `UnclassifiedNativeBound`; do not guess quotas.
- Zero-byte charges still poll; an existing terminal cause prevents further polls
  and debits. Cancellation precedes quota rejection and remains terminal at semantic,
  post-consume and post-drop checkpoints, including after local denial.
- Release underflow preserves an existing terminal primary or associated earlier
  local quota and adds cleanup detail. Sink failures are captured before semantic
  releases so capacity is never relabeled as a local quota.
- This does not change source certificates, initialization, parser admission,
  normative JSON, vendor/parser code, default limits, public schema, G5 or G6.

### Example usage

Private in-module test usage, not a public profile API:

```rust,ignore
let limits = NativeLimits {
    semantic_working: 64 * 1024,
    ..NativeLimits::default()
};
let result = extract_native_v1_with(&sources, |_| false, limits, None)?;
// Inspect result.complete and aligned result.controls before using candidates.
// A local SemanticWorking quota retains only that file's module baseline.
// A terminal Err must not publish any partial candidates or replay.
```

### Tests

**Main-supplied technical receipts; this delegate ran no commands/tests.** First
compile PASS; initial semantic-working filter **15 tests: 12 PASS / 3 FAIL**.
The 8,192-element list / 4,096-line fixtures exceeded an existing parser limit,
and the warning fixture's whole parse was not admitted. Main corrected only test
fixtures, with no parser/quota-limit increase; runtime is unchanged from that first
compile. The follow-up command timed out at **120 s during compilation**: no test
or lint PASS is claimed for it. Main verified no process remained before retry.

Current focused Native controls: **31 PASS, 71.23 s (11 new + 20 existing)**;
semantic ledger: **6 PASS, 0.00 s**: **17 new ordinary tests** since controls-1.
First all-target Clippy (`--no-deps -- -D warnings`): **PASS, 27.23 s**.
Coverage includes zero/exact/one-byte-
below limits, actual context debit, sibling isolation after emitted facts/warnings,
live reuse, alias/header ownership, metadata/render/signature/literal paths,
independent fatal sink capacity, overflow/underflow and post-consume cancellation.
Initial source-only review: **no P0–P3**; suggested same-named-scope alias/header and
post-consume-cancel coverage was added. Re-review: **no P0–P2, one P3** for the stale
scripts-unchanged/no-fresh-Python-claim text, corrected here. The Python checker
changed after the draft; fresh Python results follow. Reviewers ran no commands/tests.

**Final bounded technical gates PASS (main-observed):**

- Ruff ordinary **639 PASS / 36 ignored, 867.58 s, ONCE**. This is **not** a
  full-project **1,239-library** run, nor inherited validation from the historical
  **1,222** run. Runtime remains unchanged from first compile; Rust corrections
  were test-fixture-only, with no parser/quota-limit increase.
- **18 adapter PASS, 15.71 s; 8 engine PASS, 1.07 s**.
- All **204 explicit gates PASS**: **165 reference, 226.43 s + 3 native, 1.23 s +
  36 Ruff, 491.77 s**. Includes known non-parity assertions, not all parity matches.
- Five original groups **117/71/44/112/20** retain exact resource/codec `[]`;
  **364 normal / 677 byte-positive** comparisons preserved. Initialization **1,503**,
  old **784** matrices / **88** outside controls, and long-spelling **38 positives /
  16 certificates / 4 unresolved controls** preserved. These are overlapping
  inventories, not a summed unique-case count.
- Target checker tests **25 PASS, 0.061 s (+2)**. Python **526 discovered:
  513 PASS / 13 isolation-required skips, 5.174 s**; isolated byte **23**, visitor
  **43**, codec **24**, all PASS without skips. Across lanes this covers **526 unique
  tests**, not 526 discovery-lane passes or a sum with isolated reruns.
- Final fmt and all-target Clippy **PASS, 12.43 s** (first Clippy also PASS above).
  Source **308 PASS**; unchanged vendor **99 files / 67 Rust / 2,392,196 bytes PASS**.
  Static target checks retain G4 OPEN / implementation Pending, six OPEN / one
  IN_PROGRESS / one CLOSED; resources full audit **NOT_ENUMERATED** and
  `closureEvidence=[]`.

### Delivery receipt — bounded IMPLEMENTATION + DELIVERY PASS

**Bounded semantic-working IMPLEMENTATION + DELIVERY PASS**, not G4/resources
closure. Technical results above and delivery results here are fresh main-supplied
receipts, not inherited controls-1 validation. This delegate ran no commands/tests.

**Fresh consumer PASS (main-observed):** **105 fresh-lock packages**;
`native_typescript_public_api_offline` **1 PASS, 0.42 s** (build **20.62 s**),
five contained local Ruff crates, ABI **0.1.5**, offline/source-hash recheck PASS.
Tested SOURCE snapshot
`9ebaf9513b737f1beae21e462805991a9f6c53f45a4ea990c6c3f6a7212d4c29`:
**308 paths / 13,984,165 bytes**. This is **not a Git commit or an attestation of
later receipt prose**. Helper verified child shutdown and copy cleanup; empty owned
parent `rmdir` PASS. Scratch parent verified EMPTY; no owned run retained, and
nonowned fixtures were never deleted.

**Guarded cleanup PASS (main-observed):** dry-run clear, zero blockers/protected
outputs. Main reviewed `target/debug` as ordinary Cargo outputs and `target/tmp`
as empty, with no requested retained deliverables. Apply **cleaned, Cargo return 0**;
removed **1,576,148,992 estimated allocated bytes (~1.47 GiB)**, not exact APFS delta.
Target **ABSENT**, follow-up **already_clean / Git diff check PASS**; **no Cargo
after cleanup**. No owned run retained; this run did not inspect or remove nonowned scratch.

Docs **FROZEN for main's final read-only source/vendor/target/helper/Git checks,
without rebuilding**, after these receipt-only edits. No new-feature authorization.

### Limits

The full G4 counter/debit/poll audit remains **NOT_ENUMERATED**. Only this bounded
semantic-working adapter gap is implemented. G4 stays **six OPEN / resources
IN_PROGRESS / initialization CLOSED**, `openObligations=7`; target ADOPTED/PRIVATE,
implementation Pending / G4 OPEN and `nativeTargetPending` unchanged. Initialization
is COMPLETE/STOPS. No allocator-abort/OS recovery, forced real OOM coverage,
CPython time/RSS/MemoryError equivalence or hard deadline is promised.

Initial tree was clean at user-committed **`88551e5` (`Native v1 typed resource/control
slice`)**; current controls-2 work is unstaged/uncommitted, with no commit made.
Delivery PASS does not attest a Git revision. Pre-existing nonowned user
fixtures are neither inspected nor touched by this delegate. This six-file docs-only edit
uses reads/search/`apply_patch` only: no commands/builds/tests/Cargo/Git/cleanup.

### Related files

- [`python_ruff.rs`](../src/analysis/python_ruff.rs): private entrypoint.
- [`facts.rs`](../src/analysis/python_ruff/facts.rs): limits, ledger, Driver,
  context/projection adapters and transaction settlement; six ledger unit tests.
- [`expressions.rs`](../src/analysis/python_ruff/expressions.rs) and
  [`metadata.rs`](../src/analysis/python_ruff/metadata.rs): arena/render/literal/metadata owners.
- [`native_target.rs`](../src/analysis/python_ruff/native_target.rs): typed controls;
  [`native_control_tests.rs`](../src/analysis/python_ruff/native_control_tests.rs): integration coverage.
- [`projection.rs`](../src/analysis/python_native/projection.rs),
  [`type_comments.rs`](../src/analysis/python_ruff/type_comments.rs),
  [`python_facts.rs`](../src/analysis/python_facts.rs): related storage and sink interfaces.

## Native v1 typed resource/control boundary

**HISTORICAL at user-committed `88551e5` (`Native v1 typed resource/control slice`).**
The controls-1 design, original HEAD/WORKTREE inputs, hashes and receipts below are
preserved history, not current controls-2 validation or cache status. The bounded
semantic file-working adapter gap is now implemented by the
[independent semantic-working budget](#native-v1-independent-semantic-working-budget);
the full G4 audit remains open.

### Overview

**Bounded typed Native control/resource batch IMPLEMENTATION + DELIVERY PASS.**
This is an explicit private opt-in,
not a production backend, grammar proof or G4 closure. The normative target stays
ADOPTED/PRIVATE with implementation Pending / G4 OPEN; `nativeTargetPending` is
unchanged. Progress is six OPEN, one IN_PROGRESS (G4-RESOURCES), one CLOSED
(frozen initialization); summary `openObligations=7` includes resources.

### Architecture

The root `python_ruff.rs` entrypoint delegates to `facts.rs`, which runs the byte
lane with a `NativeControl` controller. `byte_facts.rs` adapts source preparation,
compatibility and parser boundaries; the semantic Driver and shared `FactSink`
retain transactional baseline/rollback behavior. No vendor/parser, normative JSON,
default, public schema, Evidence, G5/G6 or helper contract change is made by this
batch. Historical byte-facts-22, text facts-7, frontend-5 and production static-8
policies remain distinct and unchanged.

### API / Interfaces

- `extract_native_v1_fact_candidates(&[Source]) -> NativeResult<NativeCandidateReport>`
  is private to analysis and uses policy
  `python-native-target-312-v1-private-controls-1`. Its normal wrapper uses the
  existing cooperative deadline; private `extract_native_v1_with` accepts limits
  and a checkpoint callback for deterministic controls, not a public profile API.
- `NativeCandidateReport` contains `candidate` (report plus byte outcomes),
  aligned per-file `controls: Vec<Option<NativeFailure>>`, and `complete`.
  `complete` means every file is `AcceptedFacts`, not compatibility certification.
  Syntax/unsupported files can make it false without a resource control.
- `NativeFailure` carries typed cause, phase and file/invocation scope. Quota
  debits preserve actual `used`, `requested`, `limit`, including overflow operands;
  a nonrejecting quota becomes an invocation invariant, never a fabricated quota.
- `NativeResult<T>` has a fixed `Copy` `NativeTerminal` error containing `primary`
  and optional `cleanup`, bounded to **<=128 bytes**, without boxing. Narrow,
  function-scoped `clippy::result_large_err` exceptions document why OOM reporting
  must not allocate to box the error; a unit test pins Copy and the size bound.
- `SourceResource` and shared `SinkFailureDetail` are typed at the originating
  guard. Adapters do not guess causes from reason strings, parser statistics or
  lowered test limits. Sink capacity stays invocation-wide even during one file.

### Data Flow

1. Validate capture count, raw byte caps and source metadata before parsing;
   allocate the bounded controller with checked reservation and establish identity.
2. Hash original captured bytes and prepare once. Known local prepared-byte and
   compatibility debits retain their actual operands; invocation aggregates remain
   separate. Preserve source-selection provenance and the frozen initialization
   certificates; no new source exception authority is introduced.
3. Use one checked byte parse for an accepted file, existing compatibility/context
   admission and semantic lowering. Known file-local preparation/compatibility and
   semantic node/edge/depth quota failures roll back semantic facts/warnings to the
   original-hash module baseline, mark the file incomplete and continue siblings.
4. Record typed sink failures before legacy lowering. Report capacity records its
   actual rejected operands **before** returning generic `ReportLimit`. Finalize
   and measure output only while the invocation has no terminal failure.
5. Return `Ok` only after terminal checks. Capture/raw/aggregate/report/sink/output
   capacity, checked recoverable allocation failure, invariant and sticky cancel
   are terminal `Err`: no successful partial result, replay or Evidence publication.

### Edge Cases

- The controller preserves the first terminal primary; explicit cleanup may add a
  separate cleanup cause. Cleanup after an associated earlier local quota retains
  that quota as primary **and** the cleanup failure, rather than erasing either.
- Ordinary later cancellation after a local quota is invocation-terminal; it does
  not make earlier sibling output publishable. Finalization, serialization and
  final/post-drop checkpoints are included in sticky cancellation handling.
- Opaque vendor lexer/parser resource limits and opaque context/projection bounds
  terminate as `UnclassifiedNativeBound` with origin, not a fictitious file quota.
  A known projection invariant is terminal `InternalInvariant`, not unsupported
  syntax. Unsupported source/payload and certified Syntax@0 remain distinct from
  resource failures and do not gain invented Python exception certificates.
- Empty input may complete; `ByteOutcome::Parsed` alone still means parser
  acceptance, not `AcceptedFacts`, CPython admission or complete target support.

### Example usage

Private in-module usage (not a public Rust API or a runnable external example):

```rust,ignore
match extract_native_v1_fact_candidates(&sources) {
    Ok(result) => {
        // Inspect result.complete and each aligned control before using candidates.
        // A local quota leaves only that file's module baseline; siblings may survive.
        inspect_candidates(result);
    }
    Err(terminal) => {
        // Inspect terminal.primary and terminal.cleanup; publish no partial output.
        inspect_terminal(terminal);
    }
}
```

The `inspect_*` names are illustrative. Integration fixtures use three files to
check middle-file isolation against complete legacy facts/IDs/diagnostics/raw replay,
and tiny private limits to test terminal invocation dispositions deterministically.

### Tests

**Main-reported integrated technical gates PASS; this docs-only delegate ran no
tests/commands.** Initial focused receipts and corrections are retained below:

- Python target tests **23 PASS**. Initial compile failed an old test-only Driver
  initializer missing `native`/`context_limits`; next failed an added serializer
  test's unqualified `Result` alias. Both test-only issues were fixed; not a
  first-try-all-green claim.
- Native integration **20 PASS, 12.14 s**; native_target filter **17 PASS, 0.81 s**
  including one unrelated test. One bounded-carrier unit test was added afterward
  and is covered by the full library run below, not the earlier focused count.
- Byte **13 PASS, 0.46 s**; shared **14 PASS**; source **20 PASS / 1 ignored**.
  Coverage includes local isolation, actual debit operands, report capacity,
  opaque terminal bounds, identity preservation and first/last observed cancellation
  ticks at every applicable checkpoint (including empty input).
- First Clippy failed only five `result_large_err` warnings; intentional
  allocation-free fixed carrier rationales and the bound test address them.
  Final Clippy **PASS, 13.36 s**. Fmt, source **308**, vendor **99 files / 67 Rust /
  2,392,196 bytes**, target checker and Git diff whitespace check **PASS** as reported.
- Independent review found **two P2**, fixed; re-review found **no P0–P3**.
  Reviewer was read-only and ran no tests.

**Final integrated results (main-observed):**

- Full library **1,222 PASS / 210 ignored, 988.80 s, ONCE**: 50 new ordinary
  tests since the historical 1,172 checkpoint. **18 adapter_api PASS, 16.19 s**;
  **8 engine_api PASS, 1.08 s**.
- All **204 explicit gates PASS**: **165 reference, 228.43 s + 3 native,
  1.24 s + 36 Ruff, 497.91 s**. These include known non-parity assertions,
  not all parity matches.
- All **364 normal / 677 byte-positive comparisons preserved**. Five original
  groups **117/71/44/112/20** retain exact resource/codec `[]`. Initialization
  **1,503**, old **784** matrices / **88** outside controls, and long-spelling
  **38 positives / 16 certificates / 4 unresolved controls PASS**. Keep these
  overlapping comparison inventories separate, not a summed unique-case count.
- Python **524 discovered: 511 PASS / 13 isolation-required skips, 5.597 s**;
  isolated byte **23**, visitor **43**, codec **24**, all PASS without skips.
  Across lanes this covers **524 unique tests**, not 524 discovery-lane passes
  or a sum with isolated reruns. Target checker mutation tests **23 PASS**.
- Final lint **PASS, 13.36 s**; fmt, source **308**, unchanged vendor **99 files /
  67 Rust / 2,392,196 bytes**, and target checker PASS. Target checker retains
  six OPEN / resources IN_PROGRESS / initialization CLOSED and identity Pending /
  G4 OPEN. Runtime is unchanged after the review fixes. The bounded-carrier test
  and function-scoped lint allowances were added before successful final Clippy;
  the test is covered by final Clippy and the full library run, not initial focused
  counts. Earlier test-only compile
  and intentional fixed-error lint iterations remain part of this receipt:
  **not first-try-all-validation PASS**.

### Limits

The full counter/debit/poll audit is **NOT_ENUMERATED**; G4-RESOURCES remains
IN_PROGRESS with no closure evidence. The independent semantic file-working origin
adapter is **OPEN**: the default is indirectly bounded by the shared sink; there is
no ineffective semantic-working test override or independent coverage claim.
Opaque bounds remain terminal pending typed origin coverage. Recoverable checked
allocation handling is not a catch-all for every internal/infallible allocation.
No forced real allocator OOM coverage is claimed. Allocator abort and OS/process
termination have no recovery guarantee; no CPython wall-time/RSS/MemoryError
equivalence or hard deadline is promised. Initialization is COMPLETE/STOPS.

### Delivery receipt — bounded IMPLEMENTATION + DELIVERY PASS

**Bounded typed-control IMPLEMENTATION + DELIVERY PASS**, not G4/resources closure.
Broad Rust, API, all explicit oracles and Python preservation PASS as recorded above.

**Fresh consumer PASS (main-observed):** 105 fresh-lock packages;
`native_typescript_public_api_offline` **1 PASS, 0.45 s** (build **20.92 s**),
five contained local Ruff crates, `tree_sitter_language` ABI **0.1.5**, offline
source-hash recheck PASS. Tested SOURCE snapshot
`dfb7784e65d8566c3d484b02d870401c2f8aad43345e8fb66d0e1e71c9535db3`:
**308 paths / 13,932,098 bytes**. This is **not a Git commit or an attestation of
later receipt prose**. Helper verified child shutdown/copy cleanup; the empty owned
parent was removed by `rmdir`, and the cache scratch parent was verified EMPTY.
No historical target-adoption consumer/cache PASS is inherited.

**Guarded cleanup PASS (main-observed):** dry-run clear, zero blockers/protected
outputs. Main reviewed `target/debug` as ordinary Cargo outputs and `target/tmp`
as empty, with no requested deliverable or retention. Guarded apply returned
**cleaned, Cargo code 0**; removed **1,583,030,272 estimated allocated bytes
(~1.47 GiB)**, not exact APFS/free-space delta. Target **ABSENT**, follow-up
**already_clean / Git diff whitespace check PASS**; **no Cargo after cleanup**.
No artifacts retained. Protected `.ideomancer/`, `dev-artifacts/javascript-worker`,
global caches/toolchains and other projects were untouched.

Docs **FROZEN for main's final read-only source/target/vendor/helper/Git checks,
without rebuilding**, after these receipt-only edits. No new-feature authorization;
G4 remains six OPEN / resources IN_PROGRESS / initialization CLOSED, implementation
Pending and `nativeTargetPending` unchanged. Initialization COMPLETE/STOPS.
Initial HEAD **`dea9b0c`**, dirty completed uncommitted admission docs + target
adoption; all current changes unstaged/uncommitted, with no stage/commit authorized.
This six-file delegate uses reads/search and `apply_patch` only, with no commands,
builds/tests/Cargo/Git/cleanup. All validation/consumer/cleanup receipts above were
supplied by main, not newly executed by this delegate.

### Related files

- [`python_ruff.rs`](../src/analysis/python_ruff.rs),
  [`facts.rs`](../src/analysis/python_ruff/facts.rs),
  [`native_target.rs`](../src/analysis/python_ruff/native_target.rs),
  [`byte_facts.rs`](../src/analysis/python_ruff/byte_facts.rs).
- [`source.rs`](../src/analysis/python_ruff/source.rs),
  [`python_facts.rs`](../src/analysis/python_facts.rs),
  [`native_control_tests.rs`](../src/analysis/python_ruff/native_control_tests.rs).
- [Adopted target](python-native-target-312-v1.json),
  [separate progress ledger](python-native-g4-obligations.json),
  [admission/action boundaries](python-g4-admission-boundaries.md).

## Approved finite Native v1 target

**HISTORICAL target-adoption/streaming-resolver checkpoint below.** Its APIs,
policy names, validation, hashes, WORKTREE and cache receipts describe that slice,
not current typed Native control validation. For current behavior/status see the
[typed boundary](#native-v1-typed-resourcecontrol-boundary); the adopted contract
and historical byte candidate remain unchanged.

### Overview

The user **explicitly approved** a new finite Native boundary, not a narrowing of
the legacy selected Python >=3.12 helper. The canonical
[`python-native-target-312-v1.json`](python-native-target-312-v1.json) is
ADOPTED/PRIVATE, target ID `ideomancer-native-python-312-v1`. First reference:
**CPython 3.12.11 / Unicode 15.0.0**, original captured bytes,
`ast.parse(bytes, mode='exec', type_comments=True)` followed by the existing extractor.
No compilation/execution of analyzed code is implied.

The target covers **full Python 3.12 file-reachable grammar and exact observable
first exception class/line**, including IndentationError/TabError, within declared
encodings and native quotas; not full human error text. `unsupportedSyntax=[]`
and `malformedPayloadWaivers=[]`; unproved in-target behavior **BLOCKS G4**.
Invalid grammar is in scope too: Python 3.13 syntax under PY312 needs the proper
reference failure, not an unsupported-syntax waiver.
All 72 unresolved outside controls are regression witnesses, not requirements.
The 45 contextual exclusions remain implementation blockers, not domain waivers.
Generic ModuleGrammarWitness remains **NO-GO** without independent production
membership/earlier-action proof; target approval or a profile field cannot supply it.

### API / Interfaces

Only the private byte candidate carries `native_target=Some(...)`; normal text
facts and syntax reports retain `None`, omitted when serialized. Identity contains
`target_id`, `reference_implementation`, `reference_python`, `reference_unicode`,
`codec_revision`, `unicode_revision`, `resource_revision`, `contract_sha256`, and
`status=Pending`. Revisions are `cpython-3.12.11-codecs-stream-v2`,
`ucd-15.0.0-v1`, `ideomancer-native-python-resources-v1`.
Pending is **not** admission, support or a resource-compliance seal. Reference
versions never become fabricated actual `pythonVersion` metadata.

`source_fp` includes named, length-framed native module, normative contract,
checker and checker-test inputs. The mutable progress ledger is separate from the
normative contract SHA: opening obligations does not change that SHA.
Private policy is `python-ruff-private-byte-facts-22`; facts-7/frontend-5 and
production `python-static-8-generic-facts` names remain unchanged. No public
schema/evidence/default/toolchain/version change, G5/G6 authorization or cutover.

### Data Flow

Codec membership is immutable by value, not whatever the resolver happens to accept:
445 alias records (all five fields, including origin) and 70 table records freeze
the **62 ASCII-identity table families**, strict ASCII/Latin-1/UTF-8 and finite
aliases. UTF-8-SIG requires the captured-source BOM/history gate on the remaining
signature-free buffer; tokenizer canonicalization/source origin precedes lookup.
Alias SHA256: `9c7f6617eea816ee0ec104455c667da8fa0799137b5b596475c7671d3d249e43`.
Table SHA256: `de9d711ea15bbca0cd3ab1af19d591a275946532c3e4ac5d4c3c31bf22296c43`.

**Implemented first generic conformance fix:** `codecs312::lookup` streams raw
spelling into a fixed **64-byte normalized-key buffer**, replacing the arbitrary
64-byte raw cutoff. It polls at most every 256 raw bytes, rejects NUL/non-ASCII
per byte without copying the raw spelling, and bounds-checks both pending separator
and next character. ASCII alphanumerics lowercase; dots remain; intervening
punctuation collapses to `_`, leading/trailing punctuation disappears. An overlong
normalized key cannot match immutable keys or length-preserving dot fallback:
it is Unknown/nonmembership, **not quota failure**. Exact alias-over-module flags,
alias-only dot fallback and unreachable mixed-case `csHPRoman8` remain preserved.
Long raw spellings of 65/255/256/257/1024/4097 bytes that normalize to supported
names now match CPython; no codec data was added.

### Edge Cases

The contract requires distinct UnsupportedText (44 frozen T families),
PlatformCodec (`mbcs`/`oem`) and UnknownCodec taxonomy with no dynamic hooks,
imports, probes or fallback. Frozen non-text and always-failing codecs remain
initialization-failure obligations. Earlier certified NUL/BOM errors still dominate.
These are requirements, not a claim that all current private distinctions comply.

Native quotas and dispositions are **adopted requirements, not fully enforced
implementation claims**. Numeric limits are normative in the JSON; accounting
requires actual debit before work/allocation, separate cumulative lexer/parser/
compatibility charges and no rollback refunds. Actual file-local quota exhaustion
must carry a typed stage and baseline-only incomplete result; siblings may continue.
Capture/raw caps/invocation aggregates/report/output/sink capacity and recoverable
checked allocation failures require a hard typed invocation error: **no successful
partial result or Evidence**. Cooperative sticky cancellation is terminal with no
Evidence. OS termination/unrecoverable allocator abort has no recovery guarantee;
neither successful analysis nor a new fabricated Python exception is promised.
This is not CPython wall-time/RSS/MemoryError equivalence. Existing legacy private
ResourceLimit reports/cancellation do not close G4-RESOURCES.

### Example usage

When reviewing a private byte candidate, read `native_target.reference_python`
as reference intent only; independently check admission, certificate and progress.
A long punctuation prefix followed by `U8` normalizes to `u8` and resolves through
the frozen registry, while an overlong normalized key remains Unknown. A successful spelling
comparison proves neither general grammar nor resource-policy compliance.

### HISTORICAL implementation and validation receipt — bounded implementation + DELIVERY PASS

Main reports **first focused PASS**, with no subsequent runtime-code fixes:
20 Python checker mutation tests; five native-target Rust tests (filter selected
six including one unrelated); nine codec unit passes / one old ignored;
18 byte-codec passes (14 old + four new). The new ignored oracle
`trusted_long_codec_spellings_preserve_source_facts_and_initialization_policy`
PASS **31.29 s**: 38 complete facts/raw-replay positives, 16 Syntax@0 initialization
controls, four unresolved non-parity controls. Main reconciled JSON schema/Rust
field names/CamelCase/revisions before compilation, not as a post-failure fix.
Private identity and streaming lookup runtime/data remain unchanged since first focus.

Final source inventory **307 PASS** (+5 from 302). New static checker
`scripts/check_python_native_target.py` and its 20 mutation tests are integrated
into CI by main. Data 445 / tables 70 / families 62 / aliases 326, manifests, PSF
notices and 13 vendor patches remain unchanged; the codec provenance reader section
was updated to stream-v2 by its owner, not this delegate.

**Actual final technical gates PASS (main-reported):** full Rust library **1,172 PASS /
210 ignored, 972.60 s, ONCE**; **18 adapter, 17.45 s / 8 engine, 1.14 s PASS**.
All **204 explicit gates PASS**: 165 reference (245.85 s), 3 native (1.24 s),
36 Ruff (492.59 s), including known non-parity assertions, not all parity matches.
Product fmt check / all-target Clippy PASS (Clippy 27.36 s), no lint failure.

Python preservation resolved: **521 discovered, 508 PASS / 13 isolation-required
skips**; isolated byte **23**, visitor **43**, codec **24**, all PASS with no skips.
Together these lanes cover **all 521 unique tests** (old 501 + 20 target tests),
not 521 discovery-lane passes and not an additive count of isolated reruns.
The first 521-test discovery attempt had **504 PASS / 13 skips / 2 errors /
2 failures**: the reviewed stream-v2 `PROVENANCE.md` had changed while the independent
checker anchor was stale. Main advanced **only** its provenance anchor in
`scripts/check_python_codecs312.py` from `c4cd…` to
`cfef226a0858cd32ce9f69e0a422e2f869771141727367bc1ecd5b70fbbe1987`
(plus comment). License mutation tests then reached the intended license checks.
Tables/aliases/manifest/PSF license/source-closure hashes unchanged: a documentation
anchor correction, not a waiver or runtime fix. The failed Python chain stopped
**before** initial broad Rust/Clippy; do not claim first-try-all-validation PASS.

Final long-spelling oracle PASS: **38** new complete facts/IDs/diagnostics/raw
unsorted-replay positives, **16 Syntax@0 initialization controls**, **4 unresolved
non-parity controls**; raw headers 65/255/256/257/1024/4097 plus punctuation variants
and two canonical bad-ordinary controls. Old normal **364** and byte **639**
comparisons preserved; 639 + 38 = **677 byte-positive comparisons**, not unique-input
counts. All five old groups **117/71/44/112/20** retain exact resource/codec `[]`.
Keep the existing **1,503 initialization comparisons**, **784 old-family matrix
cases**, and new **16 long-source certificate comparisons** separate, not unique
case claims. All ten legacy source promotions and scope pins PASS.

Priority review of the exact scoped diff and pinned CPython: **no P0–P3**; reviewer
ran no builds/tests. Vendor PASS **99 files / 67 Rust / 2,392,196 bytes**, **65 pristine /
14 modified / 51 unchanged / 2 authored**; schema 13 unchanged, no patch 14.
Codec checker PASS **70 tables / 62 families / 445 records / 326 aliases**, license
verified. No source.rs/D1–D7 predicate/parser/vendor/payload/manifest changes;
private ParserIdentity optional metadata/fingerprint and codec reader changed,
not legacy helper/public API/default/G5/G6.

[`python-native-g4-obligations.json`](python-native-g4-obligations.json) tracks eight
categories: **seven OPEN**, only frozen F3e initialization failure policy CLOSED.
Initialization stays COMPLETE/STOPS. Next: typed resource/control batch, then
production grammar/action/rejection-diagnostic proofs, not another init microstage.

**Target-adoption + streaming-resolver slice DONE / implementation + DELIVERY PASS**,
not G4 acceptance. Static target checker retains ADOPTED / Pending / G4 OPEN;
mutable progress is not embedded in the normative contract SHA. Adopted resource
dispositions remain unimplemented; current native ResourceLimit/cancel reports
retain legacy behavior. NativeTarget Pending remains reference intent, not an
admission/support/resource-compliance seal.

**Fresh consumer PASS (main-reported):** 105 fresh-lock packages,
`native_typescript_public_api_offline` **1 PASS**, five contained Ruff crates,
`tree_sitter_language` **0.1.5**, source-hash recheck PASS. Tested SOURCE snapshot
`5ba7d6e3ebd9aa85fae7c395e31f450f78669ceda3c3fbbe18416911b737c659`:
**307 paths / 13,758,940 bytes**. This is **not a Git commit or an attestation of
later receipt prose**. Owned helper child cleaned; parent
`~/.cache/agent-test-runs/native-target-consumer-parent.sHkHl7` removed successfully
by the rmdir trap; no owned artifacts retained, no inherited consumer/cache PASS.

**Guarded cleanup PASS (main-reported):** preflight clear, zero blockers/protected
outputs, no samples; only normal debug/tmp top-level entries, no user deliverables;
shared scratch parent empty at inspection. Apply returned **status=cleaned,
Cargo return code 0**, target ABSENT. Removed **1,486,258,176 estimated allocated
bytes (~1.38 GiB)**, not an exact APFS/free-space delta. Follow-up helper
**already_clean** and Git diff whitespace check PASS; **NO Cargo after cleanup**.
Protected JS `.ideomancer/`, global caches, toolchains and other projects untouched;
no owned test/build/debug artifacts retained.
HEAD supplied as `dea9b0c`; initial DIRTY docs-only admission consolidation and new
work uncommitted. Historical clean/absent-target and HEAD/WORKTREE receipts below
describe their snapshots only. Work unstaged/uncommitted. Docs frozen for main's
final read-only source/target/vendor/helper verification **without rebuilding**.
This delegate ran no commands/builds/tests/Cargo/cleanup/Git writes.

### Related files

- [Normative Native target](python-native-target-312-v1.json) and separate
  [G4 progress ledger](python-native-g4-obligations.json).
- [Admission/action boundaries](python-g4-admission-boundaries.md) and
  [version strategy](python-native-replacement-feasibility.md#version-strategy-approved-private-native-v1).
- [`native_target.rs`](../src/analysis/python_ruff/native_target.rs),
  [`codecs312.rs`](../src/analysis/python_ruff/codecs312.rs),
  [`source.rs`](../src/analysis/python_ruff/source.rs) and
  [`byte_facts.rs`](../src/analysis/python_ruff/byte_facts.rs).
- [`check_python_native_target.py`](../scripts/check_python_native_target.py) and
  [`test_python_native_target.py`](../scripts/test_python_native_target.py).

## Native migration parity foundation

### Completion contract and remaining gates

P1 finishes when a native backend can replace the existing extractor through the
supported product seams, not when another synthetic fixture parses. The contract
is the observable behavior of `python_extract.py`: complete ordered facts and
diagnostics, redaction, identities/spans, supported input bytes, failures and
resource behavior. It is **not** Python execution, type inference or a control-flow
graph. Syntax without a dedicated fact still needs exact descendant traversal.

The development comparison baseline is **Python 3.12**, with the actual trusted
interpreter patch reported by the oracle gate. This is not a change to production's
existing Python >=3.12 prerequisite, nor approval of a narrower production language
or encoding contract. Additional minor-version claims need separate acceptance.

The finite completion ledger is:

| Gate | Outcome and required acceptance | State |
| --- | --- | --- |
| P1-G1 | Generic expression and ordinary-body coverage: containers/operators/indexing, call-free defaults, conditions, loops and context managers; hidden calls/warnings, owner restoration, spans and one counted walk remain exact. | Implemented and locally validated for the bounded G1 subset below |
| P1-G2 | Close the generic visitor inventory: remaining statements, targets/writes/imports, arbitrary callees/splats, comprehensions/lambdas/generators, await/yield/walrus, all headers and literal/identifier forms. Every target-version node has a normalization/traversal rule and cross-family oracle cases. | **PRIVATE IMPLEMENTATION COMPLETE/CLOSED** for current admitted Python 3.12 Module-AST lane: closed class/field inventory + full-output/raw-replay coverage, 364 matching positives and completed preservation checkpoint; not complete Python compatibility or G4–G6/cutover |
| P1-G3 | Preserve every existing discovery/framework side output: decorators, CLI/job/API entry facts, route diagnostics and FastAPI host/prefix/include/mutation metadata, including aliases and literal-retention limits. | **PRIVATE IMPLEMENTATION COMPLETE/CLOSED** for the same admitted lane, including metadata/diagnostic/cap coverage and completed preservation: 108 Ruff (17 opt-in), 685 library (191 ignored), 18 adapter / 8 engine, 165 reference + 3 native; no new framework semantics or G4–G6/cutover approval |
| P1-G4 | Close grammar/version/encoding/failure differences: original-byte digests, decoding/cookies, physical layout and exact observable parse diagnostics. No unexplained valid-file rejection or invalid-file acceptance in the approved compatibility suite. | Open overall: [finite F3e initialization failure-policy batch COMPLETE](#f3e-initialization-failure-policy-batch-closure), all five exit items PASS; STOP initialization substages. Broad + focused corrected-test coverage, not one full 1,157-PASS run; 26 API/203 explicit/final lint/source/vendor and fresh consumer/guarded cleanup PASS. Target absent, already_clean, no Cargo afterward. This closes only the existing-profile failure policy, not initialization success, unknown codecs, grammar/payload/resource/version compatibility or G4/G5/G6. E1/D7 receipts remain historical. |
| P1-G5 | Integrate distinct native identity, evidence/snapshots, CLI/library dispatch, workflow revalidation and capabilities. Preserve old-save reading/rendering; rediscovery invalidates stale claims. Native operation must not probe Python. | Pending; public migration design required |
| P1-G6 | Existing-engine usefulness and operational/cutover acceptance: class/callable/API/network/services views, adapter proofs, saved-source reuse, supported platforms/toolchain/package/resource checks, then explicit replacement approval. | Pending |

G1's named-base/annotation predecessors and its next expression/body work do not
close G2–G6. Partial milestones remain partial; passing oracle counts are not a
coverage percentage. A production incomplete backend is a separate, explicitly
approved product boundary—not a substitute for replacement parity.

#### Generic inventory and implementation strategy

- **Declarations/headers:** all function/class forms, signatures, parameter/default/
  annotation facts, bases, decorators and child visitation order.
- **Expressions:** every special `expression()` branch plus exact opaque AST-node
  names; descendant calls/warnings remain independent from shape rendering.
- **Statements/writes/imports:** exact helper traversal, bindings/invalidation,
  annotation-only nonwrites, router mutation behavior, aliases and neutral syntax.
- **Existing metadata:** all custom helper visitors and diagnostics, without adding
  private conventions or strengthening runtime claims during migration.
- **Input/failure/integration:** bytes and grammar, complete versus incomplete,
  hard extraction limits, identity/capability policy and old-save compatibility.

Keep capture/admission, the pinned front end, transactional emitters, IDs and budgets.
Grow the bounded AST-shaped descriptor layer rather than add fact-specific parsers
for each context. Known fact-neutral wrappers require explicit validation rules;
unknown grammar nodes must not be silently ignored. The one counted CST walk may
build bounded semantic events for later processing, but must not be replaced by
an uncounted traversal or source rescan.

Implementation and handoff use larger, cross-family batches. Within a batch,
disjoint implementation ownership and focused tests remain incremental, but shared
Cargo work is serial and the broader gates/cache cleanup happen at one integrated
checkpoint. Adding one more syntax node is not itself a delivery milestone.

Source order is sufficient only where proven equivalent to helper visitation.
Header/decorator calls require explicit AST-order scheduling before admission:
body imports can affect later-visited return/decorator calls in the helper. Do not
enable these calls merely because their shapes can be rendered.

#### Compatibility and rollout decisions that cannot be skipped

- Resolve the known Python-2 grammar acceptance and valid-Python nested import-layout
  rejection. Collector checks can reject specific invalid forms; they cannot recover
  a tree for every grammar rejection. Maintain a finite correction/exclusion list.
  Reassess the pinned parser before G2/G3 investment if no credible correction path
  exists; no parser dependency replacement is approved by this plan.
  A further AST-only discrepancy is the standalone starred conditional root
  `*(a if ready() else b)`: the Python oracle constructs an AST, while the pinned
  grammar rejects it. That explicit module-only rejection is not counted as parity.
  Ungrouped chained-subscript/member annotation spellings such as
  `def f(x: T[A][B]) -> T[A][B]: pass` are another explicit AST-positive/native
  syntax-error case. Grouped equivalents are separately tested as accepted. These
  differences remain parser-feasibility work, not permission to ignore ERROR nodes.
- Decide encoding coverage explicitly. Current Ruff frontend-5 retains UTF-8/BOM,
  eligible cookies, strict ASCII and 62 pinned ASCII-identity single-byte tables
  with the existing Latin-1 fast path; other codecs remain unsupported or
  unresolved. Historical Tree-sitter/earlier Ruff cookie exclusions below are not
  the current Ruff profile. A narrower production contract needs an explicit
  decision, not a silent migration.
- Scope a production semantic fingerprint to a reviewed closed set of implementation,
  normalization/decoding and dependency inputs. Current private fingerprints include
  test-bearing files and are conservative development identities, not the final policy.
- Design native metadata without inventing `pythonVersion`; review public request
  compatibility and retirement of interpreter settings. Never silently reinterpret
  an AST request or upgrade an old saved snapshot's capabilities.
- Reconcile private module-only `ResourceLimit` reports with production hard-limit
  failures before promotion. Cooperative in-process parsing is not an RSS sandbox.
- Keep representative real-source acceptance consumer-owned and outside project
  source. Never run the analyzed application's commands or import its modules.

Implementation proceeds through G1, G2 and G3; grammar feasibility
is tracked from the start, not postponed until cutover. G4 must close before G5 can
be accepted as a replacement, and G6 is the final stopping gate. New analysis
features or later Python-version lanes are separate work after these gates.

#### Parser-feasibility checkpoint and stop decision

**Historical records:** the following chronological probes and implementation
checkpoints describe their then-current policies, exclusions, inventories and
validation only. They are not current facts-7 limitations or a final integrated
pass. See [the current frontend-5/facts-7 batch](#ruff-visitor-contract-batch-frontend-5--private-facts-7)
for the current finite profile and validation record.

A bounded isolated prototype used the installed Tree-sitter CLI **0.26.11**, native
JavaScript runtime and ABI **15**, cached Python grammar **0.25.0** at revision
`293fdc02038ee2bf0e2e206711b69c90ac0d413f`, and runtime **0.25.10**. Generated C
compiled with the existing C compiler, and language installation/controlled parsing
worked against that pinned runtime. The shipped parser's generator provenance was
0.25.9: regenerated parser-C bytes changed, even though grammar/node-types JSON and
the 20 tested CST structures/acceptance results were unchanged. This is bounded
compatibility evidence, not general generator equivalence or fact parity.
Recorded SHA-256 provenance: upstream grammar
`48bb681fdcc51784077b7d2cbc138a1994309400d32e4ac74fcd304d9fe8ad81`, shipped parser C
`a895f10b3cf7b2608f3283b43cd5cfed70971c7ee4a0136abbaaccbc4a7a25e0`, and regenerated parser C
`543ece58a3968522f2515f6c9a5bd7086cc25fac747e5ed209c3be5a0813f2f9`.

The correction attempt did **not** establish a suitable patched parser:

| Family | Observed prototype outcome |
| --- | --- |
| Nested import layout | Simple variants parsed; an AST-positive comment-containing nested variant rejected. A scanner-only dedent guard produced no improvement. |
| Standalone starred conditional/lambda roots | AST-positive forms still rejected; simple standalone stars and call-argument controls parsed. |
| Ungrouped chained annotations/alias RHS | Chained-subscript/member forms still rejected; grouped/simple/generic declaration controls parsed. |
| Python-2 statements | Python 3 AST rejected while the grammar accepted; collector/failure mapping still needs explicit closure. |

The combined grammar proposal stopped after three successive generation conflicts
(splat/collection, splat/as-pattern, primary/generic-type). It was never compiled or
tested as a corrected parser. The separately compiled scanner-only patch changed
none of the tested results and must not be integrated on this evidence. No registry,
workspace dependency, parser source, global configuration or production default
was changed. All copied/generated sources and test libraries were deleted after
their processes stopped.

**Decision at that checkpoint:** stop unbounded correction-fork investment and do
not begin substantial G3 integration against an assumed-correct frontend. The next
architectural checkpoint was a separately approved native AST-parser evaluation,
now recorded below. Reusable token-local literal validation may proceed; source
rewriting, inserted grouping, recovery reparses and ignored ERROR nodes are not
substitutes for compatible parsing.

Read-only candidate screening identified Ruff **0.12.0**, revision
`87f0feb21a1af67195bebf94d811770393f9f447`, as a possible Rust-1.89-compatible
evaluation lane (declared workspace MSRV 1.85). Its parser is an unpublished
workspace crate. The subsequent isolated evaluation is recorded below; it does not
establish full AST/fact compatibility. Current Ruff main exceeds the project's
compiler baseline.
RustPython Parser **0.4.0** is separately packaged and declares an older MSRV, but
source screening found pending PEP 701 handling and surrogate-value replacement;
it is not an unqualified full-3.12 solution. Its default bigint backend also requires
license review rather than an MIT-only assumption.

The lexical batch performed read-only screening, not candidate builds. Subsequent
explicit approval covered one isolated, exactly pinned Ruff source/dependency
retrieval, license/MSRV/feature review, locked offline build and compatibility
matrix using existing tools. That evaluation did not authorize toolchain
installation, repository adoption, public request/schema changes or a production
switch. No candidate dependency or parser source was added to the product.

#### Isolated Ruff evaluation and next decision

The approved evaluation used upstream tag **0.12.0**, verified at revision
`87f0feb21a1af67195bebf94d811770393f9f447`. Provenance SHA-256 values were:

| Input or inventory | SHA-256 |
| --- | --- |
| Source archive | `c92776b2ecf7f212777a23f165d49f8950fcc40da38b48f770577a8a24788b81` |
| Upstream lockfile | `ccc843838d16f203d18a3410dd120e72e750a89ee42164145ae9cbf181fb6f47` |
| Pruned probe lockfile | `9c9807c1e45cb16fb8626fe59a5b90d516190cb47851be15512649bfcc700fb0` |
| Selected version/feature inventory | `aa9ea3a106f337c043ab95787896cf2c28383a9233d1471e20c46b0a25cb8f26` |

Archive paths and entry types were checked before extraction; one validated
in-tree corpus symlink was omitted. The temporary probe used path dependencies on
`ruff_python_parser`, `ruff_python_ast` and `ruff_text_size`, plus
`serde_json = "=1.0.140"`. Its closure contained **53 upstream packages plus the
probe**. Retained upstream lock entries matched versions, sources and checksums;
selected missing packages were fetched without substituting newer versions. The
Ruff crates had no enabled features; serde_json used default/std features.

The probe built with **Rust 1.89.0 on macOS arm64**, `RUSTUP_AUTO_INSTALL=0`,
locked/offline resolution, two jobs, line-table-only debug information and no
incremental compilation. It used the existing project target directory, not a
second build cache. Ruff declared workspace MSRV **1.85**, but 17 dependency
manifests lacked an MSRV declaration. A successful 1.89 build is not proof of the
declared lower MSRV or of other supported platforms. License metadata review found
no declared copyleft in the retained closure; Unicode notices and upstream
RustPython notices still require preservation/review before redistribution. This
was not full source, binary or legal clearance.

The comparison oracle was **Python 3.12.11**, with Unicode data **15.0.0** and
integer digit limit **4300**. Ruff was explicitly targeted at **PY312**. Candidate
acceptance required both parse success and an empty separate unsupported-version
diagnostic channel: no recovered or errored tree counted as accepted.

Of **114 independently synthetic cases, 105 matched and nine differed** under the
probe's selected comparisons:

| Category | Differences |
| --- | --- |
| Acceptance (3) | Python AST accepts duplicate call keywords (`f(x=1, x=2)`), while Ruff rejects with `DuplicateKeywordArgument`; Python rejects a nonzero 4301-digit decimal integer, while Ruff accepts; Ruff accepts Unicode-16 identifier U+1C89, outside this oracle's Unicode-15 repertoire. |
| Ranges (3) | Ruff's function range includes decorators rather than beginning at `def`; its direct generator-argument range omits the parentheses; its typed-assignment range omits an ending type comment included by the comparison AST. |
| Literal/value API (3) | Escaped lone surrogates `\ud800` and `\udfff` become replacement U+FFFD; the large-hex case exposes raw spelling rather than a decoded big integer. The last difference is an API representation mismatch, not a demonstrated numeric-value error. |

The tested Tree-sitter rejection families and PEP 701/`:=` f-string call
distinctions worked in Ruff. The compared AST inventory had no differences, but
excluded f-string wrapper/constant representation; neither that result nor the
105 matching cases establishes full AST, fact, diagnostic or Python-version
parity. The probe imposed a 1 MiB input gate, not a hard memory/resource sandbox.
Original-byte decoding/cookies and the complete product resource contract remain
separate work.

**Decision: do not adopt unmodified Ruff 0.12.0 as a drop-in replacement.** Its
syntax coverage makes it a credible candidate for one further bounded experiment,
not permission to relax the AST contract or proceed with G3 integration. The
duplicate-keyword check is a post-argument-construction validator; a dedicated
AST-only parser policy or reviewed upstream patch may be a finite correction.
Blindly suppressing errors or consuming recovered trees is not that policy.

The recommended next checkpoint was one isolated AST-only-policy plus
compatibility-adapter experiment at this same pin. It was subsequently approved
and completed as recorded in the next section, with these intended gates:

1. Prove duplicate-keyword AST acceptance without weakening genuine syntax/version
   rejection or accepting recovery output.
2. Prove bounded source-backed literal handling, including lone surrogates and
   large integers, plus Python-3.12 Unicode/digit admission gates.
3. Prove explicit token/range projections for the three observed span differences
   and test the corrections together against the full probe matrix and focused
   adversarial controls.

Stop if those corrections require broad grammar changes, unsound diagnostic
waivers or an unbounded compatibility layer. Even a successful experiment only
justifies a separate parser-adoption design; G2–G6 and explicit production cutover
approval remain necessary. No public backend/default, product manifest or product
lockfile changed in this evaluation.

Temporary source, archive, probe and reports were removed after processes stopped.
The hashes and aggregate findings above are retained as the evaluation record,
not as a checked-in reproducible harness. Downloaded Cargo registry dependencies
remain in the normal reusable cache, outside project-cache cleanup scope.

#### Bounded AST-only-policy and adapter experiment: completed, not adoption-ready

The separately approved experiment retained the same Ruff **0.12.0** commit,
Python **3.12.11** / Unicode **15.0.0** / decimal limit **4300**, and explicit
**PY312** parser target. No product source, dependency, manifest, schema, backend
identity or default changed. Scratch-only code and generated tables were removed
after the probe processes stopped. This record describes selected synthetic
comparisons, not a retained executable harness or complete fact parity.

**Policy result.** Two scratch parser files, `parser/options.rs` and
`parser/expression.rs`, added a default-false `ast_only` option and guarded the
existing duplicate-keyword check at `validate_arguments`:

```rust
if !self.options.ast_only && !all_arg_names.insert(arg_name) {
    self.add_error(
        ParseErrorType::DuplicateKeywordArgumentError(arg_name.to_string()),
        range,
    );
}
```

This selects a validation policy before emitting the diagnostic; it does not
filter diagnostics after parsing. The default policy retained rejection. Both
ordinary parse errors and the separate unsupported-version errors still had to
be empty before any AST traversal. Repeated keywords around unpacking,
normalization-equivalent names and repeated class-header keywords were admitted
under the experimental policy. Malformed arguments, positional-after-keyword,
invalid generator arguments and later-version syntax controls remained rejected.
This establishes only a narrow duplicate-keyword correction, not comprehensive
AST-only semantics or an upstream-supported API.

**Adapter result.** A Python prototype consumed Ruff AST/token ranges; it did not
use Python AST reparsing or `literal_eval` to obtain candidate values. It proved
finite corrections, not an implemented native Rust compatibility layer:

- Source-backed ordinary/raw/bytes/adjacent literal decoding represented strings
  as integer code-point sequences, preserving lone surrogates separately from
  U+FFFD. Tested escapes included octal, hex, Unicode, unknown escapes, physical
  newline normalization and escaped joins. Named escapes used only three entries:
  `LATIN CAPITAL LETTER A`, `LATIN SMALL LETTER SHARP S` and `NULL`.
- Integer reconstruction selected the source radix and accumulated digits. The
  decimal admission gate counted non-underscore digits and rejected nonzero
  decimal integers beyond 4300 digits; all-zero/base-prefixed forms were separate.
  A deliberate 10000-digit reconstruction cap was not Python compatibility.
- Oracle-generated Unicode-15 raw identifier admission tables had 136323 start
  and 139463 continuation code points. Ruff supplied whole-name normalization;
  semantic-name comparisons covered normalization-sensitive cases. An auxiliary
  3630-entry per-code-point NFKC map was not a whole-string normalizer. Generated
  tables are experiment evidence, not an approved distributable data strategy.
- Balanced token projections corrected definition starts past decorators while
  retaining `async`, selected generator parentheses, and extended applicable
  assignment type-comment ends. Controls included multiline syntax, nested
  grouping, comments, semicolons, UTF-8 and CRLF. These AST byte-range comparisons
  are not all observable product differences: the helper emits line/end-line
  evidence, and has no standalone generator-span fact.

The reconstructed matrix was **169 cases**, not a rerun of the deleted 114-case
suite. Counts below compare uncorrected and combined-policy/adapter behavior on
this new matrix only; they are not a general compatibility percentage.

| Category | Cases | Before: matching / differing | Combined: matching / differing |
| --- | --- | --- | --- |
| Keywords and malformed arguments | 20 | 13 / 7 | 20 / 0 |
| Grammar and version controls | 26 | 26 / 0 | 26 / 0 |
| AST-only versus compile controls | 12 | 11 / 1 | 12 / 0 |
| Integer and digit controls | 17 | 9 / 8 | 15 / 2 |
| Identifier controls | 24 | 19 / 5 | 24 / 0 |
| String/bytes literals | 36 | 27 / 9 | 34 / 2 |
| F-strings | 8 | 8 / 0 | 8 / 0 |
| Ranges/type comments | 26 | 4 / 22 | 24 / 2 |
| **Total** | **169** | **117 / 52** | **163 / 6** |

All cases compared acceptance. Further checks were category-specific: decoded
string/integer values, normalized names, selected statement/generator ranges, or
call/name/named-expression inventories. F-string checks did **not** compare
decoded literal segments, debug-text synthesis, wrapper representation or
constant merging. No synthetic source was executed; compile controls only
distinguished AST acceptance from compilation.

The complete six remaining differences in those selected comparisons were:

| Synthetic case | Python oracle | Combined prototype | Interpretation |
| --- | --- | --- | --- |
| `x='\N{SNOWMAN}'` | Accepts and decodes | Unsupported named escape | Deliberate finite-table omission |
| `x='\N{BOM}'` | Accepts name alias | Unsupported named escape | Deliberate finite-table omission |
| `x=0x` followed by 10001 `f` digits | Accepts | Reconstruction limit | Deliberate prototype cap |
| `x=` followed by 10001 zeros | Accepts | Reconstruction limit | Deliberate prototype cap |
| `# type: int` followed by newline and `x=1` | Rejects | Accepts | Genuine acceptance gap |
| `pass # type: int` | Rejects | Accepts | Genuine acceptance gap |

The type-comment comparison is required: production calls
`ast.parse(..., type_comments=True)`, not the default mode. Extending assignment
end ranges does not enforce valid type-comment placement. The first four cases
show incomplete prototype domains, **not inherent Ruff infeasibility**.

**Unproved obligations.** Rust `String`/`char` cannot preserve lone surrogate code
points. A code-point or explicitly specified alternate representation is feasible,
but the Python prototype does not establish its Rust integration, escaping,
equality, limits or identity serialization. Replacing surrogates with U+FFFD is
lossy, and storing literal backslash escape text is not an equivalent semantic
representation. Full named Unicode data/aliases, native f-string values,
original-byte decoding/cookies, complete diagnostics and fact parity remain
unproved. The prototype's 1 MiB check happened after parsing: it is not a preparse
resource gate or hard memory sandbox. Platform, supported-interpreter and product
resource acceptance remain separate.

**Build and provenance.** The existing Rust **1.89.0** compiler built the isolated
53-upstream-package closure plus probe with `RUSTUP_AUTO_INSTALL=0`,
`--locked --offline --jobs 2`, low-disk profiles and the existing project target.
There were no tool installations, dependency downloads, substitutions or unlocked
Cargo invocations. Initial locked attempts rejected incomplete isolation/lock
reconstruction before compilation. Scratch manifests omitted dev/unused optional
dependencies while preserving selected upstream versions/checksums. The upstream
lock hash matched the preceding evaluation. Only macOS arm64/Rust 1.89 was built;
the declared 1.85 MSRV and other platforms were not verified.

The commit-addressed codeload archive had a different hash from the prior archive;
the initial strict comparison failed and that attempt was cleaned. A subsequent
attempt explicitly recorded the new archive hash and verified the upstream tag
commit and lockfile. The old archive was not retained, so no byte-for-byte archive
equivalence is claimed. Paths/types were checked and symlinks omitted. Recorded
SHA-256 values for the completed experiment were:

| Artifact | SHA-256 |
| --- | --- |
| Commit-addressed source archive | `e4613ad9fe6f7293510586649aab788e10610ab80fe9dd509ba7ac2364413631` |
| Reconstructed probe lockfile | `9e2eb5608266cd32bae6eaef87aea0e41e2c01b82d98ed63e0f5a2c6fcb6cd25` |
| Two-file policy diff | `d21e3afc1871fc478ddcebe04b9bf58c62cea38342cad0ee67a7b7ee8f0c2cdc` |
| Generated Unicode table blob | `4c23e0acc9a15d573a67dd6c29067c70c857b8b3f3e8fd50a27949137528cd62` |
| Canonical 169-case matrix tuples | `fe028289d3cc15e4d3c5de45297dd4aaf814c57163316cf769a98adb6b3ed06a` |
| Adapter | `4ceb82aa7beaa0ff60b726e6ff9fc40072edf65ba9c0e86feef22f908bdcd6fd` |
| Final probe | `cb0a2553908992dcfd823a1c8b147a75bb52ecbe722b63b37f03d6fc5da6a9e5` |
| Final comparison script | `582c080ef4e20b137f3ae7016ee9503e5185966611c9a48d31d0b74dc7be090b` |
| License/MSRV inventory | `b4462af77ed45fb31f9c61807d0640243911dbe0f6dd37a3d5c07a447b9edd23` |

Selected manifest licenses again showed no declared copyleft, not redistribution
clearance. Unicode/RustPython notices, generated-data provenance, unpublished
workspace-crate isolation and policy-patch maintenance remain adoption obligations.
Seventeen selected dependency manifests lacked declared MSRV.

**Stop decision:** retain the production Python helper and close this experiment.
The bounded investigation demonstrated localized corrections but did not establish
a complete native adapter or product parity; do not proceed to parser adoption on
this evidence. An independent read-only architecture review agreed with this
scope. This is neither approval for another parser-shopping/probe loop nor proof
that native compatibility is impossible. Reopening native replacement requires an
explicit product/architecture decision about remaining compatibility and
maintenance costs, not another syntax-slice milestone. G2–G6 remain open.

#### Native Rust continuation design and first foundation batch

The subsequent continuation moves from parser probes to a **parser-independent
implementation of observable helper behavior**. It does not adopt Ruff or reopen
the closed experiment. The existing AST helper remains production; the pinned
Tree-sitter candidate remains a conservative private regression lane. At that
checkpoint Ruff was a possible future frontend. The subsequent selection below
chooses it as the implementation direction, not as a compatible production backend.

##### Reconstruct only observable semantics

The experiment compared more value/range detail than the product necessarily
exposes. Keep its failures as recorded evidence, but scope implementation to the
actual helper contract:

| Input | Observable requirement | Unnecessary reconstruction |
| --- | --- | --- |
| Numeric constants | Validate spelling and applicable decimal admission; render `<literal>` | Arbitrary-precision numeric values or a new integer-digit conversion cap |
| Ordinary string/bytes constants | Validate all input; render `<literal>`; retain only direct text required by existing metadata | Unbounded decoded payloads or general constant evaluation |
| F-strings | Correct admission, `<JoinedStr>` rendering, descendant calls/names and visitor order | Evaluated strings, debug-text synthesis or constant merging that cannot affect facts |
| Literal API metadata | Exact code-point lengths, route text, HTTP whitelist behavior and restricted prefixes | An unrestricted public literal-value API |
| AST/token ranges | Exact emitted fact line/end-line and failure line | Every parser byte range when no fact or diagnostic observes it |

Redaction never excuses skipping validation. Unknown named escapes, malformed
strings, misplaced type comments and unsupported versions still affect admission
even when they produce no retained literal value. Generator grouping can affect
a parameter-default span, so range normalization remains driven by the emitting
fact rather than discarded wholesale.

##### Recommended private architecture

Use **captured bytes → decoding/admission → validated frontend → bounded semantic
projection → helper-order visitor → transactional facts**. Keep this a private
Python language implementation, not a general plugin framework or public AST API.

- Reuse captured-byte digests, deadline/cancellation latching, bounded emitters,
  fact IDs, alias primitives and final sorting/deduplication. Extract reusable
  pieces from CST state machines rather than replacing validated semantics.
- Lower once through a counted frontend walk into owned names, expression
  descriptors, literal summaries, logical spans and explicit child references.
  No parser nodes/lifetimes cross that seam. Bound arena capacity and child edges
  before allocation. Charge semantic interpretation to the same invocation budget
  and deadline; a second semantic pass is not an uncounted parser walk or reparse.
- Separate rendering edges from visitation edges: shape truncation and opaque
  `<NodeKind>` rendering must not hide descendant calls or warnings.
- Preserve helper phases, not source order or runtime execution order. Definitions
  push scope and emit declaration/header metadata first. Python-3.12 function
  generic traversal visits arguments, body, decorators, return annotation and type
  parameters; class traversal visits bases, keywords, body, decorators and type
  parameters. Argument traversal has its own AST field order. Body imports can
  therefore affect later decorator/return-call alias resolution even though
  decorator discovery metadata was already emitted.
- Preserve path-keyed alias scopes, including repeated same-named definitions.
  Imports update the helper's alias map; ordinary assignment invalidation facts
  do not erase it. Final sorting cannot repair a wrong resolution decision.

##### Implemented foundation: text retention and ASCII JSON

`src/analysis/python_native/scalars.rs` is a standard-library-only private module,
independent of parser nodes and frontend cancellation enums. It provides:

- Checked code points from zero through U+10FFFF, including lone surrogates.
- Streaming Python `ensure_ascii=True` string spelling with lowercase escapes,
  bounded output, cancellation and explicit I/O failures.
- Bounded retention of fallible decoded-code-point events using existing route
  (2048) and prefix (128) limits. Length counts Python code points, not UTF-8 bytes
  or UTF-16 units. Overflow drops retained payload but continues consuming events
  so a late invalid/unresolved escape event cannot become successful admission.

These are retention/serialization primitives, **not a literal decoder**. Callers
still own lexical validity, source bounds, named-Unicode lookup and method
normalization. The retention seam is not wired to G3 admission in this batch.

The shared writer is integrated into private fact-ID hashing and signature
metadata. Hashing remains streaming with Python's default spaced identity array;
signature metadata remains compact with sorted keys and its 128-parameter/16384
encoded-byte bounds. The byte cap is applied after ASCII escaping. Import metadata
remains on the existing path and needs coordinated ASCII-writer integration before
Unicode import admission. The new module participates in the private implementation
fingerprint. Existing accepted-source semantics and private policy 15 are retained;
the implementation fingerprint changes, not the public backend identity.

No global `Fact.value` or serde representation changes are needed to support
surrogates in metadata: emit them as ASCII escapes inside the inner JSON text,
then escape that text again for the fact-ID preimage. Do not round-trip the inner
metadata through a Unicode-scalar-only JSON value representation. A non-BMP point
and two explicit surrogate points can have identical ASCII JSON spellings but
different Python lengths; retention eligibility must be decided before encoding.

##### Remaining implementation batches and decisions

1. **Helper-order semantic projection.** The admitted-lane call/scope and
   statement/header portions are implemented below; new header-call admission
   remains separate. Use
   bounded descriptors and explicit
   definition phases, render/visit edges, argument order, imports and calls. Prove
   body-import effects, early discovery metadata, nested owner restoration and
   repeated scope-name behavior using synthetic semantic traces. Integrate an
   already-admitted private lane without expanding acceptance on an assumed-correct
   frontend. Include imports' ASCII serialization and contextual metadata sinks;
   do not approximate Python Unicode uppercase with ASCII-only method conversion.
2. **Reviewed frontend and complete visitor/metadata coverage.** Before any parser
   dependency change, decide the exact revision, unpublished-crate distribution
   mechanism, maintained AST-only policy, closure/notices, MSRV and platforms.
   Reuse the probe findings rather than another shopping round. Then lower all
   headers, expressions, statements, patterns and existing G3 side outputs. Empty
   parse and unsupported-version error channels remain mandatory; no recovery-tree
   publication or diagnostic waivers.
3. **Input and failure closure.** Choose reviewed versioned Unicode data for raw
   identifiers, whole-name NFKC, named escapes/aliases/algorithmic names and the
   necessary uppercase behavior. Record immutable inputs, generator provenance
   and notices; neither the three-name prototype nor per-code-point NFKC mappings
   are sufficient. Enforce `type_comments=True` placement, decoding/cookies/BOM,
   original-byte digests and exact observable failures. Enforce byte limits before
   parsing, then bounded decoded storage/descriptors/events/output under one
   deadline. Cooperative limits remain distinct from process/RSS isolation.
4. **Public migration and acceptance.** Design identity, capabilities, saved-state
   compatibility and interpreter-setting retirement only after G2–G4 close.
   Never invent `pythonVersion`, silently reinterpret a request or upgrade old
   capabilities. Complete existing-engine, adapter, platform/package/resource and
   saved-source acceptance before explicit cutover approval.

The first implementation boundary was the private foundation above; the next
admitted-lane projection batch is recorded below. Parser
adoption, distributable Unicode/codec data and a production native language/version
profile remain explicit decisions. Python 3.12.11 / Unicode 15 / decimal limit
4300 describe the development oracle only; production's Python >=3.12 contract is
unchanged. No new toolchain, Unicode-data retrieval or public backend is approved
by this design. Completing these foundations does not close G2–G6.

##### Foundation validation record

The foundation was validated with existing Rust **1.89.0**, two Cargo jobs/test
threads and `RUSTUP_AUTO_INSTALL=0`; synthetic test scratch used owned disk-backed
directories with cleanup. No new dependency or toolchain was installed.

| Gate | Actual result |
| --- | --- |
| Ordinary library tests | 570 passed; 169 opt-in tests ignored by this invocation, not counted as passing |
| Public API regression targets | `adapter_api`: 18 passed; `engine_api`: 8 passed |
| Explicit existing Python oracle gate | All 162 `analysis::python_parity` tests passed with trusted Python 3.12.11 |
| Scalar-focused checks | Four scalar-module tests and two emitter integration-unit tests passed; the `scalar --include-ignored` filter also passed the new oracle and two existing OpenAPI tests |
| New retained-text oracle | Eight synthetic route cases compared metadata and fact IDs against the trusted helper, including lone surrogates, U+FFFD, controls, non-BMP text and the 2048/2049-point boundary |
| Static checks | Formatting check and all-target Clippy with warnings denied passed; independent read-only review found no blocking issue |
| Package inventory | 117 paths verified, including the new scalar module; no publication |

The new oracle is
`analysis::python_native::facts::tests::scalar_bridge_retained_route_metadata_matches_trusted_ast`.
It requires explicit `IDEOMANCER_TEST_PYTHON` and is **not** selected by the sibling
`analysis::python_parity` filter; run it separately or include ignored tests in the
focused scalar filter. It proves the retained-event → metadata → ID seam, not a
native literal decoder or G3 acceptance.

An initial focused invocation correctly failed without explicit oracle selection;
the oracle fixture's initially invalid native-only hex transport was then fixed.
The first broad library attempt hit the command timeout, not a reported assertion
failure. Its stopped processes were checked and exact owned scratch was removed;
the completed rerun above used an adequate timeout. These interrupted/failed
attempts are not counted as passing validation.

#### Helper-order call and scope projection: admitted lane integrated

The next implementation batch adds private `python_native/projection.rs` and
integrates it behind the existing counted CST collector. There is no new parser,
dependency, backend, public capability or syntax admission. Private policy 15
remains; implementation fingerprint inputs now include the projection module.
The production helper and evidence identity are unchanged.

**Actual integrated behavior:**

- `Projection` owns persistent parent/name-keyed scope identities and import
  aliases, separate from parser nodes. The collector's existing definition stack
  retains lexical ownership and supplies explicit scope IDs. Repeated definitions
  reuse path identities even across class/function kinds. Lookup selects the
  nearest prefix, substitutes once and retains the full target without reclipping;
  assignment/invalidation facts still do not mutate import aliases. Fixed hashed
  keys retain original spellings and fail closed on a collision.
- Import metadata is emitted before applying its absolute-alias updates. Calls
  emit their fact before the dynamic-discovery diagnostic, then replay descendant
  calls. Relative imports and conservative constructor/mutation guards retain
  their existing behavior. Import metadata serialization remains ASCII-only on
  its existing path; this is not Unicode import admission.
- Expression completion builds intrusive call chains from validated child
  topology, independently of renderer edges. Calls visit the callee, positional/
  starred arguments, then keyword/unpacked-keyword values. Dictionaries visit all
  keys before values; conditionals visit test before body/alternate; lambda
  keyword defaults precede positional defaults. Comprehension element/key/value
  traversal precedes generator target/iterable/conditions. Opaque nodes, f-string
  fields and children past render caps remain observable. Splat and await/power
  normalization retain each call once. Unknown nonleaf scheduling forms reject
  rather than silently adopting source order.
- Declaration/signature facts are now tentatively emitted before admitted bodies.
  Their end lines and IDs are finalized after the suite's counted walk, excluding
  trailing comments from definition evidence. Provisional records are never
  published on cancellation, unsupported syntax or resource failure.

At that checkpoint this did **not** complete the entire helper event schedule:
parameter/base/header facts still used their existing call-free lowering path,
and assignment-specific metadata still needed its pre-child phase integration.
The subsequent batch below integrates those admitted-lane phases. Header calls
and decorators remain excluded; their generic visit groups are exercised with
synthetic observations, not newly admitted source. No full parser-neutral AST has
been introduced as unused infrastructure.

**Bounds and failure behavior:** call links live inside already charged expression
entries; `ENTRY_WORK` automatically includes the additional storage. Building
chains visits sibling edges a constant number of times and replay follows each
call link once, with cancellation checks. There is no second CST walk, recovery
parse or render-limit-dependent traversal. Scope maps and target copies are
charged before growth through frontend-independent charge/checkpoint callbacks.
Definition finalization reserves 256 bytes of scratch per active definition and
one additional function-owner symbol copy. Provisional maximum-width end lines
reserve output conservatively before finalization releases unused bytes. Tight
private working/output limits can therefore reject earlier than the preceding
implementation; this is not a change to production hard-limit behavior or a claim
of an allocator/RSS sandbox.

**Validation for this batch:**

- The completed ordinary library gate passed **577 tests**, with 173 opt-in tests
  ignored by that invocation. API regressions passed **18 adapter** and **8 engine**
  tests. Ignored tests are not counted as passing ordinary tests.
- The explicitly selected trusted **Python 3.12.11** gate passed all **165**
  `analysis::python_parity` tests, including the three new `projection_batch` cases:
  cross-family facts/warnings and persistent ownership; captured replay and
  nonexecution past rendering caps; unchanged header/constructor rejection with
  full-file rollback.
- Two separate opt-in native-module oracle tests passed: the existing eight-case
  retained-text metadata/ID seam and a new **18-expression raw call-order**
  comparison against stdlib `ast.NodeVisitor`. The latter deliberately compares
  unsorted traces, not final fact arrays. It covers interleaved argument groups,
  dictionary unpacking, lambda parameter separators, conditional expressions,
  comprehension targets, nested f-string specifications, normalized splats,
  await/power, deep calls and calls beyond rendering caps. Python only parses the
  independent synthetic inputs; no target code is executed or imported.
- Unit traces cover alias overwrite, lexical fallback, one-step substitution,
  full long targets, repeated paths and future definition phases. Bounds/collision
  checks run before allocations; per-file resource failures discard facts and
  warnings. Cancellation was injected at **every fact-ID checkpoint** in a nested
  definition fixture, including provisional/final IDs; only the module baseline
  and deadline status survive.
- Formatting and all-target Clippy with warnings denied passed on existing Rust
  1.89.0 with two jobs and `RUSTUP_AUTO_INSTALL=0`. The exact package inventory
  passed at **119 paths**, including both new source files; nothing was published.
  Independent read-only review identified the initially missing inventory entries,
  which were added before this gate. No blocking code issue was found.

The raw-order test is
`analysis::python_native::facts::expressions::tests::projection_semantic_call_trace_matches_trusted_ast`.
Like the scalar seam test, it is outside the `analysis::python_parity` filter and
must be selected separately; the native-module `--ignored` gate selects both.
These checks establish the integrated admitted lane, not complete G2/G3 traversal,
encoding/failure compatibility, a reviewed frontend replacement or cutover.

#### Statement and header phases: admitted lane integrated

The following batch completes the statement-local and definition-local ordering
work for the **already-admitted private lane**, not all Python headers or G3.
No parser dependency, source-admission rule, production identity, public schema or
default changed. Existing private policy 15 and final fact/diagnostic semantics
remain; the implementation fingerprint changes with the implementation.

**Assignment observations.** Assign/AnnAssign retain unresolved call observations
until their outer statement closes. The collector emits class attribute annotation
metadata first, then the helper's LIFO binding/invalidation metadata, then target
and value child calls in AST order. A call still emits its fact before its dynamic
diagnostic. Annotation-only targets retain their calls even without an RHS.
Capturing child visits does not reverse them with the binding-target stack and
does not pre-resolve aliases. AugAssign/Delete, ordinary expressions/returns and
loop/with/exception expressions keep their existing immediate paths; no statement
buffer crosses a compound suite or nested definition. Constructor/mutation guards
remain in force.

**Definition metadata.** Owned header descriptors retain compact shapes and
logical spans during the existing counted walk. Before the body, functions emit
declaration/signature, positional-only and positional parameters, keyword-only
parameters, vararg, kwarg, then return-annotation metadata. Each parameter emits
parameter → annotation → default, preserving the argument's annotation span and
the default's independent span. Classes emit declaration before base metadata;
keyword values do not become bases. Signature truncation still leaves all
parameter facts observable. Declaration/signature end spans and IDs finalize after
the body as before.

**Owned phase driver.** `HeaderSchedule` replaces the iterator-only integration
with bounded metadata and visit groups, consume-once pre-body/post-body drains,
and a poisoned state after failed drains. Metadata emission is separate from
generic child visitation. Function argument visit groups follow AST field order:
posonlyargs, args, vararg, kwonlyargs, kw_defaults, kwarg, defaults. Bases/keywords
are the class pre-body groups; decorators, function return and type parameters are
post-body groups. Post-body draining occurs before the definition owner is popped.
Synthetic call observations exercise the same drain implementation and prove that
body imports affect later resolution without changing earlier resolution or
leaking nested-owner imports.

Current admitted headers are call-free, so their visit groups remain empty.
Source decorators and calls in defaults, annotations, bases and return annotations
are **not** enabled by this batch. Existing ASCII-name and duplicate-parameter
restrictions remain. In particular, the current name-based metadata role
classification must be replaced by syntactic roles before any future relaxation
of the duplicate-parameter guard; current accepted inputs cannot reach that
ambiguity. This is not full AST-only parameter compatibility.

**Resource and transaction discipline.** Call buffers charge retained text,
initial/geometric capacity and growth transients before storage. Rendering scratch
and expression storage remain charged while observations are captured. Completed
expressions and statements drop owned storage before refunding its charge. Header
descriptors retain only compact annotation/default text after rendering; renderer
and temporary parameter scratch do not accumulate across parameters. Header vector
capacity remains charged until owner disposal. Tight private working limits can
reject earlier because of the new bounded scheduling storage; no production
hard-limit behavior or hard RSS guarantee is implied. Partial drains, capture
failures and cancellation still discard the whole file's facts and warnings.

**Raw trace proof.** An opt-in, test-only indexed observation capture records facts
and warning positions before global sorting/deduplication, then resolves indices
after declaration spans/IDs finalize. Ordinary extraction/tests do not retain a
second fact array. Per-file failure truncates its trace prefix; final cancellation
clears the trace with the facts/warnings. Module baselines are deliberately excluded
from this comparison because native preflight reserves them batch-wide rather
than visiting them sequentially.

The new ignored oracle is
`analysis::python_native::facts::phase_batch::phase_batch_raw_trace_and_complete_facts_match_trusted_helper`.
It instruments the repository's trusted `Extractor.fact` and diagnostic append
methods without replacing visitor semantics. Nine independently synthetic source
cases compare **unsorted fact/warning traces, finalized IDs/spans, complete fact
arrays and diagnostics**. Cases cover chained/destructured/annotation-only writes,
class fields, typed and variadic/async headers, multiline defaults, interleaved
class arguments, persistent/repeated owners, control flow and AugAssign/Delete,
duplicate same-line calls, 129 parameters, captured replay and nonexecution. Only
the trusted helper/stdlib AST parses source; analyzed source is never executed or
imported. The oracle has a Unix guard and sits outside the `python_parity` filter.

**Completed behavioral gates:** **585** ordinary library tests passed, with 174
opt-in tests ignored by that invocation; API regressions passed **18 adapter + 8
engine** tests. All **165** explicitly selected `analysis::python_parity` tests
passed with trusted **Python 3.12.11**. The separate native-module ignored gate
passed all **three** oracle tests: raw expression call order, retained-text
metadata/IDs and the new full raw-phase trace. Ignored tests are not counted as
passing ordinary tests.

Additional unit checks prove 4096 defaults, 4096 annotations and 4096 typed defaults
each fit a 16 MiB working budget without clipping parameter facts; 100 sequential
assignments fit 64 KiB without accumulating statement storage. Accepted/rejected/
accepted file traces keep correct finalized indices, and final sort/output
cancellation leaves only module baselines. Cancellation is injected across all
observed collector/working/ID/sort/final checkpoints in the bounded phase fixture;
working/count/output/warning-limit failures discard trace prefixes as well.
Independent review caught the initial retained-renderer overcharge, the new test's
missing Unix guard and missing inventory entry; those were corrected before the
completed gates. No blocking issue remained in the follow-up review.
Formatting and all-target Clippy with warnings denied passed on existing Rust
1.89.0, using two jobs/test threads and `RUSTUP_AUTO_INSTALL=0`. The package
inventory passed at **120 paths**, including `phase_batch.rs`; nothing was
published. Test scratch was restricted to owned disk-backed run directories.
No cross-platform compiler/toolchain matrix was run for this private slice.

That batch reached the frontend adoption/packaging boundary. The subsequent Ruff
selection below resolves parser choice, not remaining language/encoding
compatibility or broader G3 admission. G2–G6 remain open.

#### Ruff selected: initial dependency distribution decision

**Decision:** use Ruff as the native Python frontend direction; do not reopen
parser shopping without a concrete new blocker. The source baseline is Ruff
**0.12.0**, revision `87f0feb21a1af67195bebf94d811770393f9f447`, with the
previously demonstrated default-false AST-only duplicate-keyword policy. This
selection authorizes the adoption direction, not acceptance of recovery trees,
weaker compatibility, publication or a production switch. Both parser diagnostic
channels must remain empty before lowering.

At that checkpoint root integration had a distribution decision to resolve. The selected Ruff
parser/AST workspace crates are unpublished. Ideomancer's current release gates
require a standalone Cargo source package and independently resolved consumer:

- `check_package_archive.py::dependency_tables` supports registry dependency
  manifests and rejects path/git/workspace rewriting.
- `check_package_consumer.py::validate_package` requires normalized, registry-only
  dependencies without a workspace/patch/replace escape hatch.
- CI checks package inventory, builds the package, verifies archive/extracted
  bytes and exercises an independent package consumer.

A private Rust module does not make its Cargo dependencies private to packaging.
Exact-revision Git dependencies would support checkout development, but do not
satisfy this release contract. Adding registry version fields does not make
unpublished crates available. Local path crates likewise do not become usable
dependencies merely by placing their source inside the root package's include
boundary. Optional dependency flags do not remove these distribution obligations.

**Recommended route:** preserve the existing package contract and prepare a minimal,
maintained, separately publishable Ruff-derived crate closure, with selected source
provenance, self-contained manifests, complete applicable notices and an auditable
policy patch. Registry publication, remote fork creation and ownership/naming
decisions need separate authorization. Root dependencies must not reference
invented/unpublished registry versions while that work is pending.

An independent non-publishable development package containing reviewed selected
Ruff sources could bridge the implementation work, but must stay outside the root
dependency graph and source package. It would be a maintained development
integration—not proof of root-package adoption or a replacement for distribution
acceptance. Alternatively, an explicitly approved Git-only distribution contract
could permit pinned fork dependencies, but would require deliberate changes to
the existing release/consumer gates rather than silently disabling them.

No root manifest, dependency lockfile, package gate or production dispatch changed
when recording that initial decision. The subsequent personal/company delivery
decision below removes registry compatibility as an adoption requirement. No
further parser comparison is required.

#### Ruff private frontend and Git-source delivery: implementation boundary

**Historical first-integration checkpoint:** the delivery model and five-crate pin
remain current, but the byte count, two-file patch and encoding/admission profile
recorded here predate frontend-2/facts-4. Use the facts-6 batch section below for
the four-file patch, current inventory and finite compatibility profile.

**Approved delivery decision:** personal/company consumers use pinned Git source
or approved mirrors; registry/crates.io publication is not a requirement. Preserve
reproducible source/consumer builds and notices, not a registry-only restriction.
The root manifest is now `publish = false`. A maintained, selected-source Ruff
snapshot travels inside Ideomancer's checkout via local path dependencies, so no
remote fork, submodule, separately published Ruff crate family or invented registry
version is needed. Source selection remains generic; this decision does not admit
private fixtures, company paths or consumer-specific interpretation into the engine.

**Maintained source:** `vendor/ruff` contains five unpublished Ruff workspace crates
at **0.12.0**, revision `87f0feb21a1af67195bebf94d811770393f9f447`:
parser, AST, trivia, source-file and text-size libraries. The selected production
source comprises **65 files / 1629332 pristine bytes**. The complete maintained
snapshot is **85 files / 1878654 bytes**, including adapted manifests, original
upstream manifests/lockfile, complete upstream license/RustPython attribution,
applicable pinned Unicode-name notices, the separate two-file policy patch and
closed provenance. It does not contain a nested Git repository, unused Ruff crates,
fixtures, parser test resources, registry implementation sources or tool binaries.

The commit-addressed archive SHA-256 is
`e4613ad9fe6f7293510586649aab788e10610ab80fe9dd509ba7ac2364413631`;
upstream lockfile SHA-256 is
`ccc843838d16f203d18a3410dd120e72e750a89ee42164145ae9cbf181fb6f47`.
`check_ruff_vendor.py` anchors the committed provenance digest, checks exact file
membership/types/hashes and self-contained manifest edges, and reverses the narrow
policy patch to verify pristine source hashes. This is reviewed-source integrity,
not a remote signature or a hostile same-user sandbox. See the maintained
[snapshot instructions](../vendor/ruff/README.md).

Root dependencies select parser/AST/text-size; sibling path dependencies supply
the five-crate closure. Optional upstream features, auto targets and vendored
library tests/doctests are disabled. Required generated AST source is retained;
no regeneration or new toolchain was needed. Only the two reviewed parser source
files differ from the selected upstream source. Product formatting and Clippy are
scoped to the product, not used to rewrite third-party code.

**Merged dependency graph:** the product lockfile adds **35 packages**—five local
Ruff crates and 30 registry packages—while retaining every previously locked
product version. Shared compatible requirements use existing product selections;
unshared direct Ruff requirements use reviewed exact pins. The former isolated
probe lock is provenance, not the merged product lock. `cargo fetch --locked
--offline` found the selected inputs already cached; no new tools were installed.
Only existing Rust **1.89.0 on macOS arm64** has been locally exercised for this
adoption slice. The new registry metadata declares no MSRV above 1.73; thirteen
new registry packages omit MSRV, and local Ruff manifests declare 1.85. Successful
1.89 compilation is not a proof of undeclared/lower MSRVs or other platforms.

The actual merged `unicode-ident 1.0.24` uses Unicode **17.0.0**; pinned
`unicode_names2 1.3.0` and `unicode-normalization 0.1.24` use Unicode **16** data.
Setting `PY312` does not turn these into Python 3.12's Unicode 15 baseline. Names,
identifiers and normalization need explicit versioned admission before parity.
Selected manifest/source-notice review found no declared copyleft requirement;
this is scoped screening, not complete source/binary legal clearance. Binary
bundles still need applicable target/feature/toolchain notice review.

**Private frontend:** `src/analysis/python_ruff.rs::parse_batch` consumes captured
`Source.bytes`, ignores legacy hex transport and never reopens source paths or
probes Python. It selects `PY312` and the explicit default-false AST-only policy
override. The override removes only duplicate-keyword validation; it is not a
claim that every compile-time check now matches `ast.parse`.

Both ordinary and unsupported-version diagnostic channels determine classification.
Errored/recovered trees are never consumed. This first integration does not expose
AST nodes at all: reports contain only source identity, structured admission/syntax
classification, capped diagnostic counts/first-error lines and lexical counters.
No source excerpts, decoded literals, raw parser messages, facts or Evidence are
published. `AcceptedByRuff` is deliberately distinct from CPython compatibility;
all CPython/Unicode/digit/type-comment/encoding/normalization/fact capabilities
remain explicitly **Pending**.

Admission enforces 5000 files, 1 MiB/file, 16 MiB total and 4096-byte path/module
metadata bounds. Original-byte hashes include any BOM. Effective cookies and
invalid UTF-8 remain explicit unsupported-encoding outcomes. Before parsing, a
lexical pass caps tokens at 200000 and delimiter/indent/string nesting at 256;
strings/comments are not scanned as punctuation. Escaped worst-case report storage
is checked against 1 MiB before parsing. Cancellation latches across the batch and
final expiry invalidates earlier accepted classifications. Ruff lacks a parser
interrupt hook: the shared 60-second deadline is checked before/after parsing and
before publication. Lexical caps do not prove every parser-recursion bound, and
cooperative checks are not a hard timeout, stack/RSS limit or OS sandbox.

**Active delivery validation:** `docs/source-files.txt` replaces the historical
crate inventory as the reviewed Git-source boundary. `check_checkout.py` checks
bounded no-follow source reads, exact selected paths and a content-based snapshot
hash. The source closure includes the five Ruff crates but excludes `.git`,
`.ideomancer`, `.agents`, build trees and private material. This boundary is not a
secrets scanner or approval of every file/history entry in the Git repository.

`check_checkout_consumer.py` exports only reviewed bytes to owned disk-backed
scratch, resolves a fresh independent consumer lockfile, and performs a locked
public-API build/test with local Ruff dependencies inside that export. It reuses
the trusted project target, low-disk profiles and two jobs/test threads. It verifies
source bytes before/after, requires the ABI bridge pin, and finalizes/verifies owned
process groups even when the parent succeeds. Unverified shutdown preserves only
the owned run and reports its path/reason/manual cleanup plan rather than deleting
live files. This is an exported source-snapshot check, not attestation of an actual
uncommitted Git revision, remote availability or an OS sandbox.

CI now checks checkout/vendor integrity and the independent checkout consumer,
plus explicit trusted-Python oracle lanes. Historical package/archive helpers and
their tests remain available for old artifacts but are not active delivery gates;
they are not weakened to pretend an unpublished dependency is registry-published.
Use `cargo fmt --package ideomancer --check` and root Clippy `--all-targets
--no-deps -- -D warnings`. The preserved vendor source currently emits 19
non-fatal Rust-1.89 lifetime-style compiler warnings; these are not hidden by
rewriting upstream source or relaxing warnings in product code.

The focused Ruff suite passed **nine ordinary tests plus one ignored acceptance
oracle** with trusted Python 3.12.11. Its 16 synthetic oracle cases explicitly
assert four tracked acceptance differences (decimal limit, Unicode admission and
two type-comment placements), not full AST/fact parity. **180 Python script
tests** passed, including vendor tamper/patch/manifest checks, source-boundary
checks and successful-parent/lingering-child cleanup regression coverage.

Completed local adoption gates on existing Rust **1.89.0/macOS arm64** were:

| Gate | Actual result |
| --- | --- |
| Ordinary library suite | 594 passed; 175 opt-in tests ignored by that invocation, not counted as passing |
| API regression targets | 18 adapter and 8 engine tests passed |
| Explicit Python oracle gate | 169 passed: 165 existing captured-source parity cases, three native semantic/scalar oracles and the new Ruff acceptance oracle |
| Product static checks | Scoped formatting and all-target `--no-deps` Clippy with product warnings denied passed; the 19 preserved vendor compiler warnings remain visible |
| Source/vendor integrity | 211 reviewed source paths verified; 85 vendor files and exact policy-patch reversal verified |
| Fresh checkout consumer | Offline fresh lock resolution, locked compile and the independent native JS/TS public-API test passed from an isolated reviewed source export |

The consumer verified the five local Ruff crates stayed inside its exported tree,
the ABI bridge resolved to 0.1.5, and source/provenance were unchanged during its
run. It required neither a published Ruff crate nor a separate Ruff Git checkout.
This is build/distribution and existing public-API acceptance, not Ruff fact parity
or proof that production Python no longer needs its helper.

Fresh consumer resolution intentionally differed from the product lock, including
`clap 4.6.7`, `serde_json 1.0.154` and `unicode-ident 1.0.27`, while the product
kept its existing versions. The private frontend's root-lock hash is therefore a
development fingerprint, not proof of an arbitrary downstream compiled dependency
closure. A closed production semantic fingerprint and reviewed versioned admission
remain G4/G5 work. Consumers should pin their own lockfiles for reproducibility.
The consumer gate attests its tested source snapshot, not a real Git commit;
documentation-only result recording afterward does not mint an immutable release
pin. Hosted matrix results, a complete binary notice audit and production cutover
are not claimed by these local gates.

**Boundary at that checkpoint:** Ruff fact lowering into the helper-order semantic
core was next; the following batch implements its first cross-family lane. The
Tree-sitter fact candidate remains a reference/regression path, not an additional
replacement direction. Literal/name/version/comment/encoding/failure
and resource compatibility still require closure. Production remains the trusted
`python-static-8-generic-facts` helper; public requests, metadata, saved-state
capabilities and defaults are unchanged. G2–G6 and explicit cutover approval remain
open. No remote fork, commit, push, toolchain installation or publication is implied.

#### First Ruff generic fact candidate: cross-family lane

Private `python_ruff::extract_fact_candidates` now consumes Ruff's validated AST
and emits generic facts/IDs/diagnostics for admitted whole files. Its distinct
policy is **`python-ruff-private-facts-1`**. It remains a private candidate with
`cpython_compatibility: Pending`, not a public backend, Evidence producer or
cutover. Production `python-static-8-generic-facts`, interpreter selection,
snapshots, public request types and defaults are unchanged.

The parse-only entry point remains classification-only. Both entry points share
an internal borrowed-AST consumer seam: each eligible file is parsed **once**;
the consumer runs only after both ordinary and unsupported-version channels are
empty. AST references stay inside that callback. A semantic or compatibility
rejection can coexist with `AcceptedByRuff` syntax classification. No recovered
tree is consumed, and the fact entry point does not call the parse-only entry
point followed by another parse. Consume/drop/final checkpoints share the same
latched invocation deadline.

**Shared observable output:** `analysis/python_facts.rs` owns fact/warning record
types, canonical ASCII fact IDs, compact signatures/import metadata, bounded
measurement and a transactional sink. Projection and scalar modules now have one
private owner under `analysis`; both frontends import the same module instances.
The Tree-sitter reference delegates its record types, IDs and signature writer to
the shared core, but retains its CST collector, import serializer and specialized
finalization. It was not rewritten into a universal parser framework.

The shared sink reserves all module baselines before file marks, restores active
file facts/warnings/output accounting on failure, retains container high-water
charges, and bounds committed output separately from pending working storage.
Finalization deduplicates fact IDs only, sorts the helper's full fact tuple, and
sorts diagnostics without removing duplicate observations. Hash preimages retain
Python's spaced `ensure_ascii=True` array spelling and path-only module IDs.
Independent fixed vectors test the shared encoding rather than merely comparing
two native users of the same implementation.

**Admitted together in this lane:**

- Sync/async functions, classes, methods and nested definitions; full ordinary
  signatures, parameter annotations/defaults, return annotations, bases and class
  keyword visitation. Non-decorator header calls are now admitted.
- Plain/from/relative/star/future imports and the helper's persistent path-keyed
  alias lookup, nearest-prefix selection and one-step full-target substitution.
- Calls/arbitrary callees/unpacking, containers, operators/subscripts/slices,
  lambdas, comprehensions/generators, await/yield/walrus and f-string descendants.
- Assign/AnnAssign, chained and destructured targets, class attribute annotations,
  eligible bindings and invalidations. Annotation-only statements do not write.
- Ordinary expression/return/pass/jumps, conditions/loops, sync/async for/with,
  try/try-star, raise/assert, global/nonlocal, AugAssign and Delete. AST-positive
  but non-compilable contexts are not rejected by a new runtime-context validator.

Definitions push their owner before metadata. Parameter metadata follows
positional → keyword-only → vararg → kwarg order, each parameter preceding its
annotation/default. Generic header visits use separate typed `HeaderGroup` slots
in AST field order. Calls remain unresolved until replay, so body imports can
change later return-annotation resolution without affecting earlier argument
visits. Parameter roles come from syntax fields, not comparisons of repeated
parameter names. Class/function reuse of the same path preserves helper aliases.

Expression normalization produces bounded owned redacted descriptors once, with
separate rendering and visitation edges. Dictionaries visit keys before values,
conditionals test before branches, lambda keyword defaults before positional
defaults, and comprehensions their element/key/value before generators. Opaque
shapes and rendering caps never hide calls. Rendering retains the helper's
80-node/depth-12/first-16/per-node-512-byte rules, including independent callee
rendering. UTF-8 clipping stays saturated after truncation rather than filling a
discarded partial code point with later punctuation. No decoded literal payloads
or arbitrary-precision numeric values are reconstructed.

A universal-newline line index maps byte spans without rescanning the entire file
per fact. A token-balanced parentheses index corrects observable generator spans,
including multiline parameter defaults and grouped generator elements. Original
captured-byte digests still include BOM; source paths are never reopened and legacy
hex transport is ignored by native lowering.

**Finite whole-file exclusions, not false completion:** decorators, match/patterns,
type aliases and definition type parameters are not yet lowered. Framework
constructor/include/mutation triggers remain guarded until their G3 side outputs
exist, including triggers hidden in headers, opaque expressions or past clipping.
Alias-dependent constructor checks occur at replay under the current owner.
Ordinary body calls such as `client.get(...)` are not treated as route decorators.

Postparse/pre-lowering checks use Ruff's already-produced token stream, without a
new vendor patch: reject raw non-ASCII identifier spellings, all recognized type
comments including `ignore`, active named Unicode text escapes, and nonzero
decimal integers above 4300 digits excluding underscores. Raw strings, bytes and
escaped-backslash spellings are distinguished from active named escapes; Unicode
comments/redacted strings remain admissible. Zero-only, base-prefixed, float and
imaginary numbers retain their separate admission rules. Effective cookies and
invalid UTF-8 remain explicit unsupported encoding. These exclusions are private
`UnsupportedSyntax`/encoding outcomes, not manufactured CPython parse diagnostics.
They do not change production's Python >=3.12 language/encoding contract.

**Resources and transactions:** semantic bounds are 200000 nodes, depth 256 and
400000 bookkeeping/visitation edges, with 100000 facts/warnings, 32 MiB pending
working storage and 32 MiB complete encoded output. Frontend byte/lexical/report
gates still apply. Normalization arenas drop at expression/assignment/header
boundaries; statement refunds preserve persistent scope/alias and owner-capacity
charges, including alias replacements that shrink storage. Call resolution and
rendered temporaries are refunded after buffers drop. Finalization failure or
invocation cancellation keeps only module baselines and clears warnings; ordinary
file failure does not discard earlier accepted sibling files. Parsing and recursive
AST destruction remain uninterruptible; these are not hard stack/RSS/timeout
guarantees. Tight private resource limits can reject otherwise valid sources.

The new Ruff oracle is
`analysis::python_ruff::facts::ruff_facts_batch::ruff_facts_complete_arrays_and_raw_trace_match_trusted_ast_oracle`.
It is selected by the existing `analysis::python_ruff -- --ignored` gate, not the
Tree-sitter `analysis::python_parity` filter. **51 independently synthetic cases**
compare complete facts, IDs, encoded metadata and diagnostics **and** unsorted raw
fact/warning observations against the trusted helper. They cover header/body alias
effects, duplicate AST-only parameter/keyword forms, variadics/multiline generator
spans, assignments, exceptions/control flow, closures/comprehensions/f-strings,
render clipping, repeated scopes and Unicode source metadata. Recognized type
comments and near-miss comments have separate controls. Only the trusted helper
and stdlib AST parse synthetic inputs; target code is never executed or imported.

Local completed regression gates on existing Rust 1.89.0/macOS arm64 include
**618 ordinary library tests**, **18 adapter + 8 engine** tests and **170 explicitly
selected Python oracle tests** with trusted Python 3.12.11. The latter includes
the existing 165 comparison gates, three native semantic/scalar oracles, the Ruff
acceptance gate and the new 51-case complete-output/raw-order gate. The ordinary
invocation ignored 176 opt-in tests; those are not counted as ordinary passes.
The new oracle count is not a coverage percentage or a claim that every old
Tree-sitter case now runs against Ruff. Eight shared-core unit vectors pass as
part of the library suite. Independent read-only review found no blocking issue.

The candidate also tests one parse/zero callbacks on either error channel,
whole-file rollback for late exclusions, captured replay and input reordering,
redaction, hidden framework triggers, semantic depth limits and every named
cancellation stage. Working-region regressions include 1000 ordinary calls,
2000 calls through a 30-KiB alias both inside/across statements, alias shrinkage
and nested owner/header lifetimes. These protect bounded live state rather than
retaining renderer/normalization charges for the entire file.

Formatting and product all-target `--no-deps` Clippy with warnings denied passed;
the same 19 preserved vendor lifetime-style warnings remain non-fatal. **180**
Python script tests passed, and integrity checks verified **215** reviewed source
paths plus the unchanged **85-file** Ruff snapshot and exact policy patch. The
independent exported-checkout consumer also passed fresh offline resolution,
locked compilation and its native JS/TS public-API test. That gate verifies source
containment/build reuse, not Ruff production dispatch or an actual Git revision.
The vendor snapshot, dependency manifest and product lockfile were not changed by
this lowering batch. No additional toolchain or package build was required.

**Boundary at that checkpoint:** structural patterns, type aliases/type parameters
were next; the following batch implements that lowering. Decorator/discovery/
framework metadata and versioned literal/identifier, comment/encoding/failure
compatibility remain. G2–G6 are still open. Production promotion, public native
identity and an actual downstream compiled dependency fingerprint remain separate
decisions.

#### Ruff structural inventory: private facts-2

Private policy **`python-ruff-private-facts-2`** extends the existing lane with
match statements/all eight pattern variants, type aliases and generic function,
async-function and class declarations. It adds traversal rules, not new capture,
pattern, type-alias or type-parameter fact kinds. Shared output, parser invocation,
vendor source, dependencies, public API and production dispatch are unchanged.
The parse-only policy name and Tree-sitter private policy 15 remain unchanged;
development source fingerprints still advance with their implementation inputs.

**Match semantics:** visit subject, then each case's pattern, optional guard and
body. Mapping patterns visit all keys before patterns; class patterns visit the
class expression, positional patterns and keyword patterns. Sequence, OR, AS,
value, singleton and star forms use their explicit child rules. Capture/rest/star
names and keyword attribute names are strings, not bindings, alias mutations or
new scopes. `Record(...)`, `FastAPI(...)` and `APIRouter(...)` class-pattern syntax
does not invent a constructor call. Actual calls in formatted value patterns,
guards and bodies retain all existing observations and G3 guards. Case-body
imports can affect later cases and later statements, as in the helper.

AST-only duplicate captures, unequal OR captures, multiple stars, duplicate class
keyword attributes/mapping keys and irrefutable alternatives/cases are exercised
without invoking compile-time validation or executing source. No stronger runtime
activation, match exhaustiveness or binding claim is inferred from them.

**Type declaration semantics:** type aliases visit name → type parameters → value
under the existing owner. They bypass assignment handling: no binding,
invalidation, class attribute annotation, import-alias update or annotation scope
is manufactured. Reusing an imported name as an alias/type-parameter name does not
erase the helper's import alias.

For type parameters, TypeVar bounds—including tuple constraints—supply ordinary
expression visits; Python-3.12 TypeVarTuple/ParamSpec names have no bound children.
Function/class bounds are normalized into unresolved observation-only
`HeaderGroup::TypeParameters` visits before the body. They replay after the body
and, for functions, after return-annotation visits, before owner removal. A small
adapter helper captures these visits without rendering/staging an unused root
shape. Body-import and repeated-owner alias effects therefore occur at replay,
not at source capture. Ordinary signature/parameter metadata is unchanged, with
no type-bound annotation facts added.

**Two demonstrated pinned-parser gaps remain explicit:**

1. Bare formatted-string mapping keys such as
   `case {f'{key()}': capture}` are AST-positive in trusted Python 3.12.11 but fail
   Ruff's ordinary syntax channel. The callback count is zero, the fact candidate
   reports `SyntaxError`, and only its module baseline survives. Separate accepted
   adjacent-string-prefix fixtures establish mapping traversal order; live source
   is never rewritten into that spelling and recovery/error channels are not waived.
   This is G4 compatibility work, not proof of full pattern syntax compatibility.
2. The pin emits a version error for a TypeVar default but omits that check in
   TypeVarTuple/ParamSpec branches. Under `PY312`, those later-version defaults can
   reach a callback with both channels empty. The fact walker explicitly rejects
   **every present default for all three variants**, in aliases/functions/classes,
   before visiting any default. This is a private `UnsupportedSyntax` compatibility
   exclusion, not a fabricated parser error or a vendor patch. The acceptance
   oracle now records these two extra differences in its 18-case suite.

Decorators and missing framework side outputs remain guarded. Raw non-ASCII
identifiers, recognized type comments, active named Unicode escapes, effective
encoding cookies and the remaining finite compatibility boundaries are unchanged.
`cpython_compatibility` remains `Pending`; G2–G6 and cutover approval stay open.

Cases, patterns, class-pattern argument/keyword wrappers, type-parameter lists and
items charge semantic nodes/depth/edges even when fact-neutral. Every loop retains
bounded checks, expressions use scoped arenas, and only owned scheduled call
observations survive across a definition body. Low-budget deep/wide neutral-tree
tests discard only the failed file while preserving accepted siblings. Hidden G3
triggers beyond rendering caps, alias-dependent bound guards in both directions,
many aliases/generic bounds and nested live schedules exercise existing rollback
and working-region accounting. Parsing/destruction remain uninterruptible; no hard
stack/RSS/timeout guarantee is claimed.

**Completed local gates for this batch:** all **31 focused Ruff tests** passed;
the complete-output/raw-order oracle preserved its previous 51 cases and added
26 structural cases for **77 matching cases** (75 source fixtures plus two
metadata/BOM cases), with the bare mapping-key gap checked separately and excluded
from the matching count. The broader gates passed **622 ordinary library tests**
(176 opt-in tests ignored by that invocation), **18 adapter + 8 engine** tests,
and **170 explicitly selected Python oracle tests**, using trusted Python 3.12.11.
The latter includes the existing 165 reference comparisons, three native semantic/
scalar gates, Ruff acceptance and Ruff complete-output/raw-order gates. Formatting
and product Clippy with warnings denied passed; the same 19 preserved vendor
lifetime-style warnings remain visible. Existing Rust 1.89.0/macOS arm64 was used;
these counts are not full Python coverage or hosted-platform acceptance.
All **180** Python script tests passed. Source integrity verified the same **215**
reviewed paths, vendor verification confirmed the unchanged **85-file** snapshot,
and the independent exported-checkout consumer passed fresh offline resolution,
locked compilation and its native JS/TS public-API regression. No source paths
were added or renamed; manifests, dependency locks and vendor patches are unchanged.
The consumer attests its reviewed source snapshot, not an immutable Git commit or
Ruff production fact dispatch.

**Boundary at that checkpoint:** decorator/discovery/framework side outputs and
their bounded literal retention were next; the following batch implements them.
Versioned identifier/literal, type-comment/encoding, parser-gap and failure/resource
compatibility still precede public integration. Source selection and Git-based
delivery do not require another parser-selection exercise or registry publication.

#### Historical checkpoint: decorator/discovery/framework outputs, private facts-3

Private policy **`python-ruff-private-facts-3`** adds the helper's existing G3
outputs: decorator facts, CLI/job entrypoint candidates, API routes/diagnostics,
FastAPI hosts, router prefixes, includes and mutations. Their previous whole-file
guards are removed only alongside these implementations. These are the existing
public framework syntax contracts—not new organization-specific inference or
proof of runtime activation. Production helper/identity/defaults, public request
types and saved-state capabilities are unchanged; compatibility stays `Pending`.

**Literal correctness and privacy.** Ordinary/u/raw/triple/adjacent text literals
normalize into source-part ranges/flags, not decoded payloads. Retained values are
decoded from the same BOM-stripped captured source that Ruff parsed. Ruff's decoded
string values are never used for metadata, because they replace lone surrogates.
`python_ruff/literals.rs` streams checked code points, preserving separate surrogate
escapes, unknown escapes, physical newline normalization and part boundaries.
No arbitrary constant evaluation, full bigint conversion or Unicode-name database
is introduced. Active named Unicode escapes remain a whole-file exclusion.

Only the existing bounded contracts retain text: direct route paths at most 2048
Python code points, restricted router prefixes at most 128, and whitelist method
recognition. Invalid/nonconstant/bytes/f-string values yield the helper's dynamic
or unsupported metadata, not invented literal values. Oversize text discards its
payload while continuing decoding/cancellation checks; actual decoder errors fail
closed rather than becoming silently valid metadata. Tags, options, descriptions,
configuration and unrelated string bodies remain redacted.

Closed typed writers emit compact sorted ASCII metadata directly from code points.
Lone surrogates become inner JSON escapes stored in an ordinary Rust `String`,
which the existing fact-ID writer escapes again. No `serde_json::Value` or Rust
Unicode-scalar string round-trip alters retained code points. One non-BMP point
and two explicit surrogate points can encode identically but cross different
Python-length limits; eligibility is decided before encoding.

**Methods and prefixes.** A fixed seven-byte method recognizer implements the
Python-3.12/Unicode-15 uppercase preimages relevant to the eight HTTP words. An
exhaustive trusted stdlib oracle checked every code point through U+10FFFF,
including surrogates: the only relevant non-ASCII mappings are U+0131 → `I`,
U+017F → `S`, and U+FB05/U+FB06 → `ST`; there are no empty uppercase mappings.
ASCII uppercase plus these four property facts exactly determine whitelist
membership without Rust case folding/NFKC or unbounded decoded method strings.
The added ignored oracle independently checks this profile; it does not establish
general Unicode identifier/name compatibility. Applicable Unicode terms remain
in the existing notice collection.

Prefixes use the helper's complete ASCII grammar `(?:/[a-z0-9_{}-]+){1,8}` and
128-point limit. Braces are allowed characters, not a new template parser. Explicit
empty prefixes are invalid; missing include prefixes use the helper's valid empty
default. Missing APIRouter prefixes instead remain unknown/unsupported metadata.

**Metadata and visitation order.** Definitions push their owner and emit the
declaration, decorator facts and function discovery before signature/base metadata.
Class decorators deliberately emit no entrypoint/API discovery. Token-indexed
`def`/`async`/`class` starts correct Ruff's decorator-inclusive declaration ranges,
without regex, reparse or source rewriting. Decorator expressions retain their
own spans excluding `@`; generic calls replay after the body and before return/
type-bound calls. Body imports therefore affect delayed decorator diagnostics but
do not retroactively change early route metadata.

Path selection counts explicit `path=` keywords plus the first positional value;
it requires exactly one bounded empty/slash-prefixed direct text value. Extra
positional arguments after the first do not erase an otherwise valid path. Called
verb decorators use their fixed method; `route`/`api_route` require one literal
list/tuple/set of whitelist strings. Empty containers are valid, methods deduplicate
and sort, and invalid method collections do not retain partial valid subsets.
Path diagnostics precede methods diagnostics, then the route fact. Ordinary body
`client.get(...)` calls remain ordinary calls.

Assign/AnnAssign metadata follows helper order: class annotation, all direct target
mutations, host/prefix metadata, reverse-target bindings, then generic children.
Only direct name targets within the existing limit receive constructor host/prefix
facts. Rendered constructor aliases resolve once at the nearest owner prefix, with
terminal fallback only when no alias exists. Constructor calls elsewhere are
ordinary calls, not newly inferred assignments. Invalid/dynamic prefixes, extra
arguments/keywords and unpacking preserve the helper's null/`supported:false`
metadata instead of excluding the file.

Shared call observations now have one optional generic preceding fact, not a
framework-specific field or an arbitrary event framework. Include metadata is
captured as charged owned ASCII and emitted at replay immediately before its call
under the replay-time owner; no arena ID/AST reference or captured owner survives.
This works inside decorators, defaults, return annotations and type bounds.
The Tree-sitter reference supplies `None` and keeps its conservative admission.

Mutations inspect only direct attribute targets and the helper's clipped rendered
shape. Delete emits **all target mutations before any target child calls**.
A parenthesized tuple is one target and receives no recursively inferred mutation
facts, while its descendant calls remain. Tests distinguish both forms. Same-line
identical include facts deduplicate only at finalization; raw occurrence traces
still preserve each scheduled visit.

**Resource discipline.** Source-part/keyword-index slots, capped literal boxes,
metadata encoders and preceding-fact capacities are charged before growth. The
existing call allowance is not assumed to cover extra metadata. Storage drops
before refunds; live header preludes remain owned across bodies. A 600-call body
with decorator/default/return/type-bound includes exercises bounded repetition,
distinct raw/final duplicate counts, low working limits and cancellation. The
one-parse/both-channel gate, baseline/file transactions and parser/destruction
limitations remain unchanged. This is not a hard stack/RSS/timeout sandbox.

The full oracle retains all 77 previous matching cases and adds 40 G3 cases:
**117 complete fact/ID/diagnostic arrays and 117 duplicate-preserving raw traces**
match the trusted helper. Cases include Unicode casing, literal escapes,
surrogate/length boundaries, dynamic diagnostics, duplicate keywords/unpacks,
multiline/async/BOM declarations, class discovery exclusions, alias fallback,
prefix/include support flags and hidden/clipped descendants. The independent
uppercase-property oracle also passed with trusted Python 3.12.11/Unicode 15.

Completed local regression gates passed **633 ordinary library tests** (177
opt-in tests ignored by that invocation), **18 adapter + 8 engine** tests and
**171 explicitly selected Python oracle tests**. The last count includes the
existing reference/native gates, Ruff acceptance, the 117-case matching gate and
the new exhaustive uppercase-property gate. Product formatting/Clippy with warnings
denied passed; the same 19 preserved vendor lifetime-style warnings remain visible.
Existing Rust 1.89.0/macOS arm64 was used; hosted matrix/production cutover are not
claimed. Review caught an incorrect tuple-delete fixture, and execution caught a
raw-versus-deduplicated include-count expectation; tests now assert both semantics.
All **180** Python script tests passed, source integrity verified **217** reviewed
paths, and vendor verification confirmed the unchanged **85-file** snapshot and
two-file policy patch. The independent exported-checkout consumer passed fresh
offline lock resolution, locked compilation and its native JS/TS public-API test.
That is source/build regression acceptance, not Ruff production dispatch or an
immutable Git revision. No vendor, dependency-manifest or lockfile change was
required. New source paths are the private literal and metadata modules only.

**Remaining at the historical facts-3 checkpoint:** raw Unicode identifier/name admission, active named escapes,
recognized type comments, encoding-cookie support, exact failures/diagnostics and
parser/resource gaps still need G4 closure. Type-parameter defaults retain their
all-variant PY312 guard and bare f-string mapping keys retain their explicit parser
gap. G3 output implementation is no longer merely planned, but full replacement
parity and G2/G4–G6 acceptance remain separate. No public native selector, saved
evidence upgrade or fabricated interpreter version is introduced here.

<a id="current-ruff-compatibility-batch-frontend-2--private-facts-4"></a>

#### Historical Ruff compatibility batch: frontend-2 / private facts-4

##### Overview

This historical checkpoint, subsequently user-committed at `523cd7b`, advanced the private syntax policy to
`python-ruff-private-2-py312-versioned-compatibility` and fact policy to
`python-ruff-private-facts-4`, at the same Ruff 0.12.0 revision
`87f0feb21a1af67195bebf94d811770393f9f447`. Historical facts-3 results above remain
valid for that checkpoint, not for final validation of this batch. CPython
compatibility remains `Pending`; production `python-static-8-generic-facts`, its
trusted Python >=3.12 AST helper, public API, evidence and default are unchanged.

##### API / Interfaces

`parse_batch` remains classification-only. `extract_fact_candidates` returns bounded
generic facts/IDs/diagnostics with per-file status and a module baseline, not public
Evidence or an AST/source dump. Its per-file compatibility counters report prepass
nodes/work/depth and type ignores separately from semantic nodes/edges.
`source::decode` returns one decoded UTF-8 view with explicit reservation/cancellation;
`type_comments::analyze` returns a charged `CommentPlan` with typed range overrides.
`unicode15` supplies static raw XID membership and single-code-point name lookup.
These are private interfaces, not a new CLI/backend selector or literal-value API.

##### Data Flow

1. Validate captured original-byte limits (1 MiB/file, 16 MiB/run) and hash those
   immutable bytes, including BOM/cookies. Decode before lexing/parsing: default or
   declared UTF-8, UTF-8 BOM and a finite UTF-8/Latin-1 cookie/alias profile. Cookies
   are considered on the first two eligible physical lines; code on the first line
   blocks a second-line cookie. A BOM conflicting with a non-UTF-8 cookie is syntax
   failure. Decoded storage is capped at 2 MiB/file, 32 MiB/run and participates in
   cooperative accounting. All subsequent ranges index the same decoded view,
   never original Latin-1 byte offsets; there is no newline/source repair.
2. Retain lexical bounds and one Ruff parse with explicit PY312 / AST-only policy.
   Both ordinary and unsupported-version diagnostic lists must be empty before
   any fact callback. In the fact lane, raw source identifiers must satisfy pinned
   Unicode-15 XID start/continue (including Python's underscore exception), before
   using Ruff's whole-string NFKC names. Compiler/latest-Unicode properties and
   per-character normalization are not substitutes. Classification acceptance
   alone does not establish the fact lane's compatibility checks.
3. Run the bounded contextual type-comment prepass over validated tokens/statements,
   without parsing comment payloads or walking expressions again. It validates
   attachment/placement and ignores, and corrects assignment, parameter and enclosing
   statement/declaration spans before fact lines/IDs are emitted. Its compatibility
   node/depth caps are 200000/256, with working-byte charges and cancellation; this
   is separate accounted normalization, not an uncounted semantic traversal.
4. Preserve the existing helper-order projection, metadata limits and transactional
   file emission. Source-backed literal decoding now resolves active named escapes
   using static Unicode-15 data, not Ruff's surrogate-replacing decoded values.
   Surrogates remain Python code points encoded through ASCII JSON. Only existing
   bounded path/prefix/method metadata retains literal text; all other payloads
   remain redacted. Router host/prefix assignment targets use at most **128 normalized
   Python characters**, not UTF-8 bytes. Route/prefix limits remain 2048/128 points.

##### Edge Cases

- Unicode data includes XID membership, explicit canonical names, all **473 official
  aliases**, and algorithmic CJK unified/Hangul lookup. Explicit names/aliases use
  ASCII case folding; CJK/Hangul algorithmic names are case-sensitive. CJK hex
  spellings follow the pinned four/five-digit rules. Named sequences are absent:
  lookup returns one code point. Raw/bytes/escaped-backslash spellings remain
  distinct from active text `\N{...}` escapes. HTTP-method uppercase behavior keeps
  its finite ASCII/four-preimage Unicode-15 profile, not general case folding.
- Actual type comments inside f-string replacement fields are explicitly
  unsupported pending context-dependent CPython error-location closure; proven
  ignore markers there remain admitted. Text resembling comments in strings is
  not attached as a type comment. Type-comment payloads are not retained as facts.
  Contextual attachment covers assignments, function/async-function signatures and
  parameter slots, and for/async-for/with/async-with headers. Unattached or misplaced
  actual comments reject the file; ignores are counted separately, not emitted as
  inferred typing facts.
- A separate finite exclusion is
  `actual type comment in parameter expression with unresolved complex prefix`.
  It applies to actual comments internal to parameter annotations/defaults when
  lambda/if/else/for/async/yield tokens remain lexically active in the containing
  expression. A constant-space, cancellable token scan tracks delimiter depth and
  the shallowest active complex prefix; closing its containing delimiter clears
  that state. Only the expression containing the first internal comment is scanned:
  a completed annotation does not contaminate its following default, and opaque
  f-strings do not contaminate the prefix. Fully closed complex subexpressions,
  completed annotations before defaults, trailing type comments and ignores do not
  trigger this exclusion. They remain subject to ordinary placement/attachment
  checks; earlier ordinary grammar failures take precedence over a later exclusion.
  The 787-case contextual oracle tests these outcomes and the separate existing
  f-string-field exclusion; it is not a claim that all 787 cases match CPython.
- Invalid named escapes in ordinary strings report the opening line of their own
  token, not the escape's physical line or an adjacent group's start. F-string text
  errors are deferred until the matching closing token; nested ordinary/f-string
  failures therefore take precedence over invalid outer text. The negative oracle
  checks multiline/adjacent/nested/CRLF cases. Format-spec exception taxonomy
  remains Pending G4, not closed by these line corrections.
- The maintained patch now touches **four** vendor source files: `options.rs`,
  `expression.rs`, `pattern.rs`, `statement.rs`. In addition to the original
  default-false duplicate-keyword policy, bare f-string mapping-pattern keys are
  permitted only with `ast_only=true`. TypeVarTuple and ParamSpec defaults now
  receive the same version guard as TypeVar: PY312 reports version errors with
  either AST-only setting; PY313 accepts the defaults. These are pre-diagnostic
  parser policies, not error suppression, recovery acceptance or source rewriting.
- Finite known other codecs report unsupported encoding; unknown registry membership
  stays unresolved, not a fabricated CPython `SyntaxError`. Strict UTF-8 reports
  the offending physical byte line, not generally CPython's PEG/literal-opening
  line; BOM conflicts and registry-alias decode failures use sentinel zero.
  Four known differences are asserted separately: two multiline literal cases
  where physical/opening-token lines differ, and two malformed comment-byte cases
  CPython admits but strict decoding rejects. These are explicit differences, not
  matching negative cases. Full codec, exact failure/diagnostic and resource closure
  remain open. Nonzero decimal integers over 4300 digits (excluding underscores)
  remain excluded; all-zero,
  base-prefixed, float and imaginary forms retain their separate rules.
- Existing semantic limits (200000 nodes, depth 256, 400000 edges, 100000 facts,
  100000 warnings, 32 MiB working/output) and rollback remain. Parsing/allocation/AST
  destruction cannot be forcibly interrupted; cooperative bounds are not hard
  timeout, stack or RSS guarantees. This batch does not close G2/G4–G6.

##### Example usage

Developer-only static data reproduction/checking uses the installed trusted exact
**CPython 3.12.11 / Unicode 15.0.0**, with no target execution:

```sh
python3.12 -B scripts/generate_python_unicode15.py
python3.12 -B scripts/check_python_unicode15.py
```

Generation without `--fetch` is offline. Independent hard-coded input/table hashes,
the manifest and exhaustive trusted-oracle checks guard reproduction. The pinned
official inputs, generated tables and Unicode License V3 notice (retrieved with
its own recorded hash/date) travel with the source; they are not relicensed as
product code. The generator/check gate and CI's exact interpreter pin are oracle
requirements only, **not production Python-version narrowing**. Continue running
the separate ignored Ruff/reference/native oracles from the development skill;
ordinary test success or a `python_parity` filter alone does not select them all.

**Historical facts-4 integrated validation (reported coordinator results):**

| Gate | Actual result |
| --- | --- |
| Focused Ruff suite | All **75 tests**, including **nine opt-in tests**, passed |
| Positive full-fact oracle | All **188** cases (117 preserved + 71 new) matched complete facts, IDs, diagnostics and duplicate-preserving raw order |
| Negative line oracle | All **32** cases matched failure lines, including **16 new multiline named-escape cases** |
| Contextual type-comment oracle | **787 cases** passed their asserted outcomes, including finite exclusions; not 787 parity matches |
| Known strict-UTF-8 differences | **Four** explicit assertions passed: two multiline failure-location differences and two malformed comment-byte admission differences; not matching negative cases |
| Unicode/source/HTTP-method oracles | Passed, including exhaustive Unicode **1,114,112 membership points + 190,293 name probes** |
| Broader ordinary tests | **660 library tests passed / 183 ignored**, plus **18 adapter + 8 engine** tests passed; ignored tests are not counted as passing |
| Explicit oracle/reference gates | **165 reference + 3 native** passed; with Ruff's **nine** opt-in tests above, **177 explicit tests** passed. This total includes known-difference assertion tests, not an all-parity claim |
| Scripts/data/integrity | **192 script tests**, exhaustive Unicode-data checker, **85-file / 65-source / 1,881,065-byte** vendor check and **235-path** source check passed |
| Final Rust reruns | Product `cargo fmt --package ideomancer --check`, all **eight type-comment tests** (including the **787-case oracle**) after the equivalent boolean simplification, and all-target product Clippy with `--no-deps -- -D warnings` passed |
| Exported-checkout consumer | Passed offline fresh **105-package** lock resolution and **one** full independent native TypeScript public-API test; all five Ruff crates contained, ABI **0.1.5** verified and source hashes rechecked |

The first broad command timed out at **200 seconds**. Its processes were checked
stopped and exact owned temporary data removed. The **ten-minute rerun completed
all tests**, then Clippy reported a single `nonminimal_bool` expression in
`type_comments.rs`'s parameter lookahead (then line 371). This was a static-check
failure, not a test failure. The coordinator applied an equivalent boolean
simplification; the final formatting/type-comment/Clippy reruns above passed.

The successful consumer checked `source_sha256`
`720b58542550dc9cd26fa769c72d8f491c4673b449ba8450880a40464ca75665`.
This is the tested content snapshot, **not an actual Git commit**; final
documentation edits necessarily produce different source bytes/hash. The first
consumer invocation inherited the OS `TMPDIR` and automatically cleaned its owned
scratch. The successful rerun explicitly configured a unique owned disk-backed
cache run for `TMPDIR` and cleaned it after validation; no scratch was retained.

**Historical facts-4 local batch closeout:** post-documentation source inventory and vendor checks
passed for **235 paths** and the exact vendor closure above. The guarded helper
preflight found no active build processes, protected outputs or unexpected target
entries. Cache-only cleanup removed **1,510,563,840 estimated allocated bytes**
(about **1.41 GiB**); follow-up reported `already_clean`, with no Cargo invocation
after cleanup. Owned temporary runs were removed; no debugging artifacts were
retained. Existing `.ideomancer/` outputs and global dependency/toolchain caches
were untouched. Changes were uncommitted at that closeout and subsequently
user-committed. The separate facts-5 cleanup is recorded below.
Historical facts-3 passes did not establish facts-4 gates, and these tests do not
close the documented G4 differences or approve production cutover.

Source inventory at that checkpoint: **235 paths**. Ruff provenance: **85 vendor files / 65
source files / 1,881,065 bytes**, with the four-source-file patch and exact reversal
anchors. The five local crates, manifests/dependency pins, Git-source delivery and
`publish = false` remain unchanged; no fork/submodule/registry release is required.

##### Related files

- `src/analysis/python_ruff.rs`, `python_ruff/{facts,expressions,metadata,literals}.rs`
- `src/analysis/python_ruff/{source,type_comments,unicode15}.rs`
- `src/analysis/python_ruff/unicode15/{PROVENANCE.md,manifest.json,inputs/}` and tables
- `scripts/{generate,check,test}_python_unicode15.py`
- `vendor/ruff/{README.md,provenance.json,patches/ast-only-policy.patch}`
- `src/analysis/python_facts.rs`, `python_native/{projection,scalars}.rs`

#### Ruff failure-certificate batch: frontend-3 / private facts-5

##### Overview

This historical prior uncommitted checkpoint used frontend policy
`python-ruff-private-3-py312-failure-certificates` and fact policy
`python-ruff-private-facts-5`. HEAD `523cd7b` was observed clean before this
batch, containing the facts-4 checkpoint above. Ruff remains 0.12.0 at
`87f0feb21a1af67195bebf94d811770393f9f447`; no dependency, vendor patch, Unicode
data or notice-data change accompanied that checkpoint. Its source inventory was
**237 verified paths**, adding `python_ruff/failures.rs` and
`python_parity/ruff_failure_batch.rs`.

The policies, exclusions, validation and cleanup below are historical facts-5
evidence only. That checkpoint remains uncommitted at actual HEAD `523cd7b`;
the current frontend-4/facts-6 batch follows in its own section.

CPython compatibility remains `Pending`. Production `python-static-8-generic-facts`,
the trusted Python >=3.12 helper, public API, evidence, CLI and default are unchanged.
This is finite failure certification, not complete CPython failure parity or
approval to narrow the production language/version contract.

##### API / Interfaces

- `parse_batch` remains classification-only, but classification must consider
  `Admission` as well as `RuffSyntax`: `AcceptedByRuff` can coexist with compatibility
  rejection. Both parse and unsupported-version diagnostic channels still reject
  semantic callbacks, even without a certificate.
- Private `Failure` records contain an exception enum and line. `FileReport.failure`
  and `CandidateFile.failure` are optional and populated only for certified failures.
  `Failure::message()` formats exactly `<Class> at line <N>; source not analyzed`.
  `failure_line` remains a legacy location field: without a certificate it may be
  a physical decoder/parser or contextual type-comment line, not a proved
  exception-class/line pair.
- Fact status `ParseFailure` represents certified `UnicodeDecodeError`; syntax
  certificates use `SyntaxError`. Unproved competing failures remain
  `UnsupportedSyntax` without a certificate. Arbitrary Ruff errors and unsupported
  versions also remain uncertified, and cannot authorize AST consumption.
- Contextual type-comment `Error::Syntax` retains its legacy `SyntaxError` status
  and `failure_line`, but leaves `failure: None`. The contextual oracles establish
  placement and locations, not every concrete CPython exception subclass. Only the
  shared inspector supplies exception certificates; legacy syntax status alone
  does not certify the concrete exception class.
- `CandidateReport.diagnostics` still contains semantic warning records only.
  This batch does **not** emit public helper `parse_failure` diagnostics. The
  exception vocabulary includes `IndentationError`, `TabError` and `ValueError`;
  enum membership is not implemented parity for those exception families.

##### Data Flow

1. Preserve original-byte hashing and cumulative caps: **1 MiB/file, 16 MiB/run**
   original bytes; **2 MiB/file, 32 MiB/run** decoded text. Existing UTF-8/BOM/cookie
   and finite Latin-1 decoding supplies one unchanged decoded view for all ranges.
2. Run lexical gates and **one** Ruff parse with explicit PY312 / AST-only options.
   After that parse, `failures::inspect` reads tokens, source spellings and diagnostic
   ranges only. It never accesses an AST, including recovery output. Raw Unicode-15
   identifiers, decimal-4300 and named-escape guards move from fact indexing into
   this shared admission layer, so both private lanes apply them.
3. Certify only independently checked finite failures and first-failure precedence.
   Unproved mixed families or competing actual type comments reject compatibility
   without a certificate and with **zero validated-AST callbacks**. No diagnostics
   are waived and no reparse or source rewrite occurs.
4. Only admitted files with both diagnostic lists empty reach the borrowed-AST
   callback. Existing fact-only contextual type-comment attachment/span correction,
   helper-order projection and transactional emission remain. Failed files retain
   only their original-hash module baseline, never tentative facts or warnings;
   valid siblings are preserved in either input order.

All temporary inspector frame stacks are bounded to **256**. Storage, including
diagnostic-range scratch, is charged before allocation under a **32 MiB**
compatibility working cap, with cooperative `Checkpoint::Compatibility`
cancellation. Original/decoded cumulative reservations are unchanged. These bounds
do not interrupt Ruff parsing or AST destruction and are not hard RSS, stack or
deadline guarantees.

##### Edge Cases

- Nonzero decimal integers exceeding **4300 digits**, excluding underscores, now
  have a proved `SyntaxError` rejection rather than `UnsupportedSyntax`. All-zero,
  base-prefixed, float and imaginary forms retain their separate rules. This bounded
  policy follows the **CPython 3.12.11** oracle's configured digit limit, not a
  narrowing of production's Python >=3.12 prerequisite.
- Malformed active hex, `\u`, `\U` and named Unicode escapes in ordinary strings
  use that token's opening line, including multiline/adjacent literals. Invalid
  f-string outer text waits for its matching closing line, preserving nested
  literal failure precedence. Format-spec decode errors use
  **`UnicodeDecodeError` at line 0**, even for raw f-string formats; this is not the
  ordinary-string syntax taxonomy. Raw text, bytes, escaped backslashes, unknown
  escapes and surrogate escapes keep their distinct admission rules.
- Format replacement-field depth is **three**; a fourth nested replacement rejects.
  A nested f-string starts its own depth count. This is a token-local compatibility
  check, not a compiler-semantic validator: AST-only accepted constructs are not
  subjected to compilation checks.
- A mixture whose first failure cannot be proved, or a competing actual type
  comment, remains uncertified. This conservative path does not blanket-exclude
  supported type comments in otherwise valid files. Existing f-string-field and
  complex parameter-expression actual-type-comment exclusions remain in force.
- Codec registry coverage, strict UTF-8 physical versus CPython opening-token
  locations, malformed non-ASCII UTF-8 comment-byte admission and platform/resource
  acceptance remain open. Passing known-difference assertions is not parity.

**Historical architecture stop (F0 investigation subsequently authorized; see
[the ADR](python-native-replacement-feasibility.md)):** unchanged Ruff accepts `&str`, so bytes invalid as
UTF-8 cannot reach it unchanged. CPython admits some malformed non-ASCII UTF-8
comment bytes; that behavior cannot be reproduced with this unchanged frontend
and the no-rewriting contract. Do not add comment-byte repair, recovery or a new
parser-shopping loop as a workaround. A future byte-input frontend or an approved
compatibility boundary needs a **separate architecture/product decision**. This
finding is not permission to narrow production. G2/G4–G6 remain open.

##### Example usage

For a private certified format-spec failure, a consumer can format the certificate
as `UnicodeDecodeError at line 0; source not analyzed`. It must not infer this
message from `failure_line` or from `RuffSyntax` alone, nor treat the private warning
array as a public `parse_failure` report. There is no new public backend selector.

**Historical prior-checkpoint validation (facts-5 only):**

| Gate | Actual result |
| --- | --- |
| Initial focused run and correction | **88 tests: 87 passed, one failed** on a stale facts-4 policy assertion; corrected to facts-5 and passed in the broad run |
| Broader ordinary tests | **670 library tests passed / 186 ignored**, plus **18 adapter + 8 engine** passed; ignored tests are not counted as ordinary passes |
| Explicit opt-in gates | **165 reference + 3 native + 12 Ruff = 180** passed across initial/final runs, including known-difference/limit assertions; not 180 parity matches |
| Module oracle | **356 outcomes**: **312 exact admission/certificates**, **39 ambiguous**, **five parser-only**; not 356 parity matches |
| Actual production-helper failure records | **64 cases**: **53 certified**, **six ambiguous**, **five parser-only**; actual helper `parse_failure` messages and full module baselines checked; uncertified cases are rejection assertions, not certificate parity |
| Positive full-fact oracle | **44 new + 188 preserved = 232** exact complete facts/IDs/diagnostics and duplicate-preserving raw-order cases passed |
| Preserved negative/contextual checks | **32 prior negatives** and **787 contextual type-comment outcomes** passed; contextual outcomes include exclusions |
| Unicode/source/HTTP-method oracles | Passed, including exhaustive Unicode and HTTP-method checks |
| Rollback/hash/sibling checks | Original-hash module baseline, no failed-file warnings, and valid siblings in both input orders passed |
| Scripts/integrity | **192 script tests**, vendor check (**85 files / 65 source files / 1,881,065 bytes**) and **237-path** source check passed |
| Broad Rust static checks | Root product formatting and all-target product Clippy with `--no-deps -- -D warnings` passed |
| Final focused gates after metadata fix | All **eight failure-batch tests**, including the added ordinary regression, **64-case actual-helper failure oracle** and **44-case positive oracle**, plus all **eight type-comment tests** including **787 outcomes**, passed |
| Final Rust static reruns | Product formatting and all-target product Clippy passed after the contextual-certificate fix |
| Final read-only review | No material **P0–P3** findings after the earlier precedence fix |
| Exported-checkout consumer | **Passed offline** fresh **105-package** lock resolution and **one** native TypeScript public-API test; all five Ruff crates contained, ABI **0.1.5** verified and source hashes rechecked; unique owned cache `TMPDIR` automatically cleaned |
| Guarded cache cleanup | Preflight: **zero active blockers / zero protected outputs**, only normal `debug`/`tmp` entries. Apply removed **1,363,083,264 estimated allocated bytes (~1.27 GiB)**; `target/` absent, follow-up **`already_clean`**; no Cargo afterward |
| Final documentation verification | **237-path** source inventory and Git whitespace checks passed; read-only helper verification reported `already_clean`, without Cargo or rebuilding |

After the broad run, a conservative metadata correction removed the synthesized
`Failure { exception: SyntaxError, ... }` from contextual type-comment
`Error::Syntax` handling. Location/placement evidence does not prove all concrete
CPython subclasses; `failure` now stays `None` while legacy status/line information
is preserved. The new ordinary regression
`contextual_locations_do_not_fabricate_exception_certificates` passed in the final
focused failure-batch run. The 53 certified / six ambiguous / five parser-only
actual-helper outcomes and 232 positive fact comparisons remain intact.

The broad library count is **670**, followed by **one added ordinary regression
passed focused**—not a full 671-test library rerun. Likewise, the initial 88-test
Ruff run, the corrected assertion in the broad run and final focused checks do not
constitute a single full 89-test Ruff invocation.

That checkpoint's consumer tested `source_sha256`
`28ad32b603c5260e2733532d3ef90154383a270d3cab2f44f2a22a44dda7a2ec`.
This is a tested content snapshot, **not an actual Git revision**; later
documentation edits change the source hash and are not attested by that receipt.
Changes remain uncommitted at HEAD `523cd7b`.

**Historical facts-5 cache closeout:** the guarded cleanup above completed after the
consumer, with `target/` absent and follow-up `already_clean`. No Cargo ran after
cleanup. No debugging/test artifacts were retained; the owned cache parent was
empty. Existing `.ideomancer/` JS outputs and global dependency/toolchain caches
were untouched. The historical facts-4 **1.41 GiB** cleanup remains a separate
record, not this batch's **~1.27 GiB** removal. Final post-documentation source
inventory and Git whitespace checks passed; read-only helper verification reported
`already_clean`. This source-integrity check does not extend the consumer receipt
to documentation bytes changed after its tested snapshot.

##### Related files

- `src/analysis/python_ruff.rs`: shared parse/admission and validated callback seam
- `src/analysis/python_ruff/{failures,facts,literals,source,type_comments,unicode15}.rs`
- `src/analysis/python_parity/ruff_failure_batch.rs`: integrated actual-helper and rollback oracles
- `src/analysis/python_extract.py`: production helper failure-message contract
- `docs/development-workflow.md`, `.agents/skills/ideomancer-development/SKILL.md`

#### Ruff single-byte codec batch: frontend-4 / private facts-6

##### Overview

This historical coherent uncommitted checkpoint used
`python-ruff-private-4-py312-single-byte-codecs` / `python-ruff-private-facts-6`.
It preserves the existing uncommitted facts-5 checkpoint above; actual HEAD is
`523cd7b`, not a facts-5 commit. Production `python-static-8-generic-facts`, the
trusted Python >=3.12 helper, public API, evidence, CLI and default are unchanged.
No dependency or maintained four-file vendor-patch changes accompany this work.
CPython compatibility remains Pending; G2/G4–G6 are not closed.

The finite profile derives 70 literal 256-code-point tables (**17,920 data
points**) from installed trusted **CPython 3.12.11 / Unicode 15.0.0**. Only **62
ASCII-identity tables**, including the Latin-1 family table, are admitted; seven
EBCDIC tables and cp864 are frozen but excluded. Strict ASCII and the existing
UTF-8/Latin-1 fast paths remain separate. Of 23 tables with undefined bytes, 21
are admitted; undefined positions still fail strict decoding. Maximum defined
UTF-8 expansion is **three bytes**. The **445** combined names retain all **326
exact stdlib aliases**, including the unreachable mixed-case typo `csHPRoman8`.

The audit checks direct stateless charmap decode, stream/incremental wiring and
`getregentry` structure, plus a hash-pinned closure of **123 installed stdlib
Python files**. It is not merely a 256-sample proof, an attestation of native
`_codecs` binaries, or a byte-identical comparison of those installed sources with
an upstream commit. The full license bytes were separately verified against raw
upstream v3.12.11. No raw stdlib module is embedded in the Rust engine.

##### API / Interfaces

- `parse_batch` remains private classification; `extract_fact_candidates` remains
  bounded transactional generic facts, not public Evidence. Native Rust decoding
  requires no Python at runtime. `Admission`, both parser diagnostic channels and
  the shared compatibility inspector still control validated-AST access.
- `source::decode` returns `DecodedSource` with `Cow<str>`, encoding and live heap
  capacity. ASCII input may be borrowed for any admitted encoding; zero allocation
  is a property of `Cow::Borrowed`, no longer an iff-UTF-8 identity test.
- Source failure certification is a **closed whitelist**, not every
  `Error::Syntax`: non-text codecs, `undefined`, strict-ASCII high bytes, undefined
  table positions, source-BOM conflicts and registry-alias UTF-8 decode failures
  have finite **SyntaxError at line 0** certificates. General physical UTF-8
  failure lines remain uncertified. Contextual type-comment syntax errors also
  remain uncertified; legacy status/line alone does not establish an exception.
- Unknown names remain unresolved (`UnresolvedCodec` diagnostic), not fabricated
  syntax failures. Known unsupported multibyte/stateful codecs and the eight
  nonidentity tables remain unsupported without an exact failure certificate.

##### Data Flow

1. Hash original bytes; the root frontend rejects **raw NUL before decoding or
   cookie handling**, with a SyntaxError-at-0 certificate. The generic data decoder
   `source::decode` itself preserves NUL for data-oracle use.
2. Detect the source BOM and eligible first/second-line cookie; code on line one
   blocks a second-line cookie. Historical tokenizer `normal_name` runs before
   the BOM conflict gate, and only then does pinned registry lookup run. Registry
   dot fallback is alias-only, not general module-name fallback. `utf_8_sig` is
   equivalent to UTF-8 **only in this source context after the BOM/history gate**,
   not a general codec identity or a stateless-family member.
3. Validate/count decoded bytes, then reserve the exact decoded amount once before
   allocation (a rejected/invalid decode may never reach reservation). Successful
   ASCII identity input can borrow; other admitted single-byte input builds one
   UTF-8 view. All lexer/parser/literal/span ranges index that same unchanged view,
   never original encoded bytes. No newline rewriting or grammar repair occurs.
4. Preserve **1 MiB/file / 16 MiB/run original** and **2 MiB/file / 32 MiB/run
   decoded** caps. Three-byte expansion can hit `ResourceLimit` before parsing;
   family admission does not waive budgets. Existing cancellation, working/output
   accounting, module-baseline rollback and sibling isolation remain in force.

Codec implementation/data, generator/check/test scripts, manifest, provenance,
NOTICES and LICENSE all participate in the private implementation fingerprint.
The Git source closure is **248 paths**, 11 additions to the prior 237. This is
source/fingerprint coverage, not a claim of current broad gate completion.

##### Edge Cases

Malformed non-ASCII UTF-8 comment bytes admitted by CPython still cannot pass
unchanged Ruff's `&str` interface. The existing architecture stop remains: no
source repair, recovery-AST consumption or diagnostic waiver. Actual type comments
in f-string replacement fields and unresolved complex parameter-expression
prefixes remain excluded. Complete registry, failure, platform and general
resource parity remain open; cooperative bounds are not hard RSS/stack/deadline
guarantees. This finite development profile does not narrow production Python >=3.12.

##### Example usage

A private captured source with cookie `# coding: cp1252` and byte `0x80` inside
a quoted literal decodes that byte to U+20AC; ranges refer to its three-byte UTF-8
representation while the module hash still covers the original bytes. A strict
ASCII cookie with that byte instead produces the certified source failure
`SyntaxError at line 0; source not analyzed`. Neither example selects a public
native backend or executes the source.

**Historical facts-6 validation (local macOS / Rust 1.89; hosted results unknown):**

| Gate | Actual result |
| --- | --- |
| Focused codec Rust tests | **17 passed**, including one module oracle and three new batch oracles |
| Full Ruff gate | **104 passed, including 16 opt-in tests**, after the test-assertion corrections below |
| Decoder/location oracle | **15,872 approved table positions + 256 ASCII positions**, **63 mixed streams**, **112 byte/text AST-location comparisons** passed |
| Encoded complete positive oracle | **112** complete fact/ID/diagnostic/raw-order comparisons passed |
| Actual-helper negatives/controls | **84 certified SyntaxError-at-0 negatives** and **10 uncertified controls** passed; controls are **eight helper errors and two helper admissions**, not ten parity matches |
| Positive preservation and combined coverage | **232 preserved + 112 new encoded = 344** complete matching fact/ID/diagnostic/raw-order cases passed |
| Preserved failure/contextual gates | **32 prior negatives**, **64 actual-helper cases** (53 certified, six ambiguous, five parser-only), **356 module failure outcomes** and **787 type-comment outcomes** passed; ambiguous/parser-only/exclusion assertions are not parity matches |
| Unicode/source/HTTP-method oracles | All passed |
| Global script discovery | **216 tests: 211 passed, five skipped** because they require the isolated profile |
| Explicit isolated codec suite | **24 passed, none skipped**, using **`-I -S -B`**; combined script lanes cover all **216 unique tests**, not 216 default-lane passes |
| Codec data gates | Generator `--check` and independent checker passed with **`license_verified: true`**, using **`-I -S -B`**; CI explicitly runs all three gates, including the isolated codec suite, with these flags |
| Product static checks | Package formatting and all-target Clippy with **`--no-deps -- -D warnings`** passed |
| Source/vendor integrity | **248 source paths** and vendor **85 files / 65 source files / 1,881,065 bytes** passed |
| Broader library/API gates | **682 library tests passed / 190 ignored**, plus **18 adapter + 8 engine** tests passed; ignored tests are not ordinary passes |
| Explicit reference/native gates | **165 reference + 3 native** opt-in tests passed; with **16 Ruff opt-ins**, **184 explicit tests** passed, including known-limit assertions—not all parity matches |
| Current exported-checkout consumer | **Passed offline** fresh **105-package** lock resolution and **one native TypeScript public-API test**; all five Ruff crates contained, ABI **0.1.5** verified and source hashes rechecked; product formatting passed before the consumer |
| Consumer scratch | Unique owned cache `TMPDIR` cleaned; no retained scratch |
| Guarded cache closeout | Preflight: **zero active blockers / zero protected outputs**, normal `debug`/`tmp` only. Apply removed **1,372,758,016 estimated allocated bytes (~1.28 GiB)**; `target/` absent, follow-up **`already_clean`**; no Cargo afterward |
| Source/Git checks before final documentation edits | **248-path** source check passed with the same content hash as the consumer; Git whitespace check passed |

The initial test compile issue was a `Result` alias; it was fixed before the 17
focused tests passed. A later root-NUL assertion still expected Ruff
`StructuredSyntax`; it now explicitly requires `InvalidSource` / `NotParsed`, a
SyntaxError-at-0 certificate and zero validated callbacks. This asserts the
intended earlier check, not a weakened test. Review found only a stale facts-5
policy assertion in the old failure batch, now corrected to facts-6. The full
104-test Ruff and 682-test library suites passed after these corrections; no
engine/codec bug or blocker was found. Original-hash module baselines, zero
validated callbacks on guarded failures, source guards and baseline counts remain
checked. The 84 new certified helper SyntaxError-at-0 failures and prior 53
certified helper failures are preserved; the ten uncertified codec controls are
still control outcomes, not matching certificates. No further code changes are
planned. The current consumer tested content snapshot `source_sha256`
`74e8525de0cb80679435734c0c0ab6f374c2c6818f2008bd67a0fb5064799dc1`.
This is **not an actual Git revision** or an attestation of later documentation
bytes. All codec-family and prior facts-5 work remains **uncommitted at actual
HEAD `523cd7b`**.

That facts-6 cleanup completed after the consumer: the owned cache parent was
empty, no debugging/test artifacts were retained, and existing `.ideomancer/` JS
artifacts and global caches were untouched. No Cargo ran after cleanup. The prior
facts-5 **~1.27 GiB** removal remains historical and separate from the current
**~1.28 GiB** removal. Final source/Git/cache verification is read-only, without
rebuilding; the pre-documentation receipt does not self-attest these edited bytes.

##### Related files

- `src/analysis/python_ruff/{codecs312,source,facts}.rs`, `src/analysis/python_ruff.rs`
- `src/analysis/python_ruff/codecs312/{PROVENANCE.md,manifest.json,tables.tsv,aliases.tsv,NOTICES.md,LICENSE.txt}`
- `src/analysis/python_parity/ruff_codec_batch.rs`: encoded helper/fact/location oracles
- `scripts/{generate,check,test}_python_codecs312.py`: offline isolated reproduction and profile gates
- [Development workflow](development-workflow.md), [release boundary](releasing.md), [third-party notices](third-party-notices.md)

#### F3e initialization failure-policy batch closure

##### Overview

This is the **definitive finite F3e batch**, not an F3e2 microstage or an invitation
to keep adding initialization substages. **ALL FIVE frozen exit items PASS:
FINITE F3e INITIALIZATION FAILURE-POLICY BATCH COMPLETE. STOP INITIALIZATION SUBSTAGES.**
Docs frozen for final read-only source/vendor/Git/helper checks, without rebuilding;
no new features/substages authorized. This closes only the existing-profile failure policy.
Git-observed HEAD remains **`d33a541` (`f3 d6`)**; the baseline is **dirty completed
uncommitted D7 + E1**, and closure builds on those **unstaged/uncommitted** bytes.
Preserve historical receipts, hashes and WORKTREE inputs without rebasing.

**Frozen exit checklist (exactly five items):**

1. **Freeze/proof PASS:** exactly six existing `source::certified_syntax` line-zero reasons:
   NUL (`NULL_BYTE`), `BOM_CONFLICT`, `CODEC_DECODE`, `NON_TEXT_CODEC`,
   `UNDEFINED_CODEC`, `INVALID_UTF8`, with their initialization precedence.
2. **Publication PASS:** uniform typed publication retains line/reason and the unchanged whitelist,
   with a final **Decode cancellation poll before publishing metadata**.
3. **Independent inventory/oracle/final pins PASS:** all **128 ASCII high
   bytes**, every undefined mapping in **62 admitted ASCII-identity tables**
   (**21 with holes**), **18 non-text keys**, **one undefined key**, existing
   **eight UTF-8 alias keys/E1 matrix**, normalized BOM classes and NUL dominance.
4. **Legacy fixtures/oracles/ten promotion pins PASS:** retain bytes/order and known initialization
   promotions with strong metadata, and preserve uncertified unknown/unadmitted,
   default/canonical physical-fault, parser, resource and cancellation boundaries.
5. **Integrated technical validation + fresh consumer/guarded cleanup PASS:**
   the receipt accepts one broad run plus a focused test-only rerun, not a wasteful
   full repeat. **BATCH COMPLETE; STOP initialization substages**.
   Fresh delivery/cache receipts below, not inherited historical PASS.

##### API / Interfaces

Private `byte_facts::publish_source_failure(error: source::Error, file, cancel)
-> ByteOutcome` centralizes source syntax-error publication. It polls Decode first,
then destructures typed `Error::Syntax { line, reason }`: it does **not** replace a
typed error with a reason-only line-zero reconstruction. It publishes
`InvalidSource / SourceSyntax`, `syntax_error_line: Some(LogicalLine(line))` and the
same reason; `failure: Some(SyntaxError, line)` exists **only** when
`source::certified_syntax(error)` is true. The returned outcome is `NotParsed(reason)`.
Cancellation wins before any of those failure fields are written.

`source.rs`'s whitelist is unchanged: each of the six reasons certifies **only at
line 0**. Physical-line errors and unrelated syntax reasons remain uncertified.
Source NUL creates typed `Syntax { line: 0, reason: NULL_BYTE }` before selection;
preparation errors retain their typed line, and E1 uses the same publisher.
There are no native parser statistics, validated-AST callbacks or semantic records
on these failures; retain the module baseline and original-byte hash only.

Only private byte policy advances to **`python-ruff-private-byte-facts-21`**.
Normal facts-7/frontend-5, production static-8 / selected Python >=3.12 helper,
public API/schema, saved evidence, default and versions remain unchanged.

##### Data Flow

Hash original bytes → NUL check → BOM/cookie selection → admitted strict decoder
or E1 eager UTF-8 validation → typed failure publisher, or the existing one-parse
path. **NUL precedes BOM; BOM conflict precedes registry lookup**. Coordinates keep
their original/decoded domain; `OriginalBytes` does not mean no initialization.
Quotas, once-only cumulative reservations, source preparation, `SourceSelection`
and E1's **baseline n + eager scan n** ledger carry remain unchanged. The new final
Decode poll on errors changes private timing, **not deadline equivalence**.

The proof is pinned to **CPython 3.12.11 bytes/ONLY_AST**, not arbitrary interpreters:

- `_Py_SourceAsString` rejects NUL with SyntaxError, absent line normalized to **0**,
  **before tokenizer creation**.
- `decode_str` / `check_coding_spec` detects BOM conflicts **before lookup**.
- Strict ASCII, undefined admitted single-byte mappings, non-text/undefined codec
  selections and eager UTF-8 fail tokenizer initialization; then
  `_PyPegen_raise_tokenizer_init_error` wraps them as **SyntaxError@0 before
  `Parser_New`**. They cannot borrow D1–D7 payload UnicodeDecodeError authority.
- This covers existing admitted ASCII/Latin-1/62-table source failure categories.
  Latin-1 and fully defined tables cannot invent a decoding fault.

The consolidated ignored oracle in **existing** `ruff_codec_batch.rs` is
`trusted_byte_source_initialization_policy_is_complete`, with one ordinary closed
inventory guard. Independent Python receives codec names, enumerates **16,128
positions** (62 tables + ASCII), and compares the **complete missing-pair set before**
actual-helper/`ast.parse` checks for every source case. Observed **U = 292** canonical
undefined points across **21/62** tables give **876** three-variant cases; ASCII's
128 bad points give **384**, totaling **1,260 decoder source cases**. Add non-text
**18**, undefined **1**, NUL **72**, BOM **60**, retained codec negatives **84** and
eager UTF-8 **8**: **C = 1,503 = 3 × U + 627**. The definition's prior **+727 was
an arithmetic error**, not a historical validation receipt. Main has now pinned
`canonical_undefined == 292` and `cases.len() == 1503`; **final pinned oracle PASS**.
Retained negatives keep bytes/order; separate **168-case E1** and all D1–D7 gates remain.

Native checks run in **128-source chunks with unique synthetic paths/modules**,
not per-row identity recomputation. They still check per-source metadata/hash,
original-byte actual-helper SyntaxError@0 records, zero AST callbacks/replay and
complete batch module baselines. Requests are bounded to **128** per invocation.
These are **1,503 comparisons**, including 84 retained cases/overlap, not 1,503
unique-input or independent-proof claims.

##### Edge Cases

Known oracle promotions are **ten existing outside occurrences**, not ten new
matrix cases: D3 `[13]` ASCII; D4 `[8]` ASCII; D7 `[6]` ASCII / `[8]` NUL;
E1 `[0,1]` BOM / `[2,3]` NUL / `[6,7]` ASCII/cp1252. Original outside arrays,
bytes/order and underlying outcome categories stay unchanged. New explicit flags
assert **SyntaxError@0 initialization**, not old payload UDE authority. D1/D2
matrices are unchanged. Outside partitions become:

| Group | Globally uncertified | Existing legacy | Initialization |
| --- | ---: | ---: | ---: |
| D3 | 12 | 1 own | 1 |
| D4 | 13 | 0 | 1 |
| D7 | 14 | 0 | 2 |
| E1 | 10 | 0 | 6 |

Across all **88 outside occurrences**: **72 globally uncertified + 3 same-legacy +
3 prior cross-legacy + 10 initialization**; not 88 uncertified. Unit-fixture review
found **60 = 35 initially reviewed + 25 D5/D6 NUL occurrences**, then **two F3a NUL
occurrences** in the full run: **62 existing fixture occurrences promoted**, not
unique byte strings. Baseline helpers are not weakened: generic
`assert_source_initialization_failure` requires strong certificate/root/NoPreParse/
baseline/hash assertions; default/canonical `failure: None` controls stay intact.

**Excluded:** new codecs, unknown registry membership, unsupported text codecs,
default/canonical physical UTF-8 faults, general grammar/payload precedence,
version/resource equality, public G5/G6 integration and cutover. Completion means
**finite initialization failure-policy closure**, not full initialization success,
source or grammar compatibility, full F3/G4, parser/vendor expansion or narrowing
the production Python >=3.12/version contract.

##### Example usage

Private `b"# coding: ascii\n# ordinary \xff\n"` and
`b"# coding: u8\ndef broken(:\n# \xff\n"` require SyntaxError@0 / NotParsed before
grammar. Adding NUL wins over either codec and over a BOM conflict. Canonical
UTF-8 comment controls retain their separate admission/failure-None behavior.

##### Validation and related files

**Main-reported first executions:** focus **39 ordinary PASS = 20 byte initialization
(8 new / 12 old) + 5 private byte_facts (3 new / 2 old) + 14 byte-codec controls**;
format check and all-target Clippy **PASS first execution**. Consolidated independent
oracle **PASS FIRST, 6.84 s**, covering all 16,128 positions and 1,503 comparisons above.
- Initial integrated library: **1,156 PASS / 1 FAIL / 209 ignored, 946.60 s**.
  Sole failure: old `f3a_nul_syntax_and_version_failures_never_lower_recovery_ast`
  still used strictly globally uncertified `assert_rejected` for **two NUL fixtures**.
  Main changed only those expectations to the strong generic source-initialization
  helper + exact `NotParsed(NULL_BYTE)`; strict helper and grammar/version None
  controls unchanged. **Runtime unchanged since first focused compile**.
- Final affected **byte_fact_tests: 21 PASS / 6 ignored, 24.12 s**, executing the
  entire corrected function including all version controls. Full library **not
  repeated** after this test-only fix: **1,157 unique ordinary library tests PASS
  across broad + focused coverage**, not a single full 1,157-PASS run or first-try
  all-green broad gate. This proportional rerun satisfies preservation acceptance.
- After fix: **18 adapter_api PASS, 16.15 s + 8 engine_api PASS, 1.05 s**;
  **203 explicit PASS = 165 reference (225.43 s) + 3 native (1.13 s) + 35 Ruff
  (464.66 s)**, known limits included, not all parity. Final fmt/all-target Clippy
  **PASS, 13.03 s** (pre-fix integrated Clippy **PASS, 12.92 s**).
- Final pinned **292/1,503** oracle and independent **16,128-position** inventory,
  all old D1–D7/E1 matrices, ten initialization promotions/membership pins **PASS**.
  Keep old **784 matrix** and new **1,503 corpus comparisons** separate, not a unique
  proof aggregate; SyntaxError@0 initialization is distinct from payload UDE@0.
  **364 normal / 639 byte positives PASS**, complete facts/IDs/diagnostics/raw
  unsorted replay; old groups **117/71/44/112/20**, codec/resource membership **[]**.
- Deduplicated Rust output: **598 unique Ruff successes = 563 ordinary + 35 opt-ins**
  across broad/focused/explicit runs, not 598 new cases. Source **301 PASS**, no new
  closure paths; vendor **99 files / 67 Rust / 2,392,196 bytes PASS** (65 pristine,
  14 modified / 51 unchanged upstream / 2 authored), schema **13**, no patch **14**.
  Priority actual-closure versus inherited-D7/E1 and pinned-CPython review: **no
  P0–P3**, reviewer ran no tests. Git diff check **PASS**; unchanged source.rs,
  resolver/tables/vendor/parser/limits/scripts/helper/manifests, no fresh **501/249**
   script/vendor-script results.
- **Fresh consumer PASS:** **105 fresh-lock packages**, one
  **`native_typescript_public_api_offline` PASS**, five contained Ruff crates,
  `tree_sitter_language` **0.1.5**, source-hash recheck PASS. Tested **SOURCE snapshot
  `619c787dab8ab185b7aef400977d08b2c2d23c4a1de5f949fbe6b9a9ae7915c3`**,
  **301 paths / 13,622,720 bytes**: **not a Git commit or later receipt-prose
  attestation**. Helper child cleaned; owned parent
  `~/.cache/agent-test-runs/init-batch-consumer-parent.XxBREm` removed by successful
  `rmdir` trap; no owned artifacts retained.
- **Guarded cleanup PASS:** preflight clear, **zero blockers / protected count 0 /
  no samples**, normal `debug`/`tmp` top-level only, no user deliverables; shared
  scratch parent empty at inspection. Actual apply **`cleaned`**, Cargo return code
  **0**, target **absent**; **1,491,353,600 estimated allocated bytes (~1.39 GiB)**
  removed, not an exact APFS delta. Follow-up helper **`already_clean`** / Git diff
  check **PASS**, **NO Cargo after cleanup**. Protected JS `.ideomancer/`, global
  caches/toolchains/other projects untouched; no owned artifacts retained.
- **All five exit items PASS; finite batch COMPLETE. STOP initialization substages.**
  HEAD `d33a541`, dirty D7 + E1 baseline/closure remain unstaged/uncommitted, not
  clean or committed. No historical receipts rebased. Docs frozen for final
  **read-only source/vendor/Git/helper checks without rebuilding**. This editor
  runs no commands/tests/builds/Cargo/cleanup/Git writes; no broader approval.

Related: `python_ruff/{byte_facts,source,codecs312,byte_utf8_initialization_tests}.rs`,
`python_parity/ruff_codec_batch.rs`, retained E1/D1–D7 batches, and the
[obligation map](python-native-replacement-feasibility.md#central-obligation-map).

#### F3e1 initialization provenance and eager UTF8

**Historical completed, uncommitted E1 checkpoint:** all receipts, policy and
cache/authority statements below describe E1 only, not current F3e closure.

##### Overview

F3e1 closes one finite tokenizer-initialization category: **bounded private
IMPLEMENTATION + DELIVERY PASS**, including final revised matrix/pins and fresh
consumer/guarded cleanup with snapshot limits below, not full initialization/source
domain or F3/G4 closure. **Docs frozen for main's final read-only source/vendor/Git/
helper checks, without rebuilding.**
Actual HEAD is still **`d33a541` (`f3 d6`)**. The baseline was **dirty completed,
uncommitted D7**; new E1 builds on it **unstaged/uncommitted**. D7 source, history,
receipts, hashes and WORKTREE inputs remain preserved, **not rebased**. Its former
clean-tree/absent-target statements describe that historical checkpoint only.

There are **two logical checkpoints**: provenance preservation, then the behavior
fix. These are **not separate commits**, nor a claimed standalone intermediate
build. Private policy becomes **`python-ruff-private-byte-facts-20`**. Normal
facts-7/frontend-5, production static-8 / selected Python >=3.12 helper, public
API/schema, defaults, versions and saved evidence remain unchanged. The **private
source API and pre-parser flow intentionally change**. Vendor/scripts/data/helper/
manifests/limits stay unchanged: schema **13**, no patch **14**. Three new test/oracle
paths give **301 source paths verified PASS (298 D7 + 3 E1)**; existing runtime
`source.rs`/`byte_facts.rs` are already fingerprint inputs.

##### API / Interfaces

- Fixed-size private `SourceSelection { encoding: Encoding, origin: SelectionOrigin }`
  has private fields and `encoding()`, `origin()`, `requires_eager_utf8_decode()`
  getters. Origins are `Default`, `TokenizerCanonicalCookie`, `FiniteRegistryCookie`.
  Eager validation requires **Utf8 AND FiniteRegistryCookie**; the category does
  not assert CPython actually used registry lookup rather than a Unicode fast path.
- `PreparedByteSource::Original { bytes, selection }` / `Decoded { source, selection }`
  preserve `bytes()`, `domain()`, `allocation_bytes()` and original-byte hashing.
  Select once; BOM conflict precedes lookup. Provenance alone adds no polls/copies
  or reservation; source preparation **still does not strictly validate UTF-8 aliases**.
- `decode` and `raw_utf8_domain` project the selection into their old semantics and
  poll counts. Strict text alias errors keep line **0**; canonical/default errors
  keep physical lines. `OriginalBytes` means coordinates/backing, **not no cookie
  or no initialization**.

```rust,ignore
// In source.rs (private API):
pub(super) fn validate_eager_utf8(
    prepared: &PreparedByteSource<'_>,
    budget: &mut impl FnMut(usize) -> Result<(), Error>,
    cancel: &mut impl FnMut() -> bool,
) -> Result<(), Error>
```

This private validator is a no-op with **no extra poll or charge** for default,
tokenizer-canonical and non-UTF-8 selections. On the eager category it checkpoints,
precharges `bytes.len()`, strictly validates windows of **at most 256 bytes**,
carries an incomplete scalar into the next window, and polls finally. No source
copy, decoded buffer or whole-source `str` is constructed. Invalid input returns
exactly `Error::Syntax { line: 0, reason: INVALID_UTF8 }`, after a final validator
poll; the root performs a final **Decode** poll before publishing the certificate.

##### Data Flow

1. Hash original bytes; existing NUL rejection, source-preparation errors and BOM
   conflicts run earlier. Those other preparation errors remain **uncertified** on
   this byte path; E1 does not upgrade them via the broader text-path whitelist.
2. Prepare once and reserve source bytes once: **2 MiB/file, 32 MiB cumulative/run**.
   Successful reservations remain cumulative even for later negative outcomes.
3. Start the existing compatibility ledger at `bytes.len()`. Only eager UTF-8
   adds the strict scan's `bytes.len()` charge. Valid aliases carry this ledger
   into `parse_prepared`, guard allocations and later admission, **without reset**.
4. Invalid eager input yields root **InvalidSource / SourceSyntax / NotParsed**,
   reason `"invalid UTF-8 source"`, `Failure(SyntaxError, 0)`; candidate
   **SyntaxError / Some(0)** with the same certificate and reason. Preserve only
   the module baseline and original-byte hash: zero validated-AST callbacks,
   nodes/edges, reported compatibility nodes/work, diagnostics or raw replay. No
   **PreParse / Token / PostParse** checkpoints, and no invented parser statistics.
5. Valid aliases reach **one OriginalBytes parse**, with the retained cumulative
   ledger. Some valid and invalid alias timing/resource outcomes intentionally
   change; there is no hard-deadline or live-RSS guarantee.

The proof is pinned to **CPython 3.12.11 bytes / ONLY_AST**:
`_Py_SourceAsString` rejects NUL first; `_PyTokenizer_FromString` calls `decode_str`
(newline/BOM handling, effective first-two-line cookie and historical normalization).
A noncanonical finite UTF-8 selection calls strict **all-source `PyUnicode_Decode`**,
through its fast path or registry. Failure is wrapped by
`_PyPegen_raise_tokenizer_init_error` as **SyntaxError at helper line 0 before
`Parser_New`**. This is **not payload UnicodeDecodeError**; grammar or payload
errors cannot win after this initialization failure. No D1–D7 predicate expands;
their no-cookie proofs remain necessary for their later grammar/deferred authorities.

##### Edge Cases

- An eligible cookie inside a TYPE_IGNORE spelling can select the codec. Effective
  first/second-line history matters, not simply the presence of `coding` bytes.
- Representative spellings for the **eight actual resolution keys** are `cp65001`,
  `u8`, `utf`, `utf8`, `utf8_ucs2`, `utf8_ucs4`, `utf__8`, `utf__8_sig`. The last two
  resolve as keys **`utf_8` / `utf_8_sig`**. Literal **`utf_8`** is tokenizer-canonical,
  as are `utf-8` and historical `utf-8-…` suffix forms: **no eager validation**.
- BOM/alias conflicts remain earlier **uncertified** outcomes, not E1 promotions.
  Other codecs, NUL, unknown names and arbitrary selected-interpreter behavior gain
  no new authority. Default/canonical opaque ordinary-comment behavior is retained.
- Metering and cancellation are sticky/cumulative on success and failure; zero
  reported compatibility work on a pre-parser failure does not mean zero internal
  charges. No refund, allocation, source repair or extra parse is introduced.

##### Example usage

Private captured bytes `b"# coding: u8\n# ordinary \xff\nvalue=call()\n"` fail at
initialization with **SyntaxError@0 / NotParsed**, even if the body is instead bad
grammar. Replacing `u8` with canonical `utf_8` does not trigger E1; an ordinary opaque
comment can still reach one byte parse. Valid UTF-8 `u8` source parses once while
retaining its extra scan charge. These are private candidate examples, not a public
backend switch or a new production encoding policy.

##### Validation ledger — main-reported, final bounded IMPLEMENTATION + DELIVERY PASS

- Actual first initialization-filter focus: **24 PASS / 1 FAIL / 1 ignored**;
  filter included **23 new + 2 unrelated old** ordinary tests. Failure was a test's
  incorrect `guards < n` assumption: the existing D7 guard also precharges `n`.
  Changed only that assertion to **`> 0`**; retained binary-search exact boundary
  **±1** and default-source **n** difference. No runtime fix for this test failure.
- Rerun **25 PASS / 1 ignored, 27.01 s** = **23 new + 2 unrelated old**.
  Source filter **27 PASS / 1 ignored** = nested **11 new + 16 old**; selection-once,
  reservation and poll contracts **PASS**. These are focused, not broad receipts.
- First new oracle failed **after 168 certified cases**: an outside unsupported
  codec has root reason `unsupported source codec` versus candidate normalized
  `unsupported codec`. Corrected the test to assert the **existing explicit
  mapping**, not a runtime fix or weakening of global helpers.
- Second new oracle **PASS, 108.66 s**: **168 = 8 names × 7 bad spellings × 3
  layouts** certified SyntaxError@0, **16 globally uncertified outside**, **32
  positives = 24 alias + 8 canonical/default**. This PASS predates final revisions.
- Main **then** pinned outside outcomes: **[0,1] NotParsedBomConflict**, **[2,3]
  NotParsedNul**, **[4] Unresolved**, **[5] Unsupported**, **[6,7] Decoder**,
  **[8..13] SourceFailed**, **[14,15] SyntaxRejected**. It also added valid-grammar
  bodies in parts of matrix layouts **0/1** to cover malformed ordinary comments
   alone. **Final explicit gate verifies all revised cases and exact outside pins PASS**:
   168 certified / 16 outside / 32 positive, including bad ordinary comments with
   otherwise valid grammar. D1–D7 matrices, legacy and cross-authority pins also PASS.
- Existing effective-`u8` legacy D1 cookie-history, D2 cookie-hazard and D7
  first/second-cookie controls retain their bytes and now explicitly assert E1
  **NotParsed / SyntaxError@0**. Canonical counterparts remain
  **ParsedUnsupported / failure None**. No global helper was weakened.
- Combined negative matrix **verified PASS**: **784 = 616 post-parse D1–D7 UDE@0 +
  168 pre-parse E1 SyntaxError@0**, **not the same exception**. **88 outside = 82 globally
  uncertified + 3 same-authority promotions + 3 cross-authority**; old **72**
  partitions unchanged, plus new **16**, all **PASS**. **364 normal / 639 byte positives
  = 607 + 32 PASS**, complete facts/IDs/diagnostics/raw unsorted replay. All five old
  groups **117 / 71 / 44 / 112 / 20** retain exact codec/resource membership **`[]`**.
- Broad **full-project library ONCE** for shared source selection, not just Ruff:
  **1,145 PASS / 208 ignored, 910.37 s**, after final valid-grammar matrix/outside pins.
  **18 adapter_api PASS, 15.97 s / 8 engine_api PASS, 1.08 s**.
  All **202 explicit PASS = 165 reference (225.15 s) + 3 native (1.15 s) +
  34 Ruff (465.37 s)**, including known-limit assertions, **not all parity**.
  Main's actual full-output count confirms **585 Ruff ok = 551 ordinary + 34 opt-ins**
  across commands; do not confuse this with the full-project library count.
- Product formatting check and final all-target Clippy **`--no-deps -- -D warnings`
  PASS, 12.31 s**. Initial Clippy **PASS, 26.94 s**, before test-pin revisions;
  **no lint failure**. Core initialization/provenance unchanged since first compile;
  test-only budget-assumption/reason-normalization corrections above mean this is
  **not a first-try-all-validation claim**.
- Source checker **301 paths PASS = 298 D7 + 3 E1 test/oracle paths**; existing
  runtime files already fingerprinted. Vendor checker **99 files / 67 Rust sources /
  2,392,196 bytes PASS**, **65 pristine anchors / 14 modified / 51 unchanged upstream /
  2 authored sources**; schema **13 unchanged**, no patch **14**.
- Priority review of actual diff (**scoped E1 versus inherited D7**) and pinned
  CPython source verification found **no P0–P3 findings**; review ran **no tests**.
  All scratch owned runs removed. Unchanged **501 script / 249 vendor-script** suites
  **not rerun**, no fresh claims.
- **Fresh checkout consumer PASS**: **105 fresh-lock packages**, one
  **`native_typescript_public_api_offline` PASS**, five contained Ruff crates,
  `tree_sitter_language` **0.1.5**, source-hash recheck **PASS**. Tested **SOURCE snapshot
  `85dd3040d95fce802d362e2167fd0ee5073dbeb2c87bf8c7beee7579a8854ae5`**,
  **301 paths / 13,554,595 bytes**: **not a Git commit or later receipt-prose
  attestation**. Helper child cleaned; owned parent
  `~/.cache/agent-test-runs/f3e1-consumer-parent.wWxy9H` removed by successful
  `rmdir` trap; no owned artifacts retained.
- **Guarded cleanup PASS**: main's preflight clear, **zero blockers / protected
  count 0 / no protected samples**; normal `debug`/`tmp` top-level only, no user
  deliverables, shared scratch parent empty at inspection. Actual apply status
  **`cleaned`**, Cargo return code **0**, target **absent**. Removed **1,475,084,288
  estimated allocated bytes (~1.37 GiB)**, not an exact APFS free-space delta.
  Follow-up helper **`already_clean`** and Git diff whitespace check **PASS**;
  **no Cargo after cleanup**. Protected JS `.ideomancer/` artifacts, global caches,
  toolchains and other projects untouched; no owned artifacts retained.
- **All bounded IMPLEMENTATION + DELIVERY gates PASS**; no historical D7 consumer/
  cache PASS inherited. **Docs frozen for main's final read-only source/vendor/Git/
  helper checks, without rebuilding.** Actual HEAD still `d33a541`; current D7 + E1
  remain unstaged/uncommitted on the dirty D7 baseline, not clean or committed.
  Historical D7 receipts remain unchanged, not rebased. No broader public/default/
  production approval. This eight-file
  docs-only editor runs **no commands/scripts/tests/builds/Cargo/cleanup/Git writes**.

##### Related files

- `src/analysis/python_ruff/{source,codecs312,byte_facts,facts}.rs`
- `src/analysis/python_ruff/{source_initialization_tests,byte_utf8_initialization_tests}.rs`
- `src/analysis/python_parity/ruff_byte_utf8_initialization_batch.rs`
- D1/D2/D7 controls in `byte_type_{comment,ignore}_failure_tests.rs` and their
  original-byte parity batches; [central obligation map](python-native-replacement-feasibility.md#central-obligation-map)

#### F3d7 comment-sequence type-ignore certificate

**Historical completed, uncommitted D7 checkpoint:** the following clean-tree,
policy, cache and delivery receipts describe D7 only. E1 starts from dirty D7 at
the same actual HEAD `d33a541`, not a D7 commit. Preserve source/history/receipts,
hashes and WORKTREE inputs without rebasing; D7 PASS does not validate E1.

##### Overview

A meaningful compositional proof over a closed whole-module comment sequence,
not a generic precedence scheduler or a succession of isolated bad-tag cases.
Git-observed HEAD **`d33a541`** (`f3 d6`) contains complete D6; initial tree clean,
new D7 **unstaged/uncommitted**. Private policy is **`python-ruff-private-byte-facts-19`**.
Normal facts-7/frontend-5, production static-8 / selected Python >=3.12 helper,
public API/schema, evidence, default and versions remain unchanged. No vendor,
parser, limits, source-API, scripts, data, helper or manifest changes; schema **13**,
no patch 14. The only new source path is the sequence oracle: main registered
**298 (+1)** paths, source checker **PASS**. Final bounded **IMPLEMENTATION + DELIVERY
PASS**, including fresh consumer/guarded cleanup with snapshot limits below.
Docs frozen for main's final read-only source/vendor/Git/helper checks, without rebuilding.

##### API / Interfaces

Separate existing-style entry point in `byte_type_ignore_failure.rs`:

```rust,ignore
pub(super) fn inspect_comment_sequence(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error>
```

`MALFORMED_COMMENT_SEQUENCE_IGNORE` is exactly
`"malformed UTF-8 comment-sequence type-ignore tag"`. The existing owner-only
`Proof` converts to `UnicodeDecodeError` at helper line **0**; no source/tag escapes.
`None` means this inspector declines, not a global admission/failure guarantee.
Singleton/D3/D4 runtime predicates and authorities remain unchanged. The new
`byte_facts` hook runs **after singleton and before D3**, using existing sticky
error mapping and a final cancellation check before publishing the certificate.

##### Data Flow

1. Require **OriginalBytes**, **3..=128 retained tokens**, first token `Comment`
   (ENDMARKER is not retained), and **2..=64 comment-only physical lines**.
   Each line is `SP/TAB* Comment` followed by a real `NonLogicalNewline` with
   exact **LF/CR/CRLF** bytes; only the last comment may end directly at **EOF**.
2. Check ordered ranges and full original-byte coverage independently of token
   ownership. No blank lines, whitespace-only tail, NUL, BOM, code or joins.
   Prefix formfeed is excluded; formfeed inside an ignore tag is allowed.
3. Classify **every comment** with shared `raw_comment_payload`. Ordinary comments
   must be ASCII with neither `:` nor `=` anywhere after `#`. Otherwise require
   TYPE_IGNORE: tag empty or strict-valid UTF-8 is allowed, but a nonempty tag's
   first byte must be ASCII non-alphanumeric. Ban **both `:` and `=` anywhere in
   every tag**, not merely before/after a selected malformed segment.
4. Require at least one strict-invalid UTF-8 tag. Validate the **whole module**,
   including every later tag/comment, before certifying. A later actual
   TYPE_COMMENT or cookie-capable comment invalidates the proof even after a bad tag.
5. CPython **3.12.11** source proof: comment-only lines set `blankline` before
   indentation/alternate-column checks, even with mixed SP/TAB. Restrictions on
   **all comments**, not OriginalBytes alone, exclude eligible first-two-line cookies:
   the fixed ASCII type prefix's colon precedes any possible `coding`, and tags
   and ordinary comments cannot supply a subsequent cookie delimiter.
6. `_PyPegen_fill_token` buffers/filters TYPE_IGNOREs in source order. Ordinary
   comments and valid tags cause no competing grammar failure; empty-body file
   grammar reaches ENDMARKER. `_PyPegen_make_module` strictly decodes stored tags
   in order through `_PyPegen_new_type_comment`, failing at the **first bad tag**.
   Normalized/appended ASCII newlines cannot repair malformed UTF-8. The
   non-SyntaxError survives the second-pass gate; UDE has no `lineno`, hence **0**,
   and the helper runs **no visitor**.
7. Native result retains the same original-byte hash and module baseline only:
   zero semantic callbacks, nodes, edges, compatibility work, ignores, diagnostics
   and raw replay. Parser statistics remain **one parse**, `Parsed` in
   `OriginalBytes`, Ruff accepted; parser acceptance is not compatibility admission.

##### Edge Cases

- **64 lines is a private proof-domain cap**, not Python semantics or a parser limit.
  No source repair, AST walk, reparse, payload copy/allocation, cache or refund.
- Precharge `bytes.len() + size_of::<Proof>()` before linear byte scans. Poll per
  token and each **256-byte** chunk, and finally before conversion/publication.
  Validate all tags, never short-circuit after finding the required malformed one.
- Safe strict UTF-8 validation is precharged but linear and uninterruptible, bounded
  by **2 MiB**, not a hard deadline or live-RSS guarantee. Cancellation and resource
  failures remain sticky and cumulative across inspectors.
- Some small comment-prefixed files now pay this charge **before declining**.
  Private resource/callback timing is therefore not identical to D6, although old
  singleton/D3/D4 predicates and runtime behavior are unchanged.
- Outside vectors are regression witnesses, **not a requirements inventory** or
  proof of arbitrary mixed grammar, cookies or exception precedence. See the
  [obligation map](python-native-replacement-feasibility.md#central-obligation-map).

##### Example usage

Private bytes `b" \t# ordinary\r\n\t# type: ignore_\xff\n# end"` certify UDE@0
after whole-module validation, not when the bad tag is first encountered.
Appending `b"\n# type: int"` or a cookie-capable comment makes this proof decline;
that alone does not determine the global parser/admission result.

##### Validation ledger — final bounded IMPLEMENTATION + DELIVERY PASS, main-reported

- **Actual first focused run: 39 PASS / 2 FAIL**. Negative controls unwrapped an
  accepted owner despite correct parser rejection of malformed grammar/interior
  BOM. Fixed only the negative helper: accept **only** nonempty SyntaxRejected
  diagnostics with parse count 1, or accepted owner with inspector `None`; always
  assert globally uncertified. Positive helper remains strict; **no runtime fix**.
- **Second focus: all 41 PASS = 29 old + 12 new, 91.64 s**.
- New sequence oracle initial **PASS, 57.99 s**: **84 matrix = 7 bad spellings ×
  4 tails × 3 positions**, plus **16 outside / 16 positive**. Main **then** pinned
  outside categories: local **6 NotParsedDecoder**, **8 NotParsedNul**, other
  **14 ParsedUnsupported**, and changed **12 of 84** matrix inputs at bad-index
  **6** to include **64 lines**. The initial PASS predates those revisions;
  **final explicit gate now verifies all 84 revised cases and exact outside pins,
  plus 16 positives PASS**, including all 12 at 64 lines.
- Existing standalone oracle initial **PASS, 108.74 s**, and final gate **PASS**:
  **168 matrix + 1 D5 legacy +
  2 D7 cross-legacy [3,13] + 11 globally uncertified (9 parsed / 2 syntax,
  local [10,11]) + 34 positive**. Old vector bytes/order retained; singleton
  inspector directly returns `None` for [3,13], with strong UDE@0/new-reason and
  static-helper `certified=true` assertions. New 84-case matrix avoids exact
  legacy [3,13] bytes; old 168-case matrix was **not expanded**.
- All five matrices/pins/cross-controls **verified PASS**:
  **616 = 140 D1 + 168 D2/D5 + 140 D3 + 84 D4 + 84 D7**, **not 618**.
  All **72 outside = 66 globally uncertified + 3 own-authority
  promoted legacy (D1[5], D3[1], D5[1]) + 3 cross-authority (D1[7] D3 overlap,
  D2[3]/[13] new D7) PASS**, not 72 uncertified. All old bytes/order retained;
  strong assertions preserved, not weakened.
- **364 normal / 607 byte = 591 + 16 positives PASS**, complete facts/IDs/
  diagnostics/raw unsorted replay. All five old byte groups **117 / 71 / 44 / 112 /
  20** retain exact resource/codec membership **`[]`**.
- Relevant Ruff **528 ordinary PASS / 33 ignored, 723.32 s**, run once;
  **18 adapter_api PASS (15.84 s) / 8 engine_api PASS (1.05 s)**.
  All **201 explicit PASS = 165 reference (220.63 s) + 3 native (1.14 s) +
  33 Ruff (409.50 s)**, including known-limit assertions, not all parity.
  **561 unique Ruff tests = 528 ordinary + 33 opt-ins** across commands.
- Product formatting check and all-target Clippy **`--no-deps -- -D warnings`
  PASS on first execution (26.36 s)**; not a first-try-all-validation claim.
  Source checker **298 paths PASS**, new sequence oracle only. Unchanged schema-13
  vendor checker **99 files / 67 Rust sources / 2,392,196 bytes PASS**: 65 pristine
  anchors, 14 modified / 51 unchanged upstream, two authored sources; no patch 14.
- Priority review of actual diff and pinned CPython source found **no P0–P3
  findings**; review executed no tests. All owned TMP scratch removed.
- **Fresh checkout consumer PASS**: **105 fresh-lock packages**, one
  **`native_typescript_public_api_offline` PASS**, five contained Ruff crates,
  `tree_sitter_language` **0.1.5**, source-hash recheck **PASS**. Tested **SOURCE snapshot
  `5e14b4a441c48a6191fbe13deab659d8a8163afa696a6f0910feae43ae31530d`**,
  **298 paths / 13,454,512 bytes**: **not a Git commit or later receipt-prose
  attestation**. Helper child cleaned; owned parent
  `~/.cache/agent-test-runs/f3d7-consumer-parent.WV07ww` removed by successful `rmdir`
  trap; no owned artifacts retained.
- **Guarded cleanup PASS**: preflight clear, **zero blockers / protected count 0 /
  no protected samples**; normal `debug`/`tmp` top-level only, no user deliverables,
  shared scratch parent empty at inspection. Apply status **`cleaned`**, Cargo return
  code **0**, target **absent**. Removed **1,473,134,592 estimated allocated bytes
  (~1.37 GiB)**, not an exact APFS free-space delta. Follow-up helper **`already_clean`**
  and Git diff whitespace check **PASS**; **no Cargo after cleanup**. Protected JS
  `.ideomancer/` artifacts, global caches/toolchains/other projects untouched;
  no owned artifacts retained.
- **All bounded IMPLEMENTATION + DELIVERY gates PASS**; no historical consumer/cache
  PASS inherited. D7 remains **unstaged/uncommitted** at Git-observed HEAD **`d33a541`**.
  **Docs frozen for main's final read-only source/vendor/Git/helper checks, without
  rebuilding**. No broader public/default/production approval.
- No full-project **1,122 library** claim. Unchanged historical **501 script /
  249 vendor-script** tests not rerun; no inherited fresh claims. This eight-file
  docs-only editor runs no commands/scripts/tests/builds/Cargo/cleanup/Git writes.
  No further family, scheduler/profile, public/version/production or cutover approval.

##### Related files

`src/analysis/python_ruff/{byte_type_ignore_failure,byte_type_ignore_failure_tests,
byte_facts,type_comments,source,failures}.rs`;
`src/analysis/python_parity/{ruff_byte_comment_sequence_batch,ruff_byte_type_ignore_batch}.rs`.

#### F3d6 single-sign assignment-comment witness

**Historical D6, now committed at Git-observed HEAD `d33a541` (`f3 d6`).**
Following receipts, HEAD/cache/authorization statements describe D6 only, not
current D7 validation. Preserve exact hashes and WORKTREE inputs without rebasing.

##### Overview

Direct extension of the shared structural witness to one optional unary sign,
not a general expression or numeric-value evaluator. Git-observed HEAD **`590faab`**
(`f3 d5`) contains complete D5; initial tree clean, current D6 **unstaged/uncommitted**.
Private byte policy and all its assertions advance to **`python-ruff-private-byte-facts-18`**.
Normal facts-7/frontend-5, production static-8 / selected Python >=3.12 helper,
public API/schema, evidence, default and versions remain unchanged.
Runtime changes are only the shared premise plus independent D1/D3 proof comments;
`byte_facts` dispatch is unchanged. No vendor/scripts/data/helper/manifests/limits/
source-API changes or new source paths: **297 paths**, schema **13**, no patch 14.

##### API / Interfaces

`prove_simple_assignment_comment(owner, domain, budget, check)` still returns
`Result<Option<SimpleAssignmentComment>, failures::Error>` with the same lifetimes.
Its private accepted-owner and comment-range fields/accessors are unchanged.
It supplies **structural evidence only**, never classification or failure authority.
D1 `byte_type_comment_failure::inspect` and D3
`byte_type_ignore_failure::inspect_attached_assignment` independently classify and
construct their private `Proof`; signatures, reason strings and UDE@0 conclusion
are unchanged. `None` continues existing admission, not a global outcome promise.

##### Data Flow

- Require `OriginalBytes` and exactly **five unsigned tokens**
  `Name Equal Int Comment Newline`, or **six signed tokens**
  `Name Equal (Plus|Minus) Int Comment Newline`; EOF is omitted from the recorder.
  A synthetic final Newline is allowed only with exact raw EOF coverage.
- Independently verify ordered raw ranges, literal single-byte `=` and optional
  single-byte sign matching its token kind. The ASCII identifier begins at byte
  zero; all gaps, including **sign-to-integer**, permit only SP/TAB.
  The unsigned operand has **1..=64 ASCII decimal digits**; a leading zero is
  allowed only when every digit is zero. The sign does not count toward 64.
- Cover one physical line of original bytes, with exact **EOF/LF/CR/CRLF** tail;
  no NUL, BOM, indentation, joins, extra lines, statements or tokens.
  Opaque comment bytes remain unchanged; formfeed is forbidden in gaps, not
  newly forbidden in the opaque comment.
- Precharge `bytes.len() + size_of::<SimpleAssignmentComment>()` before linear
  raw coverage; each consumer separately precharges `size_of::<Proof>()` before
  classification/validation. No payload allocation/copy or later charge refund.
  Poll each 256-byte raw/payload chunk and finally before publication; retain
  sticky cancellation and cumulative compatibility accounting.
- A D1 decline followed by D3 repeats the witness scan and charge cumulatively.
  Newly recognized signed shapes, whether eventually certified or declined, can
  pay charges previously avoided. **Identical resource/callback timing is not
  promised**. Safe strict UTF-8 validation is linear and uninterruptible, bounded
  by **2 MiB**, not a hard deadline or RSS guarantee.

##### Edge Cases

- No repeated signs, parentheses, powers, floats, bases, imaginary literals,
  underscores or general RHS expressions. Token shape alone never proves raw
  coverage. Contextual names remain recorded `Name`; no compiler-only checks added.
- **D1 actual TYPE_COMMENT:** shared classification must say `ignore=false`,
  and its payload must fail strict UTF-8. In pinned **CPython 3.12.11** ordinary
  expression `factor`, `+ factor` / `- factor` constructs UAdd/USub over a NUMBER
  Constant: at most 64 digits, below the **640-digit conversion threshold**.
  This is not pattern `signed_number`, a signed token or a computed numeric value.
  The RHS UnaryOp is constructed before `NEW_TYPE_COMMENT` strictly decodes via
  `_PyPegen_new_type_comment`; an **Assign need not already have been built**.
- **D3 attached TYPE_IGNORE:** separately require `ignore=true`, a complete tag
  immediately after `ignore` whose first byte is ASCII non-alphanumeric, and
  strict UTF-8 failure. `_PyPegen_fill_token` buffers/skips the ignore; the same
  ordinary factor/NUMBER construction makes a signed Assign **without an actual
  type comment**. It reaches ENDMARKER, then `_PyPegen_make_module` strictly decodes
  before TypeIgnore/Module construction. This is a distinct deferred-decode proof,
  not inherited D1 precedence.
- In both proofs the non-SyntaxError survives the second-pass gate;
  UnicodeDecodeError has no `lineno`, so the helper reports **0**, runs no visitor
  and retains only the original-byte-hashed module baseline. Certified native
  failures have zero semantic callbacks/counters/diagnostics/raw replay.
- Code (`Name`) at byte zero still makes the line cookie-ineligible, including
  target name `coding`; **`:`/`=` in attached TAG remain allowed**. D2/D5 standalone
  delimiter bans and D4 pass-attached authority/proof are unchanged.

##### Example usage

Private input `b"x=-\t1 # type: \xff\n"` uses D1; input
`b"coding=+ 00 # type: ignore:coding=ascii \xff\r\n"` uses D3.
Both certify UDE@0, not signed-value extraction. `x=--1`, `x=+(1)` and
`x=+01` are outside this witness; no particular global failure follows from that.

##### Validation ledger — final bounded implementation/delivery PASS, main-reported

- **Actual first focus: 97 ordinary PASS = 85 old + 12 new, 410.78 s**, six new
  functions per affected unit file; two older oracles ignored, not passes.
- Affected actual-comment / attached-ignore first oracles **PASS, 88.27 / 104.04 s**:
  **140 matrix = 84 old bytes/order preserved + 56 signed (2 signs × 7 malformed
  spellings × 4 tails)**; each **42 positives = 18 old + 24 signed** matched full
  facts/IDs/diagnostics/raw replay. Signed matrices exclude exact promoted legacy bytes.
- All legacy outside bytes/order retained. D1 local **5** is now D1-certified;
  local **7** stays known-D3 (direct D1 `None`). Remaining **12 globally uncertified =
  11 ParsedUnsupported + 1 SyntaxRejected**, syntax local **12**.
- D3 local **1** is now D3-certified. Remaining **13 uncertified =
  11 ParsedUnsupported + SyntaxRejected at 11 + NotParsedDecoder at 13**.
  Promoted legacy cases request `certified=true` from the static helper comparison.
- Existing D2/D5 and D4 oracles unchanged except policy-18 assertions. Final gate
  verified all four matrices/cross-pins: **532 matrix PASS = 140 D1 + 168 D2/D5 + 140 D3 + 84 D4**;
  **56 outside = 52 globally uncertified + 3 same-authority promoted legacy cases
  (D1[5], D3[1], D5[1]) + 1 overlapping known-D3**, all **PASS**.
- **364 normal / 591 byte = 543 + 48 positives PASS**, complete facts/IDs/diagnostics/
  raw unsorted replay. All five old byte groups **117 / 71 / 44 / 112 / 20** retain
  exact codec/resource membership (`[]`).
- Relevant Ruff **516 ordinary PASS / 32 ignored, 703.72 s**, run once.
  **18 adapter_api PASS (15.83 s) / 8 engine_api PASS (1.01 s)**.
  Explicit **165 reference (221.34 s) + 3 native (1.19 s) + 32 Ruff (382.37 s) =
  all 200 PASS**, including known-limit assertions, not all parity.
  **548 unique Ruff tests = 516 ordinary + 32 opt-ins** across commands;
  **not the full-project 1,110 library suite**, which was **not run**.
- Product formatting check and all-target Clippy **`--no-deps -- -D warnings`
  PASS on first execution (27.31 s)**. Source checker **297 paths PASS**, no
  inventory change. Unchanged schema-13 vendor checker **99 files / 67 Rust sources /
  2,392,196 bytes PASS**: 65 pristine anchors, 14 modified / 51 unchanged upstream,
  two authored sources; no patch 14.
- Priority review of actual diff found **no P0–P3 findings**, including the
  source-proof premise; review executed no tests. Git diff whitespace check **PASS**.
  No implementation fixes needed after first focused PASS. All scratch runs removed.
  Unchanged **501 script / 249 vendor-script** suites not rerun; no fresh claims.
- **Fresh checkout consumer PASS**: **105 fresh-lock packages**, one
  **`native_typescript_public_api_offline` PASS**, five contained Ruff crates,
  `tree_sitter_language` **0.1.5**, source-hash recheck **PASS**. Tested **SOURCE snapshot
  `073dc7c5e9cc0de0c00a694903bdc0ef6b64674308a043fa3b9662ca27d10301`**,
  **297 paths / 13,379,784 bytes**: **not a Git commit or an attestation of later
  receipt prose**. Helper child cleaned; owned parent
  `~/.cache/agent-test-runs/f3d6-consumer-parent.8yhTvp` removed by successful `rmdir`
  trap; no owned artifacts retained.
- **Guarded cleanup PASS**: preflight clear, **zero blockers / protected count 0 /
  no protected samples**; normal `debug`/`tmp` top-level only, no user deliverables,
  shared scratch parent empty at inspection. Apply status **`cleaned`**, Cargo return
  code **0**, target **absent**. Removed **1,449,095,168 estimated allocated bytes
  (~1.35 GiB)**, not an exact APFS free-space delta. Follow-up helper **`already_clean`**
  and Git diff whitespace check **PASS**; **no Cargo after cleanup**. Protected JS
  `.ideomancer/` artifacts, global caches/toolchains/other projects untouched;
  no owned artifacts retained.
- **All bounded implementation/delivery gates PASS**; no historical consumer/cache
  PASS inherited. D6 remains **unstaged/uncommitted** at HEAD **`590faab`**.
  **Docs frozen for main's final read-only source/vendor/Git/helper checks, without
  rebuilding**. No new broader/public/default/production/version approval.
  This eight-file docs-only editor runs no commands/scripts/tests/builds/Cargo/
  cleanup/Git writes; no broader/public/production/version/cutover approval.

##### Related files

`src/analysis/python_ruff/{byte_type_comment_failure,byte_type_ignore_failure,
byte_type_comment_failure_tests,byte_type_attached_ignore_failure_tests,
byte_facts,type_comments,source,failures}.rs`;
`src/analysis/python_parity/{ruff_byte_type_comment_batch,ruff_byte_attached_ignore_batch}.rs`.

#### F3d5 standalone type-ignore leading SP/TAB prefix

**Historical D5, now committed at `590faab` (`f3 d5`).** Following receipts,
HEAD/cache/authorization statements describe D5 only, not current D6 validation.
Preserve all old receipts, hashes and WORKTREE inputs without rebasing.

##### Overview

Direct extension of existing standalone `inspect`, from `#` at byte zero to an
optional SP/TAB-only prefix. Git-observed HEAD **`411c448`** (`f3 d4`)
contains completed D4; initially clean, new D5 **unstaged/uncommitted**. Byte policy
`python-ruff-private-byte-facts-17` and all its assertions advance; normal facts-7 /
frontend-5, production static-8 / selected Python >=3.12 helper, public API/schema,
default, evidence and versions stay unchanged. No new source paths: **297 unchanged**.
Vendor/scripts/data/helper/manifests/limits/source API unchanged; schema 13, no patch 14.

##### API / Interfaces

Existing `byte_type_ignore_failure::inspect(owner, domain, budget, check)` still
returns `Result<Option<failures::Failure>, failures::Error>`. No new method, reason,
`Proof` or path. Reason remains `malformed UTF-8 standalone type-ignore tag`;
certificate remains **UnicodeDecodeError@0**. D1/D3/D4 inspectors, assignment witness
and byte-facts dispatch are unchanged; `None` continues existing admission.

##### Data Flow

Require `OriginalBytes`, checked **comment_start < comment_end <= bytes.len()**,
exact tokens **Comment [NonLogicalNewline]** and exact EOF/LF/CR/CRLF tail. Independent
raw-prefix coverage is inside the existing precharged, 256-byte-polled raw scan:
one physical comment only, no NUL/BOM/extra lines/code/tokens. Same cumulative
`bytes.len() + size_of::<Proof>()` precharge; no allocation, refund or weakening
of cancellation/final publication checks. Safe strict UTF-8 validation remains
bounded by **2 MiB**, linear and uninterruptible, **not a hard deadline**.
Removing the start-at-zero early gate means rejected non-SP/TAB-prefix near misses
(for example BOM) can now pay the conservative precharge before raw-coverage
rejection. This intentional bounded private accounting difference is not a limit
waiver; no refunds or exact old resource-callback timing are promised. Prior
byte-zero domains still pass.

##### Edge Cases

- Prefix permits only SP/TAB, **not formfeed**. Formfeed inside opaque TAG remains
  in the old standalone domain, unlike D4's whole-file formfeed ban.
- Shared classification must give `ignore=true`; complete TAG starts immediately
  after `ignore`, with ASCII non-alphanumeric first byte and strictly bad UTF-8.
  The ban on **any `:` or `=` anywhere in TAG remains essential**: leading SP/TAB
  does **not** block an encoding cookie. No trimming or cookie-policy expansion.
- Pinned **CPython 3.12.11** `Parser/tokenizer.c::tok_get_normal_mode` sets
  `blankline=1` at the comment before `!blankline` indentation-stack/alternate-column
  checks: even mixed SP/TAB creates neither INDENT nor TabError. Deferred TYPE_IGNORE
  buffering/skipping in `_PyPegen_fill_token` reaches ENDMARKER and
  `_PyPegen_make_module` strict TAG decode. UnicodeDecodeError lacks `lineno`, so
  helper line is 0; no visitor runs. New source-comment proof only; no CPython C copied.

##### Example usage

`source_bytes = b" \t# type: ignore[\xff]\r\n"` is private candidate input data:
D5 certifies UDE@0. A formfeed **before** `#`, or `:`/`=` anywhere in TAG, is outside
this certificate, not proof of any particular global rejection.

##### Validation ledger — final bounded implementation/delivery PASS, main-reported

- Actual first focus **85 ordinary PASS = 76 old + 9 new**; two older oracles ignored
  by that filter. Existing standalone oracle first **PASS**: **168 matrix negatives =
  84 old byte-zero inputs preserved byte-for-byte/in order + 84 new prefix inputs
  (7 bad spellings × 4 tails × 3 variants)**. **34 positives = 18 old + 16 new** matched
  complete facts/IDs/diagnostics/raw replay; no out-of-resource/out-of-codec cases.
- All **14** old outside bytes/order preserved. Local index **1**, `prefix indentation`,
  is now same-authority D5-certified: a **separate historical-control comparison**,
  not a 169th matrix case. New matrix explicitly excludes those exact legacy bytes.
  Remaining **13 globally uncertified = 11 ParsedUnsupported + 2 SyntaxRejected**;
  exact syntax pins **10/11 PASS**.
- Final broad gate verified all matrices/cross-pins: **420 matrix negatives PASS =
  84 D1 + 168 extended D2 +
  84 D3 + 84 D4**; **56 outside = 54 globally uncertified + 1 overlapping known-D3 +
  1 separate legacy D5-certified comparison**, all PASS. Standalone **168 matrix +
  1 legacy certified + 13 uncertified + 34 positives PASS**, not 169 matrix cases.
- **364 normal / 543 byte = 527 + 16 positives PASS**, complete facts/IDs/diagnostics/
  raw unsorted replay. Old five byte groups **117 / 71 / 44 / 112 / 20** preserve
  exact codec/resource membership (`[]`).
- Relevant Ruff **504 ordinary PASS / 32 ignored, 463.37 s**. Explicit **165 reference
  (230.57 s) + 3 native (1.28 s) + 32 Ruff (343.08 s) = all 200 PASS**, including
  known-limit assertions, not all parity. **536 unique Ruff tests = 504 ordinary +
  32 opt-ins** across commands, not the full-project **1,098** library suite,
  which was **not run** for this proportional tiny inspector slice.
- **18 adapter_api + 8 engine_api PASS**. Product formatting and all-target Clippy
  **`--no-deps -- -D warnings` PASS** on first execution (**28.34 s**).
- Source checker **297 paths PASS**, no inventory change. Unchanged schema-13 vendor
  checker **99 files / 67 Rust sources / 2,392,196 bytes PASS**: **65 pristine anchors,
  14 modified / 51 unchanged upstream, two authored sources**; no patch 14.
- Independent read-only priority review of the exact Git diff found **no material
  P0–P3 findings** and approved the source-proof premise; it did not run tests.
  No fixes needed after first focused PASS. Runtime change is only the existing
  standalone `inspect` predicate; policy assertions advance to 17, nine new unit
  functions, no new sources or dispatch changes.
- Unchanged **501 script / 249 vendor-script tests not rerun**; no fresh claims.
- **Fresh checkout consumer PASS**: **105 fresh-lock packages**, one
  **`native_typescript_public_api_offline` PASS**, five contained Ruff crates,
  `tree_sitter_language` **0.1.5**, source-hash recheck **PASS**. Tested **SOURCE snapshot
  `39dd50fd060598e35b25188cf38a6decdd54346ef752f14e2214dea8341482d8`**,
  **297 paths / 13,327,829 bytes**: **not a Git commit or an attestation of later
  receipt prose**. Helper child cleaned; owned parent
  `~/.cache/agent-test-runs/f3d5-consumer-parent.dZGzOF` removed by successful `rmdir`
  trap; no owned artifacts retained.
- **Guarded cleanup PASS**: preflight clear, **zero blockers / protected count 0 /
  no protected samples**; normal `debug`/`tmp` top-level only, no user deliverables,
  scratch parent empty at inspection. Apply status **`cleaned`**, Cargo return code
  **0**, target **absent**. Removed **1,459,531,776 estimated allocated bytes
  (~1.36 GiB)**, not an exact APFS free-space delta. Follow-up helper **`already_clean`**
  and Git whitespace check **PASS**; **no Cargo after cleanup**. Protected JS
  `.ideomancer/` artifacts, global caches/toolchains/other projects untouched;
  no owned artifacts retained.
- **All bounded implementation/delivery gates PASS**; no historical consumer/cache
  PASS inherited. D5 remains **unstaged/uncommitted** at HEAD **`411c448`**.
  **Docs frozen for main's final read-only source/vendor/Git/helper checks, without
  rebuilding**. No new broader/public/production approval. This editor runs no
  commands/scripts/tests/builds/Cargo/cleanup/Git writes.

##### Related files

`src/analysis/python_ruff/{byte_type_ignore_failure,byte_type_ignore_failure_tests,
byte_facts,type_comments,source,failures}.rs` and
`src/analysis/python_parity/ruff_byte_type_ignore_batch.rs`.

#### F3d4 closed pass attached type-ignore certificate

**Historical D4, now committed at `411c448` (`f3 d4`).** Following status/cache/
authorization statements and receipts describe D4 only, not D5. Preserve old
receipts, hashes and WORKTREE inputs without rebasing.

##### Overview

User “continue” authorizes only the next bounded attached-pass TYPE_IGNORE family.
Actual Git-observed HEAD **`bc59087`**, subject **`f3 complete`**, contains complete
committed D3; initial tree clean, new D4 **unstaged/uncommitted**. Byte policy is
`python-ruff-private-byte-facts-16`; normal facts-7/frontend-5 and production static-8
/ selected Python >=3.12 helper, public API/schema/evidence/default/versions stay
unchanged. No parser/vendor/source-API/numeric-limit changes: **schema 13 unchanged,
no fourteenth patch**. Full F3/G4 and public/production cutover remain open.

##### API / Interfaces

Independent private entry point in existing `byte_type_ignore_failure.rs`:

```rust
inspect_attached_pass(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error>
```

`MALFORMED_ATTACHED_PASS_IGNORE` is exactly **`malformed UTF-8 attached pass
type-ignore tag`**. No assignment-witness or D1/D2/D3 inspector change; only the
existing module-private owner-bound `Proof` and its fixed UDE@0 conclusion are
shared, not shape/cookie authority. No tag or accepted owner escapes.

##### Data Flow

Order: **generic guards -> D1 -> D2 -> D3 -> D4 -> malformed-payload fallback ->
semantics**. Charge `bytes.len() + size_of::<Proof>()` before linear work; poll
256-byte chunks and final control before conversion/publication. Safe strict UTF-8
validation is linear, uninterruptible and bounded by 2 MiB. Charges are cumulative,
without refunds or new source reservations; control is cooperative, not a hard
deadline/RSS guarantee. No payload copy, reparse, AST walk or source repair.

Certification maps InvalidSource/SourceSyntax to ParseFailure, UDE@0 and helper
line 0. Only the module baseline/original-byte hash remains: zero semantic
callbacks/nodes/edges, zero compatibility nodes/type-ignores, empty replay/semantic diagnostics.
Ruff syntax remains accepted, `Parsed { OriginalBytes, stats }`, one parse;
parser acceptance is not successful CPython Module/fact admission.

##### Edge Cases and pinned proof

- Require `OriginalBytes`, literal `pass` at raw **0..4**, a **nonempty SP/TAB-only
  gap**, then one comment. Exactly three retained tokens **Pass Comment Newline**;
  EOF omitted. Full raw coverage permits one physical line ending EOF/LF/CR/CRLF,
  with real or synthetic EOF logical newline. No NUL or formfeed **anywhere**, BOM,
  indentation, extra lines/tokens or semicolons.
- Shared classifier must return `ignore=true`. Complete TAG is checked
  `payload.start + 6 .. comment_end`, nonempty, first byte ASCII non-alphanumeric,
  and strictly invalid UTF-8. Do not trim or skip leading tag bytes. `:`/`=` and
  cookie lookalikes are allowed: code at byte zero blocks cookie recognition.
- Pinned **CPython 3.12.11** tokenizer normalizes LF/appends a synthetic EOF newline;
  `_PyPegen_fill_token` buffers/filters TYPE_IGNORE. `pass` is a `simple_stmt`
  alternative, **not `pass_stmt`**: parser-facing **pass NEWLINE ENDMARKER** reaches
  the file module action. `_PyPegen_make_module` / `_PyPegen_new_type_comment`
  strictly decode TAG before TypeIgnore/Module construction. Pass may already be
  allocated, but no visitor runs. UnicodeDecodeError has no `lineno`: helper 0.
  See the same pinned tokenizer/grammar/pegen/action-helper references in D3 below;
  no arbitrary competing-failure precedence or production-version narrowing.

##### Example usage

`source_bytes = b"pass # type: ignore[coding: latin-1 \xff]\r\n"` is data for the
private byte candidate path, not executable example code. Its attached cookie
lookalike is ineligible; D4 certifies UDE@0. Removing the required gap is outside
D4, not necessarily outside Ruff parsing; `None` continues existing admission.

##### Validation ledger — final bounded implementation/delivery PASS, main-reported

- First focus: **76 ordinary PASS (60 old + 16 new)**; two older oracles ignored
  by that filter, new oracle outside it. Final broad receipts follow.
- New oracle first PASS: **84 negatives = 7 malformed spellings × 4 tails × 3
  variants**, **14 globally uncertified outside controls**, and **16 complete
  facts/IDs/diagnostics/raw-replay positives**. D4 outside exact pins: indices
  **6/12 SyntaxRejected**, **8 NotParsedDecoder**, other **11 ParsedUnsupported**.
  These exact pins were verified after pinning, before final closeout.
- Old D2/D3 exact `pass # type:ignore[bad]` unit controls now explicitly recognize
  known D4; direct old inspectors still return `None`. Global strict helpers are
  not weakened. This new unit known-D4 control is **not an extra oracle case**.
  Old oracle matrices/exact pins unchanged. All **four × 84 = 336 matrix negatives
  PASS**, with **55 globally uncertified + one overlapping known-D3 among 56 outside
  controls** separately counted.
- Full Rust suite **1,089 passed / 206 ignored, 582.94 s**, run once after final
  test/exact-pin edits; **18 adapter_api + 8 engine_api PASS**. Main initially
  requested nonexistent `adapter_contract` after the successful full suite; Cargo
  rejected that target before integration execution. Corrected `adapter_api` and all
  subsequent gates passed: command bookkeeping, not a code/test failure; no full
  repeat needed, and not a claim that every command passed first try.
- Product formatting check and all-target Clippy **`--no-deps -- -D warnings` PASS**
  on their first actual lint execution. Explicit **165 reference + 3 native + 32
  Ruff = 200 PASS**, including known-limit assertions, **not all parity matches**.
- **364 normal / 527 byte positives PASS**, complete facts/IDs/diagnostics/raw
  unsorted replay. Byte total **511 + 16**; old five groups **117 / 71 / 44 / 112 /
  20** retain exact codec/resource membership (`[]`). Separately, **527 unique Ruff
  tests = 495 ordinary + 32 ignored opt-ins** across full suite/explicit gates;
  that coincidental 527 is **not the same unit** as byte-positive comparisons.
- Source checker **297 paths PASS**, including two new test paths. Unchanged vendor
  checker **99 files / 67 sources / 2,392,196 bytes PASS**: **65 pristine-source
  anchors, 14 modified / 51 unchanged upstream, two authored sources**.
- Independent priority review found **no material findings**; it ran no Git diff or
  commands. Source proof is separate. No implementation fixes were needed after
  first focused PASS. Generated-test `size_of` on `&&owner` was corrected before
  first compile, not a validation failure. Formfeed **anywhere, including TAG**, is
  excluded; its new unit case was present before the full suite.
- Scripts/data/helper/vendor runtime unchanged: **501 Python tests / 249 vendor-
  script tests were not rerun for D4**; prior D3 receipts remain historical only.
- **Fresh post-freeze checkout consumer PASS**: **105 fresh-lock packages**, one
  **`native_typescript_public_api_offline` PASS**, five contained Ruff crates,
  `tree_sitter_language` ABI **0.1.5**, source-hash recheck **PASS**. Tested source
  snapshot **`26059a2cc4df8d861ff407c6b7538e84a6065fff018378d3eafb2a04afe02b2c`**,
  **297 paths / 13,299,153 bytes**: a **source snapshot, not a Git commit or an
  attestation of later receipt prose**. Owned parent
  `~/.cache/agent-test-runs/f3d4-consumer-parent.9PkCZI` was removed after the helper
  cleaned its child and the `rmdir` trap succeeded; no owned artifacts retained.
- **Guarded cleanup PASS**: preflight clear, **zero blockers / protected count 0 /
  no protected samples**, normal `debug`/`tmp` top-level only, no deliverables;
  shared scratch parent empty at inspection. Apply returned **`cleaned`**, Cargo
  return code **0**, target **absent**. Removed **1,461,460,992 estimated allocated
  bytes (~1.36 GiB)**, not an exact APFS free-space delta. Follow-up helper
  **`already_clean`**, Git whitespace check **PASS**, **no Cargo after cleanup**.
  `.ideomancer/dev-artifacts/javascript-worker` stayed protected/unchanged;
  global caches/toolchains/other projects untouched. No owned artifacts retained.
- **All bounded implementation/delivery gates PASS**; no historical consumer/cache
  PASS inherited. D4 remains unstaged/uncommitted at HEAD `bc59087`. **Docs frozen
  for main's final read-only source/vendor/Git/helper checks, without rebuilding**.
  No broader/public/version/production approval. This eight-file docs editor runs
  no commands/scripts/tests/builds/Cargo/cleanup or Git writes.

##### Related files

- `src/analysis/python_ruff/{byte_type_ignore_failure,byte_facts,type_comments,source,failures}.rs`
- `src/analysis/python_ruff/byte_type_pass_ignore_failure_tests.rs`
- `src/analysis/python_parity/ruff_byte_pass_ignore_batch.rs`, `src/python_extract.py`
- [Workflow](development-workflow.md), [release boundary](releasing.md), [notices](third-party-notices.md)

#### F3d3 closed simple-assignment attached type-ignore certificate

**Historical D3 checkpoint, now committed at `bc59087`.** All “Current”, HEAD,
unstaged/uncommitted, authorization, PASS and absent-target statements below are
historical D3 receipts, not current D4 status. Preserve hashes and WORKTREE inputs.

##### Overview

**Current: all bounded private F3d3 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
User “continue” authorizes **TYPE_IGNORE attached to one closed simple assignment**,
using approved structural-premise sharing rather than a new parser or broader
certificate authority. F3d1 actual TYPE_COMMENT and F3d2 standalone TYPE_IGNORE
retain their own classification/cookie premises. No expanded RHS/whole-file
precedence, source-cookie API, numeric limits/profile/public/version migration
or full F3/G4 cutover is authorized.

Actual user-reported HEAD **`7a3d02a`**, commit subject **`f3 d3`**, contains
**completed F3d2 standalone-ignore work**, **not new F3d3 attached-ignore logic**.
Initial F3d3 tree **clean**; new F3d3 uncommitted/unstaged. Preserve exact historical
F3d2 receipts (then HEAD `3e3e638`/uncommitted), hashes and thirteenth WORKTREE input;
the later commit does not rebase history or attest later prose.

Private byte policy is **`python-ruff-private-byte-facts-15`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
wire/API, saved evidence, default and versions remain unchanged. No vendor,
scripts/data/parser/numeric-limit/source-API changes; **schema 13 unchanged, no
fourteenth patch**. Receipts are main-reported, not gates executed by this editor.
This eight-file **docs-only slice**, not the implementation as a whole, runs no
commands/scripts/Cargo/tests/builds/cleanup or Git writes.

##### Architecture and API / Interfaces

Only **structural evidence** is shared in existing `byte_type_comment_failure.rs`:

```rust
prove_simple_assignment_comment<'owner, 'src, 'check>(
    owner: &'owner AcceptedByteModule<'src, 'check>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<SimpleAssignmentComment<'owner, 'src, 'check>>, failures::Error>
```

`SimpleAssignmentComment` has private accepted-owner/comment-range fields and only
`owner()` / `comment_range()` readers. It proves **no ignore classification,
malformed payload or Failure conversion**. Immutable bytes/ranges remain tied to
one accepted owner. It is a structural predicate, not a Python parser or AST walk.

F3d1 `inspect` consumes that witness, then requires **actual comment (`ignore=false`)
and malformed full payload**, charging its own private Proof before classification.
Its semantic authority/reason stays `MALFORMED_ATTACHED_ASSIGNMENT` / UDE@0.
F3d2 standalone `inspect` remains unchanged, including its colon/equal prohibition.

New entry point, appended to **existing `byte_type_ignore_failure.rs`**:

```rust
inspect_attached_assignment(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error>
```

No third runtime certifier file: both ignore entry points use the same module-
private owner-bound Proof for deferred make_module decoding, with **separate shape/
cookie premises**. New static reason **`malformed UTF-8 attached assignment type-ignore
tag`** (`MALFORMED_ATTACHED_ASSIGNMENT_IGNORE`); only UnicodeDecodeError at helper
line 0, not decoder reason/offsets. No arbitrary caller cookie-mode flag.

##### Closed shape, no-cookie proof and Edge Cases

- **OriginalBytes** and exactly five retained **Name Equal Int Comment Newline**
  tokens; EOF omitted. Name at raw byte 0, ASCII `[A-Za-z_][A-Za-z0-9_]*`, including
  accepted recorded soft `match`/`case`/`type`, `__debug__` and `coding`. Hard-keyword
  exclusion follows diagnostic-free acceptance, not a copied keyword parser;
  `__debug__` remains AST-only, not a compiler-semantic check.
- Integer is **1..64 ASCII decimal digits**, leading zero only when all zeros;
  no underscores, signs, bases/floats. SP/TAB-only gaps; one unindented physical
  line with exact EOF/LF/CR/CRLF tail. Real or zero-width synthetic logical Newline
  covers the tail. Full coverage excludes BOM/NUL/extra tokens/statements/lines,
  joins, operators and non-ASCII before the comment. No AST access or reparse.
- Shared raw classifier must give **IGNORE=true**. Tag is exactly checked
  `payload.start + 6 .. comment_end`, nonempty, first byte ASCII non-alphanumeric
  (underscore allowed), complete tag strictly invalid UTF-8. No bracket closing
  requirement or tag/type-expression parser; no skipping leading tag bytes.
- **Unlike F3d2, `:`/`=` and `coding: latin-1` / `coding=ascii` inside the attached
  tag are allowed.** Code at byte 0 makes CPython `get_coding_spec` return success
  with **NULL encoding spec before searching the comment**. A target named
  `coding` is still code. This is not a new source-cookie scanner/API or a mode
  that weakens standalone F3d2's cookie-impossible predicate.
- Calls, unary/parenthesized/annotated/chained/semicolon RHS forms, larger integers,
  extra lines, indentation/BOM and eligible header cookies stay outside D3.
  `None` continues existing admission and can accept valid decoded-cookie inputs;
  it is not a blanket UnsupportedSyntax claim. Generic failure guards still strip
  certificates outside dedicated authorities; no general negative precedence.

##### Data Flow and metering

Order is **generic accepted-byte guards -> D1 -> D2 -> D3 -> unchanged malformed-
payload fallback -> staging/semantic consumer**. The structural witness charges
source length + its size **before full raw scans**; each D1/D3 consumer separately
charges its own Proof size **before classifier/payload/tag scanning**. Repeated
D1->D3 shape scans/charges are intentionally **cumulative, no refunds**: old
cancellation/resource-boundary timing is **not identical**. Poll 256-byte chunks
and final control before certificate construction and caller `file.failure`
publication. Safe UTF-8 validation is uninterruptible, <=2 MiB: no hard deadline/RSS
claim, payload copy/tag retention, source repair or AST preflight. D1 budget tests
now account for **two charges**, not a bypass or raised limit.

Existing root **InvalidSource / SourceSyntax** maps to candidate **ParseFailure /
Some(UnicodeDecodeError@0), failure_line Some(0)**, new static reason. Only module
baseline/original hash remains; nodes/edges/compatibility/type-ignores and semantic
diagnostics/raw replay are zero/empty, zero validated callbacks. Ruff remains
**AcceptedByRuff**, `ByteOutcome::Parsed { OriginalBytes, stats }`, **one parse**:
parser acceptance is not successful CPython Module/fact admission. Worst-case
report reservation already covers UDE; source reservations remain cumulative.
Rollback/cancellation clears certificates/output but preserves earlier good-sibling
statistics. No new public parse_failure emission.

##### Deferred-decode proof and pinned references

Main reports independent source proof and architecture/core semantic **PASS** for
the closed predicate. In CPython **v3.12.11**, get_coding_spec's code-before-`#`
path rules out source cookies; tokenizer TYPE_IGNORE on this **nonblank attached
line excludes the newline** (D2 standalone buffering may include ASCII LF).
`_PyPegen_fill_token` buffers/filters the ignore. Parser-facing stream is
Name Equal NUMBER NEWLINE ENDMARKER, producing an ordinary Assign with **absent
TYPE_COMMENT tc**. Assign may already be allocated, but only after ENDMARKER does
`_PyPegen_make_module` strictly decode the buffered tag through
`_PyPegen_new_type_comment`, **before TypeIgnore/Module construction**. A non-
SyntaxError PyErr is preserved before a second-pass retry; there is **no successful
Module/Visitor**. UnicodeDecodeError has no lineno, so the helper reports 0 and
rolls back to module baseline. No eager initialize_token or arbitrary-precedence claim.

Read-only pinned references, not copied runtime C/license expansion:

- [Parser/tokenizer.c](https://github.com/python/cpython/blob/v3.12.11/Parser/tokenizer.c): get_coding_spec early code exit and attached TYPE_IGNORE tag boundaries.
- [Grammar/python.gram](https://github.com/python/cpython/blob/v3.12.11/Grammar/python.gram): assignment, simple_stmts and file completion.
- [Parser/pegen.c](https://github.com/python/cpython/blob/v3.12.11/Parser/pegen.c), [pegen.h](https://github.com/python/cpython/blob/v3.12.11/Parser/pegen.h), [parser.c](https://github.com/python/cpython/blob/v3.12.11/Parser/parser.c): buffering/filtering, actions and preserved exception/retry gate.
- [Parser/action_helpers.c](https://github.com/python/cpython/blob/v3.12.11/Parser/action_helpers.c): make_module/new_type_comment strict decode before TypeIgnore/Module.
- [Include/internal/pycore_long.h](https://github.com/python/cpython/blob/v3.12.11/Include/internal/pycore_long.h): minimum nonzero digit limit 640, above the predicate's 64; local `src/python_extract.py` supplies rollback/line-0 formatting.

Only exact exception class/helper line are certified. Trusted 3.12.11 / Unicode 15
oracle pins do not narrow production Python >=3.12.

##### Example usage

```python
source_bytes = b"coding=1 # type: ignore[coding: latin-1 \xff]\n"
```

The leading assignment makes its attached cookie lookalike ineligible; D3 may
certify UDE@0. The same malformed tag on a **standalone** first-line comment may
select a codec instead and must follow D2/source rules, not D3. Inputs are data,
not execution instructions. General attached expressions are not included.

##### Registration, focused evidence and cross-family accounting

New **ordinary-test and oracle** paths only: source inventory **295 verified**
(+`byte_type_attached_ignore_failure_tests.rs`, `ruff_byte_attached_ignore_batch.rs`),
in the fresh checker. The two modified runtime certifier files are already
fingerprinted; new children/policy assertions use byte-facts-15. No vendor layer:
schema **13**, **99 files / 98 records / 67 Rust sources / 2,392,196 bytes** and old
maps/pristine/F2/WORKTREE inputs unchanged. Fresh **501-test Python preservation,
249 vendor tests and schema-13 checker PASS**, not inherited D2 PASS.

**First focused execution: 60 ordinary PASS** (20 D1 + 20 D2 + 20 new D3), **two
older oracles ignored by the filter**; new oracle child is not selected by that
`byte_type_` filter. No fixes were needed for that first focus; later mechanical
lint fixes are recorded below. New named ignored oracle's **first
execution PASS**: **84 verified D3 UDE@0 negative-certificate comparisons** against
actual helper records/module-ID baselines/original hashes/zero callbacks, **14
globally uncertified outside controls** (12 ParsedUnsupported, one SyntaxRejected
at outside-local **11**, one NotParsedDecoder at **13**), **18 accepted positives**
with complete facts/IDs/diagnostics/raw replay. Helper observed indentation error
line 1 for index 11 and SyntaxError@0 for ASCII-cookie index 13. Main then pinned
those exact categories; **the final explicit gate now verified the pin PASS**.

Retained inputs are not deleted/replaced. D1 direct inspection still returns None
for attached ignore, but D1's historical outside-local **7** now globally receives
the **known-other-family D3** certificate/reason. Its 14 outside-*family* controls
split **13 globally uncertified (12 ParsedUnsupported + one Rejected at 12)** and
**one known D3 at 7**. This cross-check is **not** another D1 certificate or an extra
unique D3 matrix case. Four old D1 unit controls now assert direct-D1 None/global-D3
certificate; actual `ignore\xff`/`ignoreZ\xff` D1 reason stays unchanged.
D2 standalone inspect is entirely unchanged; one old attached-Int unit control is
known-other-D3 with direct-D2 None, other strict uncertified helpers unchanged.
All 14 D2 oracle outside controls stay globally uncertified: indices 10/11 rejected,
other 12 Unsupported. Older oracles after these cross-family changes **now passed
the final full explicit gate**, including direct-family None/global-known-D3
assertions and zero-callback/module-only output. These are fresh preservation
receipts, not inherited prior PASS.

##### Final bounded implementation and delivery receipts

| Gate | Current main-reported status |
| --- | --- |
| Source/architecture proof | Independent read-only and core semantic PASS, closed premises only |
| Focused ordinary controls | **60 PASS first execution**, 20 per family; two older oracles ignored, new oracle outside filter |
| Post-lint ordinary regression | **All 60 PASS** after the two mechanical lint fixes; two older oracles ignored by this filter, all explicit oracles run separately afterward |
| New D3 oracle | **84 verified negatives / 14 globally uncertified outside / 18 positives PASS first execution and final explicit gate** |
| New exact pin / retained old oracles | **Final explicit PASS**: D3 outside 11 SyntaxRejected / 13 NotParsedDecoder, other 12 ParsedUnsupported; D1 known-D3 cross-check and D2 preservation verified after updates |
| Normal / byte positives | **364 normal + 511 byte complete positives PASS**, separately counted, complete facts/IDs/diagnostics/raw unsorted replay |
| Negative/outside totals | **252 verified negative-certificate matrix comparisons PASS = 84 × three**, not 253; **42 outside-family controls = 41 globally uncertified + one overlapping known-D3 control**, not 42 globally uncertified/non-parity |
| Broad Rust / API | **1073 library PASS / 205 ignored** (558.64 s), full suite once including new 20 and retained 40; **18 adapter + 8 engine PASS**. Full library not repeated after the mechanical lint fixes below |
| Ruff / explicit gates | **510 unique Ruff PASS = 479 ordinary + 31 opt-ins** across commands; **165 reference + 3 native + 31 Ruff = 199 explicit PASS**, including known-limit assertions, **not 199 parity matches** |
| Python discovery / isolation | Fresh **501 discovered: 488 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 501 unique tests**, not 501 discovery-lane passes |
| Unchanged vendor / source | Fresh schema-13 checker **99 files / 98 records / 67 Rust sources / 2,392,196 bytes PASS**; **249 existing vendor tests PASS**, no skips; source **295 paths PASS** |
| Product fmt / all-target Clippy | Final product fmt **CHECK PASS** and all-target Clippy **`--no-deps -- -D warnings` PASS** after two mechanical fixes, **not first-try Clippy/all validation** |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, licenses; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships** |
| Fresh post-freeze consumer / snapshot | **PASS**: offline fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5**, source-hash rechecks; tested snapshot and limits below |
| Guarded cleanup / follow-up | **PASS**: apply-time **1,444,118,528 estimated allocated bytes (~1.34 GiB)** removed, status **cleaned**, Cargo return code **0**; target absent, follow-up **`already_clean`**, no Cargo afterward |

Final lane accounting (matrix/control counts do not assert distinct source bytes):

| Lane | Actual verified result |
| --- | --- |
| Normal complete positives | **364 matched**; groups 117 / 71 / 44 / 112 / 20 |
| Retained/new byte positives | **511 matched = 493 prior + 18 D3** = 364 old byte groups + 93 original-byte witnesses + 18 D1 + 18 D2 + 18 D3 accepted controls |
| Three primary negative matrices | **252 verified UnicodeDecodeError@0 certificate comparisons = 84 D1 + 84 D2 + 84 D3**, separate closed semantic domains/class-line claims |
| D1 historical 14 outside-family controls | **13 globally uncertified** (12 ParsedUnsupported, one SyntaxRejected at local 12) + **one known-other-D3 certificate at local 7**; direct D1 None, global new D3 reason/module-only/zero callbacks |
| D2 outside-family controls | **14 globally uncertified**: 12 ParsedUnsupported, two SyntaxRejected at local 10/11 |
| D3 outside-family controls | **14 globally uncertified**: 12 ParsedUnsupported, SyntaxRejected at local 11, NotParsedDecoder at local 13 |
| Combined outside-family controls | **42 = 41 globally uncertified matrix controls + one overlapping verified known-D3 cross-control**; do not call all 42 globally uncertified/non-parity |

The known-cross certificate is **not** an extra D1 certificate, a 253rd primary
negative comparison or an additional unique D3 matrix case. Retained inputs were
not deleted/replaced. All five old byte-positive groups matched all **364** with
exact codec/resource indices **[]**; finite corpus only, not universal resource
equivalence/full G4. Attached TAG `coding:latin1` / `coding=ascii` cases matched
under OriginalBytes because code before `#` makes cookies ineligible, not because
of a new source-cookie API. No third runtime certifier file; two existing runtime
files are already fingerprinted, with only two new test/oracle source paths.

**Run-accounting:** initial Clippy failed on D3 core `nonminimal_bool` and an
adapted D1 test's reference-to-reference `size_of_val`. Main used a **semantically
equivalent guarded conjunction inside negation**, preserving **short-circuit bounds
checks before byte slicing**, and `size_of::<&AcceptedByteModule>()` in the test.
No certificate-predicate/authority expansion, limit change or proof-domain change.
Afterward all **60 certificate unit regressions**, **all explicit gates**, final
fmt and all-target Clippy passed. Full library was **not repeated** after these
mechanical fixes; focused/full-explicit reruns were proportional. Do not claim
first-try Clippy or first-try all-validation success. Shared witness/repeated-scan
metering changes remain intentional as documented above. All owned scratch was
safely cleaned, with parents empty at cleanup and no retained owned artifacts; repository guarded-cache
cleanup also completed as recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
`check_checkout_consumer.py` passed with a fresh **105-package** consumer lock,
**one `native_typescript_public_api_offline` test**, five contained Ruff crates,
`tree_sitter_language` ABI **0.1.5** and source-hash rechecks.

| Tested source snapshot field | Value |
| --- | --- |
| SHA-256 | `a6ddf87b32db053a677cf09518ca4da87261cf52a61e7948f28272d33a211961` |
| Paths | **295** |
| Bytes | **13,235,197** |
| Identity kind | **`source_snapshot_not_git_commit`** |

The consumer attests **that tested snapshot, not a Git commit or this later receipt
prose's bytes**. Do not label a changed final source hash consumer-tested. Owned
child groups were stopped and verified; the helper removed its run and the successful
parent `rmdir` trap removed `~/.cache/agent-test-runs/f3d3-consumer-parent.lpcAJW`.
The owned run parent was removed; no owned artifacts were retained. The shared
scratch parent was empty at cleanup, but final read-only inspection found unrelated
sessions' run directories there. Those directories are outside this feature's
ownership and were left untouched.

**Main-reported guarded cleanup receipt: PASS.** Dry-run/preflight found **zero
blockers / protected_count 0 / no protected samples**, reviewed normal `debug`/`tmp`
top-level entries only and an empty scratch parent, with no user outputs.
Guarded `--apply` returned **status cleaned / Cargo return code 0**, removing
**1,444,118,528 estimated allocated bytes (~1.34 GiB)**. This is the **apply-time
allocation estimate**, not the earlier, different dry-run estimate or an exact
APFS free-space delta. Target absent; follow-up **`already_clean`**. Main's
`git diff --check` also passed. **No Cargo commands ran after guarded cleanup**,
including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was untouched; global caches were
untouched, and toolchains, installed outputs and other projects stayed outside
scope. No owned debug/test artifacts remain. These are fresh F3d3 delivery receipts,
not inherited F3d2 PASS.

All bounded private F3d3 implementation/delivery gates pass for this **closed
attached-ignore family**, not broader precedence/resource equivalence, full F3/G4,
public/version/default/production cutover or source-cookie API approval. Exact
accounting remains **252 primary negative-matrix comparisons**, **42 outside-family
controls (41 globally uncertified + one overlapping known-D3)**, **511 byte positives**
and **364 normal positives**; no cross-control inflation. Test/lint corrections,
post-lint focused-versus-full rerun limits and historical WORKTREE inputs above
remain intact. No vendor/parser/limits/source-API changes or fourteenth patch.
**Docs frozen for main's final read-only Python/source, Git and helper checks,
without Cargo or rebuilding.** Only those read-only final checks remain; they are
not an implementation/delivery blocker. HEAD `7a3d02a`, subject `f3 d3`, actually
contains completed F3d2; new attached F3d3 remains **unstaged/uncommitted** after the
clean start. No further implementation/domains/name/operand/certificate/source-cookie
API/public/version work, narrowing or cutover authorized. This docs-only editor
runs no commands/gates/cleanup or Git writes.

##### Related files

- `src/analysis/python_ruff/byte_type_comment_failure.rs`: structural-only witness,
  D1's separate actual-payload authority; `byte_type_ignore_failure.rs`: unchanged
  standalone D2 and appended attached D3 with separate cookie premises.
- `src/analysis/python_ruff/{byte_facts,facts,failures,source,type_comments}.rs`:
  admission order/identity, generic stripping, unchanged preparation/classifier.
- `src/analysis/python_ruff/byte_type_attached_ignore_failure_tests.rs`, retained
  D1/D2 ordinary tests; `src/analysis/python_parity/ruff_byte_attached_ignore_batch.rs`:
  new helper matrix/pin/positives; retained `ruff_byte_{type_comment,type_ignore}_batch.rs`:
  cross-family controls; `src/python_extract.py`: helper exception/rollback.
- `docs/source-files.txt`, unchanged `vendor/ruff/provenance.json`: closure/integrity.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3d2 closed standalone type-ignore byte failure certificate

**Historical F3d2 handoff follows.** Complete standalone F3d2 is now user-committed
at `7a3d02a`, whose subject is **`f3 d3`**; the subject does not attest new attached
F3d3 logic. All prior HEAD `3e3e638`, uncommitted/initial-tree, policy, authorization,
validation and cache statements below describe that earlier handoff only. Preserve
exact receipts/hashes and old WORKTREE history; no inherited F3d3 delivery PASS.

##### Overview

**Current: all bounded private F3d2 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
User “continue” authorizes a **separate root-only standalone TYPE_IGNORE** negative
certificate: one comment-only physical line, strict malformed tag and an explicit
**cookie-impossibility** predicate. F3d1's attached TYPE_COMMENT certifier stays
separate and unchanged. No expanded tag-cookie/attached/whole-file precedence,
generic failure authority, public/default/version change or full G4 cutover.

User-reported HEAD **`3e3e638`** (`f3 d1`) contains complete user-committed F3d1.
Initial F3d2 tree **clean**; new F3d2 uncommitted/unstaged. Preserve exact historical
F3d1 receipts, old HEAD `ec4ae2c`/uncommitted handoff and thirteenth WORKTREE patch
history; the later commit does not rebase inputs or attest later prose bytes.

Private byte policy is **`python-ruff-private-byte-facts-14`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
API/wire schema, saved evidence, default and versions remain unchanged. No vendor,
scripts/data, parser/limits/profiles or public source-preparation API changes;
**schema 13 unchanged, no fourteenth patch**. Receipts are main-reported, not
gates run by this editor. This eight-file **docs-only slice**, not the whole
implementation, runs no commands/scripts/Cargo/tests/builds/cleanup or Git writes.

##### Architecture and API / Interfaces

New **`byte_type_ignore_failure.rs`** has the dedicated private interface:

```rust
inspect(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error>
```

The accepted owner binds raw bytes and exact recorded token ranges; local private
`Proof` borrows that owner, does not escape, and is consumed only after the final
control check. No AST access, payload copy or retained tag. `Some` means only
**UnicodeDecodeError at helper line 0**, static reason
**`malformed UTF-8 standalone type-ignore tag`** (`MALFORMED_STANDALONE_IGNORE`).
No decoder reason/offset claim. `None` continues the existing pipeline; outside
inputs can still **accept**, for example when a non-UTF-8 cookie decodes a valid
tag. It is not blanket UnsupportedSyntax.

##### Exact domain, cookie proof and Edge Cases

- Prepared **OriginalBytes**, exactly one comment beginning at **raw offset 0**.
  At EOF retained tokens are **[Comment]**, range `0..len`. With LF/CR/CRLF they
  are **[Comment, NonLogicalNewline]**, comment `0..C`, newline `C..len`, matching
  exactly that tail. No synthetic logical Newline or trivia skipping.
- No BOM, indentation, leading blank, code, extra comment/line/newline, internal
  CR/LF or NUL. Full raw coverage is checked, not inferred from kinds alone.
- Shared unchanged raw classifier must yield **ignore=true** for
  `#` + SP/TAB + `type:` + SP/TAB + `ignore`. The **tag is exactly
  `payload.start + 6 .. comment_end`**: do not skip tag-leading spaces, underscore,
  `#` or `[`. It is nonempty, its first byte is **ASCII non-alphanumeric**
  (underscore allowed), and its complete byte string fails strict UTF-8.
- `ignore\xff` is actual TYPE_COMMENT (non-ASCII boundary), not TYPE_IGNORE;
  `ignore_\xff` is ignore-eligible. This preserves the existing classifier rather
  than expanding F3d1 authority.
- **Forbid ASCII `:` and `=` anywhere in the tag**, even when no actual cookie
  is present. The fixed ASCII prefix contains no `coding`; its earlier `type:`
  colon cannot complete a later `coding[:=]` cookie. Without either delimiter in
  the remaining tag, no eligible cookie is possible. **OriginalBytes alone does
  not prove no cookie**. Existing source preparation exposes no no-cookie history;
  this slice adds no scanner/refactor or source API to infer one.
- Cookie-bearing tags, attached ignores, extra lines and competing grammar remain
  uncertified by this family. Valid standalone ignores may yield only the module
  baseline for an empty Module but **do run semantics**: positive root nodes >0/type_ignores=1,
  unlike certified negatives with zero compatibility/semantic nodes and ignores.

##### Data Flow and control/resource bounds

One diagnostic-free byte parse yields the accepted owner. Order is **unchanged
generic accepted-byte guards (still strip all certificates) -> F3d1 -> F3d2 ->
unchanged malformed-payload fallback -> string staging/semantic consumer**.
F3d1's predicate, classifier and 84/14/18 test data are unchanged; only its oracle
identity assertion advances to byte policy 14. The two certifiers model distinct
CPython failure points and remain separate files/authorities.

`Some` yields existing root **InvalidSource / SourceSyntax** and maps to candidate
**ParseFailure / failure_line Some(0)**. Ruff stays **AcceptedByRuff** and
`ByteOutcome::Parsed { domain: OriginalBytes, stats }` retains **one parse invocation**:
parser acceptance is not fact admission. Certified file output is original-hash
module baseline only, zero nodes/edges/compatibility nodes/type ignores, empty
semantic diagnostics/raw replay and zero validated callbacks. No new public
`parse_failure` diagnostic; the oracle compares the private certificate message
to the actual helper failure record.

Precharge source length + local proof size before linear scans; poll full raw/tag
coverage in **256-byte chunks**, with final checks before certificate construction
and caller publication. Safe UTF-8 validation is linear and **uninterruptible**,
bounded by **2 MiB**: no hard deadline/RSS guarantee. No allocation/tag retention,
refund or changed parser 256 bound. Final/PostDrop/final-sink rollback clears facts,
diagnostics, trace and certificates/status without erasing prior **good sibling
accounting/stats**. Cumulative source reservations never refund a later negative.

##### Deferred-decode proof and reference evidence

Main reports independent read-only source review/architecture signoff for the
closed predicate. Crucially, strict tag decoding is **not in initialize_token**:
`_PyPegen_fill_token` buffers/skips raw TYPE_IGNORE; after optional statements and
ENDMARKER, the file action calls `_PyPegen_make_module`, which calls
`_PyPegen_new_type_comment` for strict UTF-8 **before constructing TypeIgnore**.
Tokenizer CR/CRLF normalization/appended LF can leave ASCII LF in a buffered tag;
that cannot repair invalid UTF-8. A non-SyntaxError PyErr propagates before the
second parse pass. Stored ignore lineno **1** is not the UnicodeDecodeError's
attribute; the existing helper formats absent lineno as **0** and rolls back to
module baseline without a Visitor run.

Therefore a later grammar SyntaxError can prevent Module construction and **win**:
the oracle validates bad-ignore-then-grammar **SyntaxError at line 2** and
grammar-before-ignore **SyntaxError at line 1**. No eager-decode or general
negative-precedence claim. An initial research inquiry considered initialize_token;
the reference account was corrected **before code**, not a shipped code bug.

Pinned **CPython v3.12.11** references (read-only, no copied runtime C/license expansion):

- [Parser/pegen.c, buffering](https://github.com/python/cpython/blob/v3.12.11/Parser/pegen.c#L294): `_PyPegen_fill_token`; non-SyntaxError propagation before retry is also in this file.
- [Parser/action_helpers.c, module construction](https://github.com/python/cpython/blob/v3.12.11/Parser/action_helpers.c#L805): make_module/new_type_comment strict decode before TypeIgnore.
- [Grammar/python.gram, file rule](https://github.com/python/cpython/blob/v3.12.11/Grammar/python.gram#L86) and [Parser/tokenizer.c](https://github.com/python/cpython/blob/v3.12.11/Parser/tokenizer.c#L1914): completion, raw tags/newline handling.
- [Python/pythonrun.c](https://github.com/python/cpython/blob/v3.12.11/Python/pythonrun.c#L1865), [Lib/ast.py](https://github.com/python/cpython/blob/v3.12.11/Lib/ast.py#L33), [Objects/exceptions.c](https://github.com/python/cpython/blob/v3.12.11/Objects/exceptions.c#L2914): AST-only parse/exception context; local `src/python_extract.py` supplies helper rollback/line formatting.

Only exception class/helper line are certified, not decoder reason/offsets.
Exact trusted 3.12.11 / Unicode 15 oracle pins do not narrow production Python >=3.12.

##### Example usage

```python
source_bytes = b"# type: ignore[\xff]\r\n"
```

This standalone cookie-impossible malformed tag can certify UnicodeDecodeError@0.
`b"# type: ignore[tag: \xff]\n"` is outside even without an actual cookie;
`b"# type: ignore[coding: latin-1 \xff]\ncall()\n"` can decode/accept through the
unchanged source path. Neither is certified by F3d2. Examples are input data,
not execution instructions or new public APIs.

##### Registration, preservation and focused evidence

Runtime module, 20-test ordinary child, ignored oracle child and new runtime-file
fingerprint input are registered; policy/identity assertions use byte-facts-14.
F3d1 code/tests/data otherwise stay unchanged. Source inventory **293 verified**
(+certifier/unit/oracle files). No vendor layer:
schema **13**, **99 files / 98 records / 67 Rust sources / 2,392,196 bytes**, old
patch maps/65 pristine anchors/F2 and WORKTREE histories stay frozen. Existing
**249 vendor tests and 501 unique Python baseline freshly verified PASS**, not inherited PASS.

**20 new ordinary tests PASS** after two test-only corrections: mutable outcomes
binding for compile error **E0596**, and cancellation expectation that wrongly
required the earlier consumed good sibling's nodes to be zero (actual **11**).
Final assertions preserve that sibling's accounting equal to control while the
certified file's nodes/edges/compatibility/ignores stay zero; rollback clears
facts/diagnostics/trace/failure. No core/predicate correction. Initial combined
F3d1+F3d2 focus gave **39 passed / one failed / two ignored oracles**; final new
20 passed. Full broad verification now also passed all 20 new and all 20 retained
F3d1 ordinary tests; do not rewrite earlier corrections as first-try ordinary success.

**First F3d2 oracle execution PASS**: **84 new verified UnicodeDecodeError@0
negative-certificate comparisons**, **14 outside/non-parity** controls (12 Parsed/
Unsupported, two SyntaxRejected), and **18 accepted complete positive** facts/IDs/
diagnostics/raw replay comparisons. Includes valid empty/unbracketed tags,
malformed ordinary comments and valid decoded embedded-cookie cases. Main then
pinned exact outside categories: **indices 10/11 SyntaxRejected, all others
ParsedUnsupported**. This post-observation pin **now reran PASS in the full explicit
gate**. Keep the chronology: first successful execution preceded the pin; broad
verification establishes the later pinned source, not an assumed earlier rerun.

##### Final bounded implementation and delivery receipts

| Gate | Current main-reported status |
| --- | --- |
| New ordinary controls | **20 PASS** after two test-only corrections; no predicate/core fixes |
| New helper oracle | **84 verified negatives / 14 outside non-parity / 18 accepted positives PASS first execution and full gate**, exact helper records/baselines/original hashes/zero callbacks |
| New exact outside-category pin | **Full-gate PASS**: outside-local indices 10/11 SyntaxRejected; other 12 ParsedUnsupported, not parity matches |
| F3d1 retained family | Fresh full **84 verified negatives / 14 outside non-parity / 18 accepted positives PASS**; predicate/data unchanged, only policy-14 identity assertion |
| Normal / byte positive totals | **364 normal + 493 byte complete positives PASS**, separately counted, complete facts/IDs/diagnostics/raw unsorted replay; membership below |
| Negative/outside totals | **168 verified negative-certificate comparisons PASS = 84 F3d1 + 84 F3d2**; **28 outside non-parity controls = 14 + 14**, not positive/parity matches |
| Broad Rust / API | **1053 library PASS / 204 ignored** (500.50 s), full suite once including 20 new and 20 retained F3d1; **18 adapter + 8 engine PASS** |
| Ruff / explicit gates | **489 unique Ruff PASS = 459 ordinary + 30 opt-ins** across commands; **165 reference + 3 native + 30 Ruff = 198 explicit PASS**, including known-limit assertions, **not 198 parity matches** |
| Python discovery / isolation | Fresh **501 discovered: 488 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 501 unique tests**, not 501 discovery-lane passes |
| Unchanged vendor / source | Fresh schema-13 checker **99 files / 98 records / 67 Rust sources / 2,392,196 bytes PASS**; **249 existing vendor tests PASS**, no skips; source **293 paths PASS** |
| Product fmt / all-target Clippy | Product fmt **CHECK PASS**; all-target Clippy **`--no-deps -- -D warnings` PASS first try**, pre-existing vendor warnings visible |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, licenses; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships** |
| Fresh post-freeze consumer / snapshot | **PASS**: offline fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, ABI **0.1.5**, source-hash rechecks; tested snapshot and limits below |
| Guarded cleanup / follow-up | **PASS**: **1,437,564,928 estimated allocated bytes (~1.34 GiB)** removed; target absent, follow-up **`already_clean`**, no Cargo afterward |

Final lane accounting:

| Lane | Actual verified result |
| --- | --- |
| Normal complete positives | **364 matched**; groups 117 / 71 / 44 / 112 / 20 |
| Retained byte positives | **475 matched** = 364 old groups + 93 original-byte witnesses + 18 F3d1 accepted controls |
| New F3d2 accepted controls | **18 matched**, complete facts/IDs/diagnostics/raw replay |
| Total complete byte positives | **493 matched = 475 + 18** |
| F3d1 negative certificates | **84 verified UnicodeDecodeError@0 comparisons**; 14 outside controls: 13 ParsedUnsupported / one Rejected, exact outside-local rejection index 12 |
| F3d2 negative certificates | **84 verified UnicodeDecodeError@0 comparisons**; 14 outside controls: 12 ParsedUnsupported / two SyntaxRejected, exact outside-local indices 10/11 |
| Combined negative/outside counts | **168 verified negative-certificate comparisons**, separate families; **28 outside non-parity controls**, not positive/parity matches |

All five old byte-positive groups **117 / 71 / 44 / 112 / 20** matched all 364
inputs with exact codec/resource indices **[]**. Zero exclusions remains finite
positive-corpus evidence, not universal Python resource equivalence/full G4.
The actual helper's later-grammar SyntaxError@2 and earlier-grammar SyntaxError@1
controls passed; both remain globally uncertified. Strict TYPE_IGNORE tag decode
is still **deferred Module construction, not initialize_token**, and authority is
standalone-only. Generic guards still strip certificates; F3d1 predicate and its
84/14/18 data remain unchanged except the identity assertion. No script/vendor/
data/parser/limits/resource-profile/source-API changes or fourteenth patch.

**Run-accounting:** retain the E0596 mutable-outcomes and prior-good-statistics
test corrections above; neither changed the predicate/core. Cancellation preserves
already consumed good-sibling stats instead of forcing them to zero. The source-
level decode-stage research was corrected before implementation, not a shipped
code bug. All owned scratch was safely cleaned, parents empty, no retained
artifacts; repository guarded-cache cleanup also completed as recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
Fresh **105-package** consumer lock, **one `native_typescript_public_api_offline`
test**, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5** and
source-hash rechecks all passed.

| Tested source snapshot field | Value |
| --- | --- |
| SHA-256 | `826b4a002a85f574f706af819bc4d35be4a7524eb8de8afb0712241aa1765bd2` |
| Paths | **293** |
| Bytes | **13,146,514** |
| Identity kind | **`source_snapshot_not_git_commit`** |

The consumer attests **that tested snapshot, not a Git revision or this later
receipt prose's bytes**. Do not label a changed final source hash consumer-tested.
The helper stopped and verified owned child groups, removed its run, and the parent
trap removed the scratch parent; the cache parent is empty. No owned artifacts
were retained.

**Main-reported guarded cleanup receipt: PASS.** Preflight found **zero blockers /
zero protected outputs**, reviewed normal `debug`/`tmp` only and no user outputs.
Guarded `--apply` removed **1,437,564,928 estimated allocated bytes (~1.34 GiB)**.
Target absent; follow-up **`already_clean`**. **No Cargo commands ran after guarded
cleanup**, including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was retained untouched; global
caches, toolchains, installed outputs and other projects were outside scope and
unmodified. No owned debug/test artifacts remain. These are fresh F3d2 delivery
receipts, not inherited F3d1 PASS.

All bounded private F3d2 implementation/delivery gates pass for this **standalone,
cookie-impossible closed family**, not broader byte failure precedence, source-cookie
API expansion, universal resource equivalence, full F3/G4, version policy or
public/default/production cutover approval. The **493 byte positives / 364 normal
positives**, **168 verified negative-certificate comparisons (84 per family)** and
**28 outside non-parity controls** remain separately counted. Deferred strict
decode at make_module after ENDMARKER, cookie/tag exclusions, exact outside pins
and first-execution-versus-later-pin chronology remain intact above. No predicate/
core fix or vendor change: schema 13, no fourteenth patch.
**Docs frozen for main's final read-only Python/source, Git and helper checks,
without Cargo or rebuilding.** HEAD `3e3e638` contains user-committed F3d1; F3d2
remains uncommitted/unstaged after the clean start. No further implementation/
families/cookie-tag/attached/whole-file certificate/public/API/version work,
narrowing or cutover authorized. This docs-only editor runs no commands/gates/
cleanup or Git writes.

##### Related files

- `src/analysis/python_ruff/byte_type_ignore_failure.rs`: standalone owner-bound
  proof/cookie predicate; separate unchanged `byte_type_comment_failure.rs`: F3d1.
- `src/analysis/python_ruff/{byte_facts,facts,failures,source,type_comments}.rs`:
  integration/identity, generic certificate stripping, source preparation/raw classifier.
- `src/analysis/python_ruff.rs`, `src/analysis/python_ruff/byte_type_ignore_failure_tests.rs`:
  registration/ordinary controls; `src/analysis/python_parity/ruff_byte_type_ignore_batch.rs`:
  helper class/line/precedence/outside pin/complete positives.
- `src/analysis/python_parity/ruff_byte_type_comment_batch.rs`, `ruff_facts_batch.rs`
  in that directory; `src/python_extract.py`: retained F3d1/oracle/helper semantics.
- `docs/source-files.txt`, unchanged `vendor/ruff/provenance.json`: source/integrity closure.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3d1 closed attached assignment type-comment byte failure certificate

**Historical F3d1 handoff follows.** Complete F3d1 is now user-committed at
`3e3e638` (`f3 d1`). All prior HEAD `ec4ae2c`, uncommitted/initial-tree, policy,
authorization, validation and cache statements below describe that handoff only,
not current F3d2. Preserve exact receipts/hashes and old WORKTREE inputs; the later
commit does not rebase predecessor history or validate F3d2 delivery.

##### Overview

**Current: all bounded private F3d1 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
After finite positive resource exclusions closed at F3c10, main
prioritized an **observable failure gap** over debug-constant synthesis. Read-only
tracing found debug constants are not currently fact-observable: `JoinedStr` is
opaque, descendants already visit, source identity remains correct. No debug/vendor
change was justified. This slice adds only one root-owned **original-byte negative
certificate** for a strictly closed attached assignment `TYPE_COMMENT` family.

User-reported HEAD **`ec4ae2c`** (`f3 c10`) contains complete user-committed
F3c9+F3c10. Initial F3d1 tree **clean**; new F3d1 uncommitted/unstaged. Preserve
historical F3c10 receipts and thirteenth-patch frozen F3c9 WORKTREE input; that
earlier dirty/uncommitted handoff is not rebased by the later commit.

Private byte policy is **`python-ruff-private-byte-facts-13`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
API/wire schema, saved evidence, default and versions remain unchanged. No vendor,
scripts, data/codecs, parser, resource limits or construction-scope modifications;
no debug synthesis, broader certificate authority or cutover/version narrowing.
Receipts are main-reported. This eight-file **docs-only slice**, not the whole
implementation, runs no commands/scripts/Cargo/tests/builds/cleanup or Git writes.

##### Architecture and API / Interfaces

`byte_type_comment_failure.rs` is the sole new closed certifier. Its interface is:

```rust
inspect(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error>
```

The accepted owner supplies **both original bytes and retained tokens**: callers
cannot supply foreign ranges independently. Local private `Proof` borrows that
owner, cannot escape, and is consumed into `Failure` only after the final control
check. The certifier never accesses an AST or retains/copies a payload. `Some`
authorizes only **`UnicodeDecodeError` at helper line 0**, not decoder reason,
byte offsets or arbitrary negative precedence.

`type_comments::raw_comment_payload` supplies shared raw classification and payload
range. Refactoring the normal type-comment pass through it preserves its whitespace
checkpoints/tick counts, not a reduced-facts policy. Generic
`failures::inspect_accepted_bytes` still strips certificates and has **no expanded
authority**. The bad-payload guard/fallback remains unchanged outside this family.

##### Closed domain and Edge Cases

All conditions are required; a near miss is uncertified, not guessed:

- Prepared **`OriginalBytes` only**, with exactly **five retained tokens**:
  `Name Equal Int Comment Newline`. Recorder removes EOF; final Newline is real
  or exact zero-width synthetic, and covers the entire remaining tail.
- Name starts at raw byte **0**, matches ASCII `[A-Za-z_][A-Za-z0-9_]*`. Accepted
  recorded soft-keyword assignments `match`/`case`/`type` are allowed; no original
  lexer-Name claim or copied hard-keyword whitelist. `__debug__` is an AST-only
  boundary witness, not permission to import compiler-only semantic checks.
- Integer is **1..64 ASCII decimal digits**, no underscore/sign/base/float; leading
  zero is allowed only when all digits are zero. Inter-token gaps are only SP/TAB.
- Exactly **one physical source line**; comment tail is only EOF/LF/CR/CRLF.
  No BOM/cookie header, leading blank/indent, extra statement/comment, NUL anywhere,
  non-ASCII outside payload, joins, annotation, f-string or complex RHS.
- Raw comment is `#` + SP/TAB + `type:` + SP/TAB + **actual TYPE_COMMENT** payload
  with **invalid strict UTF-8**. Shared ignore classification keeps the existing
  ASCII-alphanumeric/non-ASCII boundary: `ignore\xff` is actual type-comment
  payload and may qualify; `ignore[\xff]` is TypeIgnore and does not.
- Payload type expressions are **not parsed**. Valid payloads, malformed ordinary
  comments, ignores, decoded codecs, complex/multiline/mixed-source/syntax cases
  and BOM/cookie histories do not acquire this certificate. General type-comment
  admission/failure precedence remains open.

##### Data Flow and resource/control bounds

One checked byte parse with both diagnostic channels clear yields the accepted
owner. Existing generic token inspection runs first; **only after `None`**, invoke
the certifier **before unchanged bad-payload guarding, string staging or semantic
callbacks**. `Some(Failure)` sets existing root `Admission::InvalidSource` /
`Diagnostic::SourceSyntax`, static reason
**`malformed UTF-8 attached assignment type comment`**. Ruff syntax remains
**AcceptedByRuff** and `ByteOutcome::Parsed { domain: OriginalBytes, stats }` keeps
**one parse invocation**: parser acceptance is not fact/compatibility admission.

Existing candidate mapping produces **ParseFailure**, `failure_line: Some(0)` and
the private certificate. Only the original-hash module baseline remains; semantic
nodes/edges, diagnostics and raw replay are empty, with zero validated-AST callbacks.
There is **no new public `parse_failure` diagnostic**. The oracle compares private
`Failure::message()` to the actual helper's failure diagnostic, not identical
native/helper diagnostic arrays.

Precharge source length + local proof size to cumulative compatibility working
**before linear scanning**. Full raw coverage polls in **256-byte chunks**, raw
classification keeps its checks, and final publication checks cancellation.
Safe `str::from_utf8` is linear and **uninterruptible**, bounded by **2 MiB** here:
no hard-deadline/RSS claim. No payload allocation or successful-charge refund.
Cancellation stays sticky through post-publication/finalization and clears any
failure on rollback; already reserved source bytes are not refunded on later
failure. Worst-case report reservation now includes a UnicodeDecodeError
certificate with `usize::MAX` line, retaining conservative output bounds.

##### Independent proof and pinned reference evidence

Main reports independent read-only architecture/proof review **PASS**, conditional
on the closed predicate and pinned CPython **v3.12.11** source below—not proof of
all names/negative contexts. No runtime C is vendored or executed to inspect it.

- [Grammar/python.gram](https://raw.githubusercontent.com/python/cpython/v3.12.11/Grammar/python.gram): assignment consumes attached TYPE_COMMENT through NEW_TYPE_COMMENT.
- [Parser/action_helpers.c](https://raw.githubusercontent.com/python/cpython/v3.12.11/Parser/action_helpers.c): `_PyPegen_new_type_comment` uses strict `PyUnicode_DecodeUTF8`.
- [Parser/pegen.h](https://raw.githubusercontent.com/python/cpython/v3.12.11/Parser/pegen.h): the macro sets the error indicator while preserving the exception.
- [Parser/pegen.c](https://raw.githubusercontent.com/python/cpython/v3.12.11/Parser/pegen.c): non-SyntaxError propagates before the second pass.
- [Parser/tokenizer.c](https://raw.githubusercontent.com/python/cpython/v3.12.11/Parser/tokenizer.c): no-BOM/no-cookie string-tokenizer path does not require whole-line UTF-8; TYPE_COMMENT retains raw payload.

The existing `src/python_extract.py` catches UnicodeError, rolls back to its module
baseline and formats absent `lineno` as 0 without visiting the failed AST. The
64-digit bound is below CPython's minimum nonzero configurable integer-digit limit
of 640. Exact exception class/helper line are the claim, not CPython's decoder
message/offset. Trusted oracle uses isolated exact **3.12.11 / Unicode 15.0.0**,
decimal limit 4300; this oracle pin does not narrow production Python >=3.12.

##### Example usage

```python
source_bytes = b"x=1 # type: \xff\n"
```

Under the private byte candidate lane, this closed form can receive the private
UnicodeDecodeError-at-0 certificate with module-only facts, even though Ruff
accepted the syntax. `b"x=call() # type: \xff\n"` and
`b"x=1 # type: ignore[\xff]\n"` stay outside the certificate domain. This is input
data, not a target execution example or a new public API.

##### Registration, provenance and focused evidence

Certifier, 20-test ordinary child module and ignored oracle child are registered;
the byte-policy assertion is updated. `facts::fact_identity` includes certifier
bytes using existing length framing. New byte policy and implementation identity
are private; public schemas are unchanged. No fourteenth vendor patch: **schema
13** and all **99 files / 98 records / 67 Rust sources / 2,392,196 bytes**, old
patch maps/65 pristine anchors/F2 and WORKTREE histories remain unchanged. Fresh
schema-13 checker and **249 existing vendor tests PASS**, no skips; these are current
preservation receipts, not inherited baseline PASS. Source inventory **290 verified**
(+certifier, ordinary tests, oracle child). No artifact-copy tools were installed.

Focused **20 ordinary tests PASS** after two **test-expectation-only** fixes:
literal assignments emit `binding_invalidation {"target":"x"}`, not a literal-source
binding. Core unchanged. First helper-oracle attempt wrongly required Parsed for
all 14 outside controls; corrected to permit Parsed/Unsupported or syntax Rejected,
never Failed/resource. Observed outside syntax membership is pinned exactly to
**[(12, "competing literal failure remains a generic guard")]**: 13 parsed
UnsupportedSyntax, one parser Rejected, all uncertified/non-parity.

The subsequent focused oracle passed **84 certified UnicodeDecodeError-at-0**
cases against actual helper class/line/module baselines and failure records,
**14 outside/non-parity** cases, and **18 accepted complete positive** comparisons
(facts/IDs/diagnostics/raw replay). These lanes are separate, not 116 parity matches.
Main **then added the `__debug__` target variant**, preserving 84 cases/domain size;
the final full ordinary and explicit-oracle gates **now verify that variant PASS**.
Do not rewrite the earlier test-expectation/outside-assertion corrections as
first-try success. Soft `match`/`case`/`type` and `__debug__` controls concern AST-only
parsing, not compiler semantics. Arbitrary-name/context proof is not exhaustive.

##### Final bounded implementation and delivery receipts

| Gate | Current main-reported status |
| --- | --- |
| Closed proof/predicate review | Read-only PASS, conditional on pinned source and exact predicate. Initial P1 wiring/P2 identity registration obligations were main's pending work, resolved before compilation, not reported source defects |
| Ordinary certifier tests | **20 PASS**, including final `__debug__` AST-only target control in full suite; prior two expectation-only corrections retained above |
| Final trusted helper oracle | **84 certified / 14 outside non-parity / 18 accepted positives PASS**, including final `__debug__` variants, after prior outside-outcome assertion correction |
| Normal / byte complete positives | **364 normal + 475 byte positives PASS**, separately counted, complete facts/IDs/diagnostics/raw unsorted replay; 84 certified negatives and 14 outside controls are **not** positives |
| Broad Rust / API | **1033 library PASS / 203 ignored** (467.81 s), full suite once, including new 20 and final target control; **18 adapter + 8 engine PASS** |
| Ruff / explicit gates | **468 unique Ruff PASS = 439 ordinary + 29 opt-ins** across commands; **165 reference + 3 native + 29 Ruff = 197 explicit PASS**, including finite known-limit assertions, **not 197 parity matches** |
| Python discovery / isolation | Fresh **501 discovered: 488 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 501 unique tests**, not 501 discovery-lane passes |
| Unchanged vendor / source | Fresh schema-13 checker **99 files / 67 Rust sources / 2,392,196 bytes PASS**, **249 existing vendor unit tests PASS**, no skips; source **290 paths PASS** |
| Product fmt / all-target Clippy | Product fmt **CHECK PASS**; all-target Clippy **`--no-deps -- -D warnings` PASS first try**, pre-existing vendor warnings visible |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, licenses; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships**. Ruff token/literal-failure, 787-outcome contextual type-comment and known-limit oracles also passed |
| Fresh post-freeze consumer / snapshot | **PASS**: offline fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, ABI **0.1.5**, source-hash rechecks; tested snapshot and limits below |
| Guarded cleanup / follow-up | **PASS**: **1,427,144,704 estimated allocated bytes (~1.33 GiB)** removed; target absent, follow-up **`already_clean`**, no Cargo afterward |

Final lane accounting:

| Lane | Actual verified result |
| --- | --- |
| Normal complete positives | **364 matched**; groups 117 / 71 / 44 / 112 / 20 |
| Retained byte positives | **457 matched = 364 old byte + 93 original-byte witnesses**; exact codec/resource indices `[]` in all five old groups |
| New accepted byte controls | **18 matched**, complete facts/IDs/diagnostics/raw replay |
| Total complete byte positives | **475 matched = 457 + 18** |
| Certified negatives | **84 UnicodeDecodeError-at-0 certificates**, compared to actual helper ParseFailure records/module-ID baselines/original hashes; zero validated callbacks |
| Outside-domain controls | **14 uncertified/non-parity: 13 Parsed/UnsupportedSyntax + one syntax Rejected**; exact outside-local rejection pin **[(12, "competing literal failure remains a generic guard")]** verified in full gate |

Do not add the 84 certified negative comparisons to positive-match totals. The
14 outside-domain controls are not parity matches.
Zero codec/resource exclusions applies to the finite positive preservation corpus,
not arbitrary Python resource equivalence or all negative tests. Generic accepted-
byte inspection still strips certificates; only this dedicated family can publish
the new byte failure. Ambiguous source faults/lazy-error ordering and broader
type-comment precedence remain **open and uncertified**, without fabricated failures.
Certifier predicate/core, parser limits (including 256), resource profiles, vendor,
data and codecs remain unchanged by test expectation/oracle-assertion corrections.
All owned scratch was safely cleaned, parents empty, no retained artifacts;
repository guarded-cache cleanup also completed as recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
Fresh **105-package** consumer lock, **one `native_typescript_public_api_offline`
test**, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5** and
source-hash rechecks all passed.

| Tested source snapshot field | Value |
| --- | --- |
| SHA-256 | `270f3ad1cc567171756a26588a536012d50d1294bb80cab7aebfed359c7bce20` |
| Paths | **290** |
| Bytes | **13,071,250** |
| Identity kind | **`source_snapshot_not_git_commit`** |

This tested snapshot included main's clarification that **84 verified negative-
certificate comparisons are not added to positive totals; the 14 outside controls
are not parity matches**. The consumer attests **that snapshot, not a Git revision
or this later receipt prose's bytes**. Do not label a changed final source hash
consumer-tested. The helper stopped and verified owned child groups, removed its
run, and the parent trap removed the scratch parent; the cache parent is empty.
No owned artifacts were retained.

**Main-reported guarded cleanup receipt: PASS.** Preflight found **zero blockers /
zero protected outputs**, reviewed normal `debug`/`tmp` only and no user outputs.
Guarded `--apply` removed **1,427,144,704 estimated allocated bytes (~1.33 GiB)**.
Target absent; follow-up **`already_clean`**. **No Cargo commands ran after guarded
cleanup**, including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was retained untouched; global
caches, toolchains, installed outputs and other projects were outside scope and
unmodified. No owned debug/test artifacts remain. These are fresh F3d1 delivery
receipts, not inherited F3c10 PASS.

All bounded private F3d1 implementation/delivery gates pass for this **closed
certificate family**, not general byte failure/type-ignore/lazy-error precedence,
universal resource equivalence, full F3/G4, version policy or public/default/
production cutover approval. The 84 verified negative-certificate comparisons,
475 byte positives, 364 normal positives and 14 outside non-parity controls stay
separate. Test-expectation/oracle-assertion corrections and final `__debug__`
verification remain recorded above. No vendor changes: schema 13, no fourteenth
patch; pinned CPython references are not runtime C vendoring or license expansion.
**Docs frozen for main's final read-only Python/source, Git and helper checks,
without Cargo or rebuilding.** HEAD `ec4ae2c` contains user-committed F3c9+F3c10;
F3d1 remains uncommitted/unstaged after the clean start. No further implementation/
certificate families/debug synthesis/profile/public/API/version work, narrowing
or cutover authorized. This docs-only editor runs no commands/gates/cleanup or Git writes.

##### Related files

- `src/analysis/python_ruff/byte_type_comment_failure.rs`: owner-bound certifier;
  `type_comments.rs`: shared raw classifier and unchanged broad fallback.
- `src/analysis/python_ruff/{byte_facts,facts,failures,source}.rs`: admission ordering,
  candidate mapping/identity, generic no-certificate guard and prepared-source domain.
- `src/analysis/python_ruff.rs`, `src/analysis/python_ruff/byte_type_comment_failure_tests.rs`:
  registration and ordinary controls; `src/analysis/python_parity/ruff_byte_type_comment_batch.rs`:
  actual-helper failure records/outside pins/positive oracle.
- `src/analysis/python_parity/ruff_facts_batch.rs`, `src/python_extract.py`:
  common complete-output/raw-replay oracle and production helper exception path.
- `docs/source-files.txt`, unchanged `vendor/ruff/provenance.json`: source/integrity closure.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c10 whole class fields and closed declaration handoff

**Historical F3c10 handoff follows.** User now committed complete F3c9+F3c10 at
`ec4ae2c` (`f3 c10`). All prior HEAD `be61383`, dirty-start/uncommitted, policy,
authorization, validation and cache statements below describe that earlier handoff,
not current F3d1. Exact receipts/hashes and thirteenth WORKTREE input remain
historical, **not rebased** by the later commit or inherited as F3d1 delivery PASS.

##### Overview

**Current: all bounded private F3c10 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
User “continue” explicitly approves **whole CLASS fields plus closed function/class
decorator handoff**, retaining the nine prior conceptual families. No internal
type-parameter/argument-field split, generic reset, additional family/profile/
public/API/version work, production narrowing or full F3/G4 cutover is authorized.

Actual user-reported HEAD remains **`be61383`**, committed F3c7+F3c8. F3c10 started
**DIRTY with completed UNCOMMITTED F3c9**, including the untracked twelfth Name
patch; F3c10 is additional uncommitted/unstaged work. **No F3c9 Git commit or clean
initial F3c10 tree is attested.** Preserve all F3c9 working bytes and exact receipts.
Its earlier clean pre-F3c9/absent-target handoff statements are historical only.

Private policy is **`python-ruff-private-byte-facts-12`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, wire
schema/API, saved evidence, default and versions remain unchanged. Receipts are
main-reported, not gates executed by this editor. This eight-file **docs-only
slice**, not the whole implementation, runs no commands/scripts/Cargo/tests/builds/
cleanup or Git writes.

##### Architecture and API / Interfaces

Closed, non-`Clone` **`ClassFieldConstructionScope`** has fixed phases
**Header -> Arguments -> Body -> Finished**. Its actual B_C is captured immediately
after the original class guard, not inferred from later counters. The private
`DecoratedFunctionHandoffScope` / phase and begin/finish bridges are mechanically
renamed to **`DecoratedDeclarationHandoffScope`** / `DecoratedDeclarationHandoffPhase`,
adding only the closed **ClassRemainder** path beside FunctionRemainder.

| Private interface | Contract |
| --- | --- |
| `ParserBudget::begin_class_field_construction(&self) -> PResult<ClassFieldConstructionScope>` | At C, create scope and immediately capture B_C via same-C engine transition; Header |
| `ClassFieldConstructionScope::{begin_arguments, begin_body}(&mut self, budget: &ParserBudget) -> PResult<()>` | Ordered same-C transitions, save completed field maximum and restart from B_C |
| `ClassFieldConstructionScope::finish(&mut self, budget: &ParserBudget) -> PResult<()>` | Only from Body at C, max-join before class assembly |
| `ParserBudget::begin_decorated_declaration_handoff(&self) -> PResult<DecoratedDeclarationHandoffScope>` | Capture actual pre-decorator B_D at D; Decorators |
| `DecoratedDeclarationHandoffScope::{transition_to_function, transition_to_class}(&mut self, budget: &ParserBudget) -> PResult<()>` | Only once from Decorators at D; save decorator maximum, restore B_D, enter confirmed declaration remainder |
| `DecoratedDeclarationHandoffScope::finish(&mut self, budget: &ParserBudget) -> PResult<()>` | Max-join at D; invalid declarations finish directly from Decorators, without reset |

`TokenSource::begin_{class_field_construction,decorated_declaration_handoff}` returns
`PResult<Option<the corresponding scope>>`; legacy text returns `None`. Concrete
`begin_class_arguments`, `begin_class_body`, `finish_class_field_construction` take
`&mut ClassFieldConstructionScope`; `transition_to_function`, `transition_to_class`,
`finish_decorated_declaration_handoff` take `&mut DecoratedDeclarationHandoffScope`;
all return `PResult<()>`. Byte adapters poll sticky source control before transitions;
scope failures latch resource failure, supplied legacy scopes are invalid state.
Phases advance only after success; invalid order is checked through `budget.update`.
Private phase misuse enforcement is **source-inspected, not exhaustively runtime-
tested through hooks**. No arbitrary declaration-kind/depth API is added.

##### Data Flow

After the **original class guard at C**, before `Class` bump, capture B_C. Parse
**whole Header**: class name, entire type-parameter list and version diagnostics,
with no internal width reset. `begin_arguments` precedes **whole optional
`parse_arguments`**: all bases/keywords, closer, validation and boxing. Existing
argument-item child scopes remain; there is no new bases-versus-keywords fork.
Even absent arguments pass through the ordered Arguments phase. `begin_body`
precedes colon and **entire body**, including compound headers, all branches,
suites and nested declarations. Finish only from Body at C, **before `StmtClassDef`
assembly**.

The renamed handoff captures B_D at **D immediately after original decorator
entry and before decorator work**. Existing decorator child scope/loop is unchanged
and joins first. Only confirmed **Class** gets new `transition_to_class` at D,
before class parsing; class scope joins before outer finish at D after return.
Function/async-function checks, operation order and control-poll semantics remain
unchanged apart from identifier renaming. Invalid declarations, including
`@d` followed by `async class`, finish **without transition before diagnostics/
recursive recovery**. New class/control polls can alter cancellation timing;
do not claim identical timing for newly enabled class phases.

##### Conditional proof and bounds

Use **R = max(current C, all active saved maxima)** across nested scopes. The
original **statement entry S pays `StmtClassDef` on every saved path, including
decorators**; decorator entry G pays `Decorator`. The class guard H remains in
B_C as conservative extra and need not fund the earlier decorator path. Header
children have their own subparse entries; `parse_arguments` pays its **Arguments**
container, **not `ExprCall`**. Body/suite/statement guards pay their own nodes.
`Box`/`Vec`/`Option` containers and a moved `Stmt` variant are not extra semantic
AST parents. This extends only the existing **conditional** four-wrappers-per-entry
`4 * 256 + 1 = 1025` argument, **not a new full AST-height, hard stack/RSS or deadline
proof**.

Defaults remain 256 active/construction entries; work/512-byte entry charges,
single-owner <=512-byte bound, cumulative quotas/peaks and checkpoint no-refund
remain. Drop max-merges without polling/resetting/clearing terminal failure.
**No shared-engine code changes** in this slice: F3c9 join-only factoring and
checked D+2 Name finish remain unchanged. No limit increase, source repair or
diagnostic waiver.

##### Edge Cases and focused evidence

- Plain/decorated classes, actual saved decorator baseline, absent header/arguments,
  whole generic header/defaults, complete argument validation and existing item
  forks, largest fields, whole bodies, nested/parent joins and ten-family LIFO.
- Invalid declarations/recovery, function paths, true single-field/nested-class
  depth, mapping/OR/comprehension/type-list controls, cumulative quotas, faults,
  version channels, cancellation and original source identity remain guarded.
- **24 new tests PASS after test-only corrections**, not first-try/core/limit fixes:
  shared deep attributes **32 -> 16** for composed positives; a copied **140**-
  attribute intended positive would fail alone, so positive uses **48**. Main
  restored the **exact original 140-attribute Resource negative**, now verified in
  the full suite; this is not a removed depth control.
- Ambiguous-with parent control initially **16+16** resource-limited; **8+8** masked
  the Header peak. Final **first field 16 / later field 8** derives independent
  peak limits and exceeds both controls. **Four older CLASS contract tests** were
  deliberately adapted to independent field maxima/parents; function and invalid-
  recovery safety is not weakened.
- **Three original-byte class helper witnesses matched first try**: ordinary UTF-8,
  BOM/CRLF, cp1252/CRLF; complete facts/IDs/diagnostics/raw replay cover alias and
  class-header ordering, nested owners and class decorators without route discovery.
  All three passed again in the full explicit gate.
- Visitor-20 probe actually gave **20 matches / zero codec / zero resources**.
  The old **[18] assertion failed as expected**, main updated the exact resource
  pin to **[]**, then reran PASS **before** the broad gate. Do not claim the first
  probe passed. Full explicit verification now passed with exact empty pins in
  all five old byte groups. This is **finite positive-corpus resource closure only**, not
  all-valid-Python resource equivalence or full F3/G4 compatibility/cutover.

##### Example usage

```python
@decorate(item())
class Owner[T: bound()](base(), metaclass=meta()):
    body()
```

Decorators hand off only after Class is confirmed. Header, optional whole Arguments
and whole Body are independent ordered fields; no type-parameter or bases/keyword
split. Bounded private tests compare accepted AST/tokens via `parse_module_checked`
and `with_module`; helper tests parse original bytes, not compiled/imported/executed
target applications. No new public entry point/default.

##### Provenance and source closure

**Schema 13** adds `class_field_construction_experiment`, artifact
`vendor/ruff/patches/class-field-construction-experiment.patch`, exactly parser
`src/{byte,token_source}.rs` and `src/parser/statement.rs` beneath
`vendor/ruff/crates/ruff_python_parser/`. Reverse thirteenth **first** to exact
**frozen UNCOMMITTED F3c9 WORKTREE** hashes/bytes, **not Git HEAD F3c8**. Main's
provenance owner reconstructed it from Git `be61383` plus immutable twelfth Name
patch and matched the old schema-12 sidecar, **39,438 bytes**, SHA-256
`51ccd57fc8069454bfa623595a73328e864819150ab0a889911f7f2d45941e74`.
Then reverse twelve old layers. Preserve all twelve patches/maps (including
untracked twelfth), 65 pristine anchors, F2 authored history and eighth/eleventh
WORKTREE histories. A later Git commit must not rebase these inputs. Caps remain
**100 records**, 2 MiB/file, 4 MiB total, 128 KiB sidecar; no dependency/license expansion.

| Thirteenth-layer predecessor | Bytes | SHA-256 |
| --- | --- | --- |
| Authored `src/byte.rs` | 32,120 | `20a2b6164669604e320df93fecadfa273eeb1b30325566fd20cf55c6095d29b2` |
| `src/token_source.rs` | 39,829 | `82a774c292a0df8bd1c3b798fc16b09f19c0f8d2472e063ae666e772b195f77d` |
| `src/parser/statement.rs` | 159,005 | `59fac68416433f7d87e8bfaf05d5642b44529668a2375d6b2e102d2f51a1eee5` |

| Current artifact | Bytes | SHA-256 |
| --- | --- | --- |
| Provenance | 40,484 | `b9ac3e0b90163dfb5b3e8cf18123117eb44a8fa51fbba1ac8dd144d1405aa6ed` |
| Thirteenth patch | 13,096 | `282e2e864cfc13a17f5e9f0998044867fee2ae6cdaa20e516b6c103fb1ef3b03` |
| Authored `src/byte.rs` | 34,639 | `6b71abc84dd335881d29344c2b37f7bf5c6e8633d295058c58fc962185dbb375` |
| `src/token_source.rs` | 42,575 | `59c896e30ea9525b7b32da1de61c5ba8ec34c345ea539f5ce41e70ab252fb775` |
| `src/parser/statement.rs` | 159,865 | `60b9d5a6fd4b90245ba5bfb8fd2d27e5b956feab23192fbfe6af570e7f7d89a9` |

Reported schema-13 live checker PASS: **99 files / 98 records / 67 Rust sources /
2,392,196 bytes**, **65 upstream + two authored**, **14 modified / 51 unchanged
upstream**; vendor tests **249 PASS**, no skips. Source inventory **287 verified**
(+new test module/thirteenth patch over 285).
Integrity is not runtime/compatibility proof.

##### Final bounded implementation and delivery receipts

| Gate | Current main-reported status |
| --- | --- |
| New class tests / older contracts | **24 PASS after test-only corrections**, four older class contracts deliberately adapted; restored exact 140-attribute Resource negative **verified in full suite** |
| Byte-prefix preservation | Full suite selected **277 byte-prefix tests PASS**; not a claim of an earlier complete focused 277-test pass |
| New helper oracle / visitor rerun | **Three matched first try in focused and full gates** / exact empty-resource pin **[] PASS** after old-[18] assertion failure, before broad gate; full membership now verified |
| Vendor tests / live checker | **249 PASS**, schema-13 closure above |
| Normal / byte complete positives | **364 normal + 457 byte positives PASS**, separately counted, complete facts/IDs/diagnostics/raw unsorted replay; finite-corpus membership below |
| Broad Rust / API | **1013 library PASS / 202 ignored** (440.29 s), full suite once, including **257 legacy**, no core stack regression; **18 adapter + 8 engine PASS** |
| Ruff / explicit gates | **447 unique Ruff PASS = 419 ordinary + 28 opt-ins** across commands; **165 reference + 3 native + 28 Ruff = 196 explicit PASS**, including finite known-limit assertions, **not 196 parity matches** |
| Python discovery / isolation | **501 discovered: 488 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 501 unique tests**, not 501 discovery-lane passes |
| Source checker | **287 paths PASS** |
| Product fmt / all-target Clippy | Product fmt **CHECK PASS** after formatting; all-target Clippy **`--no-deps -- -D warnings` PASS first try**, no additional fixture/lint fixes |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, licenses; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships** |
| Fresh post-freeze consumer / snapshot | **PASS**: offline fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, ABI **0.1.5**, source-hash rechecks; tested snapshot and limits below |
| Guarded cleanup / follow-up | **PASS**: **1,416,814,592 estimated allocated bytes (~1.32 GiB)** removed; target absent, follow-up **`already_clean`**, no Cargo afterward |

Exact final comparison membership:

| Old byte group | Complete matches | Codec indices | Typed resource indices |
| --- | --- | --- | --- |
| 117 | **117** | `[]` | `[]` |
| 71 | **71** | `[]` | `[]` |
| 44 | **44** | `[]` | `[]` |
| 112 codec | **112** | `[]` | `[]` |
| 20 visitor | **20** | `[]` | `[]` |
| Total | **364** | **0 exclusions** | **0 exclusions** |

All normal groups **117 / 71 / 44 / 112 / 20 = 364** matched separately. Former
visitor index **18** now matches complete outputs in the full gate. Original-byte
positives **63 malformed-comment + ten families × three witnesses = 93** all
matched; together these establish **457 complete byte-positive comparisons**.
This is the **first zero-resource checkpoint for this finite positive preservation
corpus**, **not universal Python resource equivalence, full F3/G4 compatibility,
version-policy approval or default cutover**. Exact empty pins were observed,
updated and rerun before broad verification, not silently assumed. **Zero resources
here refers only to the positive corpus, not all tests**: many known-negative
`ResourceLimit` assertions still passed, including the restored 140-attribute case.

**Run-accounting:** full broad suite ran once. Earlier iterative focused runs had
partial output/failing tests during fixture work; do **not** label any earlier
focused run a complete 277-test pass. The full run establishes all 277 byte-prefix
passes, including 24 new tests, four adapted class contracts and the exact original
140-attribute Resource negative. Focused/full overlaps are not extra unique tests.
Runtime phase enforcement remains source-inspected, not exhaustive misuse-hook
testing. F3c9's join-only engine factor and D+2 Name finish remain unchanged.
All owned scratch was safely cleaned, parents empty, no retained artifacts;
repository guarded-cache cleanup also completed as recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
Fresh **105-package** consumer lock, **one `native_typescript_public_api_offline`
test**, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5** and
source-hash rechecks all passed.

| Tested source snapshot field | Value |
| --- | --- |
| SHA-256 | `2de8f3c73a06dace9e8c470a350c21dcafd4eb1f107331260a0aa693698f20b6` |
| Paths | **287** |
| Bytes | **13,004,727** |
| Identity kind | **`source_snapshot_not_git_commit`** |

The consumer attests **that tested source snapshot, not a Git revision or this
later receipt prose's bytes**. Do not label a changed final source hash consumer-
tested. The helper stopped and verified owned child groups, removed its run, and
the parent trap removed the scratch parent; the cache parent is empty. No owned
artifacts were retained.

**Main-reported guarded cleanup receipt: PASS.** Preflight found **zero blockers /
zero protected outputs**, reviewed normal `debug`/`tmp` only and no user outputs.
Guarded `--apply` removed **1,416,814,592 estimated allocated bytes (~1.32 GiB)**.
Target absent; follow-up **`already_clean`**. **No Cargo commands ran after guarded
cleanup**, including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was retained untouched; global
caches, toolchains, installed outputs and other projects were outside scope and
unmodified. No owned debug/test artifacts remain. These are fresh F3c10 delivery
receipts, not inherited F3c9 PASS.

All bounded private F3c10 implementation/delivery gates pass, **not full F3/G4,
universal Python resource equivalence, version policy or default/public/production
cutover approval**. Finite-corpus, fixture-correction, old-pin-failure/rerun and
source-inspected phase limits above remain intact. **Docs frozen for main's final
read-only Python/source, Git and helper checks, without Cargo or rebuilding.**
HEAD remains F3c8 `be61383`; completed F3c9 and new F3c10 remain **uncommitted/
unstaged**, preserving the **dirty** start and all WORKTREE histories, including
the frozen thirteenth input. A later commit must not rebase those inputs. No Git
writes, further implementation/families/profile/public/API/version work, narrowing
or cutover authorized. This docs-only slice runs no gates/cleanup.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs`: closed class/
  declaration phases and control adapters; unchanged shared engine/Name join.
- That crate's `src/parser/statement.rs`: class fields and declaration dispatch;
  retained `src/parser/{expression,mod,pattern}.rs`: call/argument/generic controls.
- `src/analysis/python_ruff/byte_class_field_tests.rs`, deliberately adapted older
  class contracts; `src/analysis/python_parity/ruff_facts_batch.rs`: helper/pins.
- `src/analysis/python_ruff/{byte_facts,byte_fact_tests}.rs`,
  `src/analysis/python_ruff.rs`: private policy/consumer wiring.
- `vendor/ruff/{README.md,provenance.json,patches/class-field-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: integrity/closure.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c9 original plain Name first-postfix-call accounting

**Historical completed UNCOMMITTED F3c9 WORKTREE checkpoint follows.** Preserve
all working bytes, exact receipts/hashes and patch history. Clean pre-F3c9 tree,
policy, authorization, validation and absent-target statements below describe that
handoff only, not current F3c10. HEAD is still F3c8 `be61383`; F3c10 started dirty
with this work, including untracked twelfth patch, not a user-committed F3c9 revision.

##### Overview

**Current: all bounded private F3c9 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
User “continue” approves **only an original plain Name's immediate first postfix
Call**, not arbitrary expression-callee, generic, keyword-name/value or class-field
resets. Retain seven whole-item families plus F3c8 function fields/handoff: with
Name-first-call this is **nine conceptual families**; the two suite wrappers are
not two families. No further family/profile/public/API/version work, production
narrowing or full F3/G4 cutover is authorized.

User-reported HEAD **`be61383`** (`f3 c8`) contains complete user-committed F3c7+F3c8.
The initial tree before F3c9 was **clean**; F3c9 is uncommitted/unstaged. Exact prior
receipts remain historical, including F3c8's dirty uncommitted-F3c7 start. The
eighth and eleventh patches retain their frozen WORKTREE inputs: the later commit
does not rebase old layers or turn old consumer snapshots into Git attestations.

Private byte policy is **`python-ruff-private-byte-facts-11`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
wire schema/API, saved evidence, default and versions remain unchanged. This
eight-file **docs-only slice**, not the whole implementation, runs no commands/
scripts/Cargo/tests/builds/cleanup or Git writes; receipts are main-reported.

##### Architecture and API / Interfaces

Closed, non-`Clone` **`PlainNameFirstCallConstructionScope`** owns the shared
`Rc`-budget sibling engine with checked owner/ID/LIFO state. Its fixed phase paths
are **Prospective -> FirstCall -> Finished** or **Prospective -> Finished**.

| Private interface | Contract |
| --- | --- |
| `ParserBudget::begin_plain_name_first_call(&self) -> PResult<PlainNameFirstCallConstructionScope>` | At original LHS depth D, create scope and immediately capture actual B via same-D first transition |
| `PlainNameFirstCallConstructionScope::begin_first_call(&mut self, budget: &ParserBudget) -> PResult<()>` | Only from Prospective at D: save Name maximum, restore B before real call entries |
| `...::finish_without_call(&mut self, budget: &ParserBudget) -> PResult<()>` | Only from Prospective at D: max-join, no reset |
| `...::finish_first_call(&mut self, budget: &ParserBudget) -> PResult<()>` | Only from FirstCall at checked D+2: max-join once after Call assignment, before later adoption |
| `TokenSource::begin_plain_name_first_call(&mut self) -> PResult<Option<PlainNameFirstCallConstructionScope>>` | Poll byte control; legacy text returns `None` |
| `TokenSource::{plain_name_begin_first_call, plain_name_finish_without_call, plain_name_finish_first_call}(&mut self, scope: &mut PlainNameFirstCallConstructionScope) -> PResult<()>` | Poll sticky control before transitions; scope failure latches resource failure; supplied legacy scope is invalid state |

Phase validity is checked through `budget.update`; phase advances only after
success. Private phase placement, checked join depth and Drop require source
review: ordinary byte-API tests do **not** expose/simulate every invalid phase.
No arbitrary-depth reset/join API is exposed to parser callers.

##### Data Flow

Original `parse_lhs_expression` keeps its guard at **D** and prefix dispatch.
Only original **`TokenKind::Name`** enters new **`#[inline(never)]`
`parse_plain_name_lhs_expression(start)`**, which owns `Option<Scope>` but adds
**no ParseGuard**. Begin before `parse_atom`, capturing actual pre-atom B. Eligibility
then requires a nonempty `Expr::Name`, context not `Invalid`, unparenthesized,
and immediate **`Lpar`**. Ineligible Names finish without reset at D.

Eligible Names transition at D **before postfix entry and its first extend**.
`parse_postfix_expression(lhs, start, Option<&mut Scope>)` borrows, not owns, the
scope. Original postfix entry, extend and call/argument entries are charged **after**
the restart, not subtracted or fabricated. Once the first complete `Expr::Call`
is assigned to `lhs`, `.take()` consumes the optional borrow and joins at checked
**D+2**, **before testing/precharging any later suffix**. Later adopting wrappers
inherit the joined maximum and keep old precharges. If parsing errors, postfix
guards unwind before the Name helper's owned scope drops at creation depth D.

Grouped/dotted/subscript receivers, recovered hard keywords, original soft-keyword
tokens, non-Name atoms and later calls in `f()()` get no new reset. Their descendant
argument Name calls may independently qualify. Non-Name/prefix/recursive-Lpar
paths remain outside the new scope-owning frame. New control polls can alter
cancellation timing; grammar, work/512-byte charges and guard lifetimes stay intact.

##### Join factoring, conditional proof and bounds

The only shared-engine change factors existing `finish` through private
`finish_at(budget, Some(creation_depth))`; **old finishes still check original D**.
Only the new typed first-call finish supplies `creation_depth.checked_add(2)`.
Owner/LIFO/sticky checks and max-only join stay intact; **Drop still requires
creation D**, not D+2. This is a join-only factor, not elevated-depth reset permission.

The already-paid LHS entry supplies the **root `ExprCall` plus fixed `ExprName`**,
two semantic nodes within the existing conditional four-wrappers allowance. Real
postfix/extend/call/argument entries after reset pay their own paths. During forks
use **R = max(current C, all active saved maxima)**; join before later adoption
preserves genuine composed depth. This extends only the existing **conditional**
`4 * 256 + 1 = 1025` argument, **not a new unconditional AST-height, hard stack/RSS
or deadline guarantee**. Active/construction defaults remain 256; owner-storage
compile-time bound stays <=512 bytes. Cumulative work/storage/tokens/checkpoints/
diagnostics and peaks, terminal failure, checkpoint no-refund and source-backed
`DebugText` identity remain unchanged. No limits/core correction was used to fit tests.

##### Edge Cases and focused evidence

- Recursive plain calls fit modest paths while real deep calls remain resource-
  limited; excluded receivers retain individual limits. First-call joins precede
  every later suffix, binary/group/parent continuation and whole header/body paths.
- Whole keyword name/value, generator head/clauses and parameter annotation/default
  remain indivisible. Nine-family LIFO, cumulative quotas, cancellation/recovery,
  both diagnostic channels, original offsets and f-string debug identity are tested.
- Reported focused byte prefix: **252 PASS**, including the initial **24 new** tests
  after **two test-only fixes**: invalid legacy `123.a` became `(123).a`; soft-keyword
  assertions now inspect raw lexer `Match`/`Case`/`Type`, since parser tokens can be
  reclassified as Name. No core/limit fix or old-test adaptation; old tests unchanged.
- A subsequently added **25th test PASS first try** accepts isolated dotted
  `api.route(tags=14 nested Name calls including include_router)`; class bound alone
  and base alone fit, but their combined class fields still resource-limit. This
  **generic synthetic diagnostic control is not a fresh complete-witness failure
  trace**. The source may now admit the earlier decorator path; the old typed
  resource outcome does not identify its exact current failure site.
- **Three new original-byte helper witnesses matched first try**: module scope
  reaches 18 nested Name calls, function/class bodies 14 with modest class prefix;
  complete facts/IDs/diagnostics/raw unsorted replay include opaque comments,
  BOM/CRLF, cp1252 and hidden descendants. No target execution/compilation/import.
- Visitor-20 remains **19 matched / zero codec / one typed resource exactly [18]**;
  the pin is **untouched**, never forced to zero, and not full F3/G4 closure.

##### Example usage

```python
value = outer(inner(leaf))       # each original Name's first call may qualify
other = receiver(item())(tail()) # only receiver's first call gets its scope
third = obj.method(child())     # method receiver excluded; child may qualify
```

Eligibility uses the original token and validated atom shape, not textual spelling
or a generic callee rule. Bounded tests compare accepted AST/tokens through
`parse_module_checked` / `with_module`; internal phase/depth behavior also relies
on source inspection. No public API/default is introduced.

##### Provenance and source closure

**Schema 12** adds `plain_name_first_call_construction_experiment`, artifact
`vendor/ruff/patches/plain-name-first-call-construction-experiment.patch`, exactly
parser `src/{byte,token_source}.rs` and `src/parser/expression.rs` beneath
`vendor/ruff/crates/ruff_python_parser/`. Reverse twelfth **first** to exact Git
**`be61383` F3c8 hashes/bytes**, then eleven old layers. Preserve all old patches/
maps, 65 pristine anchors, F2 authored history and both eighth/eleventh WORKTREE
histories. Source integrity is not behavior/compatibility proof. Caps remain
100 records, 2 MiB/file, 4 MiB total, 128 KiB sidecar; no dependency/license expansion.

| Twelfth-layer predecessor | Bytes | SHA-256 |
| --- | --- | --- |
| Authored `src/byte.rs` | 29,670 | `7fb4ee4c53dcf786ff2df682a9623d765681e19d9888759b5260185253e3acfd` |
| `src/token_source.rs` | 37,578 | `e128f507dd89baa1883421dd97fc6cab38e7b2c0ae530c62724a7bcaaefa3679` |
| `src/parser/expression.rs` | 123,599 | `e9518672e4837921a3ec928afb8fddafa5d60ed8aa04ddd33e8033615deb4494` |

| Current artifact | Bytes | SHA-256 |
| --- | --- | --- |
| Provenance | 39,438 | `51ccd57fc8069454bfa623595a73328e864819150ab0a889911f7f2d45941e74` |
| Twelfth patch | 8,193 | `db1f5291a0b5dd44235c70ca79be916c2274d14d976a7c0fc86e3b8b618b6e4c` |
| Authored `src/byte.rs` | 32,120 | `20a2b6164669604e320df93fecadfa273eeb1b30325566fd20cf55c6095d29b2` |
| `src/token_source.rs` | 39,829 | `82a774c292a0df8bd1c3b798fc16b09f19c0f8d2472e063ae666e772b195f77d` |
| `src/parser/expression.rs` | 125,382 | `58d45cc96b3e9dc4a62b94db94dff08626a3cc061a60cd55bb73457e1cc6ef3a` |

Reported schema-12 live checker PASS: **98 files / 97 records / 67 Rust sources /
2,369,662 bytes**, **65 upstream + two authored**, **14 modified / 51 unchanged
upstream**; vendor tests **232 PASS**, no skips. Source inventory **285 verified**
(+new test module/twelfth patch over 283).

##### Final bounded implementation and delivery receipts

| Gate | Current main-reported status |
| --- | --- |
| Focused byte prefix / added control | **252 PASS**, including initial 24 new after two test-only fixes; subsequently added 25th test **PASS first try**, not folded into that earlier prefix receipt |
| Final new-test / byte-prefix preservation | **25 new tests PASS** after test-only array fixes below; full suite selected **253 byte-prefix tests PASS**. These overlap focused/full receipts, not extra unique tests |
| New helper oracle / visitor membership | **Three matched first try in focused and full gates** / **19 matched, 0 codec, resource [18] unchanged**, pin never relaxed |
| Vendor tests / live checker | **232 PASS**, schema-12 closure above |
| Normal / byte complete positives | **364 normal + 453 byte positives PASS**, separately counted, complete facts/IDs/diagnostics/raw unsorted replay; membership below |
| Broad Rust / API | **989 library PASS / 201 ignored** (439.93 s), including **257 legacy**, no core stack regression; **18 adapter + 8 engine PASS**. Full suite was not repeated after later test-only array fixes |
| Ruff / explicit gates | **422 unique Ruff PASS = 395 ordinary + 27 opt-ins** across commands; **165 reference + 3 native + 27 Ruff = 195 explicit PASS**, including known-limit assertions, **not 195 parity matches** |
| Python discovery / isolation | **484 discovered: 471 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 484 unique tests**, not 484 discovery-lane passes |
| Source checker | **285 paths PASS** |
| Product fmt / all-target Clippy | Product fmt **CHECK PASS**; final all-target Clippy **`--no-deps -- -D warnings` PASS** after two new-test `useless_vec` fixes, not first-try Clippy; pre-existing vendor warnings remain visible |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, licenses; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships** |
| Fresh post-freeze consumer / snapshot | **PASS**: offline fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, ABI **0.1.5**, source-hash rechecks; tested snapshot and limits below |
| Guarded cleanup / follow-up | **PASS**: **1,416,097,792 estimated allocated bytes (~1.32 GiB)** removed; target absent, follow-up **`already_clean`**, no Cargo afterward |

Exact final comparison membership:

| Old byte group | Complete matches | Codec exclusions | Typed resources |
| --- | --- | --- | --- |
| 117 | **117** | 0 | 0 |
| 71 | **71** | 0 | 0 |
| 44 | **44** | 0 | 0 |
| 112 codec | **112** | 0 | 0 |
| 20 visitor | **19** | 0 | **1, exactly [18]** |
| Total | **363** | **0** | **1** |

All normal groups **117 / 71 / 44 / 112 / 20 = 364** matched separately. Original-byte
positives **63 malformed-comment + nine families × three witnesses = 90** all
matched; together these establish **453 complete byte-positive comparisons**.
The remaining resource **[18] is not counted as a match**, and its exact pin was
never relaxed. The dotted-decorator/class-field synthetic control above is still
**not** a fresh full-case failure trace or authorization for class-field resets.

**Run-accounting:** initial Clippy failed on two new-test `useless_vec` findings.
Main changed **only fixed-width 9/8 vectors to arrays**, preserving identical
generated strings; no production changes. Final **25 new-test focused regressions
and all-target Clippy passed** after these fixes. The already-passing full broad
suite was **not repeated** afterward; the focused rerun was proportional to the
test-only change. Earlier numeric/soft-keyword fixture corrections remain recorded
above. All old tests stayed unchanged, with no adaptations. Guards, 512-byte entry
charges, limits, owner storage and cumulative accounting remain unchanged; the
shared engine has the documented **join-only factor**, not wholly unchanged code.
All owned scratch runs were safely cleaned, parents empty, no retained artifacts;
repository guarded-cache cleanup also completed as recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
Fresh **105-package** consumer lock, **one `native_typescript_public_api_offline`
test**, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5** and
source-hash rechecks all passed.

| Tested source snapshot field | Value |
| --- | --- |
| SHA-256 | `0ca6878362e3a72e90b03a1821b251b7a187c9a08b3806c3ed841aae8d95a7b6` |
| Paths | **285** |
| Bytes | **12,901,319** |
| Identity kind | **`source_snapshot_not_git_commit`** |

The consumer attests **that tested source snapshot, not a Git revision or this
later receipt prose's bytes**. Do not label a changed final source hash consumer-
tested. The helper stopped and verified owned child groups, removed its run, and
the parent trap removed the scratch parent; the cache parent is empty. No owned
artifacts were retained.

**Main-reported guarded cleanup receipt: PASS.** Preflight found **zero blockers /
zero protected outputs**, reviewed normal `debug`/`tmp` only and no user outputs.
Guarded `--apply` removed **1,416,097,792 estimated allocated bytes (~1.32 GiB)**.
Target absent; follow-up **`already_clean`**. **No Cargo commands ran after guarded
cleanup**, including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was retained untouched; global
caches, toolchains, installed outputs and other projects were outside scope and
unmodified. No owned debug/test artifacts remain. These are fresh F3c9 delivery
receipts, not inherited F3c8 PASS.

All bounded private F3c9 implementation/delivery gates pass, **not full F3/G4
compatibility, public/version policy, production or cutover approval**. Test-only
fixture/Clippy corrections, focused versus full-run limits, conditional proof and
resource [18] caveats above remain intact. **Docs frozen for main's final read-only
Python/source, Git and helper checks, without Cargo or rebuilding.** HEAD `be61383`
contains user-committed F3c7+F3c8; F3c9 remains uncommitted/unstaged after the clean
start. No Git writes, further families/class/profile/public/API/version work,
narrowing or cutover authorized. A next family needs a separate bounded “continue”;
no class-field scope is promised. This docs-only slice runs no gates/cleanup.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs`: typed phases,
  join-only factoring and sticky control adapters.
- That crate's `src/parser/expression.rs`: original-token dispatch, Name-only frame,
  postfix borrow/take and original call/argument entries; retained `statement.rs` paths.
- `src/analysis/python_ruff/byte_plain_name_call_tests.rs`, retained byte tests;
  `src/analysis/python_parity/ruff_facts_batch.rs`: actual-helper witnesses/exact pins.
- `src/analysis/python_ruff/{byte_facts,byte_fact_tests}.rs`,
  `src/analysis/python_ruff.rs`: private policy/consumer wiring.
- `vendor/ruff/{README.md,provenance.json,patches/plain-name-first-call-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: integrity/closure.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c8 function-only fields and prospective decorator handoff

**Historical F3c8 handoff follows.** User now committed complete F3c7+F3c8 together
at `be61383` (`f3 c8`). All prior HEAD `bd6d0a4`, dirty-start/uncommitted, policy,
authorization, validation and cache statements below describe that handoff only,
not current F3c9. Exact receipts/hashes and eighth/eleventh WORKTREE inputs remain
historical, **not rebased** by the later commit or inherited as F3c9 delivery PASS.

##### Overview

**Current: all bounded private F3c8 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
User “continue” approves **function-only whole fields plus prospective decorator
handoff**, retaining the seven prior families. No class-field reset, generic
type-parameter/comprehension/pattern reset, annotation/default split, further family,
public/API/profile/version work, production narrowing or full F3/G4 cutover.

Actual user-reported HEAD remains **`bd6d0a4`**, committed F3c6. F3c8 started
**DIRTY with completed UNCOMMITTED F3c7**, including the untracked tenth dictionary
patch. F3c8 is additional uncommitted/unstaged work. **No F3c7 Git commit or clean
initial F3c8 tree is attested.** Preserve all F3c7 working bytes and receipts.
Its earlier clean pre-F3c7 tree/absent-target handoff statements are historical only.

Private byte policy is **`python-ruff-private-byte-facts-10`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
API/wire schema, saved evidence and defaults remain unchanged. This eight-file
**docs-only slice**, not the whole implementation, runs no commands/scripts/Cargo/
tests/builds/cleanup or Git writes. Receipts below are main-reported, not gates
executed by this editor.

##### Architecture and API / Interfaces

Two closed, non-`Clone`, **ordered** scopes reuse the **unchanged** private
`SiblingConstructionScope`, single `Rc` owner and checked owner/ID/LIFO discipline.
They expose named phases, not a generic next/depth-reset capability.

| Private interface | Contract |
| --- | --- |
| `ParserBudget::begin_decorated_function_handoff(&self) -> PResult<DecoratedFunctionHandoffScope>` | At D, create engine and immediately perform first same-D transition to capture actual pre-decorator B_D; phase `Decorators` |
| `DecoratedFunctionHandoffScope::transition_to_function(&mut self, budget: &ParserBudget) -> PResult<()>` | Once, same D: save decorator maximum, restore B_D, enter `FunctionRemainder` |
| `DecoratedFunctionHandoffScope::finish(&mut self, budget: &ParserBudget) -> PResult<()>` | Max-join at D from decorators-only or function remainder; then `Finished` |
| `ParserBudget::begin_function_field_construction(&self) -> PResult<FunctionFieldConstructionScope>` | At F, immediately capture pre-header B_F; phase `Header` |
| `FunctionFieldConstructionScope::{begin_parameters, begin_return, begin_body}(&mut self, budget: &ParserBudget) -> PResult<()>` | Ordered same-F transitions `Header -> Parameters -> Return -> Body`, saving each completed maximum before restart from B_F |
| `FunctionFieldConstructionScope::finish(&mut self, budget: &ParserBudget) -> PResult<()>` | Only from `Body`, max-join at F before assembly, then `Finished` |

`TokenSource::begin_{decorated_function_handoff,function_field_construction}` returns
`PResult<Option<the corresponding scope>>`; legacy text returns `None`. Its concrete
adapters `transition_to_function` / `finish_decorated_function_handoff` accept
`&mut DecoratedFunctionHandoffScope`; `begin_function_{parameters,return,body}` /
`finish_function_field_construction` accept `&mut FunctionFieldConstructionScope`;
each returns `PResult<()>`. Byte adapters poll sticky source control before work;
invalid supplied legacy scopes are `InvalidState`, scope failure latches resource
failure. Invalid/out-of-order phases fail through `budget.update`; phase advances
**only after success**. This enforcement is **source-inspected, not exhaustively
runtime-tested for every invalid phase sequence**. No generic/public phase escape is added.

##### Data Flow

**Outer prospective handoff:** immediately after original `parse_decorators` entry
guard at **D**, **before any decorator work**, begin and capture B_D even though
declaration kind is not known. Existing decorator-sibling child scope/loop stays
unchanged and joins first. Only confirmed `Def`, or `Async` with peeked `Def`, may
transition once at D **before** the function call / async bump. This saves the full
decorator maximum and restores B_D. After the function returns, finish at D.
For **Class** and **invalid declarations**, finish **without transition**, before
class parsing or diagnostics/recursive recovery: all decorator charges remain.
Classes never receive a new reset, but prospective capture/control polls are new
and can change cancellation timing; do not claim their control timing is identical.

**Inner fields:** after original `parse_function_definition` entry guard at **F**,
before `Def` bump, capture B_F. Parse the whole **Header** (name, type parameters,
version diagnostics); then `begin_parameters` before **whole Parameters**. Existing
parameter child scope stays nested; each annotation/default remains indivisible.
Next `begin_return` before the **whole optional return** expression/box/diagnostics;
then `begin_body` before the colon and **entire body**, including compound headers,
all branches and nested scopes. Finish only from `Body`, after parsing it and
**before `StmtFunctionDef` assembly**.

Unlike the dictionary full-first-item rule, B_D/B_F are **pre-decorator/header**
baselines: the first completed phase is retained as a **saved maximum**, not kept
inside B. Original parse guards, work/512-byte charges, reserves and lifetimes
remain unchanged; new source-control polls are explicit. Checkpoints never fund
construction/cumulative budgets. Error `Drop` only max-merges without polling,
restoring a baseline or clearing terminal failure/cancellation.

##### Conditional proof and bounds

Use **R = max(current construction C, all active saved maxima)** through nested
scopes; whole independent fields compose by maximum, not serial parentage. The
existing **parse_statement entry S pays `StmtFunctionDef` on every saved field
path, including decorators**. The `parse_decorators` entry G pays `Decorator`;
the later function guard H need not pay that earlier saved decorator path.
Header identifiers/type-parameter containers and children have their own subparse
entries; `parse_parameters` pays its container, return expressions have their own
entries, and body/suite/statement guards pay their own nodes. H remains in B_F as
conservative extra charge. `Box`/`Option`/`Vec` are not semantic AST nodes; the
async struct update and `Stmt` variant do not create another AST parent.

This **extends only the existing conditional four-wrappers-per-entry argument**:
`4 * 256 + 1 = 1025`, **not a new full AST-height, hard stack/RSS or deadline
guarantee**. Active/construction defaults remain 256; unchanged single-owner
compile-time bound remains <=512 bytes. Cumulative work/storage/tokens/checkpoints/
diagnostics and peaks remain charged. No limit increase or whole-parser proof.

##### Edge Cases and focused evidence

- Plain/async/decorated/decorated-async functions; independent header/parameters/
  return/body maxima, deep decorator rejection before handoff, class-base and
  invalid-declaration conservative paths, largest phase positions and parent joins.
- Annotation/default stays one item; return-expression internals, whole body
  compound paths, nested functions, eight-family LIFO composition, recovery/faults,
  version diagnostics, BOM/CRLF/opaque comments, cancellation and quotas remain gated.
- **24 new parser tests PASS first try**, plus **five deliberately adapted older
  decorator/parameter contract tests**: focused **29 PASS / one oracle ignored by
  default**. All **228 byte parser/lexer tests PASS**. Adapted field-independence
  expectations are not deletion of real-depth safety.
- **Three new original-byte function-field helper witnesses matched first try**:
  opaque ordinary comments, BOM/CRLF and cp1252; rich calls after 17 literal padding
  arguments test aliases/header order and complete facts/IDs/diagnostics/raw replay.
- Visitor probe actually produced **19 matches / zero codec / one typed resource
  exactly [18]**. The old **[12, 18] assertion failed intentionally on changed
  membership**, main updated to **[18]**, then reran PASS **before** the broad gate.
  Do not call the first probe a pass. The single deep decorator at index **18**
  still resource-limits; this is not parity or authorization to raise bounds.

##### Example usage

```python
@decorate(item())
def owner[T: bound()](value: annotation() = default()) -> result():
    body()
```

Decorators hand off only after `def` is confirmed. Header, whole parameters,
optional return and whole body are ordered independent phases; annotation/default
are **not** split. Private tests compare bounded accepted AST/tokens through
`parse_module_checked` / `with_module`; trusted helper tests parse original bytes,
not executed/compiled target applications. No new public entry point or default.

##### Provenance and source closure

**Schema 11** adds `function_field_construction_experiment`, artifact
`vendor/ruff/patches/function-field-construction-experiment.patch`, exactly parser
`src/{byte,token_source}.rs` and `src/parser/statement.rs` beneath
`vendor/ruff/crates/ruff_python_parser/`. Reverse eleventh **first** to exact
**frozen UNCOMMITTED F3c7 WORKTREE** hashes/bytes, **not Git HEAD F3c6**. Main's
provenance owner reconstructed that input from Git `bd6d0a4` plus immutable tenth
patch and matched the schema-10 sidecar, **37,320 bytes**, SHA-256
`4e54e9ba5728154ce455c8d0c440b48789eb3d53e5619993fea7f60a6dc23abe`.
Only then reverse ten old layers. Preserve all ten patches/maps, including the
untracked tenth, 65 pristine anchors, F2 authored history/caps and eighth-layer
F3c4 WORKTREE history. No F3c7 Git commit is inferred.

| Eleventh-layer predecessor | Bytes | SHA-256 |
| --- | --- | --- |
| Authored `src/byte.rs` | 25,600 | `c0940cbc5fa30b13c642a9c6a5f9a36d81bceed01ebb83470b44915ddbde70a5` |
| `src/token_source.rs` | 33,137 | `9cd3bbadf3076cf9c8c5a01b73304f5e71b5448fa23c8655051af653d2c5c842` |
| `src/parser/statement.rs` | 156,447 | `7c1cd70863f9558aa20ad41275328d6525c0e3e363215d521ec71b4ffafe84e7` |

| Current artifact | Bytes | SHA-256 |
| --- | --- | --- |
| Provenance | 38,372 | `f2ff1d7148a9cde1d777ff288541798bf4839461e7a51a58d1b463caeca304db` |
| Eleventh patch | 12,674 | `11e3c8ca87c4848c7b2eeab5c379de063ce75fbd03bac53f29eb354e66a9c3ca` |
| Authored `src/byte.rs` | 29,670 | `7fb4ee4c53dcf786ff2df682a9623d765681e19d9888759b5260185253e3acfd` |
| `src/token_source.rs` | 37,578 | `e128f507dd89baa1883421dd97fc6cab38e7b2c0ae530c62724a7bcaaefa3679` |
| `src/parser/statement.rs` | 159,005 | `59fac68416433f7d87e8bfaf05d5642b44529668a2375d6b2e102d2f51a1eee5` |

Reported schema-11 live checker PASS: **97 files / 96 records / 67 Rust sources /
2,351,665 bytes**, **65 upstream + two authored**, **14 modified / 51 unchanged
upstream**; vendor tests **215 PASS**, no skips. Source inventory **283 verified**
(+test module and eleventh patch over 281). Provenance
integrity is not runtime/compatibility proof; no dependency/license expansion.

##### Final bounded implementation and delivery receipts

| Gate | Current main-reported status |
| --- | --- |
| Focused new/adapted contracts | **24 new PASS first try + five adapted PASS = 29 PASS**, one oracle ignored by default |
| Byte parser/lexer preservation | **228 PASS** |
| New helper oracle / membership rerun | **Three matched first try in focused and full gates** / corrected exact pin **[18] PASS** after old-pin failure described above, before the broad gate |
| Vendor tests / live checker | **215 PASS**, schema-11 closure as above |
| Normal / byte complete positives | **364 normal + 450 byte positives PASS**, separately counted, complete facts/IDs/diagnostics/raw unsorted replay; exact membership below |
| Broad Rust / API | **964 library PASS / 200 ignored** (440.74 s), including **257 legacy**, no core stack regression; **18 adapter + 8 engine PASS** |
| Ruff / explicit gates | **396 unique Ruff PASS = 370 ordinary + 26 opt-ins** across commands (the latter ignored in ordinary runs); **165 reference + 3 native + 26 Ruff = 194 explicit PASS**, including known-limit assertions, **not 194 parity matches** |
| Python discovery / isolation | **467 discovered: 454 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 467 unique tests**, not 467 discovery-lane passes |
| Source checker | **283 paths PASS** |
| Product fmt / all-target Clippy | Product fmt **CHECK PASS first try after product formatting**, no fixture fixes; all-target Clippy **`--no-deps -- -D warnings` PASS**; pre-existing vendor warnings remain visible |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, licenses; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships** |
| Fresh post-freeze consumer / snapshot | **PASS**: offline fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, ABI **0.1.5**, source-hash rechecks; tested snapshot and limits below |
| Guarded cleanup / follow-up | **PASS**: **1,398,530,048 estimated allocated bytes (~1.30 GiB)** removed; target absent, follow-up **`already_clean`**, no Cargo afterward |

Exact final comparison membership:

| Old byte group | Complete matches | Codec exclusions | Typed resources |
| --- | --- | --- | --- |
| 117 | **117** | 0 | 0 |
| 71 | **71** | 0 | 0 |
| 44 | **44** | 0 | 0 |
| 112 codec | **112** | 0 | 0 |
| 20 visitor | **19** | 0 | **1, exactly [18]** |
| Total | **363** | **0** | **1** |

All normal groups **117 / 71 / 44 / 112 / 20 = 364** matched separately. Former
visitor index **12** now matches complete facts in the full gate. Original-byte
positives **63 malformed-comment + eight families × three witnesses = 87** all
matched; together these establish **450 complete byte-positive comparisons**.
The remaining typed resource at **18 is not counted as a match**. The 24 new,
five adapted, 29 focused and 228 byte-prefix receipts overlap ordinary coverage;
do not add them to unique counts. The initial old-pin assertion failure and
successful exact-[18] rerun remain recorded above, not rewritten as first-probe PASS.

All owned temporary runs were cleaned, scratch parents empty, no owned temporary
artifacts retained. Repository guarded-cache cleanup also completed as recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
Fresh **105-package** consumer lock, **one `native_typescript_public_api_offline`
test**, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5** and
source-hash rechecks all passed.

| Tested source snapshot field | Value |
| --- | --- |
| SHA-256 | `a17f16ae1ea9aceb2b2b2a6f46b7b0444f2b9929cc69fecd8a326a2b78db7220` |
| Paths | **283** |
| Bytes | **12,811,984** |
| Identity kind | **`source_snapshot_not_git_commit`** |

The consumer attests **that tested source snapshot, not a Git revision or this
later receipt prose's bytes**. Do not label a changed post-receipt source hash
consumer-tested. The helper stopped and verified owned child groups, removed its
run, and the parent trap removed the scratch parent; the cache parent is empty.
No owned artifacts were retained.

**Main-reported guarded cleanup receipt: PASS.** Preflight found **zero blockers /
zero protected outputs**, reviewed normal `debug`/`tmp` only and no user outputs.
Guarded `--apply` removed **1,398,530,048 estimated allocated bytes (~1.30 GiB)**.
Target absent; follow-up **`already_clean`**. **No Cargo commands ran after guarded
cleanup**, including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was untouched; global caches,
toolchains, installed outputs and other projects were outside scope and unmodified.
No owned debug/test artifacts remain. These are fresh F3c8 delivery receipts, not
inherited F3c7 PASS.

All bounded private F3c8 implementation/delivery gates pass, **not production,
version policy, full F3/G4 or cutover approval**. The conditional proof and
source-inspected/non-exhaustive invalid-phase runtime coverage limits above remain.
**Docs frozen for main's final read-only Python/source, Git and helper checks,
without Cargo or rebuilding.** HEAD remains F3c6 `bd6d0a4`; both completed F3c7 and
new F3c8 remain **uncommitted/unstaged**, preserved from the **dirty** task start.
No F3c7 Git commit, Git writes, further families/class/profile/public/API/version
work, narrowing or cutover authorized. This docs-only slice runs no gates/cleanup.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs`: ordered typed
  phases, unchanged shared engine and control adapters.
- That crate's `src/parser/statement.rs`: prospective decorator dispatch and whole
  function-field boundaries; `src/parser/{mod,expression,pattern}.rs`: retained paths.
- `src/analysis/python_ruff/byte_function_field_tests.rs`, retained decorator/
  parameter tests; `src/analysis/python_parity/ruff_facts_batch.rs`: helper/pin gate.
- `src/analysis/python_ruff/{byte_facts,byte_fact_tests}.rs`,
  `src/analysis/python_ruff.rs`: private policy/consumer wiring.
- `vendor/ruff/{README.md,provenance.json,patches/function-field-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: closure/integrity.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c7 narrow plain dictionary-item continuation accounting

**Historical completed UNCOMMITTED F3c7 WORKTREE checkpoint follows.** Preserve
exact receipts/hashes and working bytes. All clean pre-F3c7 tree, policy,
authorization, validation and absent-target statements below describe that earlier
handoff, not current F3c8. HEAD is still F3c6 `bd6d0a4`; F3c8 started dirty with this
work (including the untracked tenth patch), not from a user-committed F3c7 revision.

##### Overview

**Current: all bounded private F3c7 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
User “continue” authorizes only plain DICT display **whole-item continuations**:
one complete key/colon/value or `**` unpack item. This seventh family retains
arguments, function/lambda parameters, decorators, plain expression sequences,
statement suites and match-case lists. No mapping-pattern, dictionary-comprehension,
generic-helper, recovery or declaration-field reset is enabled; other pattern,
class-pattern argument, comprehension/generator and type-parameter width remains
outside this authorization. No further family/public/version work, version
narrowing or full F3/G4 cutover is approved.

User-reported HEAD **`bd6d0a4`** (`f3 c6`) contains complete user-committed F3c6.
The initial tree before F3c7 was **clean**; F3c7 is uncommitted/unstaged. Prior
F3c6 handoff HEAD `7f1fc11`, uncommitted/cache statements and exact receipts below
are historical, not current validation. Preserve old hashes and the eighth patch's
frozen F3c4 WORKTREE predecessor history.

Private policy is **`python-ruff-private-byte-facts-9`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
API/wire schema, saved evidence and defaults remain unchanged. The receipts here
are main-reported, not independently executed by this docs editor. This **docs-only
slice**, not the whole F3c7 implementation, edits only the eight authorized docs
and runs no commands/scripts/Cargo/builds/tests or cleanup; no staging/commit/push.

##### Architecture and API / Interfaces

Closed, non-`Clone` **`DictionaryItemConstructionScope`** wraps private
`SiblingConstructionScope`. All seven families share its single `Rc` budget
owner, checked owner identity and ID/LIFO chain; this is not a generic reset API.

| Private interface | Contract |
| --- | --- |
| `ParserBudget::begin_dictionary_item_construction(&self) -> PResult<DictionaryItemConstructionScope>` | Begin at concrete dictionary helper depth D |
| `DictionaryItemConstructionScope::next_dictionary_item(&mut self, budget: &ParserBudget) -> PResult<()>` | Default engine transition at D+1; capture B once, save completed maximum, restore B only for later continuations |
| `DictionaryItemConstructionScope::finish(&mut self, budget: &ParserBudget) -> PResult<()>` | At D, max-join and close |
| `TokenSource::begin_dictionary_item_construction(&mut self) -> PResult<Option<DictionaryItemConstructionScope>>` | Poll byte control; legacy text returns `None` |
| `TokenSource::{next_dictionary_item_construction, finish_dictionary_item_construction}(&mut self, scope: &mut DictionaryItemConstructionScope) -> PResult<()>` | Poll sticky control before transition; scope failure latches resource failure; a supplied legacy scope is invalid state |

##### Data Flow

Dispatch parses the first full key/value or unpack value **before** concrete
`parse_dictionary_expression(key, value, start)`. That helper retains its entry
guard at D, initial comma handling, reserve and push of the **complete first
`DictItem`**. Only then begin the scope. Unchanged
`parse_comma_separated_list(RecoveryContextKind::DictElements, FnMut)` adds its
existing guard; each callback transitions at **D+1 before `DoubleStar` detection,
reservation or expression parsing**.

The first callback captures the **fully charged first key/value or unpack +
enclosing prefix + generic-helper entry** as B. The first item is never
retroactively forked/refunded; zero callbacks never decrease construction. Each
later callback constructs one fresh independent `DictItem`: key + colon + value
and its recovery are indivisible, or `**` plus its bitwise-OR-precedence-restricted
value is indivisible. Do not reset between those parts or adopt a previous item.
Finish at D after the generic guard drops, **before `Rbrace` and `ExprDict`**.
No generic helper, recovery grammar, dict-comprehension branch or field reset changes.

##### Conditional proof and bounds

The baseline conservatively retains the entire first item and enclosing path;
completed continuation siblings contribute a maximum, not a parent chain. Genuine
composed/deep-first paths remain charged. During nested forks use
**max(current, all active saved maxima)**, not the scalar alone. The existing
four-wrappers-per-entry argument gives only the **conditional** `4 * 256 + 1 = 1025`
envelope, **not a new full AST-height, hard stack/RSS or deadline proof**.
Active/construction defaults remain 256 and the shared-owner compile-time bound
remains <=512 bytes. Work/storage/tokens/checkpoints/diagnostics and peaks remain
cumulative. Source control precedes decreases; error `Drop` max-merges without
polling, baseline reset or clearing terminal failure. Checkpoints never refund
construction. No limit increase, diagnostic waiver, repair or new failure
certificate is part of this family.

##### Edge Cases and focused evidence

- Wide literal pairs/unpacks/mixed items, empty/single/trailing-comma forms,
  deepest first/middle/last items, full first-key/value/unpack retention, whole
  continuation key/value charging, parent/postfix/binary joins and seven-family
  LIFO composition are covered by synthetic AST/token differentials.
- Malformed colon/value/comma/closer and re-lex paths, both diagnostic channels,
  BOM/CRLF/opaque comments, cancellation and reduced cumulative quotas retain
  zero validated callbacks on rejection. Mapping patterns, comprehensions,
  generators/types and OR-fold controls remain conservative.
- **22 new parser tests PASS**. The composition fixture initially failed the
  intended two-cycle positive with **24**, then **16**, attributes. Final **8**
  attributes give a two-cycle positive and eight-cycle resource rejection under
  unchanged 256 bounds. This was a fixture correction, not limits/core changes;
  do not claim first-try parser-test success.
- **Three original-byte helper witnesses, widths 129 / 160 / 200, all matched
  first try**: malformed ordinary comments, UTF-8 BOM/CRLF and cp1252/CRLF;
  mixed key/value/unpack items with small ordinary children and sparse hidden
  labels after 17 literal padding arguments. Complete facts/IDs/diagnostics/raw
  unsorted replay are compared, not a repaired-source control.
- Exact visitor resource pins remain **[12, 18]**; DICT continuation accounting
  does **not** claim to close them. Static review suggests declaration-field
  accumulation and a deep internal decorator path, **not a runtime counter trace**;
  the typed `ResourceLimit` enum alone cannot distinguish their causes.

##### Example usage

```python
value = {first_key(): first_value(), next_key(): next_value(), **tail()}
```

The first full pair stays in B. Subsequent pair and unpack are whole continuation
items; the colon is not a fork boundary. Private tests call `parse_module_checked`
with PY312/AST-only options and unchanged limits, comparing bounded accepted
AST/tokens through `with_module`. Helper original-byte comparisons are separate;
no target application is compiled, imported or executed.

##### Provenance and source closure

**Schema 10** adds `dictionary_item_construction_experiment`, artifact
`vendor/ruff/patches/dictionary-item-construction-experiment.patch`, covering exactly
parser `src/{byte,token_source}.rs` and `src/parser/expression.rs` beneath
`vendor/ruff/crates/ruff_python_parser/`. Reverse tenth **first** to exact F3c6
**`bd6d0a4`** hashes/byte counts, then nine old layers. Keep all nine earlier patches/
maps, 65 pristine anchors and historical F2 authored predecessors frozen; the
eighth-layer F3c4 WORKTREE input is not rebased. Dependencies/manifests/lockfile/data
remain unchanged. Caps stay 100 records, 2 MiB/file, 4 MiB total, 128 KiB sidecar.

| Tenth-layer predecessor | Bytes | SHA-256 |
| --- | --- | --- |
| Authored `src/byte.rs` | 24,726 | `b641451b065a0c56bfaa939304317ea9353790261059c65c7ea7c97f8e2a3e79` |
| `src/token_source.rs` | 31,355 | `022d758e1109106d57bf0a50bb07399ece089e7f089394d80fbe9997521e435b` |
| `src/parser/expression.rs` | 122,850 | `ee0dd36f33b1b31f1c2e88e661d30f08bd171b2cbe130ab0e657a350746f4511` |

| Current artifact | Bytes | SHA-256 |
| --- | --- | --- |
| Provenance | 37,320 | `4e54e9ba5728154ce455c8d0c440b48789eb3d53e5619993fea7f60a6dc23abe` |
| Tenth patch | 5,006 | `d4a38ca88fcb986c8778a43fb90a588f4c88b0d2412ec7614fffa61710fdaa31` |
| Authored `src/byte.rs` | 25,600 | `c0940cbc5fa30b13c642a9c6a5f9a36d81bceed01ebb83470b44915ddbde70a5` |
| `src/token_source.rs` | 33,137 | `9cd3bbadf3076cf9c8c5a01b73304f5e71b5448fa23c8655051af653d2c5c842` |
| `src/parser/expression.rs` | 123,599 | `e9518672e4837921a3ec928afb8fddafa5d60ed8aa04ddd33e8033615deb4494` |

Reported schema-10 checker PASS: **96 files / 95 records / 67 Rust sources /
2,324,454 bytes**, **65 upstream + two authored**, **14 modified / 51 unchanged
upstream**; vendor tests **198 PASS**, no skips. Source inventory **281 verified**
(+`byte_dictionary_tests.rs` and tenth patch over 279).
Provenance integrity does not prove runtime behavior or compatibility.

##### Final bounded implementation and delivery receipts

| Gate | Current main-reported status |
| --- | --- |
| Architecture read-only review | No material finding reported; narrow conditional proof only; core frozen |
| New dictionary parser tests | **22 PASS**, after composition fixture corrections above |
| New actual-helper original-byte oracle | **Three matched first try**, complete outputs/raw replay; passed again in the full gate, no oracle fixture correction |
| Vendor tests / checker | **198 PASS**, schema-10 closure as above |
| Normal / byte complete positives | **364 normal + 446 byte positives PASS**, separately counted, complete arrays/facts/IDs/diagnostics/raw unsorted replay; membership below |
| Broad Rust / API | **940 library PASS / 199 ignored** (439.91 s), full suite once, including all six prior ordinary families and **257 legacy**, no core stack regression; **18 adapter + 8 engine PASS** |
| Ruff / explicit gates | **371 unique Ruff PASS = 346 ordinary + 25 opt-ins** across commands; **165 reference + 3 native + 25 Ruff = 193 explicit PASS**, including known-limit assertions, **not 193 parity matches** |
| Python discovery / isolation | **450 discovered: 437 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 450 unique tests**, not 450 discovery-lane passes |
| Source checker | **281 paths PASS** |
| Product fmt / all-target Clippy | Product fmt **CHECK PASS** after format-only test fix; all-target Clippy **`--no-deps -- -D warnings` PASS**; pre-existing vendor warnings remain visible |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, licenses; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships** |
| Fresh post-freeze consumer / snapshot | **PASS**: offline fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, ABI **0.1.5**, source-hash rechecks; exact tested snapshot and limits below |
| Guarded cleanup / follow-up | **PASS**: **1,414,365,184 estimated allocated bytes (~1.32 GiB)** removed; target absent, follow-up **`already_clean`**, no Cargo afterward |

Exact final comparison membership:

| Old byte group | Complete matches | Codec exclusions | Typed resources |
| --- | --- | --- | --- |
| 117 | **117** | 0 | 0 |
| 71 | **71** | 0 | 0 |
| 44 | **44** | 0 | 0 |
| 112 codec | **112** | 0 | 0 |
| 20 visitor | **18** | 0 | **2, exactly [12, 18]** |
| Total | **362** | **0** | **2** |

All normal groups **117 / 71 / 44 / 112 / 20 = 364** matched complete arrays and
raw replay separately. Original-byte positives **63 malformed-comment + seven
families × three wide witnesses = 84** all matched; with the old byte groups,
**446 complete byte-positive comparisons** passed. The two exact typed resources
remain **unchanged and are not matches**. Repeated focused/full runs do not add
unique tests or comparisons.

**Run-accounting:** an initial fmt check failed **before** the broad suite; the
format-only test correction and later fmt check passed. This was not a failed
Rust suite. The new parser composition fixture's 24 -> 16 -> 8 attributes changed
only test input, not the 256 default or core; all 22 tests passed after that fix.
The three dictionary helper witnesses needed no oracle-fixture fixes and passed
again in the full gate. The Python owned scratch run was safely cleaned without
issue; its parent is empty. This is separate from the completed repository cache
cleanup recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
Fresh **105-package** consumer lock, **one `native_typescript_public_api_offline`
test**, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5** and
source-hash rechecks all passed. Tested snapshot:
`38d66650f77ced2d1f7c9ee9d51e64fd8d84d5afeec853b66a826e2e15daecfa`,
**281 paths / 12,710,068 bytes**, explicitly **`source_snapshot_not_git_commit`**.
This attests the tested source snapshot, **not a Git revision or this later
receipt prose's bytes**. Main's final source hash after these edits will differ;
do not label that later snapshot consumer-tested. The helper stopped and verified
owned child groups, removed its run directory, and the parent trap removed the
owned scratch parent; the scratch cache parent is empty.

**Main-reported guarded cleanup receipt: PASS.** Preflight found **zero blockers /
zero protected outputs**, reviewed normal `debug`/`tmp` only and no user outputs.
Guarded `--apply` removed **1,414,365,184 estimated allocated bytes (~1.32 GiB)**.
Target absent; follow-up **`already_clean`**. **No Cargo commands ran after guarded
cleanup**, including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was untouched. Global caches,
toolchains/installs and other projects were outside scope and unmodified. No
owned debug/test artifacts were retained. These are fresh F3c7 delivery receipts,
not inherited F3c6 PASS.

All bounded private F3c7 implementation/delivery gates pass, **not production,
full F3/G4, public/version/profile work or cutover approval**. **Docs frozen for
main's final read-only Python/source, Git and helper checks, without Cargo or
rebuilding.** HEAD remains `bd6d0a4`, F3c7 uncommitted/unstaged; no staging/commit/
push. No additional families/public/version/production cutover work is authorized.
This docs-only slice performs no commands, gates or cleanup.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs`: typed scope,
  shared owner/LIFO engine and sticky-control adapters.
- That crate's `src/parser/{expression,mod,pattern}.rs`: concrete dictionary
  dispatch/continuations, unchanged generic helper and conservative pattern path.
- `src/analysis/python_ruff/byte_dictionary_tests.rs` and retained byte-family tests;
  `src/analysis/python_parity/ruff_facts_batch.rs`: original-byte helper witness/pins.
- `src/analysis/python_ruff/{byte_facts,byte_fact_tests}.rs`,
  `src/analysis/python_ruff.rs`: private policy/consumer wiring.
- `vendor/ruff/{README.md,provenance.json,patches/dictionary-item-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: integrity/closure.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c6 narrow match-case list construction accounting

**Historical F3c6 handoff follows.** Complete F3c6 is now user-committed at
`bd6d0a4` (`f3 c6`). All HEAD `7f1fc11`, uncommitted/initial-tree, authorization,
policy, validation and cache statements below describe that earlier handoff only,
not current F3c7. Preserve exact receipts/hashes and old patch predecessor history;
no historical consumer/cache PASS validates F3c7.

##### Overview

**Current: all bounded private F3c6 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.**
User “continue” approves only the list of whole `MatchCase` siblings in
`Parser::parse_match_case_blocks`, retaining arguments, function/lambda parameters,
decorators, plain list/tuple/set expression sequences and statement suites. It does
**not** authorize pattern width, class-pattern argument lists, mapping patterns,
dictionaries, comprehensions, generators, type-parameter lists or generic resets.
Existing support for small children is not new width optimization of those families.

User-reported HEAD **`7f1fc11`** (`f3 c3 complete`) now contains complete
user-committed F3c4 and F3c5. The initial tree before F3c6 was **clean**; new F3c6
is uncommitted/unstaged, no staging/commit/push. Preserve exact historical receipts
below, including the eighth patch's frozen **F3c4 WORKTREE** input: that history
does not become a new Git-predecessor claim because both slices are now committed.

Private policy is **`python-ruff-private-byte-facts-8`**. Normal
`python-ruff-private-facts-7` / `python-ruff-private-5-py312-visitor-patterns`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
API/schema, saved evidence, default and versions remain unchanged. No future
Python-version narrowing, further families/public/version work or full F3/G4
cutover is authorized. Receipts here are coordinator-reported; this eight-file
docs-only task runs no commands/scripts/Cargo/builds/tests or cleanup.

##### Architecture and API / Interfaces

Closed, non-`Clone` **`MatchCaseConstructionScope`** wraps the same private
`SiblingConstructionScope` used by the five retained families. The six-family
engine shares one `Rc` budget owner with checked owner identity, scope IDs and
LIFO nesting (suite scopes retain distinct indented/inline wrappers).

| Private interface | Contract |
| --- | --- |
| `ParserBudget::begin_match_case_construction(&self) -> PResult<MatchCaseConstructionScope>` | Begin at direct loop depth D |
| `MatchCaseConstructionScope::next_match_case(&mut self, budget: &ParserBudget) -> PResult<()>` | At D, check owner/LIFO, capture baseline B once, save completed maximum and restore B for later whole cases |
| `MatchCaseConstructionScope::finish(&mut self, budget: &ParserBudget) -> PResult<()>` | At D, max-join and close |
| `TokenSource::begin_match_case_construction(&mut self) -> PResult<Option<MatchCaseConstructionScope>>` | Poll byte-source control before begin; legacy text returns `None` |
| `TokenSource::{next_match_case_construction, finish_match_case_construction}(&mut self, scope: &mut MatchCaseConstructionScope) -> PResult<()>` | Poll sticky control before transitions; scope failure latches resource failure; supplied legacy scope is invalid state |

##### Data Flow

`parse_match_statement` parses the subject, then `parse_match_body` handles the
newline/indent and calls the concrete case-list helper. After its unchanged entry
guard at **D**, `parse_match_case_blocks` keeps the existing **`!Case` diagnostic
and early return before scope creation**. Begin after that check and before the
handwritten loop. Each iteration checks progress, transitions at D, reserves and
pushes a fresh `parse_match_case()` result into `Vec<MatchCase>`.

One item includes **the whole pattern + optional guard + body**, nested headers,
suites, speculation and recovery. It never adopts an earlier case; never reset
between its parts. B retains the subject, match-body and enclosing prefix. Nested
suite/case scopes join in LIFO order. Finish at D **before return**, the caller's
`Dedent`, match-version diagnostic and `StmtMatch` construction. No generic helper,
entry guard/work/512-byte charge or pattern OR-fold recovery precharge changes.

Source control precedes any decrease. Error `Drop` max-merges only, without polling,
restoring B or clearing terminal failure/cancellation. Checkpoints do not refund
construction or cumulative work. Both diagnostic channels still gate AST access;
no source repair, diagnostic waiver or fabricated exception certificate is added.

##### Conditional proof and bounds

Fresh whole cases are flat vector siblings, not parent chains. Their maximum
retained path composes with the fully charged enclosing prefix; during forks use
**max(current, all active saved maxima)**, not the scalar alone. The existing
four-wrappers-per-entry argument gives the **conditional** `4 * 256 + 1 = 1025`
envelope only, **not a new full AST-height, hard stack/RSS or deadline proof**.
Active depth/construction defaults remain 256, the shared-owner compile-time
assertion remains <=512 bytes, and cumulative work/storage/tokens/checkpoints/
diagnostics and peaks remain charged. No limits are raised or waived.

##### Edge Cases and test evidence

- New synthetic tests cover wide simple/guarded cases, all case fields/order,
  inline/indented bodies, missing-case early returns, deepest case first/middle/
  last, retained subject/enclosing prefixes, indivisible pattern/guard/body,
  nested matches/suites and all six families sharing the owner.
- Deep attributes, OR-fold and pattern width, dictionary/comprehension/generator/
  type-parameter controls remain resource-limited. Recovery, ambiguous `match`
  fallback/`with` speculation, pre-PY310 version errors, source faults, cancellation
  and reduced cumulative quotas must not expose rejected ASTs or refund work.
- **22 new parser tests PASS** after a fixture's **24 attributes -> 16** correction,
  not a code/limit increase. Initial new helper-oracle fixtures hit cumulative
  `ResourceLimit`; fixes made children smaller: 17 literal padding arguments,
  decorated functions in only three cases, and 197 plain patterns in the 200-case
  witness. Do not claim first-try success or change the bounds to fit fixtures.
- Three actual-helper **original-byte** witnesses at widths **129 / 160 / 200**
  matched complete facts/IDs/diagnostics/raw replay: module, BOM+CRLF function,
  and cp1252+CRLF class. Only the case list is wide; sparse labelled children
  still test replay beyond rendering caps and import/header ordering.
- The visitor-20 probe now has **18 matches / zero codec exclusions / two typed
  resources, exactly [12, 18]**. Former case-list resource index **3** now matches.
  Full explicit preservation now passed with that exact membership; resources
  remain known limits, not parity matches.

##### Example usage

```python
match subject():
    case 0 if ready():
        first()
    case Record(field=value):
        second()
```

The two whole cases are siblings. The second pattern's own arguments are **not**
newly width-optimized. Private tests use `parse_module_checked` with PY312/AST-only
options and unchanged `ByteParseLimits`; successful `with_module` callbacks compare
complete AST/tokens against the legacy parser for bounded fixtures. Original-byte
helper comparisons are separate; no target code is compiled, imported or executed.

##### Provenance and source closure

**Schema 9** adds `match_case_construction_experiment` and ninth artifact
`vendor/ruff/patches/match-case-construction-experiment.patch`, covering exactly
parser `src/{byte,token_source}.rs` and `src/parser/statement.rs` under
`vendor/ruff/crates/ruff_python_parser/`. Reverse ninth **first** to exact committed
F3c5 **`7f1fc11`** hashes/byte counts, then the unchanged eight earlier layers.
All eight old patches/maps, 65 pristine anchors, F2 authored predecessor metadata,
dependencies/manifests/lockfile/data remain unchanged. Eighth-layer input remains
the historical frozen F3c4 WORKTREE, not a rebased Git input.

| Ninth-layer predecessor | Bytes | SHA-256 |
| --- | --- | --- |
| Authored `src/byte.rs` | 23,894 | `0f066578c1c3b7232c3125f77a99f2e7fc8e9cb034fed851c9dc936d265b5e27` |
| `src/token_source.rs` | 29,618 | `57f2d1e6329ba09c670b86fd5c58a3ab5f89c61437fdd04811e8b2cecfa7c724` |
| `src/parser/statement.rs` | 155,342 | `ab3cabb262f641feb36b9038d616998714ecacf3d746f23b46d440e76c4ef83f` |

| Current SHA-256 anchor | Value |
| --- | --- |
| Provenance | `6ab587adca237c8b6002db35efcb1dfa1e83fda61a924437f92f38521213034c` |
| Ninth patch | `a1a533f80cc28221191ed44636a34c903dd1b6d37e3408fbe8984ecbdd540d8a` |
| Authored `src/byte.rs` | `b641451b065a0c56bfaa939304317ea9353790261059c65c7ea7c97f8e2a3e79` |
| `src/token_source.rs` | `022d758e1109106d57bf0a50bb07399ece089e7f089394d80fbe9997521e435b` |
| `src/parser/statement.rs` | `7c1cd70863f9558aa20ad41275328d6525c0e3e363215d521ec71b4ffafe84e7` |

Reported live schema-9 checker: **95 files / 94 records / 67 Rust sources / 2,313,006
bytes**, **65 upstream + two authored**, **14 modified / 51 unchanged upstream**;
vendor tests **181 PASS**. Caps remain 100 records, 2 MiB/file, 4 MiB total,
128 KiB sidecar. Source inventory **279 paths verified** (+new test module
and ninth patch over 277). Integrity is not
runtime/parity proof; no dependency/license/public contract expansion.

##### Final bounded implementation and delivery receipts

| Gate | Current coordinator-reported status |
| --- | --- |
| New case-list parser tests | **22 PASS** after fixture correction above |
| Implementation review | No material finding reported; conditional proof only |
| New original-byte helper oracle | **Three matched**, widths 129/160/200, after cumulative-quota fixture corrections |
| Visitor exact membership | **18 matched / 0 codec / 2 resources [12, 18]**, verified in the full explicit gate; former case-list index 3 now matches |
| Vendor tests / live checker | **181 PASS** / schema-9 closure as above |
| Complete positive totals | **443 byte positives PASS = 362 old-byte + 81 original-byte; all 364 normal comparisons matched**; complete facts/IDs/diagnostics/raw unsorted replay |
| Full library / API | **918 library PASS / 198 ignored** (442 s), including **257 legacy**, no overflow; **18 adapter + 8 engine PASS** |
| Private Ruff / explicit gates | **348 unique Ruff PASS = 324 ordinary via full suite + 24 opt-ins** across commands; **165 reference + 3 native + 24 Ruff = 192 explicit PASS**, including known-limit assertions, **not all parity** |
| Python discovery / isolation | **433 discovered: 420 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips; lanes cover **all 433 unique tests**, not 433 discovery-lane passes |
| Source checker | **279 paths PASS** |
| Package fmt / all-target Clippy | Product fmt check **PASS**; all-target Clippy **`--no-deps -- -D warnings` PASS**; pre-existing vendor warnings remain visible |
| Reference / data gates | **All PASS**: Unicode **190,293 name probes**; codecs **70 tables / 445 names / 326 exact aliases**, license checks; visitor **20 witnesses / 111 classes / 147 node-bearing fields**; byte **219 outcomes / 20 debug cases / 53 relationships** |
| Fresh post-freeze checkout consumer / snapshot | **PASS**: fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, ABI **0.1.5**, source-hash rechecks; exact snapshot/limits below |
| Guarded cleanup / follow-up | **PASS**: **1,413,816,320 estimated allocated bytes (~1.32 GiB)** removed; target absent, follow-up **`already_clean`**, no Cargo afterward |

Final complete positive membership:

| Old byte group | Complete matches | Codec exclusions | Typed resources |
| --- | --- | --- | --- |
| 117 | **117** | 0 | 0 (indices `[]`) |
| 71 | **71** | 0 | 0 |
| 44 | **44** | 0 | 0 |
| 112 codec | **112** | 0 | 0 |
| 20 visitor | **18** | 0 | **2, exactly [12, 18]** |
| Total | **362** | **0** | **2** |

All normal groups **117 / 71 / 44 / 112 / 20 = 364** matched separately.
Original-byte positives **63 malformed-comment + six families × three wide
witnesses = 81** all matched. Together with the old byte groups, **443 complete
byte-positive comparisons** passed; the two resource exclusions are **not matches**.
Do not add overlapping ordinary/focused/probe runs as extra unique tests.

**Run-accounting and temporary-artifact receipts:** an earlier main focused run
timed out at 120 s with partial output; it is **not** a pass. The later full root
run passed as recorded above. The Python run's trap was corrected after use of
zsh's read-only `status` variable; shutdown verification found no children, the
exact owned run was removed and its parent is empty. A duplicate one-shot trap
`rmdir` encountered an already-absent directory; child shutdown/absence were
verified and no owned artifacts remain. This temporary-run cleanup is separate
from the completed repository guarded-cache cleanup recorded below.

**Main-reported fresh post-freeze offline checkout consumer receipt: PASS.**
Fresh **105-package** consumer lock, **one `native_typescript_public_api_offline`
test**, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5** and
source-hash rechecks all passed. Tested snapshot:
`3f71d7611eae157bbf1f801c50f56bb4c79994980d90ef5eb59f36f4673b85b3`,
**279 paths / 12,638,111 bytes**, explicitly **`source_snapshot_not_git_commit`**.
This attests the tested source snapshot, **not a Git revision or this later
final-receipt prose's bytes**. Owned scratch children were stopped, the helper
removed its owned run, and the parent trap removed the scratch parent; the cache
parent is empty. No owned artifacts were retained.

**Main-reported guarded cleanup receipt: PASS.** Preflight found **zero blockers /
zero protected outputs**, reviewed normal `debug`/`tmp` only and no user outputs.
Guarded `--apply` removed **1,413,816,320 estimated allocated bytes (~1.32 GiB)**.
Target absent; follow-up **`already_clean`**. **No Cargo commands ran after guarded
cleanup**, including after these receipt-only edits. Protected
`.ideomancer/dev-artifacts/javascript-worker` was retained untouched; global
caches, toolchains, installed binaries and other projects were unmodified. No
owned debug/test artifacts remain. These are fresh F3c6 delivery receipts, not
inherited F3c5 PASS.

All bounded private F3c6 implementation/delivery gates pass, **not production,
full F3/G4, version policy or cutover approval**. **Docs frozen for main's final
read-only Python/source, Git and helper checks, without Cargo or rebuilding.**
HEAD remains `7f1fc11`, containing user-committed F3c4+F3c5; new F3c6 remains
uncommitted/unstaged after the clean initial tree. No staging/commit/push, further
families/public/version work or cutover is authorized. This docs-only task runs
no commands/scripts/builds/tests or cleanup.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs`: typed scope,
  shared LIFO budget and sticky-control adapters.
- That crate's `src/parser/{statement,pattern,mod}.rs`: concrete loop/callers,
  unchanged pattern recovery precharges and generic helpers.
- `src/analysis/python_ruff/byte_match_case_tests.rs`, retained
  `byte_{argument,parameter,decorator,sequence,suite,parser}_tests.rs` in that directory.
- `src/analysis/python_parity/ruff_facts_batch.rs`: original-byte helper witness,
  raw replay and exact domain pins; `src/analysis/python_ruff/{byte_facts,byte_fact_tests}.rs`
  and `src/analysis/python_ruff.rs`: private policy/consumer wiring.
- `vendor/ruff/{README.md,provenance.json,patches/match-case-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: closure/integrity.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c5 narrow whole-statement suite construction accounting

**Historical F3c5 handoff follows.** F3c4 and F3c5 are now user-committed together
at `7f1fc11`; all HEAD/uncommitted/initial-tree, authorization, policy, validation
and cache statements below describe the earlier handoff only, not current F3c6.
Preserve exact receipts and the eighth patch's F3c4 WORKTREE predecessor history;
the later commit does not rebase that input or validate F3c6 delivery.

##### Overview

**Current: all bounded private F3c5 implementation/delivery gates PASS. Docs frozen
for main's final read-only checks, without rebuilding.** User
“continue” authorizes only whole-`Stmt` sibling accounting in indented
`Parser::parse_block` and inline-colon `Parser::parse_simple_statements` sequences.
The latter helper also serves ordinary simple-statement lines. Retain the four
prior families: arguments, function/lambda parameters, decorators and plain
list/tuple/set expression sequences. No match-case **list**, pattern, dictionary,
comprehension, generator, type-parameter or generic-helper reset is enabled.
Match-case bodies use ordinary suites; this does not optimize the case list.
Pattern OR-fold recovery precharges remain unchanged.

User-reported HEAD remains **`85e9b40`**, committed F3c3. The starting worktree was
**dirty with completed, uncommitted F3c4**, not clean and not a new user commit.
F3c5 is additional uncommitted, unstaged work; F3c4 also remains uncommitted and
unstaged. Preserve all prior work/receipts, including
the untracked seventh sequence patch. No staging, commit or push occurred in this
docs task. Receipts below are coordinator-reported, not independently executed
by this editor, which edits only the eight authorized docs and runs no commands,
scripts, Cargo, builds, tests or cleanup.

Private byte policy is **`python-ruff-private-byte-facts-7`**, distinct from normal
`python-ruff-private-facts-7`. Normal syntax policy remains
`python-ruff-private-5-py312-visitor-patterns`. Production
`python-static-8-generic-facts`, selected Python >=3.12 helper, public API/schema,
saved evidence, default and versions remain unchanged. Full F3/G4, compatibility,
version policy and cutover stay open; no further family/public/version work is
authorized.

##### Architecture and API / Interfaces

The closed, non-`Clone` typed wrappers are exactly
**`IndentedSuiteConstructionScope`** and **`InlineSuiteConstructionScope`**
(indented/inline suite scopes). Both wrap the same private
`SiblingConstructionScope` as the retained families, with one `Rc` budget owner,
owner-identity checks and a checked-ID LIFO chain. They are not generic reset
capabilities and use no `RefCell` borrow/panic workaround.

| Private interface | Contract |
| --- | --- |
| `ParserBudget::begin_indented_suite_construction(&self) -> PResult<IndentedSuiteConstructionScope>` | Begin at vector depth Dv |
| `ParserBudget::begin_inline_suite_construction(&self) -> PResult<InlineSuiteConstructionScope>` | Begin at inline helper depth D |
| `IndentedSuiteConstructionScope::next_statement(&mut self, budget: &ParserBudget) -> PResult<()>` | Owner/LIFO check; transition at Dv+1 |
| `InlineSuiteConstructionScope::next_statement(&mut self, budget: &ParserBudget) -> PResult<()>` | Owner/LIFO check; transition at D |
| Each wrapper's `finish(&mut self, budget: &ParserBudget) -> PResult<()>` | Max-join and close at its begin depth |
| `TokenSource::begin_{indented,inline}_suite_construction(&mut self)` | `PResult<Option<...ConstructionScope>>`; legacy text returns `None`, byte input polls control before beginning |
| `TokenSource::{next,finish}_{indented,inline}_suite_construction(&mut self, scope: &mut ...ConstructionScope) -> PResult<()>` | Poll sticky source control before a transition; supplied legacy scope is invalid state; scope failure latches resource failure |

Brace notation above denotes the two concrete typed method sets, not a generic
API. On the first transition, capture the fully charged baseline **B** once;
before each later sibling save the completed maximum and restore B. B includes
enclosing headers/decorators/parameters and earlier branch maxima. A whole `Stmt`
includes compound headers, all branches, nested bodies, speculation and recovery;
never reset between those parts or adopt a former `Stmt` from the fresh `Vec<Stmt>`.

##### Data Flow

**Indented:** after `parse_block`'s entry guard at D and `Indent` consumption,
a local **lexical vector block** reproduces the old `parse_list_into_vec` entry
guard at **Dv = D+1**, `Vec::new`, reserve and push operations. The old helper's
callback is `Fn` and cannot mutably capture the scope. Instead, unchanged
`parse_list(RecoveryContextKind::BlockStatements, FnMut)` supplies its existing
guard at **D+2 = Dv+1**, transitions immediately before reserve/push of a fresh
`parse_statement()`, and keeps the original recovery loop. After that guard drops,
finish at Dv **before** the lexical vector guard drops. Then expect `Dedent` at D.
All three old entry-work/512-byte charges and their drop timing are preserved;
no generic helper signature, flag or reset changes.

**Inline:** after the existing `parse_simple_statements` guard at D, begin the
scope and transition at D before the **whole** `parse_simple_statement`, including
reserve/push, semicolon handling and per-item diagnostics. Finish at D after the
loop **before the common newline check**. Both helpers join before parent
Dedent/newline handling or future continuations, not midway through a statement.

Both diagnostic channels still gate AST access. Byte-source control is checked
before any decrease; checkpoints restore lexical/parser state, **not** construction
budgets. Error `Drop` only max-joins (and enforces owner-chain unwind): it does not
poll, restore B or clear sticky failure/cancellation. Discarded speculative work
is not refunded.

##### Proof and bounds

Fresh vector siblings do not adopt prior statement trees. Their retained path is
bounded by the maximum whole-item path, while the baseline preserves the enclosing
prefix. During nested forks use **max(current, all active saved maxima)**, not the
current scalar alone. Join restores this maximum before parent construction.
The existing four-wrappers-per-entry argument gives only the **conditional**
`4 * 256 + 1 = 1025` envelope; this is not a new full AST-height proof or a hard
stack/RSS/deadline guarantee. Synthetic `Stmt`/`Expr` height witnesses are narrower
than all auxiliary AST nodes and machine frames.

Active parser depth and construction-entry defaults remain **256**. Cumulative
work/allocation/checkpoint/diagnostic quotas and recorded peaks stay monotonic.
The single budget-owner compile-time size assertion remains **<=512 bytes**;
scope handles clone that owner, not per-sibling heap budgets. No bound is raised
or waived, and no failure certificate, source repair or full compatibility claim
is introduced.

##### Edge Cases

- Wide indented and inline bodies; empty/recovery exits; nested compound statements
  and branches; deep enclosing headers/decorators/parameters; deepest sibling in
  first/middle/last position; parent continuations after join.
- Malformed/missing separators, newlines and dedents, re-lex/speculation,
  cancellation and quota failures must preserve sticky control and zero validated
  callbacks on rejection. Raw-byte comments remain opaque; non-comment faults do not.
- The former F2 nested **24-statement** width rejection is now a positive AST
  body-length-24/monotonic-work assertion, with a new deep **64-attribute** resource
  rejection. Old non-enabled-suite width assertions are replaced by case-list,
  dictionary and comprehension width controls, not deleted depth safety.
- Exact domain pins were finalized **before** the full explicit gate. Visitor
  index **13** (`met`, order-only) now matches; only one of the prior four resource
  outcomes improves. Indices **[3, 12, 18]** remain typed `ResourceLimit`, not parity.
  All three new actual-helper original-byte wide-200 suite witnesses (indented
  function, inline function, cp1252/CRLF class body) matched complete outputs.

##### Example usage

```python
def indented():
    first()
    if ready():
        nested()
    last()

def inline(): first(); second(); third()
```

The indented body's three whole statements are siblings; the `if` header and
nested body remain one item. The inline body has three simple-statement items.
These are syntax/accounting examples, not execution or CPython parity evidence.
Private checked-byte tests call `parse_module_checked` with PY312/AST-only options
and unchanged `ByteParseLimits`, comparing AST/tokens only through `with_module`
after successful admission; there is no new public backend selector.

##### Provenance and source closure

**Schema 8** adds eighth artifact
`vendor/ruff/patches/suite-construction-experiment.patch`, group
`suite_construction_experiment`, covering exactly parser `src/byte.rs` (authored),
`src/token_source.rs` and `src/parser/statement.rs` beneath
`vendor/ruff/crates/ruff_python_parser/`. Its exact input is the **frozen F3c4
WORKTREE**, hashed by schema 7, **not Git HEAD F3c3**. Main reports reconstructing
F3c4 in memory from Git `85e9b40` plus the frozen old seventh patch and validating
sidecar `ac568c044b19b78b4dd90adb6a71348684512653954dbe07a2b167db5eb4c13c`.
Reverse eighth to those exact F3c4 byte counts/hashes first, then old seventh and
the remaining six layers. All seven prior patches/maps, 65 pristine anchors and
historical F2 `local_sources.previous_sha256` identities remain frozen, including
the untracked seventh patch. Historical intermediate outputs are not current hashes.
The frozen seventh patch SHA-256 remains
`60fc9f780c1da6068b750a6b7e5ead373b216a43577cea33d10c62e92f6dbdab`.
Old dependencies, manifests, lockfile and data remain unchanged. Relative to Git
HEAD the vendor Rust source union spans **four** files (including F3c4's expression
change); the new F3c5 delta alone is exactly the **three** suite paths above.

| Current SHA-256 anchor | Value |
| --- | --- |
| Provenance | `35e2f268103f931994d76722b9ac0771eddafb31d0f17037079aaa649dd7b83f` |
| Eighth suite patch | `198d1f67090568b72f1b02c80a5360dab58be9b2e97591a5893af9e77c77b498` |
| Authored parser `src/byte.rs` | `0f066578c1c3b7232c3125f77a99f2e7fc8e9cb034fed851c9dc936d265b5e27` |

Coordinator reports vendor checker PASS: **94 files / 93 inventory records / 67
Rust sources**, comprising **65 upstream + two authored**, **14 modified / 51
unchanged upstream**, **2,301,127 bytes**. Vendor tests: **164 PASS, no skips**.
Source inventory **277 verified**:
F3c4's 275 plus `byte_suite_tests.rs` and the eighth patch; four additions versus
HEAD's 273. No dependency, manifest-policy, license or public version expansion.

##### Final bounded implementation and delivery receipts

| Gate | Current coordinator-reported receipt |
| --- | --- |
| Focused byte core | **160 PASS first try: 22 new suite + 138 retained** |
| Legacy preservation | **257 PASS**; no F3c5 Rust test failure, first try |
| Final independent review | No material P1/P2 finding; conditional existing four-wrapper proof only, not full height/hard stack; all three entry charges and generic helper unchanged |
| Vendor integrity/tests | PASS as recorded above; not runtime/parity proof |
| Full library | **896 PASS / 197 ignored**, including all 22 new suite, 160 core-byte and 257 legacy tests; overlapping counts, not additive |
| Public seam preservation | **18 adapter + 8 engine PASS** |
| Explicit oracle gates | **165 reference + 3 native + 23 Ruff = 191 PASS**, after exact pins finalized; includes known-limit assertions, not 191 parity matches |
| Private Ruff coverage | **325 PASS = 302 ordinary + 23 opt-ins** across commands; not a claim of one combined run |
| Normal complete positive oracle | **364 PASS**: complete facts/IDs/diagnostics/raw replay |
| Byte complete positive oracle | Exact groups and **439** complete comparisons detailed below; three typed resources remain |
| Python discovery / isolation | **416 discovered: 403 PASS / 13 isolation skips**; isolated byte **23**, visitor **43**, codec **24 PASS**, no skips, covering all **416 unique tests** across lanes |
| Source inventory | **277 verified** |
| Product formatting / all-target Clippy | Package-scoped fmt and all-target Clippy **`--no-deps -- -D warnings` PASS** |
| Reference / data gates | **All PASS, no failures**: byte **219 outcomes / 20 debug cases / 53 relationships**; visitor **111 classes / 147 node-bearing fields / 130 observable-input obligations / 17 structural witnesses / 10 ordering obligations**; codec **70 tables / 62 ASCII-identity / 445 combined names / 326 exact aliases**, license checks and generator `--check`; Unicode-15 including **190,293 name probes** |
| Fresh checkout consumer / snapshot | **PASS**: fresh 105-package lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5**, source-hash rechecks; exact snapshot/limits below |
| Guarded cleanup / follow-up | **PASS**: **1,396,449,280 estimated allocated bytes (~1.30 GiB)** removed; target absent, follow-up **`already_clean`**; no Cargo/build/tests afterward |
| Final review / read-only checks | Independent review: no material P1/P2 finding under the conditional proof; Git diff check **PASS**, privacy-term scan **empty** |

Final original-byte group membership (zero-based visitor indices):

| Retained byte group | Complete matches | Codec exclusions | Typed resource exclusions |
| --- | --- | --- | --- |
| 117 | **117** | 0 | 0 |
| 71 | **71** | 0 | 0 |
| 44 | **44** | 0 | 0 |
| 112 codec | **112** | 0 | 0 |
| 20 visitor | **17** | 0 | **3: [3, 12, 18]** |
| Total old groups | **361** | **0** | **3** |

Together with **63 retained malformed-comment positives** and **five families ×
three actual-helper wide witnesses** (calls, parameters, decorators, sequences,
suites), these establish **439 complete byte-positive comparisons**. All three
new wide-suite witnesses matched, as did retained family witnesses. The **16-test
facts probe** is included evidence, **not extra unique tests**. Keep the 364 normal
comparisons distinct from byte positives and from typed-resource known limits.

**Main-reported fresh post-freeze consumer receipt:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
**PASS**, with the consumer checks recorded above. Tested snapshot:
`32c47dd1078b7ebd4156d26cb9d7cc2ee8300f6daf9456a85aac23b1241c5670`,
**277 paths / 12,560,150 bytes**, explicitly **`source_snapshot_not_git_commit`**.
This attests the tested source snapshot, **not a Git revision or later final-receipt
prose bytes**. The schema-8 eighth-layer predecessor remains the exact frozen
F3c4 WORKTREE hashes, not a false HEAD attestation. The unique owned consumer
`TMPDIR` was removed and its cache parent is empty.

**Main-reported guarded cleanup receipt:** preflight matched this repository,
**zero blockers / zero protected outputs**, normal `debug`/`tmp` only.
`feature_cache.py --apply` removed **1,396,449,280 estimated allocated bytes
(~1.30 GiB)**. Target absent; follow-up **`already_clean`**. **No Cargo/build/test
commands ran after guarded cleanup**, including after these receipt-only edits.
No owned debug/test artifacts remain. `.ideomancer/` JS artifacts, global caches
and installed binaries were untouched. These are fresh F3c5 delivery receipts,
not inherited F3c4 PASS.

All bounded private F3c5 implementation/delivery gates pass, **not full F3/G4 or
public/version/cutover approval**. **Docs frozen for main's final read-only
Python/source, Git and helper checks, without rebuilding.** HEAD remains
`85e9b40` (committed F3c3); both completed F3c4 and new F3c5 remain uncommitted and
unstaged, preserving all prior work from the **dirty** initial tree. No staging,
commit or push. No further families/public/version work or cutover is authorized.
This docs-only task runs no commands/scripts/Cargo/builds/tests or cleanup.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs`: typed scopes,
  shared owner/LIFO engine and sticky source-control transitions.
- That crate's `src/parser/{statement,mod,pattern}.rs`: concrete suite callers,
  unchanged generic list guards/recovery and retained OR-fold precharges.
- `src/analysis/python_ruff/byte_suite_tests.rs` and
  `byte_{parser,argument,parameter,decorator,sequence}_tests.rs` in that directory:
  new witnesses, revised width assertions and retained safety controls.
- `src/analysis/python_ruff/{byte_facts,byte_fact_tests,byte_codec_tests}.rs`,
  `src/analysis/python_ruff.rs`, `src/analysis/python_parity/ruff_facts_batch.rs`:
  private policy, consumers and original-byte helper gates.
- `vendor/ruff/{README.md,provenance.json,patches/suite-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: closure and integrity.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c4 narrow plain list/tuple/set expression-element continuations

**Historical completed, UNCOMMITTED F3c4 WORKTREE checkpoint.** All receipts,
policy, authorization and absent-target statements in this section describe that
checkpoint only, not current F3c5 validation/cache state. HEAD is still F3c3
`85e9b40`; F3c5 started dirty with this work, not from a new F3c4 Git commit.
Preserve these receipts; current status is in the F3c5 ledger above.

##### Overview

**At that WORKTREE checkpoint: all bounded private F3c4 implementation/delivery gates PASS.**
User “continue” approves plain LIST/TUPLE/SET expression-element continuations,
including open expression tuples and destructuring expression ASTs, retaining
arguments, function/lambda parameters and decorators. It does **not** enable
comprehensions, dictionaries, generators, patterns, suites, type parameters,
cases or generic-list resets. No further family/profile/public/production/version
work or cutover is authorized. User-reported HEAD **`85e9b40`** (`decorator list
accounting`) contains complete user-committed F3c3. Main owns
uncommitted/unstaged F3c4; no commit/push.

Private byte policy is **`python-ruff-private-byte-facts-6`**. Normal syntax
`python-ruff-private-5-py312-visitor-patterns` / `python-ruff-private-facts-7`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
API/schema, saved evidence, default and versions remain unchanged. CPython
compatibility and full F3/G4 remain open. Receipts below are coordinator-reported,
not commands run by this docs editor; this task runs no commands/scripts/Cargo/
builds/tests or cleanup and edits only the eight authorized documentation files.

##### Architecture and API / Interfaces

The closed, non-`Clone` **`SequenceLiteralConstructionScope`** wraps private
`SiblingConstructionScope`, sharing its `Rc` budget owner and checked-ID LIFO
chain with the three retained typed families. It adds no generic reset permission.

| Private interface | Contract |
| --- | --- |
| `ParserBudget::begin_sequence_literal(&self) -> PResult<SequenceLiteralConstructionScope>` | Creates the typed scope at concrete helper depth D |
| `SequenceLiteralConstructionScope::next_sequence_literal(&mut self, budget: &ParserBudget) -> PResult<()>` | Checks ownership/LIFO and depth D+1; captures B once, saves completed maxima and restarts later continuation elements from B |
| `SequenceLiteralConstructionScope::finish(&mut self, budget: &ParserBudget) -> PResult<()>` | At D, max-joins and closes the scope |
| `TokenSource::begin_sequence_literal(&mut self) -> PResult<Option<SequenceLiteralConstructionScope>>` | Polls byte-source control; legacy text returns `None` |
| `TokenSource::{next_sequence_literal, finish_sequence_literal}(&mut self, scope: &mut SequenceLiteralConstructionScope) -> PResult<()>` | Polls sticky source control before transitions; scope failures latch resource failure; a supplied scope on legacy text is invalid state |

Only concrete `Parser::{parse_list_expression, parse_tuple_expression,
parse_set_expression}` begin this scope, **after the first child has already been
parsed, reserved and pushed**. `parse_tuple_expression` keeps its private
`FnMut(&mut Parser<'src, 'check>) -> PResult<ParsedExpr>` callback. Its closed audit
has exactly three callers: `parse_expression_list` captures only expression
context; `parse_parenthesized_expression` and `parse_match_subject_expression`
use capture-free expression parsers. All parse fresh children into flat `elts`;
none captures/adopts a prior AST. A changed/new caller requires re-audit: `FnMut`
does not prove generic sibling independence.

##### Data Flow

1. Existing list/comprehension, tuple/group/generator and set/dict/comprehension
   ambiguity dispatch occurs **before** enabled helpers. The first child and
   entire charged outer/helper prefix remain in the accounting state.
2. Begin at helper depth **D**, after pushing the first element. The first
   comma-helper callback at **D+1** captures actual charged baseline **B**,
   including that callback entry and the **full first-child charge**. Never infer
   an earlier baseline or subtract guessed first-child charges.
3. Each whole continuation element starts at B. Parsing, starred/named-expression
   handling, version diagnostics and vector reservation/push belong to that item.
   Before the next item, save its maximum; only the current path estimate restarts.
4. After the comma helper returns, join at **D** to
   **J = max(current, saved maximum)**, before the closer, return or any future
   postfix, binary or parent composition. Enclosing work continues from J, not B.
5. Error/unwind `Drop` only max-merges and checks/restores scope linkage; it never
   polls, resets to B, clears sticky failure or resumes parsing. Checkpoints do
   not own/restore construction state; speculative work within an item stays charged.

##### Proof and bounds

These concrete helpers build flat sibling vectors without folding prior children
into later descendants. Target-context mutation is not AST reparenting. The full
first child stays in B, so **first + worst continuation** can be conservatively
overcharged; minimal actual AST height, symmetric first/later charges and universal
width admission are not goals.

During nesting, the retained-path bound is **max(current, all active saved
maxima)**, not the current scalar alone. Conditional on the existing **four
wrappers per charged entry** argument, `4 * depth + 1` remains **1025** at default
256. This is **not a new full-height proof**, measured height or a hard stack/RSS/
deadline guarantee. Parsing/destruction are not made interruptible.

All existing **256** limits, active-depth/reduction guards, cumulative work,
allocation, token, checkpoint and diagnostic quotas and peaks remain unchanged.
The shared-owner **512-byte** precharge/assertion (including `Rc` counters),
sticky control, LIFO checks, checkpoint independence and max-only `Drop` remain.
`PatternSequence` and OR recovery have different precharged recovery behavior;
they are untouched, not sequence-literal scopes.

##### Edge Cases

- Empty forms dispatch without this continuation scope; no callback in a
  singleton/trailing-comma helper means no baseline decrease. The first child
  cannot be erased, including a deep singleton followed by parent composition.
  `{}` remains a dictionary, not an empty set literal.
- Deep first/middle/last children, cached call receivers, charged parent prefixes,
  nested argument/parameter/decorator scopes and later postfix/binary composition
  retain their maxima. Real depth and cumulative quota failures still reject.
- Destructuring AST construction benefits only at the audited expression helpers.
  **Target validation is unchanged:** 129-target positives are covered, while a
  300-target control still returns typed `ResourceLimit`. Do not claim all width
  is admitted.
- Missing separators/closers, re-lex, invalid stars/targets and set named-expression
  version errors preserve diagnostics and zero validated-AST callbacks on failure.
  No recovery AST, diagnostic waiver or guessed exception certificate is admitted.
- Original-byte ownership/hash/coordinates, BOM/CRLF, opaque comments, codecs,
  redaction and transactional fact rollback remain. Debug/type-comment/failure/
  unadmitted-codec closure and version/product approval are still separate gates.

##### Example usage

Synthetic parser-review input, not execution or a public native selector:

```python
items = [first().attribute, *middle(), (last := tail())]
values = first(), middle(), last()
unique = {first(), *middle(), last()}
left, *rest, right = values
```

For each enabled helper the already-built first element remains wholly in B;
later whole elements fork from B and max-join before returning. The open tuple
and destructuring expressions use the audited tuple/expression path, not pattern
accounting. This example is not an independent helper-parity receipt.

##### Tests and validation receipts — all bounded implementation/delivery gates PASS

These are main-reported final results. Exact domain pins were finalized **before**
the broad 190-gate run and passed there; membership is no longer a probe.

| Gate | Actual reported receipt |
| --- | --- |
| Initial core run | **138 selected: 134 PASS / four new positive-fixture failures**. All 116 retained core tests passed. The failures were overcomplex fixture sums exceeding unchanged 256, not a vendor-core defect |
| Test-only corrections | 129-target positive + explicit 300-target ResourceLimit; bounded two-cycle positive + eight-cycle rejection; simplified nested headers retaining individually derived negative-limit proofs; `with` rewind/cancellation moved after the function as a separate top-level statement in the same input so header + body do not sum into one budget. No budget increase or vendor-core correction |
| Focused / retained core | **22 new sequence tests PASS**, all **116 retained byte-core tests** and **legacy 257-parentheses control** preserved in the final full library run |
| Architecture/proof audits | First and final independent review found **no material P1/P2** issue under the narrow source conditions above; conditional four-wrapper proof only, not a new full-height/hard-stack proof |
| Vendor checker/tests | **147 tests PASS, no skips**; live schema-7 checker PASS, closure below |
| Existing byte-domain membership / exact pins | **PASS**: 360 existing-corpus complete matches, zero codec exclusions, four typed resource outcomes; exact membership below |
| New actual-helper byte cases | **All three PASS**: original-byte 300-element list, 300-element tuple and cp1252/CRLF 300-element set, comparing complete facts/IDs/diagnostics/raw replay |
| Full library / API | **874 library PASS / 196 ignored**, including all new/retained controls above; **18 adapter + 8 engine PASS**. Ignored cases are not passes |
| Explicit reference/native/Ruff | **165 + 3 + 22 = 190 PASS**, including known-limit assertions, **not all parity matches**. Private Ruff **302 = 280 ordinary + 22 opt-ins** across commands, not one invocation |
| Normal-text preservation | All **364** complete fact/ID/diagnostic/raw-replay positive comparisons **PASS** |
| Python scripts | **399 discovered: 386 PASS / 13 isolation skips**; isolated byte/visitor/codec **23 / 43 / 24 PASS**, no skips. Combined lanes cover **399 unique tests**, not 399 discovery-lane passes |
| Reference / data gates | **All PASS, no failures**: byte **219 outcomes / 20 debug cases / 53 relationships**; visitor **111 classes / 147 node-bearing fields / 130 observable-input obligations / 17 structural witnesses / 10 ordering obligations**; codec **70 tables / 62 ASCII-identity / 445 combined names / 326 exact aliases**, license checks and generator `--check`; Unicode-15 including **190,293 name probes** |
| Formatting / product Clippy | Package format check and all-target product Clippy **`--no-deps -- -D warnings` PASS** |
| Final source closure | **275 paths verified**, including new `byte_sequence_tests.rs` and seventh patch |
| Fresh independent consumer | **PASS**: fresh **105-package** consumer lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5**, source-hash rechecks. Exact snapshot/attestation limits below |
| Guarded cleanup | **PASS**: matched repository, zero blocking processes / zero protected outputs, normal `debug`/`tmp` only; apply removed **1,412,485,120 estimated allocated bytes (~1.32 GiB)**. Target absent, follow-up **`already_clean`**, no Cargo afterward; no owned debug/test artifacts retained |
| Final independent review | **No material P1/P2** finding; narrow conditional wrapper proof, not a full-height/hard-stack proof. Git diff check **PASS**, privacy-term scan empty. Six old patches/maps, 65 pristine anchors, dependencies/manifests/lockfile/data unchanged |

The focused tests compare complete legacy/byte ASTs and token kinds/ranges/flags
for bounded synthetic positives, check observed height only conditionally, and
exercise retained maxima with individually derived tighter negative limits.
They also cover nested families, whole-item version checks, malformed/re-lex exits,
patterns/non-enabled families, original BOM/CRLF/opaque bytes and late faults,
one-shot cancellation, cumulative quotas and retained argument/parameter/decorator
behavior. Those synthetic parser controls alone are **not CPython or fact-parity
evidence**; separate actual-helper comparisons above passed. The final 874-test
library run covers the corrected whole core set. Historical F3c3 tests/consumer/
cache PASS is not inherited.

Final existing-corpus byte classifications; resource indices are zero-based and
local to each group. Complete matches compare facts/IDs/diagnostics and raw replay.

| Group size | Complete matches | Codec exclusions | Typed resource outcomes (local indices) |
| --- | ---: | ---: | --- |
| 117 | 117 | 0 | 0; former index **110** now matches |
| 71 | 71 | 0 | 0 |
| 44 | 44 | 0 | 0 |
| 112 codec | 112 | 0 | 0 |
| 20 visitor | 16 | 0 | 4: **3, 12, 13, 18**, unchanged |
| **364 total** | **360** | **0** | **4** |

This improves **one of F3c3's five** resource outcomes without changing either
256 default or target validation. The **63** malformed-original-byte matches,
**three** wide-call, **three** wide-parameter, **three** wide-decorator and **three
new wide-sequence** helper matches give **360 + 63 + 3 + 3 + 3 + 3 = 435** complete
byte-positive comparisons. All three new original-byte helper cases passed.
The **15 facts-oracle probe tests are not additional unique gates**; final pins
passed in the broad explicit gate.

##### Provenance

Schema **7** adds the **seventh** ordered
`vendor/ruff/patches/sequence-construction-experiment.patch`, covering exactly:

- `vendor/ruff/crates/ruff_python_parser/src/byte.rs` (authored evolution);
- `vendor/ruff/crates/ruff_python_parser/src/token_source.rs`;
- `vendor/ruff/crates/ruff_python_parser/src/parser/expression.rs`.

Reverse it **first to exact F3c3 hashes and byte counts**, then the six older layers
in established order. All six old patches/maps, 65 pristine upstream anchors and
historical F2 authored predecessor anchors remain frozen. Authored evolution is
not pristine upstream or relicensed Ruff. Dependencies, data, manifest policy and
license terms do not expand; retain root MIT, complete Ruff/RustPython, Unicode
and full PSF/codec notices.

Reported live checker PASS: **93 vendor files / 92 hash records / 67 Rust sources**
(65 upstream + two authored), **14 modified / 51 unchanged upstream**,
**2,280,791 bytes**. Final source checker **PASS: 275 verified paths**. All six
old patches/maps, 65 pristine anchors, historical F2 authored predecessor anchors,
dependencies, manifests, lockfile and data remain unchanged.

| Input | SHA-256 |
| --- | --- |
| Provenance | `ac568c044b19b78b4dd90adb6a71348684512653954dbe07a2b167db5eb4c13c` |
| Seventh patch | `60fc9f780c1da6068b750a6b7e5ead373b216a43577cea33d10c62e92f6dbdab` |
| Authored parser `byte.rs` | `ef59505d2a811fc26e988f8e70dcf85f1d3e11c493ea8d84c455e8262000d8e6` |

**Main-reported fresh post-freeze consumer receipt:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
passed with the fresh 105-package lock, API test, five-crate containment, ABI 0.1.5
and source-hash rechecks above. Tested SHA-256
`ea0645afb9d7efade9efa2f762d3fe65189473b6af53d178ce1d36ea538dc686`
covers **275 paths / 12,466,955 bytes**, explicitly
`source_snapshot_not_git_commit`. It is **not a Git revision** or an attestation
of these later final-receipt prose bytes. The unique owned consumer `TMPDIR` was
removed; its cache parent is empty.

Guarded `feature_cache.py` preflight matched this repository with **zero blocking
processes / zero protected outputs** and normal `debug`/`tmp` only. `--apply`
removed **1,412,485,120 estimated allocated bytes (~1.32 GiB)**; target is absent
and follow-up reported **`already_clean`**. **No Cargo/build/test commands ran
after guarded cleanup**, including after these receipt-only edits. No owned
debug/test artifacts were retained; `.ideomancer/` JS artifacts, global caches
and installed binaries were untouched. These are fresh F3c4 delivery receipts,
not inherited historical F3c3 PASS.

All bounded private F3c4 implementation/delivery gates pass, **not full F3/G4 or
version/public/cutover approval**. **Docs frozen for main's final read-only
Python/source, Git and helper checks, without rebuilding.** This docs editor runs
no commands/scripts/Cargo/builds/tests or cleanup. HEAD remains user-reported
`85e9b40` (complete committed F3c3); F3c4 is uncommitted/unstaged,
no commit/push.
No further family, profile, public/production/version work or cutover is authorized.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs` and
  `src/parser/expression.rs` beneath that crate: typed scope, shared engine,
  concrete helpers and list/tuple/set ambiguity dispatch.
- Parser `src/parser/{statement,pattern,mod}.rs`: match-subject caller, retained
  parameter/decorator families, distinct recovery/target validation and generic
  comma helper; not additional sequence-family enablement.
- `src/analysis/python_ruff/{byte_sequence_tests,byte_argument_tests,byte_parameter_tests,byte_decorator_tests}.rs`:
  new and retained synthetic controls.
- `src/analysis/python_ruff/{byte_facts,byte_fact_tests,byte_codec_tests,facts}.rs`,
  `src/analysis/python_ruff.rs`, `src/analysis/python_parity/ruff_facts_batch.rs`:
  private policy, fact consumers and original-byte helper oracles.
- `vendor/ruff/{provenance.json,patches/sequence-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: ordered provenance
  and source closure.
- [ADR](python-native-replacement-feasibility.md), [workflow](development-workflow.md),
  [delivery](releasing.md), [notices](third-party-notices.md).

#### F3c3 narrow decorator-list construction accounting

**Historical F3c3 handoff follows.** All policy, authorization, HEAD/uncommitted,
test/domain/source/consumer/cache and future-work statements in this section
describe that checkpoint only, now user-committed at `85e9b40`. They do not
validate F3c4 or attest its cache state; use the F3c4 ledger above for current
scope and pending receipts.

##### Overview

**At F3c3 handoff: all bounded private implementation/delivery gates PASS.**
User “continue” authorizes this family only, retaining F3c1
arguments and F3c2 function/lambda parameters. Suites, type parameters, containers,
match cases, generic reset semantics, profiles, public/product/version work and
production cutover are not authorized. User-reported HEAD **`25964d5`** (`f3 c2`)
contains complete user-committed F3c2 and was initially clean. Main owns current
uncommitted/unstaged F3c3; no commit/push. Receipts here are coordinator-reported,
not commands run by this docs editor.

Private byte policy is **`python-ruff-private-byte-facts-5`**. Normal syntax
`python-ruff-private-5-py312-visitor-patterns` / `python-ruff-private-facts-7`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper, public
API/schema, saved evidence, default and versions remain unchanged. CPython
compatibility stays Pending; this is neither full F3/G4 closure nor a new backend.

##### Architecture and API / Interfaces

The typed, non-`Clone` decorator guard is named `DecoratorConstructionScope` in
code. Its private shared engine is `SiblingConstructionScope`, also wrapped by
distinct `ArgumentConstructionScope` and `ParameterConstructionScope` guards.
These three closed families share one `Rc` budget owner and checked-ID LIFO scope
chain; they are not a public or generic list-reset API. Token-source
`begin_decorator_construction`, `next_decorator_construction` and
`finish_decorator_construction` mediate the handwritten `Parser::parse_decorators`
loop. Legacy text parsing receives no byte scope.

Decorator transitions check active depth **D directly**, with **no comma helper**.
Argument/parameter transitions remain **D+1** under their existing comma-helper
guard. Non-enabled generic lists and `parser/expression.rs` are unchanged.
The **512-byte** shared-owner precharge and compile-time size check, including
`Rc` counters, remain unchanged; there is no allocation per typed wrapper.

##### Data Flow

1. After `parse_decorators` enters its parse frame at **D**, create the scope
   before `while self.at(TokenKind::At)`. The first item transition occurs
   **before consuming `@`**, capturing the actual statement/enclosing-prefix
   construction baseline **B**; no guessed subtraction establishes B.
2. One item includes the **whole expression**, pre-3.9 validation, vector
   reservation/push and newline consumption or its error. Nested argument and
   parameter scopes compose inside that item, not as independent restarts of it.
3. Before each later item, retain the completed maximum, then restart the path at
   B. Source control is checked **before any decrease**; owner identity, scope ID,
   LIFO order and depth must match. Checkpoints never restore construction budget.
4. Immediately after the loop, max-join to **J = max(current, saved maximum)**,
   **before** `Def` / `Class` / `Async` / recovery dispatch. Headers, signatures,
   type parameters, returns and body continue from J, never B.
5. On error/unwind, `Drop` only max-merges retained charge and maintains/checks
   scope state. It does not poll, restart at B, clear failure or resume parsing.
   Cancellation/resource failure remains sticky.

##### Proof and bounds

`ast::Decorator` entries are independent AST siblings, **not nested decorator
applications**. A charged common prefix is shared by sibling paths; whole-item
accounting retains each expression's composition, including nested scopes, and
the join carries the deepest path into subsequent declaration/recovery work.
While scopes are open, the retained-path bound is
**max(current, all active scopes' saved maxima)**, not the scalar alone.

Conditional on the existing **four wrappers per charged entry** proof, the
**`4 * depth + 1`** envelope remains **1025** at default depth 256. This is **not a
new full-AST-height proof**, measured height, hard RSS/stack bound or deadline.
Active and construction limits remain **256**; all other existing 256 limits,
OR-recovery precharges, cumulative work/allocation/token/checkpoint/diagnostic
quotas and peaks remain unchanged. Width relief is not a quota refund or resource
parity. Parsing/destruction are not made interruptible.

##### Edge Cases

- Deepest-first/middle/last decorators retain their maxima; charged statement and
  enclosing prefixes, nested calls/lambdas and declaration continuation must not
  lose charge. A genuinely deep expression still returns typed ResourceLimit.
- Pre-3.9 decorator validation, missing expressions/newlines, malformed syntax,
  speculation and re-lex keep diagnostics and charges; no admission waiver or
  failure certificate is invented. Failed fact extraction retains transactional
  module-baseline rollback.
- **Recovery currently drops the decorator list.** The upstream TODO about
  preserving/folding decorators is hypothetical, unimplemented and not approved;
  a future fold would require a new construction-path proof.
- Source ownership, original-byte hashing, opaque comments, codec selection,
  redaction and failure certificates are unchanged. Debug/type-comment/failure/
  unadmitted-codec closure, full F3/G4 and version policy remain open.

##### Example usage

Synthetic review input, not a public selector or an independent helper-parity
receipt:

```python
@first(factory(a(), b()))
@second(lambda x=default(): x)
async def sample(value: annotation() = initial()) -> result():
    pass
```

Each complete decorator starts from B; nested call arguments and lambda
parameters retain their existing scopes. The decorator list joins before the
async declaration/signature/return/body. This describes AST construction paths,
not execution or decorator-application order.

##### Provenance

Schema **6** adds the sixth ordered
`vendor/ruff/patches/decorator-construction-experiment.patch`, covering exactly
`crates/ruff_python_parser/src/byte.rs` (authored), `src/token_source.rs` and
`src/parser/statement.rs` under that crate. Reverse it first to **exact F3c2
hashes and byte counts**, then reverse the five older layers in established order.
All five old patches, historical maps, 65 pristine anchors and historical F2
`local_sources.previous_sha256` remain frozen. The sixth mapping separately
records the F3c2 authored predecessor; authored evolution is not pristine upstream
or relicensed Ruff. Dependencies, manifest policy, data and license terms do not
expand. Retain root MIT, complete Ruff/RustPython, Unicode and full PSF/codec notices.

Reported live checker **PASS**: **92 vendor files / 91 hash records / 67 Rust
sources** (65 upstream + two authored), **14 modified / 51 unchanged upstream**,
**2,265,757 bytes**. **130 vendor tests PASS, zero skips.**

| Input | SHA-256 |
| --- | --- |
| Provenance | `477e8700232b3f08271ce510ae539c7cbbc49a2fb1ee69a8b080a0db7a48ff25` |
| Sixth patch | `aa8c9eb259e162eb512f834a1cf18574159ed4d902f1e82fb0f872d2a622ac3d` |
| Authored parser `byte.rs` | `01666ab6f4024e6c44e55a1e60ef190dbad6fd96bd316886b347eabc41e6e8f4` |

Source checker **PASS: 273 verified paths**, adding `byte_decorator_tests.rs` and
the sixth patch. All five old patches/maps, 65 pristine anchors, dependencies,
manifests, lockfile and data remain unchanged.

##### Validation receipts — all bounded implementation/delivery gates PASS

These are main-reported actual final results. Exact domain pins were finalized
**before** the broad explicit gate and passed there; the probe is no longer pending.

| Gate | Actual receipt |
| --- | --- |
| Focused decorator tests | **20 new ordinary tests PASS** after fixture correction below |
| Retained controls | **20 parameter + 18 argument + legacy 257-parentheses tests PASS** |
| Fixture correction | Initial run: **19 PASS / one positive fixture failed**. Eight nested call cycles exceeded default 256; corrected to four cycles for the positive and eight for typed ResourceLimit. No numeric limit increase |
| Full library / API | **852 library PASS / 195 ignored**, including all 20 new decorator tests, retained argument/parameter controls and F2/F1 tests, after fixture correction; **18 adapter + 8 engine PASS**. Ignored tests are not passes |
| Explicit reference/native/Ruff | **165 + 3 + 21 = 189 PASS**, including known-limit assertions, **not all parity matches**. Private Ruff **279 = 258 ordinary + 21 opt-ins** across commands, not one invocation |
| Normal-text preservation | All **364** complete fact/ID/diagnostic/raw-replay positive comparisons **PASS** |
| Original-byte helper / exact domain pins | **PASS**: 359 existing-corpus matches, zero codec exclusions, five typed resource outcomes; retained/new helper matches bring complete byte positives to **431**, detailed below |
| Formatting / product Clippy | Package format check and all-target product Clippy **`--no-deps -- -D warnings` PASS** |
| Python scripts | **382 discovered: 369 PASS / 13 isolation skips**; isolated byte/visitor/codec **23 / 43 / 24 PASS**, no skips. Combined lanes cover **382 unique tests**, not 382 discovery-lane passes |
| Reference / data checkers | **PASS**: byte **219 outcomes / 20 debug cases / 53 relationships**; visitor **111 classes / 147 node-bearing fields / 130 observable-input obligations / 17 structural witnesses / 10 ordering obligations**; codec **70 tables / 62 ASCII-identity / 445 combined names / 326 exact aliases**, license checks and generator `--check`; Unicode-15 including **190,293 name probes** |
| Vendor checker/tests | **PASS**, closure and 130 no-skip tests above |
| Source / final independent review | **273-path source check PASS**; no material P1/P2 finding. Direct D-depth transition and join before declaration dispatch verified; narrow conditional four-wrapper proof only, not a new full AST-height proof |
| Fresh independent consumer | **PASS**: fresh **105-package** consumer lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5**, source-hash rechecks. Snapshot/attestation limits below |
| Guarded cache cleanup | **PASS**: repository matched, zero blocking processes / zero protected outputs, normal `debug`/`tmp` only; apply removed **1,395,081,216 estimated allocated bytes (~1.30 GiB)**. Target absent, follow-up **`already_clean`**, no Cargo afterward; no owned debug/test artifacts retained |
| Final independent review | No material P1/P2 finding; narrow conditional four-wrapper proof only. Git diff check **PASS**; privacy-term scan empty. Five old patches/maps, 65 pristine anchors, dependencies/manifests/lockfile/data bytes unchanged |

Final existing-corpus byte classifications; indices are zero-based and local to
each group. Complete matches compare facts/IDs/diagnostics and raw replay.

| Group size | Complete matches | Codec exclusions | Typed resource outcomes (local indices) |
| --- | ---: | ---: | --- |
| 117 | 116 | 0 | 1: **110** |
| 71 | 71 | 0 | 0 |
| 44 | 44 | 0 | 0 |
| 112 codec | 112 | 0 | 0 |
| 20 visitor | 16 | 0 | 4: **3, 12, 13, 18** |
| **364 total** | **359** | **0** | **5** |

This improves **one of F3c2's six** resource outcomes: visitor index **19**
(`metadataDiag`), without raising either 256 default. Retained **63** malformed-
original-byte matches, **three** wide-call matches, **three** wide-parameter
matches and **three new wide-decorator matches** give
**359 + 63 + 3 + 3 + 3 = 431** complete byte-positive comparisons. New direct
original-byte trusted-helper cases passed for **129 job decorators**, **80 async
decorator calls**, and **cp1252/CRLF with 129 API-route decorators**. These are
included in the 21 Ruff opt-ins; the **14 facts-oracle probe tests are not
additional unique gates**. Exact pins passed in the broad gate.

The initial direct-`-I` checkout-check invocation failed on a sibling import.
An explicit trusted-script-path wrapper subsequently **passed**. No Python
assertion failed and no repository edits were needed for that invocation issue.

**Main-reported fresh post-freeze consumer receipt:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
passed with the lock resolution, API test, containment, ABI and hash rechecks
above. Tested SHA-256
`ab1b37fcd2cb3826dc3dabb226b876a3ccd53372670538eea7e7b9f8bcd81849`
covers **273 paths / 12,380,221 bytes**, explicitly
`source_snapshot_not_git_commit`. It is **not a Git revision** or an attestation
of these later final-receipt prose bytes. The unique owned consumer `TMPDIR` was
removed; its cache parent is empty.

Guarded `feature_cache.py` preflight matched this repository with zero blocking
processes/protected outputs and normal `debug`/`tmp` only. `--apply` removed
**1,395,081,216 estimated allocated bytes (~1.30 GiB)**; `target/` is absent and
follow-up reported **`already_clean`**. **No Cargo ran after cleanup; no Cargo,
build or test commands run after these receipt-only edits.** No owned debug/test
artifacts were retained; `.ideomancer/` JS artifacts, global caches and installed
binaries were untouched. These are fresh F3c3 receipts, not inherited F3c2 PASS.

All bounded F3c3 implementation/delivery gates pass, **not** full F3/G4 or public/
version/cutover approval. **Docs frozen for main's final read-only Python/source,
Git and helper checks, without rebuilding.** This docs-only task runs no commands,
scripts, Cargo, builds, tests or cleanup.
HEAD remains user-reported `25964d5` (complete committed F3c2, initially clean);
F3c3 is uncommitted/unstaged, no commit/push. Full F3/G4 remains open; no further
family/profile/public/production/version implementation or cutover is authorized.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs` and
  `src/parser/statement.rs` beneath that crate: typed scope, shared owner and
  direct decorator loop/declaration dispatch.
- Parser `src/parser/{expression,pattern}.rs`: retained arguments and OR recovery;
  generic lists and expression source unchanged by F3c3.
- `src/analysis/python_ruff/{byte_decorator_tests,byte_parameter_tests,byte_argument_tests}.rs`:
  focused decorator/retained-family controls.
- `src/analysis/python_ruff/{byte_facts,byte_fact_tests,byte_codec_tests,facts}.rs`
  and `src/analysis/python_parity/ruff_facts_batch.rs`: policy, consumers/oracles.
- `vendor/ruff/{README.md,provenance.json,patches/decorator-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: provenance/closure.
- [Feasibility ADR](python-native-replacement-feasibility.md),
  [workflow](development-workflow.md), [delivery](releasing.md),
  [notices](third-party-notices.md).

#### F3c2 narrow function/lambda parameter construction accounting

**Historical F3c2 handoff follows.** All authorization, policy, HEAD/uncommitted,
tests/domain counts, source/vendor/consumer/cache and future-work statements in
this section describe that checkpoint only, now user-committed at `25964d5`.
They do not validate F3c3 or attest its cache state. Use the F3c3 ledger above for
current authorization and pending receipts.

##### Overview

**At F3c2 handoff: all bounded private implementation/delivery gates PASS.**
The user's “continue” approves function/lambda parameters only, retaining call
arguments—not decorators, suites, type parameters or general containers.
User-reported HEAD **`39275cf`** (`more f3 c1`) contains complete user-committed
F3c1 and was initially clean. Main owns new uncommitted/unstaged F3c2; no commit
or push is authorized. Receipts here are coordinator-reported, not commands run
by this docs editor.

Byte policy is **`python-ruff-private-byte-facts-4`**. Normal frontend
`python-ruff-private-5-py312-visitor-patterns` / `python-ruff-private-facts-7`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper,
public API/schema, saved evidence, default and versions remain unchanged.
CPython compatibility remains Pending; no further family/profile/production/
version work or cutover is authorized.

##### API / Interfaces

Private `SiblingConstructionScope` supplies shared bookkeeping for distinct
typed `ArgumentConstructionScope` and `ParameterConstructionScope` guards.
Concrete non-generic begin/next/finish APIs mediate the two boundaries through
the token source; there is no generic reset flag or comma-helper change.
One shared `Rc` budget owner and checked-ID LIFO stack allow call arguments and
lambda parameters to nest. Non-`Clone` guards retain fixed bookkeeping, without
a heap allocation per wrapper. The **512-byte** owner precharge and compile-time
size assertion covering `Budget` plus `Rc` strong/weak counters remain unchanged.
Legacy text parsing gets no new byte scope.

Default active depth and construction-path ceilings both stay **256**. Checkpoints
do not restore construction budgets. Work, allocation, tokens, checkpoints,
diagnostics and peaks remain cumulative; cancellation/resource failure is sticky.
No public selector, limit, report field or helper change is introduced.

##### Data Flow

1. Begin in `parse_parameters` at active frame depth **D**, preserving all
   preexisting function-prefix/type/decorator and enclosing composition charges.
   The first whole-item callback captures the actual baseline **B** at **D+1**,
   after the existing comma-helper guard; no guessed subtraction establishes B.
2. Treat the **whole parameter annotation plus default as one item**. Save each
   completed maximum before the next sibling starts from B. Slash/separator
   handling, sibling-vector swaps, discarded varargs and overwritten kwargs
   retain all maxima and conservative charges, including malformed temporaries.
3. Before any estimate decrease, poll source control and check owner, ID, LIFO
   and depth. Nested parameter/argument scopes retain their own maxima.
4. Join immediately after the helper returns at **D**, **before** star errors,
   `Rpar`, enclosing return annotation/function body or lambda body. Continuation
   starts from the maximum, never the sibling baseline.
5. Error/unwind `Drop` only max-merges; it does not poll, reset on unwind, clear
   failure or make a failed parse resumable. Boundary failures remain latched.

##### Proof and limits

During a fork the retained-path bound is **max(current, all active scopes' saved
maxima)**, not the current scalar alone. Each sibling shares its charged outer
context; whole-item charging bounds annotation/default composition, nested scopes
join before continuation, and discarded/replaced items cannot erase their charge.
Conditional on the existing **four wrappers per charged entry** proof, the
**`4 * depth + 1`** envelope remains **1025** at defaults. This is not measured
AST height or a hard stack/RSS/deadline guarantee. Parsing/destruction are not
made interruptible. OR-recovery precharges/guard, generic-list handling and
`parser/expression.rs` are unchanged from F3c1.

##### Edge Cases

- Preserve deepest-first/middle/last maxima, nested call/lambda scopes and charged
  prefixes; annotation and default may not independently restart at B.
- Slash/star separators, duplicate varargs/kwargs and recovery/vector moves must
  retain charges even when syntax diagnostics prevent AST admission.
- Missing commas/closers, speculation and re-lex cannot refund budgets or waive
  either diagnostic channel. Genuine deep inputs still require typed resource
  rejection and transactional module-baseline rollback.
- Width relief is not cumulative-quota relief or full resource parity. Final
  domain pins below establish two improvements over F3c1; six typed resource
  outcomes remain explicit non-parity.
- Original-byte hashes, prepared-source ownership, opaque comments, redaction
  and failure certificates remain unchanged. Full F3/G4, debug/type-comment/
  unadmitted-codec/failure closure and version policy stay open.

##### Example usage

Synthetic review input, not a public selector or a claim of helper parity:

```python
def sample(a: annotation() = default(), /, b=other(), *, c=last()):
    pass
value = lambda a=first(), b=second(): body(a, b)
```

The first function parameter charges `annotation()` and `default()` together;
`/` does not erase its maximum. Each parameter list joins before its body, and
retained F3c1 call-argument scopes can nest within parameter expressions.

##### Provenance

Schema **5** adds fifth ordered
`vendor/ruff/patches/parameter-construction-experiment.patch`, covering exactly
`crates/ruff_python_parser/src/byte.rs` (authored), `src/token_source.rs` and
`src/parser/statement.rs` under the same crate. Reverse this delta first to
**exact F3c1 hashes and bytes**, then reverse the four older layers in their
established order. The fifth layer records F3c1 as its immediate predecessor.
**All four old patches, historical maps and 65 pristine anchors stay frozen**,
including historical F2 `local_sources.previous_sha256`; do not rewrite that
historical field to describe the new predecessor. Authored evolution is not
pristine upstream or relicensed Ruff.

Reported checker **PASS**: **91 vendor files / 90 hash records / 67 Rust sources**
(65 upstream + two authored), **14 modified / 51 unchanged upstream**,
**2,253,608 bytes**. **113 vendor tests PASS, zero skips.**

| Input | SHA-256 |
| --- | --- |
| Provenance | `22ead0c38525883dc0a44c3e3097e3085ee5212ca4aa9d97184aac67680958f7` |
| Fifth patch | `5a98d1ccd3823c48037d4770200ba4c7145446a58fde4863ea83a0468f18ec98` |
| Current authored parser `byte.rs` | `622cb9de46cb660132353cf8be1df708b530bbeae25f2ce23b8347dbc1898de9` |

Source checker **PASS: 271 paths**, adding `byte_parameter_tests.rs` and the fifth
patch. All four old patches/maps, 65 pristine anchors, dependencies, manifests,
lockfile and data remain byte-identical. No license terms expand.

##### Validation receipts — all bounded implementation/delivery gates PASS

These are main-reported final results. Exact domain pins were finalized **before**
the broad 188-test explicit gate and passed there; the probe is no longer pending.

| Gate | Actual receipt |
| --- | --- |
| Focused parameter tests | **20 new ordinary tests PASS on first try**; no F3c2 Rust test failure |
| Retained focused controls | **18 argument tests + legacy 257-parentheses test PASS** |
| Full library / API preservation | **832 library passed / 194 ignored**, including all 20 new parameter, 18 retained argument, 35 F2 and 23 F1 tests; **18 adapter + 8 engine PASS**. Ignored tests are not passes |
| Explicit reference/native/Ruff gates | **165 + 3 + 20 = 188 PASS**, including known-limit assertions, **not all parity matches**. Private Ruff **258 = 238 ordinary + 20 opt-ins** across commands, not one invocation |
| Normal-text preservation | All **364** complete facts/IDs/diagnostics/raw-replay comparisons **PASS** |
| Original-byte helper / exact domain pins | **PASS**: 358 existing-corpus matches, zero codec exclusions, six typed resource outcomes; retained/new helper matches bring complete byte positives to **427**, detailed below |
| Formatting / product Clippy | Package format check and all-target product Clippy **`--no-deps -- -D warnings` PASS** |
| Python scripts | **365 discovered: 352 passed / 13 isolation skips**; isolated byte/visitor/codec **23 / 43 / 24 PASS**, no skips. Combined lanes cover **365 unique tests**, not 365 discovery-lane passes |
| Reference / data checkers | **PASS**: byte **219 outcomes / 20 debug cases / 53 relationships**; visitor **111 classes / 147 node-bearing fields / 130 observable-input obligations / 17 structural witnesses / 10 ordering obligations**; codec **70 tables / 62 ASCII-identity / 445 combined names / 326 exact aliases**, license checks and generator `--check`; Unicode-15 including **190,293 name probes** |
| Vendor checker/tests | **PASS**, closure and 113 no-skip tests above |
| Source / final read-only review | **271-path source check PASS**; no material P1/P2 finding. Narrow conditional retained-path proof remains explicit, not a new full AST-height proof |
| Fresh independent consumer | **PASS**: fresh **105-package** consumer lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5**, source-hash rechecks. Snapshot/attestation limits below |
| Guarded cache cleanup | **PASS**: repository matched, zero blocking processes / zero protected outputs, normal `debug`/`tmp` only; apply removed **1,411,276,800 estimated allocated bytes (~1.31 GiB)**. Target absent, follow-up **`already_clean`**, no Cargo afterward; no owned artifacts retained |
| Final read-only review | No material P1/P2 finding; narrow conditional proof remains explicit. Git diff check passed; privacy-term scan empty. Four prior vendor patches/maps, 65 pristine anchors, manifests/dependencies/lockfile/data unchanged |

Final existing-corpus byte classifications; indices are zero-based and local to
each group. Complete matches compare facts/IDs/diagnostics and raw replay.

| Group size | Complete matches | Codec exclusions | Typed resource outcomes (local indices) |
| --- | ---: | ---: | --- |
| 117 | 116 | 0 | 1: **110** |
| 71 | 71 | 0 | 0 |
| 44 | 44 | 0 | 0 |
| 112 codec | 112 | 0 | 0 |
| 20 visitor | 15 | 0 | 5: **3, 12, 13, 18, 19** |
| **364 total** | **358** | **0** | **6** |

This improves **two of F3c1's eight** resource outcomes (117-group index 36 and
visitor index 7), without increasing either 256 default. Retained **63**
malformed-original-byte matches, **three** wide-call matches and **three new
wide-parameter matches** give **358 + 63 + 3 + 3 = 427** complete byte-positive
comparisons. The new direct original-byte trusted-helper cases cover a function
with **300 simple parameters**, a lambda with **129 defaults**, and a **cp1252 /
CRLF** case with **129 defaults**. These are included in the 20 Ruff opt-ins;
the earlier **13 fact probe tests are not additional unique gates**.

The initial Unicode checker invocation with `-I` raised `ModuleNotFoundError`
because script-directory imports were isolated. Both the documented `-B`
invocation and a safe isolated trusted-script-path wrapper subsequently **passed**.
No repository assertion failed and no edit was needed for this invocation issue.

**Main-reported fresh post-freeze consumer receipt:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
passed with the lock resolution, API test, containment, ABI and hash rechecks
above. Tested SHA-256
`ff0312a455efd24b27ab4c516cc9a1b3b5e0433e3d54fc93d102465b459c7efe`
covers **271 paths / 12,303,000 bytes**, explicitly
`source_snapshot_not_git_commit`. It is **not an actual Git revision** or an
attestation of these later final-receipt prose bytes. The unique owned consumer
`TMPDIR` was cleaned; its cache parent is empty.

Guarded `feature_cache.py` preflight matched this repository with zero blocking
processes/protected outputs and normal `debug`/`tmp` only. `--apply` removed the
estimated allocation above; `target/` is absent and follow-up reported
**`already_clean`**. **No Cargo ran after cleanup; no Cargo/build/test commands
will run after these receipt-only edits.** No owned artifacts were retained;
`.ideomancer/` JS artifacts, global caches and installed binaries were untouched.
No F3c1 consumer or cleanup PASS is inherited: these are fresh F3c2 receipts.

All bounded F3c2 implementation/delivery gates pass, **not** full F3/G4,
public/version policy or cutover. No further family/profile/production/version
implementation is authorized. HEAD remains user-reported `39275cf` (complete
user-committed F3c1); new F3c2 remains uncommitted/unstaged, no commit/push.
This docs-only task runs no commands/scripts/Cargo/builds/tests or cleanup.
Documentation is frozen for main's final read-only Python/source, Git and helper
checks, without rebuilding.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs` and
  `src/parser/statement.rs` beneath that crate: shared owner/typed scopes and
  concrete function/lambda parameter boundary.
- Parser `src/parser/{expression,pattern}.rs`: retained F3c1 call arguments and
  unchanged OR recovery; generic comma helper unchanged.
- `src/analysis/python_ruff/{byte_parameter_tests,byte_argument_tests}.rs`:
  focused parameter cases and retained argument controls.
- `src/analysis/python_ruff/{facts,byte_facts,byte_fact_tests,byte_codec_tests}.rs`,
  `src/analysis/python_parity/ruff_facts_batch.rs`: policy, consumers and probes.
- `vendor/ruff/{provenance.json,patches/parameter-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: closure/proof.
- [Feasibility ADR](python-native-replacement-feasibility.md),
  [workflow](development-workflow.md), [delivery](releasing.md),
  [notices](third-party-notices.md).

#### F3c1 narrow call-argument construction accounting

**Historical F3c1 handoff in full:** policy, architecture, hashes, pins, HEAD,
authorization, test/consumer/cache and future-work statements below describe that
checkpoint only. Complete F3c1 is now user-committed at `39275cf` (`more f3 c1`).
Use the F3c2 ledger above for current status; no old PASS or absent-target receipt
validates F3c2. F3c2 subsequently authorizes parameters only.

##### Overview

**All bounded private F3c1 implementation/delivery gates PASS.** The user
approved call-argument accounting via “continue” after F3c design. User-reported
HEAD `cefd157` (commit message `f3c1`) contains **user-committed F3b plus design,
not this new implementation**; the checkout was initially clean. Main owns the
current uncommitted, unstaged implementation and will commit only if asked.

Private byte policy is now **`python-ruff-private-byte-facts-3`**. Normal syntax
`python-ruff-private-5-py312-visitor-patterns` and `python-ruff-private-facts-7`,
production `python-static-8-generic-facts` / selected Python >=3.12 helper,
API/schema, saved evidence, versions and default remain unchanged. Fingerprints
change. CPython compatibility remains Pending. No additional accounting family,
profile, product/version change or further implementation is authorized.

##### Architecture

Only concrete `Parser::parse_arguments` forks the checked byte parser's current
construction-path estimate across independent whole arguments. There is **no
generic list reset or reset flag**. Parameters, decorators, suites and general
containers retain existing accounting. Legacy text parsing gets no scope.

`ArgumentConstructionScope` is non-`Clone`, holds an `Rc` budget owner and fixed
stack bookkeeping, and uses checked monotonic IDs with LIFO/owner/depth checks.
The existing 512-byte owner precharge has a compile-time assertion covering
`Budget` plus the `Rc` strong/weak counters; scopes clone the owner, not the AST.

##### API / Interfaces

- No new public engine API, selector, parser limit or report field. The private
  `extract_byte_fact_candidates` entry/report and prepared-byte domains remain as
  in F3b; `Parsed` still does not establish `AcceptedFacts` or CPython parity.
- Internal token-source `begin_argument_construction`,
  `next_argument_construction` and `finish_argument_construction` mediate the
  scope; source control is polled before any estimate decrease. Legacy begin
  returns `None`.
- Active parser depth and construction-path ceilings both remain **256** by
  default. Construction checkpoints are never restored by speculative rewind.
  Work, allocation, token, checkpoint, diagnostic and peak charges are not refunded;
  cancellation/resource failure stays sticky.

##### Data Flow

1. Begin at the arguments frame's active depth **D**, retaining callee and enclosing
   composition charges. The first whole-item callback runs at **D+1**, after the
   comma helper guard is charged, and captures baseline **B**. No guessed charge
   subtraction establishes B.
2. Charge each **whole argument** from B: keyword name plus value, generator head
   plus clauses, discarded invalid key expressions, recovery and speculation all
   stay in that item. An argument never adopts a previous argument as a descendant.
3. Before each subsequent successful callback, save the completed maximum, poll
   source control, check ownership/LIFO/depth and restart only the current estimate
   at B. Nested argument scopes preserve their own completed maxima.
4. After the helper returns at D, finish with **J = max(current, saved maximum)**
   **before** closing-token `expect` and parent continuation. Attributes, calls,
   subscripts and binary reductions therefore continue from J, never B. Empty
   arguments also finish conservatively.
5. Error `Drop` only max-merges retained charges and checks the boundary; it never
   restores B, clears failure or invokes a callback. An invalid unwind boundary
   latches failure. No failed parse becomes resumable or exposes an admitted AST.

##### Proof and limits

During a fork, the scalar current estimate alone is **not** a whole-retained-AST
bound. The retained-path bound is **max(current, every active scope's saved
maximum)**. Each independent item starts from the same charged outer context;
completed siblings remain bounded by saved maxima, nested scopes join on exit,
and subsequent parent construction starts from J. This covers partial/recovery
trees as well as completed arguments; invalid keyword temporaries are not erased
from the item's conservative charge.

Conditional on the existing **at most four wrappers per charged entry** argument,
this preserves the existing **`4 * depth + 1` = 1025** composed-node envelope at
default depth. It is not measured AST height or a hard stack/RSS/deadline
guarantee. `recover_pattern_expr` OR-recovery folding retains its precharges;
left-deep recovery reductions are not independent argument siblings. Cooperative
accounting does not make parsing/destruction interruptible.

##### Edge Cases

- Deepest first/middle/last, nested scopes, deep callees and post-call reductions
  must retain the same maximum. Keyword key/value and generator construction are
  indivisible even when a malformed key is discarded.
- Missing commas/closers, re-lex and speculative fallback cannot clear charges or
  diagnostic gates. Both diagnostic channels must be empty before AST access.
- Wide calls may now fit construction limits while still exhausting unchanged
  cumulative quotas. Genuine deep 300-attribute controls still require typed
  `ResourceLimit` and transactional module-baseline rollback.
- Prepared raw/decoded ownership, opaque ordinary comment bytes, original hashes,
  redaction and failure-certificate boundaries are unchanged. Full failure/debug/
  type-comment/unadmitted-codec semantics, F3/G4, version policy and cutover stay open.

##### Example usage

Private synthetic test pattern, not a public selector or an independent oracle:

```rust,ignore
let source = format!("x=call({})\n", vec!["child()"; 300].join(","));
let mut cancelled = || false;
let parsed = parse_module_checked(
    source.as_bytes(),
    ParseOptions::from(Mode::Module)
        .with_target_version(PythonVersion::PY312)
        .with_ast_only(true),
    ByteParseLimits::default(), // parser_depth remains 256
    &mut cancelled,
)?;
parsed.with_module(|module, tokens| { /* inspect borrowed validated AST/tokens */ });
```

The root tests compare complete text ASTs and token kinds/ranges/flags, not merely
acceptance. Fact tests separately require complete facts/IDs/diagnostics and raw
replay; separate original-byte trusted-helper comparisons also passed.

##### Provenance

Schema **4** adds fourth ordered
`vendor/ruff/patches/argument-construction-experiment.patch`. Its exact three-file
closure is parser `src/byte.rs` (authored), `src/token_source.rs` and
`src/parser/expression.rs`. It includes the authored file's prior F2 hash: reverse
the fourth delta first to **exact F2**, then reverse the three old layers in their
existing order. **All three old patches and all 65 pristine anchors are frozen.**
Authored evolution is not pristine upstream or a relicensing of Ruff.

Main reports checker PASS: **90 vendor files / 89 hash records / 67 Rust sources**
(65 upstream + two authored), **14 modified / 51 unchanged upstream**, **2,237,206
bytes**; **98 vendor tests passed, zero skips**. SHA-256 anchors:

| Input | SHA-256 |
| --- | --- |
| Provenance | `e38ecd2d8af999c14b0a8bedfcd3f0122ca05234d1e959577e820314aea4ac26` |
| Fourth patch | `86adf7b07725e475632949159eeb895eceb7d89d9bc9c1ca5503b624d1c1fc3f` |
| Current authored parser `byte.rs` | `34162bcf2c6f5179a38a787c9ce1bd49751dac7b243ababe24644ce01bee7df4` |

The source checker verified **269 paths** (+ root `byte_argument_tests.rs`
and fourth patch).
Dependencies, manifest policy, data and license terms do not expand.

##### Validation receipts — main-owned; all bounded delivery gates PASS

These are main-reported actual results, not commands run by this docs editor.
Exact domain pins were finalized **before** the broad explicit oracle gate.

| Gate | Actual receipt |
| --- | --- |
| New argument tests | **18 passed** after initial 16 passes / two positive controls using too-small depth 64; controls corrected to existing default **256**, not a parser-limit increase. Derived boundary negatives still prove key+value and generator construction remain one item |
| Preservation focused | All **35 F2 tests** and existing legacy 257-parentheses test passed focused and in the full suite |
| Full Rust preservation / API | **812 library passed / 193 ignored**, including 18 new argument ordinary tests and all retained tests; **26 API tests passed: 18 adapter + 8 engine**. Ignored tests are not ordinary passes |
| Updated fact controls | **PASS:** old raw/encoded wide-300 tests compare complete facts/IDs/diagnostics/raw replay to text controls; deep 300-attribute controls still produce typed resource rejection, with defaults unchanged |
| Explicit reference / native / Ruff oracles | **165 + 3 + 19 = 187 passed**, including known-limit assertions, **not all parity matches**. Private Ruff **237 = 218 ordinary + 19 opt-ins** across commands, not one invocation |
| Normal-text preservation | All **364** complete positive facts/IDs/diagnostics/raw-replay comparisons passed |
| Byte helper / final domain pins | **PASS:** 356 existing-corpus matches, zero codec exclusions, eight typed resource outcomes; retained 63 malformed-original-byte plus three new wide-call helper matches give **422 complete byte-positive comparisons**. Exact membership below |
| Formatting / all-target product Clippy | Package format check and all-target Clippy **`--no-deps -- -D warnings` PASS** |
| Python scripts | **350 discovered: 337 passed / 13 isolation skips**; isolated byte / visitor / codec **23 / 43 / 24 passed**, no skips. Combined lanes cover **350 unique tests**, not 350 discovery-lane passes |
| Reference / data checks | **PASS:** byte **219 outcomes / 20 debug cases / 53 relationships**; visitor **111 classes / 108 Module-domain / 147 node-bearing fields / 130 observable-input obligations / 17 structural witnesses / 10 ordering obligations**; codec **70 tables / 62 ASCII-identity / 445 combined names / 326 exact aliases**, including generator `--check`; Unicode-15 including **190,293 name probes** |
| Source / vendor integrity | **PASS:** 269 source paths; vendor **90 files / 67 Rust sources / 2,237,206 bytes**, **98 vendor tests / zero skips**. All three old patches and pristine map frozen; manifests/dependencies/data unchanged |
| Final read-only architecture review | No material P1/P2 finding; unchanged helper depth **D+1** verified. Conditional four-wrappers-per-entry proof and limits above remain explicit |
| Fresh checkout consumer | **PASS:** fresh 105-package consumer lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5**, source-hash rechecks. Tested snapshot and attestation limits below |
| Guarded cleanup | **PASS:** repository matched, zero blocking processes / zero protected outputs, normal `debug`/`tmp` only; apply removed **1,410,654,208 estimated allocated bytes (~1.31 GiB)**. Target absent, follow-up **`already_clean`**, no Cargo afterward; no owned debug/test artifacts retained |
| Final read-only review | No material P1/P2 finding; conditional four-wrapper proof accurate and helper **D+1** verified. Git diff whitespace check passed; privacy-term scan empty. Three prior vendor patches, frozen 65-source pristine map, dependencies/manifests/data unchanged; schema-4 fourth delta is intentional |

Actual final existing-corpus byte classifications; indices are zero-based and
local to each group, pinned inline and passed in the broad explicit gate:

| Group size | Complete fact/ID/diagnostic/raw-replay matches | Codec exclusions | Typed resource outcomes (local indices) |
| --- | ---: | ---: | --- |
| 117 | 115 | 0 | 2: **36, 110** |
| 71 | 71 | 0 | 0 |
| 44 | 44 | 0 | 0 |
| 112 codec | 112 | 0 | 0 |
| 20 visitor | 14 | 0 | 6: **3, 7, 12, 13, 18, 19** |
| **364 total** | **356** | **0** | **8** |

This converts **11 of F3b's 19** prior resource cases to complete matches without
raising either default 256 ceiling; eight remain explicit non-parity. The retained
**63** malformed-original-byte matches and **three** new wide-300 cases (ASCII,
raw opaque malformed comment, cp1252) bring complete byte positives to
**356 + 63 + 3 = 422**. The three new cases independently match the actual trusted
helper, not merely shared text controls, and are **one gate already included in
the 19 Ruff opt-ins**. The earlier 12 fact opt-ins used for the probe are not
additional unique gates. No domain-pin rerun remains pending.

F3b's **345 + 63 matches / 19 resource outcomes** below remain historical only.
Fresh F3c1 consumer and guarded cache cleanup passed after the documentation
freeze; these are new receipts, not inherited F3b consumer/cache PASS.

**Main-reported fresh consumer receipt:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
passed with the lock resolution, public-API test, containment, ABI and hash
rechecks above. Tested SHA-256
`7600acaa5231d791f06d48b557f379fc4b3cb2b9b461ad84503dd9d0d1c3ac3b`
covers **269 paths / 12,223,184 bytes**, explicitly
`source_snapshot_not_git_commit`. It is **not** an actual Git revision or an
attestation of these later final-receipt prose bytes. The unique owned consumer
`TMPDIR` was cleaned; its cache parent is empty.

Guarded `feature_cache.py` preflight matched this repository with zero blocking
processes/protected outputs and normal `debug`/`tmp` only. `--apply` removed the
estimated allocation above; `target/` is absent and follow-up reported
**`already_clean`**. **No Cargo ran after cleanup; no Cargo/build/test commands
will run after these receipt-only edits.** No owned debug/test artifacts remain;
`.ideomancer/` JS artifacts, global caches and installed binaries were untouched.

All bounded F3c1 implementation/delivery gates pass, **not** full F3/G4, resource
equivalence, production/version policy or cutover. No further accounting family
or implementation is authorized. HEAD remains user-reported `cefd157` (F3b plus
design); new accounting remains uncommitted/unstaged, no commit/push. This docs-only
task runs no commands, scripts, Cargo, builds, tests or cleanup. Documentation is
frozen for main's final read-only Python/source, Git and helper checks, without
rebuilding.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte,token_source}.rs` and
  `src/parser/expression.rs` beneath that parser: scope, budget mediation and sole
  concrete sibling boundary; `src/parser/pattern.rs`: unchanged OR recovery.
- `src/analysis/python_ruff/byte_argument_tests.rs`: whole-item, continuation,
  malformed/re-lex, cancellation and quota controls.
- `src/analysis/python_ruff/{facts,byte_facts,byte_fact_tests,byte_codec_tests}.rs`,
  `src/analysis/python_parity/ruff_facts_batch.rs`: policy, consumers and oracles.
- `vendor/ruff/{README.md,provenance.json,patches/argument-construction-experiment.patch}`,
  `scripts/{check,test}_ruff_vendor.py`, `docs/source-files.txt`: provenance/closure.
- [F3c design and authorization](python-native-replacement-feasibility.md#f3c-proposal-width-aware-construction-accounting),
  [development workflow](development-workflow.md), [release boundary](releasing.md),
  [notices](third-party-notices.md).

#### F3b prepared-byte source and existing decoder reuse

**Historical F3b handoff in full.** The policy, HEAD/uncommitted statements,
counts/domain pins, consumer and cleanup receipts below describe that checkpoint
only. F3b plus F3c design is now user-committed at `cefd157`; no new accounting
implementation is in that commit. Use the F3c1 ledger above for current status;
do not inherit F3b's PASS or absent-target claims.

##### Overview

**Current: all bounded private F3b implementation/delivery gates PASS.**
The user's “continue” authorizes only this bounded next slice: reuse existing
decoders in the private byte-fact lane, not new codecs, profiles, versions or
production changes. User-reported HEAD `ce2ae27f3a` contains user-committed F3a;
the checkout was initially clean/ahead one. F3b is uncommitted and unstaged;
no commit or push is authorized here. Main's fresh consumer and guarded cleanup
passed. Target is absent, follow-up `already_clean`, no Cargo afterward. The tested
snapshot does not attest this later final-receipt prose or an actual Git commit.

Byte policy is now **`python-ruff-private-byte-facts-2`**. Normal
`python-ruff-private-5-py312-visitor-patterns` / `python-ruff-private-facts-7`
names remain unchanged; implementation fingerprints change. Production
`python-static-8-generic-facts`, the selected Python >=3.12 helper, public
API/schema, default and saved evidence remain unchanged. CPython compatibility
is Pending. F3a's byte-facts-1, 266-path source, consumer and cleanup receipts
below are historical, not current authorization, validation or cache state.

##### Architecture

Shared `source.rs::prepare_byte_source` selects the BOM/cookie codec once.
UTF-8 borrows the exact original bytes, including BOM and malformed ordinary
comment bytes, without whole-source UTF-8 validation. Admitted non-UTF-8 input
uses the existing strict ASCII, Latin-1 and 62 ASCII-identity table decoder
profile (the Latin-1 family table is included in those 62). Validation/counting
precedes a once-only successful reservation and any allocation. ASCII-only
payloads may borrow even in the decoded domain. There are no new tables,
aliases, grammar changes, codecs or native-version claims. Generic
`source::decode` retains its strict decoding and certification behavior.

One prepared owner encloses the unchanged F2 checked Module parser, token guards,
type-comment attachment, staged literal views, metadata and shared semantic
Driver/projection/transactional sink. There is no lexical preflight, AST clone,
reparse, repaired source or second grammar. The owner drops only after the AST,
views and consumer are finished. No owned source or parser diagnostic vectors
escape through outcomes; summaries retain fixed-size counts/statistics.

##### API / Interfaces

- Private `python_ruff::extract_byte_fact_candidates(&[Source])` still returns
  `Result<ByteCandidateReport<'_>, FrontEndError>` with `report` and `outcomes`;
  it is not a public API/CLI selector or Evidence producer.
- `PreparedByteSource::{Original, Decoded}` exposes `bytes()`, `domain()` and
  live decoded `allocation_bytes()` internally. Capacity is not the cumulative
  reservation, and borrowing does not imply original-byte coordinates.
- `ByteSourceDomain::{OriginalBytes, DecodedUtf8}` is attached to
  `ByteOutcome::{Parsed, Rejected, Failed}`. `NotParsed` contains a static reason.
  `Parsed` means parser acceptance only: require the report's `AcceptedFacts`
  status for fact admission. Decoded offsets must never index original bytes.
- Byte outcomes add **no Python exception certificates or guessed failure lines**,
  including decoder failures. Generic decoder certificates are not transferred
  to this lane. Metadata reads only staged checked string-token spellings.

##### Data Flow

1. Validate captured input under unchanged 1 MiB/file and 16 MiB/run bounds;
   hash original bytes, including BOM/cookies, even after cancellation. Captured
   `Source.bytes`, not its auxiliary hex spelling, drives preparation and hashing.
2. Reject raw NUL at the root, then prepare once with shared cookie/BOM selection.
   Reserve raw UTF-8 length **including BOM**, or strict decoded UTF-8 length,
   under **2 MiB/file / 32 MiB/run** source limits, including borrowed payloads.
3. Pass **the same prepared bytes** to parser, tokens, compatibility guards,
   type comments, literal views, metadata and Driver. Parse once with unchanged
   F2 defaults; both parser diagnostic channels must be empty before AST use.
4. Begin the **32 MiB per-file compatibility ledger at prepared length**, then
   charge guards and staged views against its remainder. Semantic working/output,
   node/edge/fact budgets remain unchanged and separately accounted.
5. Consume the validated borrowed AST transactionally, preserving IDs, helper
   replay order, ownership and redaction. Drop all parser/AST/view borrows before
   the prepared owner. Successful source reservations remain cumulative even
   after later allocation, parse or compatibility failure; they are not refunded.
   A rejected reservation charges nothing. Cancellation stays sticky through
   finalization; failed/cancelled fact work rolls back to module baselines.

##### Edge Cases

- UTF-8 aliases selected by the shared policy enter the raw byte domain without
  global validation; this is not a claim of exact CPython alias failure scheduling.
  BOM conflicts, unknown registry membership, unsupported multibyte/stateful or
  excluded nonidentity codecs retain their existing selection boundaries.
- Strict ASCII high bytes and undefined admitted-table positions reject before
  parsing, without new byte-lane certificates. Legitimate strict transcoding is
  not malformed-UTF-8 repair; newlines and grammar are not rewritten.
- F2's default **256 construction-entry quota per top-level statement** is
  unchanged. The **19 known resource cases remain open non-parity**, not a reason
  to raise/waive bounds. Cooperative accounting is not a hard RSS/stack/deadline
  sandbox; parsing and destruction remain uninterruptible.
- Full failure semantics/precedence, synthesized debug constants, complete
  type-comment payload semantics, unadmitted codecs, full F3/G4, approved version
  policy, public integration and production cutover remain open. Source/range
  debug identity is not semantic equality. No future implementation is authorized.

##### Example usage

Private synthetic test pattern only; not a public backend or independent oracle:

```rust,ignore
let sources = [Source {
    path: "unit.py".into(),
    module: "unit".into(),
    bytes: b"# coding: cp1252\n@api.get('/\x80')\ndef f(): body()\n".to_vec(),
    hex: String::new(), // Auxiliary spelling is not the source.
}];
let byte = extract_byte_fact_candidates(&sources)?;
assert_eq!(byte.report.identity.policy, "python-ruff-private-byte-facts-2");
assert_eq!(byte.report.files[0].status, FactStatus::AcceptedFacts);
assert!(matches!(byte.outcomes[0], ByteOutcome::Parsed {
    domain: ByteSourceDomain::DecodedUtf8, ..
}));
```

Here `0x80` becomes the existing cp1252 Euro mapping in the prepared UTF-8
buffer, while the digest still covers original cp1252 bytes. Conversely,
`b"\xef\xbb\xbf#\xff\ncall()\n"` stays in `OriginalBytes`, BOM and all.

##### Validation receipts — main-owned; all bounded delivery gates PASS

These are main-reported actual results, not checks executed by this docs-only
editor. No F3b test failures were reported. Fresh consumer and guarded cleanup
passed after the documentation freeze; these are F3b receipts, not inherited passes.

| Gate | Current F3b receipt |
| --- | --- |
| Focused byte-fact / preparation tests | **37 byte-fact ordinary + 8 preparation passed**; the focused byte-fact invocation ignored one opt-in, subsequently passed explicitly. **24 new ordinary** = 14 codec integration + 8 preparation + 2 pipeline budget; 21 retained F3a ordinary also passed focused |
| Full Rust preservation / API regressions | **794 library passed / 192 ignored**, including all new F3b ordinary and retained F3a/F2/F1 tests; **18 adapter + 8 engine passed**. Ignored tests are not ordinary passes |
| Explicit reference / native / Ruff oracles | **165 + 3 + 18 = 186 passed**, including known-limit assertions, **not all parity matches**. Private Ruff **218 total = 200 ordinary + 18 opt-ins**, across commands, not one invocation (194 prior + 24 new ordinary) |
| Normal-text preservation | All **364** positive complete facts/IDs/diagnostics/raw-replay comparisons **passed** |
| Byte corpus / exact inline domain pins | **345 matches + zero codec exclusions + 19 typed F2-default resource outcomes** out of 364, plus **63 retained original malformed-comment matches = 408 complete byte-positive comparisons**. Exact membership pins passed in the full explicit gate; no pin rerun is pending. Group receipts below |
| Formatting / all-target product Clippy | Package formatting and all-target Clippy **`--no-deps -- -D warnings` PASS** |
| Python scripts | **336 discovered: 323 passed / 13 isolation skips**; isolated byte / visitor / codec **23 / 43 / 24 passed**, no skips. Combined lanes cover **336 unique tests**, not 336 discovery-lane passes |
| Reference / data checks | **PASS:** codec generator `--check` (**70 tables / 62 ASCII-identity / 326 aliases**, license checks); byte (**219 outcomes / 20 debug cases / 53 relationships**); visitor (**111 classes / 108 Module-domain / 147 node-bearing fields / 130 observable-input obligations / 17 structural witnesses / 10 ordering obligations**); Unicode-15 including **190,293 name probes** |
| Source / vendor integrity | **267 source paths verified**, including `src/analysis/python_ruff/byte_codec_tests.rs`; vendor check **PASS: 89 files / 67 Rust sources / 2,219,373 bytes**. Vendor/scripts/data/manifests/lock/proof contracts unchanged against baseline `ce2ae27` |
| First read-only review | No material P1/P2 findings; exact domains, reservations and source/AST/view lifetimes reviewed |
| Independent checkout consumer / tested snapshot | **PASS:** fresh **105-package** consumer lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` ABI **0.1.5**, source-hash rechecks. Exact snapshot and attestation limits below |
| Guarded cleanup / retained artifacts | **PASS:** repository matched, **zero blocking processes / zero protected outputs**, normal `debug`/`tmp` only; apply removed **1,393,156,096 estimated allocated bytes (~1.30 GiB)**; target absent, follow-up **`already_clean`**, no Cargo afterward. No owned debug/test artifacts retained |
| Final read-only review | No material P1/P2 findings or claim mismatch; Git diff whitespace check passed, privacy-term scan empty. Vendor/scripts/data/manifests/lock unchanged against `ce2ae27` |

Actual existing-corpus byte classifications (indices local to each group):

| Group size | Complete fact/ID/diagnostic/raw-replay matches | Codec exclusions | Typed F2-default `ResourceLimit` |
| --- | ---: | ---: | --- |
| 117 | 107 | 0 | 10: **18, 36, 37, 40, 79, 80, 81, 82, 84, 110** |
| 71 | 71 | 0 | 0 |
| 44 | 44 | 0 | 0 |
| 112 codec | 112 | 0 | 0 |
| 20 visitor | 11 | 0 | 9: **3, 4, 7, 10, 12, 13, 17, 18, 19** |
| **364 total** | **345** | **0** | **19** |

Both resource-index sets are unchanged from F3a and remain explicit non-parity;
F2's default 256 construction-entry bound was not raised or waived. All **116
F3a codec exclusions now compare and match using existing codec coverage**, not
new codecs or closure of all Python encodings. With the retained 63 original
malformed-comment comparisons, 408 byte positives matched complete outputs.
Full F3/G4, failure/debug/type-comment/unadmitted-codec semantics, version policy
and public/production cutover remain open.

**Main-reported fresh F3b consumer receipt:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
passed with the fresh resolution, public-API test, containment, ABI and hash
results above. Tested SHA-256
`48e729babe18212e22e5ebf3c593ed251efde2fd1f9d76d96b23433faae9e88a`
covers **267 paths / 12,146,834 bytes**, explicitly
`source_snapshot_not_git_commit`. It is **not** an actual Git commit or an
attestation of these later final-receipt prose bytes. The unique owned consumer
`TMPDIR` was removed; its cache parent is empty.

Main's guarded `feature_cache.py` preflight matched this repository with zero
blockers/protected outputs and normal `debug`/`tmp` only. `--apply` removed the
estimated allocation recorded above; target is absent and follow-up reported
`already_clean`. **No Cargo ran after cleanup; no Cargo/build/test commands will
run after these receipt-only edits.** No owned debug/test artifacts were retained;
existing `.ideomancer/` JS artifacts, global caches and installed binaries were
untouched. Main's final source/Git/helper verification is read-only, without rebuilding.

This documentation-only update runs no commands, scripts, Cargo, builds or cleanup.
User-reported HEAD remains `ce2ae27` (F3a committed); F3b remains uncommitted and
unstaged, no commit/push. All bounded F3b delivery gates passed, **not** full
F3/G4, resource equivalence, version policy, public integration or cutover. This
closeout grants **no future implementation authorization**. Final documentation
is frozen for main's read-only checks.

##### Related files

- `src/analysis/python_ruff.rs`, `src/analysis/python_ruff/{facts,byte_facts}.rs`:
  private entry, reports, prepared-source budget and shared consumer integration.
- `src/analysis/python_ruff/{source,codecs312}.rs`, `codecs312/` beneath that
  directory: shared preparation/strict decoding and unchanged data/notices.
- `src/analysis/python_ruff/{failures,type_comments,metadata,literals}.rs`:
  guards, attachments and checked spelling consumers in prepared coordinates.
- `src/analysis/python_ruff/{byte_codec_tests,byte_fact_tests}.rs`,
  `src/analysis/python_parity/ruff_facts_batch.rs`: focused controls and passed
  independent complete-output/raw-replay oracle.
- `vendor/ruff/crates/ruff_python_parser/src/byte.rs`: unchanged F2 checked parser;
  [feasibility ADR](python-native-replacement-feasibility.md),
  [development workflow](development-workflow.md), [release boundary](releasing.md).

#### F3a captured-byte fact integration

**Historical F3a checkpoint in full:** byte-facts-1, 266-path source closure,
authorization, HEAD/uncommitted observations, all tests, consumer and cleanup
receipts below describe F3a handoff only. F3a is now user-committed at reported
HEAD `ce2ae27f3a`. They neither authorize nor validate F3b or attest current cache
state; use the F3b ledger above for current policy and completed receipts.

##### Overview

**Current: all bounded private F3a implementation/delivery gates PASS.**
Final domain-membership pin validation passed. The user authorized captured-byte fact integration
via “continue” after the explicit bounded proposal. User-reported HEAD `1ef1f0c`
contains complete F2 and was initially clean; F3a is uncommitted and unstaged. No commit or push
is part of this documentation update. F2's consumer/cache receipts below are
**historical only**, not F3a validation or current cache status.

Production `python-static-8-generic-facts`, the selected Python >=3.12 helper,
public API/schema, saved evidence and defaults remain unchanged. Normal syntax
frontend-5 and facts-7 policy names stay fixed; implementation fingerprints change.
The separate byte policy is `python-ruff-private-byte-facts-1`. Reports still mark
CPython compatibility **Pending**; this is neither full G4 nor version-policy,
production or cutover approval.

##### Architecture

`facts.rs` owns a child `byte_facts.rs` pipeline using the existing F2 checked
Module parser and the same semantic `Driver`, projection and transactional sink
as normal text facts. There is no lexical preflight, AST clone, reparse, second
grammar or vendor API change. F2 parser/lexer defaults remain unchanged. Vendor
closure remains **89 files / 67 Rust sources / 2,219,373 bytes**; F3a source closure
is **266 paths**, adding `byte_facts.rs` and `byte_fact_tests.rs`; main's source and
vendor checks passed. Scripts, vendor and data are unchanged against `1ef1f0c`.

##### API / Interfaces

- Private root `python_ruff::extract_byte_fact_candidates(sources: &[Source])`
  returns `Result<facts::ByteCandidateReport<'_>, FrontEndError>` with
  `{ report: CandidateReport, outcomes: Vec<ByteOutcome> }`. This is not an
  `engine::v1` or CLI selector and never publishes Evidence.
- `ByteOutcome` distinguishes `NotParsed`, typed `Failed`, parser `Rejected` and
  `Parsed`. `Parsed` records parser acceptance/statistics, **not** compatibility or
  fact admission; consult `report.files[*].status` for `AcceptedFacts`.
- Rejected outcomes retain fixed-size syntax/version diagnostic **counts and
  statistics**, not parser-owned diagnostic vectors/strings across the batch
  (P2 review fix). Source/view/control failures stay typed, never Python exception
  certificates.
- `FactSource::Bytes` provides original bytes and staged `ValidatedString` views.
  Metadata can slice only those checked string-token spellings, not arbitrary
  source text. The table contains zero-copy borrowed references, precharged under
  the **32 MiB compatibility working cap**.

##### Data Flow

1. Validate captured-source/input bounds and preserve the module baseline. Hash
   **all original bytes**, including BOM/cookies, even after cancellation.
2. Reject raw NUL before parsing, without a new exception certificate. Shared
   `source::raw_utf8_domain` / `select_encoding` apply BOM/cookie selection and the
   existing codec registry: UTF-8 aliases are classified; non-UTF-8 codecs are
   excluded, not newly added. This gate does **not** validate whole-source UTF-8,
   transcode, strip the backing BOM or repair source.
3. Run one `parse_module_checked` with unchanged F2 default limits. Both parser
   diagnostic channels and provider finish must succeed before accepted-AST use.
4. Token-only `failures::inspect_accepted_bytes` shares Unicode-15, decimal-4300
   and literal/format guards. Ordinary comments remain bytes, not dummy text.
   Malformed type-comment/ignore payloads reject explicitly as unsupported before
   facts. The shared attachment pass takes bytes/module/tokens; normal text
   wrappers use the same pass.
5. Stage only string-token spellings through the accepted owner's metered
   `source_text` **before** its immutable AST callback. Borrow the validated AST
   once and run the shared Driver/projection/sink: full facts, IDs, diagnostics,
   helper-order replay, ownership, rollback and redaction are retained.
6. Finalize transactionally. Cancellation is sticky across parser, compatibility,
   semantic and final checkpoints; final cancellation invalidates prior nonbaseline
   facts, warnings and test trace. Rejected files retain only their module baseline.

##### Edge Cases

- Text-lane offsets address decoded UTF-8; byte-lane offsets address original raw
  bytes, including BOM. These coordinate domains must not be interchanged.
- F2's **256 construction-entry quota per top-level statement** can reject ordinary
  wide positive fixtures as `ResourceLimit`. That is an explicit **non-parity**
  outcome, not byte parity; do not raise or waive the bound to pass the corpus.
  Cooperative quotas/cancellation are not hard RSS, stack or deadline guarantees.
- `DebugText::Source` equality is owner/range identity, not semantic equality.
  F3a does not compute synthesized CPython debug constants: existing fact traversal
  visits expressions only. Malformed ordinary comment admission does not establish
  malformed type/ignore payload semantics or lazy CPython failure precedence.
- No new Python exception certificates, codec coverage, public native identity,
  saved-evidence capabilities, full G4/version approval or production default change
  are claimed. G2/G3 closure remains limited to the admitted normal Module-AST lane.

##### Example usage

Private synthetic test pattern only (not a public backend):

```rust,ignore
let sources = [Source {
    path: "unit.py".into(),
    module: "unit".into(),
    bytes: b"# \xff\ncall()\n".to_vec(),
    hex: "2320ff0a63616c6c28290a".into(),
}];
let byte = extract_byte_fact_candidates(&sources)?;
assert_eq!(byte.report.identity.policy, "python-ruff-private-byte-facts-1");
assert_eq!(byte.report.files[0].status, FactStatus::AcceptedFacts);
```

The malformed ordinary comment is passed unchanged. A `Parsed` outcome alone is
insufficient; inspect fact status. Non-UTF-8 cookie selection and malformed
type/ignore payloads remain explicit exclusions.

##### Validation receipts — main-owned; bounded delivery PASS

These are main-reported results, not checks run by the docs-only editor. The
bounded F3a integration is validated, **not full F3/G4 or public/version approval**.
The independent consumer and guarded cleanup passed as recorded below; its tested
source snapshot does not attest these later receipt prose bytes or a Git commit.
Normal-text preservation and byte-corpus outcomes remain separate; resource and
codec exclusions are not matches.

| Item | Completed F3a receipt |
| --- | --- |
| Rust preservation / APIs | **770 library passed / 192 ignored**, including **21 F3a ordinary + six new shared compatibility tests** and preservation of all **35 F2 / 23 F1** tests; **18 adapter + 8 engine passed** |
| Explicit reference / native / Ruff oracles | **165 + 3 + 18 = 186 passed**, including known-limit assertions, **not all parity matches**. Private Ruff total **194 = 176 ordinary + 18 opt-ins**, across commands, not one invocation |
| Normal-text preservation | All **364** complete fact/ID/diagnostic/raw-order comparisons **passed** |
| New original-byte oracle | **63/63 matched** trusted CPython **3.12.11** complete facts/IDs/diagnostics/raw order: seven malformed sequences × nine contexts (standalone, suite, trailing, parentheses, f-string, debug, nested debug, metadata, BOM/CRLF); direct original bytes, no repaired controls |
| Formatting / Clippy | Package formatting and all-target Clippy **`--no-deps -- -D warnings` passed** |
| Python scripts | **336 discovered: 323 passed / 13 isolation-required skips**; isolated byte / visitor / codec **23 / 43 / 24 passed**, no skips; combined lanes cover **336 unique tests**, not 336 discovery-lane passes |
| Reference / data checks | Passed: byte **219 outcomes / 20 debug cases / 53 relationships**; visitor **20 cases / 111 classes / 147 node-bearing fields / 130 observable-input obligations / 17 structural witnesses / 10 ordering obligations**; codecs **70 audited / 62 ASCII-identity tables / 445 names / 326 aliases**, with license checks; Unicode-15 checks including **190,293 name probes** |
| Source / vendor integrity and review | Checks passed: **266 source paths**, unchanged vendor **89 files / 67 Rust sources / 2,219,373 bytes**. No material P1/P2 findings after fixed-size `Rejected` summaries closed the P2 retention issue |
| Final inline domain-membership pins | **11 focused ignored-facts tests passed**, covering all five existing groups (364 cases) plus 63 new originals with exact matched/excluded/resource membership pinned against silent resource-domain shrink. Package formatting and all-target Clippy passed again. This rerun adds **no unique gates**; the explicit total remains **186** |
| Independent checkout consumer | **PASS:** fresh **105-package** consumer lock, one `native_typescript_public_api_offline` test, five contained Ruff crates, `tree_sitter_language` **0.1.5**, source-hash rechecks; F3a receipt, not inherited F2 validation |
| Guarded final cleanup / retained artifacts | **PASS:** repository matched, **zero blocking processes / zero protected outputs**, normal `debug`/`tmp` only; apply removed **1,387,151,360 estimated allocated bytes (~1.29 GiB)**; target absent, follow-up **`already_clean`**, no Cargo afterward; no owned artifacts retained |
| Final review / unchanged inputs | Independent review found no material P1/P2 findings after diagnostic-retention fix; Git diff whitespace check passed, privacy-term scan empty. Vendor, scripts, manifests and `Cargo.lock` unchanged against `1ef1f0c` |

Exact existing-corpus byte classifications (indices are local to each group):

| Group size | Complete fact/raw-order matches | Outside raw-UTF-8 codec profile | Typed F2-default `ResourceLimit` |
| --- | ---: | --- | --- |
| 117 | 107 | 0 | 10: **18, 36, 37, 40, 79, 80, 81, 82, 84, 110** |
| 71 | 67 | 4: **57, 58, 59, 70** | 0 |
| 44 | 44 | 0 | 0 |
| 112 codec | 0 | **112 (all)** | 0 |
| 20 visitor | 11 | 0 | 9: **3, 4, 7, 10, 12, 13, 17, 18, 19** |
| **364 total** | **229** | **116** | **19** |

There are **no unexplained failures** in these classifications. Together with
the **63** new malformed-comment originals, **292 byte positive comparisons**
matched complete outputs, **not 364 byte parity matches**. The 19 resource cases
retain unchanged F2 default quotas; neither they nor the 116 codec exclusions are
parity. The initial focused run had **20 tests total: 19 passed and one incorrect test expectation**
of `UnsupportedSyntax` for an invalid escape that the parser rejects as
`SyntaxError`; the test was corrected, then the rejection-summary test was added,
giving **21 ordinary tests plus one ignored oracle gate**, all passed. No F3a Cargo stack
regression occurred; F2's stack-regression record below is historical.

Full F3/G4, version-policy, public integration and cutover acceptance remain open.
Since the full 770-library run, only test-domain pins changed in Rust; the final
11-test rerun and formatting/Clippy validated that test-only change, with core
implementation unchanged. Main then ran the independent consumer after the
documentation freeze and completed guarded cleanup, without edits during the
consumer run. These are F3a receipts, not inherited F2 passes.

**Main-reported F3a consumer snapshot:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
passed with the resolution/API/containment/hash results above. Tested SHA-256
`4b075550b1199e9fa17ae005e56f542d048c05a80039fe0e355ba78cea32e8a6`
covers **266 paths / 12,082,722 bytes**, explicitly
`source_snapshot_not_git_commit`. It is **not** an actual Git revision or an
attestation of these later final-receipt prose bytes. The unique owned consumer
`TMPDIR` was removed and its cache parent is empty.

Guarded `feature_cache.py` preflight matched this repository with zero blockers
and protected outputs; `--apply` completed the cache-only removal above. Target
is absent and follow-up reported `already_clean`. **No Cargo ran after cleanup;
no Cargo/build/test commands follow this receipt-only update.** No owned artifacts
were retained; global caches, installed outputs and existing `.ideomancer/` JS
artifacts were untouched. Main's final Python/Git verification is read-only,
without rebuilding. HEAD remains user-reported `1ef1f0c`; F3a is uncommitted and
unstaged, with no commit or push. This bounded closeout **does not authorize
future implementation** or full F3/G4/version/public integration/cutover decisions.

##### Related files

- `src/analysis/python_ruff.rs`: private root entry and unchanged normal policies.
- `src/analysis/python_ruff/{facts,byte_facts,byte_fact_tests}.rs`: report types,
  shared Driver/sink integration, byte admission and synthetic/oracle usages.
- `src/analysis/python_ruff/{source,failures,type_comments,metadata,literals}.rs`:
  selection, token guards, attachment, staged views and bounded literal handling.
- `src/analysis/python_facts.rs`, `src/analysis/python_native/projection.rs`:
  shared records, IDs, transactional sink and projection.
- `vendor/ruff/crates/ruff_python_parser/src/byte.rs`: unchanged F2 checked entry;
  [F2 historical ledger](#f2-byte-module-parser-source-and-debug-experiment),
  [feasibility ADR](python-native-replacement-feasibility.md),
  [development workflow](development-workflow.md).

#### F2 byte Module parser, source and debug experiment

**Historical F2 checkpoint in full:** authorization, HEAD/uncommitted observations,
counts, hashes, consumer and cache statements below describe F2 handoff only.
F2 is now user-committed at `1ef1f0c`; separately authorized F3a is recorded above.
F2 receipts neither validate F3a nor attest current cache/consumer status.

##### Overview

**All F2 delivery gates passed for the bounded private implementation at handoff.**
At that checkpoint, user-reported HEAD `805edb0` contained committed F1 and was
initially clean; F2 work was uncommitted and unstaged, with no commit or push.
F2 extends the byte seam into the existing Ruff Module
grammar, not a second parser or full CPython admission. Production
`python-static-8-generic-facts`, selected Python >=3.12 helper, public API, saved
evidence and dispatch are untouched. Frontend-5/facts-7 policy names stay fixed;
implementation fingerprints change with the source/provenance closure.

##### API / Interfaces

Experimental `ruff_python_parser::byte::parse_module_checked(source, options,
limits, check)` accepts borrowed bytes, Module options, `ByteParseLimits` and a
cancellation callback (`true` cancels). It returns `AcceptedByteModule` only after
both Ruff parse/version diagnostic channels are empty and the provider finishes.
`with_module` is the AST callback seam; rejection exposes diagnostics/statistics,
not an AST. Typed input/view/control failures also expose no AST (not every error
variant carries diagnostics/statistics). This is Ruff acceptance, not the existing
compatibility inspector's full admission contract. All eight legacy text entry
points retain their signatures/defaults.

`AcceptedByteModule` offers original bytes, range-checked `source_bytes`, metered
zero-copy `source_text`, `debug_bytes`, `location`, tokens and statistics. Invalid
UTF-8 text views fail locally; cancellation/resource failures latch. Source-backed
`DebugText::Source` stores a parse owner and adjacent leading/expression/trailing
byte ranges. Legacy `DebugText::Text` strings retain their content. Source equality,
hashing and comparable handling use **owner/range identity, not semantic equality**;
independent parses are not equal merely because their source spelling matches.
Opaque malformed comments remain in spans: no repaired strings, comment-elision
value reconstruction or CPython debug-constant synthesis is claimed.

##### Data Flow

Borrowed immutable bytes → closed `Legacy`/`Bytes` token provider → the existing
grammar over one shared fallible `CoreLexer` → provider finish and both diagnostic
channels → accepted callback. Effectful grammar operations propagate typed errors;
there is no diagnostic waiver, recovery-AST callback, source substitution, unsafe
UTF-8 conversion or reparse to obtain a usable tree. Recovery pattern conversion
is precharged before folding; recovery trees remain internal and never admitted.

Session checkpoints restore retained token prefixes and lexical/value/lookahead
state, not cumulative quotas or terminal control failures. Parser-driven recovery
re-lex remains live, not a stub. Original raw byte offsets include a BOM;
`location` subtracts three from first-line columns only, rejects offsets inside
the BOM and counts CRLF as one newline. BOM/non-ASCII/CRLF anchors are finite
coordinate evidence, not codec-policy closure.

| Default ledger | Bounds |
| --- | --- |
| Lexer | 2 MiB input; 32M work units (32 × 1024 × 1024); 32 MiB cumulative conservative allocation charges; 200000 tokens; depth 256; 1024 checkpoints; 10000 diagnostics |
| Parser | 200000 work units; depth 256; 4096 diagnostics; 32 MiB cumulative conservative charges |

Parser depth limits **both active grammar/reduction depth and nonrefundable
construction entries per complete top-level statement**. Nested suites and
speculative alternatives share that statement quota; only top-level sibling
completion releases its construction allowance. Fixed node-bearing wrapper layers
give the conservative derived envelope `4 * depth + 1` (**1025** by default),
**not measured AST height 256**. Cumulative charges are not exact boxed allocations
or live RSS; neither this envelope nor cancellation proves a hard stack bound or
deadline. Final safe UTF-8 borrow validation remains precharged, linear and
uninterruptible (at most 2 MiB under default input limits).

##### Edge Cases

- Module-only byte experiment; other modes reject through the experimental entry.
  Legacy text modes and entries remain available.
- A later source fault can win over an earlier syntax error during Ruff recovery.
  This is an explicit unresolved failure-priority control, not CPython parity or
  an exception certificate. Never fabricate certificates from physical locations
  or legacy syntax status/line fields.
- F2 excludes codec selection, contextual type-comment/ignore payload semantics,
  lazy CPython failure priority, facts dispatch/F3, full G4, version policy and
  public cutover. The helper stays; there is no native probe/fallback, fabricated
  `pythonVersion`, nearest-profile substitution or old-save capability upgrade.
- Immutable full-bundle native profiles with exact patch membership and a support
  window remain **proposed, not approved**. Fixed PY312 cannot preserve every
  arbitrary/future selected Python >=3.12 interpreter's grammar/stdlib/version.

##### Evidence and completed delivery

Coordinator-reported final validation passed **743 library tests / 191 ignored**,
including all **35 F2** and **23 F1** ordinary tests. Private Ruff totals are
**166 passed = 149 ordinary (114 previous + 35 new) + 17 opt-ins**, across the full
ordinary and explicit opt-in commands, **not one filter command**. All **364**
complete positive fact/ID/diagnostic/raw-order comparisons remain matched on the
normal text lane. The thirteen frozen F1 hashes (298 tokens) remain preserved.
Fixtures cover legacy AST/token comparisons,
source/debug ownership and byte identity, malformed-comment contexts, rejection
without callbacks, coordinates, quotas, cancellation, checkpoint restoration and
live re-lex. These are finite bounded evidence, not CPython parity. F1 receipts
below remain historical and cannot satisfy current F2 delivery gates.

**Regression and correction:** the initial broad run aborted on the existing
257-nested-parentheses test with a stack overflow; that run is not a pass. The fix
separates small internal `ParserFailure` propagation from the large public
`ByteParseFailure::Rejected` diagnostic/statistics report at the checked boundary.
Expression prefix and unparenthesized-atom handling were split off parenthesized
recursive frames with `#[inline(never)]`. This reduces recursive frame pressure
without allocation, a new grammar, a larger test stack or profile changes. The
failing test passed focused, then the full library rerun passed **743 tests**
(191 ignored) after the fix. This finite regression result is not a hard
stack-bound guarantee.

| F2 main-owned closeout item | Historical state at F2 handoff |
| --- | --- |
| Library / API preservation | **743 library passed / 191 ignored; 18 adapter + 8 engine passed**, after the stack regression fix |
| Explicit reference / native / Ruff oracles | **165 + 3 + 17 = 185 passed**, including known-limit assertions, **not all parity matches** |
| Product formatting / Clippy | Package formatting check and all-target `--no-deps -- -D warnings` passed; 19 upstream lifetime warnings remain visible |
| Vendor / source integrity | Schema-3 live checker passed: **89 files / 67 Rust sources / 2,219,373 bytes**, 65 upstream + two authored, 14 modified / 51 unchanged upstream; **84 vendor tests passed** after final fix; **264 source paths verified** |
| Patch layering | Third nine-file F2 patch layers **after** the old policy patch; old two patches and original 65-source pristine map unchanged. Ordered-reversal/authored-source checks passed; do not describe all three patches as disjoint |
| Python scripts | **336 discovered, 323 passed / 13 isolation-required skips**; explicit isolated byte / visitor / codec **23 / 43 / 24 passed**, none skipped; combined lanes cover **336 unique tests**, not 336 discovery-lane passes |
| Reference/data checks | Codec generator `--check` passed (70 tables / 62 ASCII-identity / 326 aliases); byte checker passed 219 outcomes / 20 debug cases / 53 relationships; visitor checks passed 111 classes / 108 in-domain / 147 node-bearing fields / 130 call-input obligations / 17 structural witnesses / 20 cross-family witnesses / 10 order obligations; Unicode-15 data/license hash checks passed |
| Independent checkout consumer | **PASS:** fresh 105-package consumer lock; one `native_typescript_public_api_offline` test; five contained Ruff crates; `tree_sitter_language` ABI 0.1.5; source-hash rechecks passed |
| Final read-only review | No material P1/P2 findings; Git diff whitespace check passed; privacy-term scan empty |
| Guarded final cache cleanup | **PASS:** matched repository, zero blocking processes / zero protected outputs, normal `debug`/`tmp` only; apply removed **1,385,746,432 estimated allocated bytes (~1.29 GiB)**; target absent, follow-up **`already_clean`**; no Cargo afterward |

Final implementation SHA-256 anchors:

- Provenance: `fa1ff1036b4c0fea10fa63454fa3aeba5f8c46a16ca023d635170fb870e6300f`.
- F2 patch: `c4a65d811a5d8bd8d2aca121c75219e6a5f2c00a4b04957278dc02157d9daf45`.
- Authored parser `byte.rs`: `3ff0ea87b77a23f7a594477007d6c8e180456dca0467dafb7012165b6f635e86`.

**Main-reported F2 consumer receipt:**
`python3.12 -B scripts/check_checkout_consumer.py --source-dir . --target-dir target --offline`
passed with the resolution/API/containment/hash results above. Its tested snapshot
is `6853da566520ac38ae6b8c021f702a57885b7e40f59ee190c946dbe32f67d82d`:
**264 paths / 12,002,034 bytes**, explicitly `source_snapshot_not_git_commit`.
It does **not** attest these later final-receipt prose bytes or an actual Git
revision. The unique owned consumer `TMPDIR` was cleaned; its cache parent is empty.

Guarded `feature_cache.py` preflight matched this repository and found zero blockers
and protected outputs, normal `debug`/`tmp` only. `--apply` completed the cache-only
removal recorded above; `target/` is absent and read-only follow-up reported
`already_clean`. **No Cargo ran after cleanup; no Cargo/build checks follow this
receipt-only update.** No owned debug/test artifacts or Python/Cargo scratch remain.
Existing `.ideomancer/` JS artifacts, global caches and installed binaries were
untouched. These were F2 receipts, not inherited F1 consumer/cache passes; they
do not attest F3a or current cache state.

All delivery gates pass **only for the bounded private implementation**. Full
CPython semantics/admission, contextual type comments, codecs, synthesized debug
constants, lazy failure priority, resource equivalence, approved version policy,
F3, full G4 and public cutover remained open at F2 handoff. That closeout did not
itself authorize further implementation; the user subsequently authorized F3a
separately. At F2 handoff HEAD was user-committed F1 `805edb0`, with F2 uncommitted
and unstaged. F2 is now committed at user-reported `1ef1f0c`.

##### Example usage

Private synthetic test pattern (not a public backend selector):

```rust,ignore
let options = ParseOptions::from(Mode::Module)
    .with_target_version(PythonVersion::PY312)
    .with_ast_only(true);
let mut cancelled = || false;
let accepted = parse_module_checked(
    b"x=f\"{call() # \xff\n=}\"\n", options,
    ByteParseLimits::default(), &mut cancelled,
)?;
accepted.with_module(|module, tokens| { /* inspect accepted Ruff syntax */ });
```

The debug span retains `0xff`; requesting it as text fails `InvalidUtf8`.
Successful Ruff syntax here does not certify CPython debug constants, cookies,
type comments or exception ordering.

##### Related files

- `vendor/ruff/crates/ruff_python_parser/src/{byte.rs,token_source.rs,lib.rs}`:
  experimental accepted-module facade, closed provider and preserved text entries.
- `vendor/ruff/crates/ruff_python_parser/src/parser/`: shared fallible grammar,
  construction/reduction accounting and precharged recovery conversion.
- `vendor/ruff/crates/ruff_python_ast/src/{nodes.rs,comparable.rs}`:
  source-backed debug storage and identity semantics.
- `src/analysis/python_ruff/byte_parser_tests.rs`: bounded ordinary F2 witnesses;
  `byte_lexer_{tests,acceptance}.rs`: retained F1 controls.
- [Feasibility ADR](python-native-replacement-feasibility.md),
  [release gates](releasing.md), `vendor/ruff/provenance.json`: decisions and
  separately owned final provenance. This documentation slice does not edit it.

#### F1 shared byte lexer experiment

**Historical F1 receipt.** F1 was subsequently user-committed at `805edb0`.
All results, counts, hashes, authorization and cache statements in this section
describe F1 handoff only; the authorized F2 ledger above supersedes its future-work
status. They do not attest the current F2 tree.

##### Overview

**Bounded F1 lexer goal COMPLETE / PROVED by compiled tests; all delivery gates PASS.**
Checkout-consumer validation and guarded cache cleanup are complete. This does
not prove byte parser input, AST/debug construction,
CPython admission, F2 or full G4, and does not authorize further implementation.
F1 supersedes F0's uncompiled feasibility finding only for lexical proof. One
fallible `CoreLexer` over borrowed bytes and a byte cursor serves both the legacy
`Lexer(&str)` facade and experimental `ruff_python_parser::lexer::byte::ByteLexer`.
There is no independent lexer, source masking/substitution, unchecked UTF-8,
parser/AST/debug-construction change, source-codec/type-comment semantic change or
facts dispatch change. Frontend-5/facts-7 names and production helper/API/defaults
remain unchanged; the implementation fingerprint changes transitively with the
new vendor provenance. At F1 handoff F2 needed approval; it has since been authorized
within the bounded scope above. Version/product-policy approval remains separate.

##### API / Interfaces

The doc-hidden `pub` vendor module is additive experimental plumbing, **not
`engine::v1` or a public backend selector**. `ByteLexer::new` takes `&[u8]`, `Mode`,
`ByteLexerLimits` and a cancellation callback (`true` cancels). `next_token`,
`current_token`, `take_value`, `checkpoint`, `rewind`, `re_lex_logical_token` and
`finish` are fallible. `finish` requires a genuine consumed EOF. Legacy signatures,
defaults and all four modes remain; legacy control is unlimited and has no
cancellation callback, with source faults unreachable from typed `&str`.

`original_bytes` and range-checked `source_bytes` borrow the unchanged backing
buffer. `source_text(&mut self, range)` returns a zero-copy checked view or
`ByteViewError::{InvalidRange, InvalidUtf8, ResourceLimit, Cancelled}`. Text views
are metered and cancellable, including repeated requests. Invalid UTF-8 views do
not poison the token stream; resource/cancellation failures latch. Validation uses
bounded chunks, then a precharged safe linear UTF-8 check to construct the borrow;
that final check is uninterruptible (at most 2 MiB under default input limits).
This is not a hard deadline or RSS guarantee.

Default limits: **2 MiB input, 32M work units (32 × 1024 × 1024), 200000 tokens,
depth 256, 32 MiB cumulative conservative allocation charges, 1024 checkpoints,
10000 diagnostics**. Allocation accounting is not live residency.

##### Data Flow

The shared cursor distinguishes scalar, malformed input and EOF; raw NUL is
`Scalar(0)`, not EOF. Only the existing `lex_comment` transition consumes opaque
payload bytes, including in the shared f-string replacement-expression context.
Malformed ordinary-string, outer f-string and format-text bytes produce structured
`SourceFault` ranges, not Python exception certificates. Token spans and borrowed
source pointers retain their original byte identity.

Checkpoints belong to a unique atomic lexer-session ID, not merely a buffer.
Restoration includes current token/value and taken state, cursor/token start,
previous opaque state, diagnostics, indentation and interpolation stacks, including
non-LIFO restores. A source fault is sticky until an owned prior checkpoint is
restored. Cancellation/resource failures and monotonic work/token/allocation/
checkpoint counts are never cleared or refunded by rewind. Re-lex rejects a
non-newline or an offset at/after the current cursor, including an unconsumed newline.

##### Edge Cases

- Malformed-byte guarantees are **Module mode only**. Valid UTF-8 differential
  coverage includes Module, Expression, ParenthesizedExpression and Ipython.
- Cookie/type/ignore payloads are lexically opaque comments, not semantic admission.
  Debug-shaped replacement comments tokenize; F1 did not construct debug storage.
  F2 now adds source-backed ranges, not CPython debug constants. Root NUL rejection
  and encoding selection remain separate.
- At F1 handoff byte parser/source/debug integration and BOM/coordinate anchors
  were future F2 work. See the current F2 ledger for implementation and finite
  evidence; full admission/lazy-error precedence remains open. F1 is not G4 parity.

**Current validation reported by the coordinator:** all **131 private Ruff tests
passed**, including **23 ordinary F1 tests** (22 acceptance + one independent
legacy baseline) and **17 existing opt-in tests**, after all fixes. All **364**
current complete positive facts/IDs/diagnostics/raw-replay cases matched on the
unchanged normal `&str` path. Current preservation passed **708 library tests
(191 ignored)** and **18 adapter + 8 engine** tests. Explicit **165 reference +
3 native** tests also passed; with the 17 Ruff opt-ins from the full 131-test run,
**all 185 explicit gates passed**, including known-limit assertions—not 185 parity
matches. These are current feature results; older receipts below remain historical.

Thirteen complete ordered kind/range/flag/value/error traces were frozen **before
core edits**, covering **298 tokens including EOF** across all four modes. Both
legacy and byte facades passed all thirteen hashes using the
[frozen baseline](python-byte-lexer-baseline.json). The legacy `Send + Sync`
assertion compiled and passed inside the baseline test in the full 131-test run.
The additional **48** full valid-UTF-8 trace comparisons share the core and are supplementary,
not independent preservation proof. The acceptance matrix includes **128** malformed
comment ending/adjacency combinations, **32** valid comment counterparts, **24**
opaque type/ignore/cookie payloads, **32** replacement-comment contexts and **48**
negative string/f-string contexts (plus **48** fault-location/unterminated probes).

The initial run had 21 passes/two failures: an unconsumed newline at
`offset == cursor` was incorrectly accepted; rejecting offsets `>= cursor` fixed
the real re-lex API issue without rewriting source. The raw-`0xff` newline
expectation was corrected from `5..6` to `4..5`: `0xff` occupies one byte (test
off-by-one). Review's P2 unmetered-source-view finding is fixed; the passing root
regression covers repeated views, cancellation and UTF-8 chunk boundaries with
bounded `&mut self` control and explicit view-error variants. The **23** F1 count
includes this additional regression beyond the agent's earlier 21 acceptance
tests. All **131** passed after these fixes. No additional core changes are
planned; provenance/patch/authored-source anchors below are stable. The P2
source-view accounting review item is closed. Final read-only review found no
material P1/P2/P3 findings; the new schema-2 guards passed. Structured source-fault
behavior and compiled lexical proof are established, not outstanding concerns.

| Current gate | Coordinator-reported result |
| --- | --- |
| Unfiltered library / API preservation | **708 library passed / 191 ignored; 18 adapter + 8 engine passed** |
| Explicit reference / native / Ruff gates | **165 + 3 + 17 = 185 passed**, including known-limit assertions, not all parity matches |
| Product formatting / all-target Clippy | Passed; product-only formatting and `--no-deps -- -D warnings` |
| Global script discovery | **310 discovered, 297 passed, 13 isolation-required skips** |
| Explicit isolated byte / visitor / codec suites | **23 / 43 / 24 passed**, no skips; combined lanes cover **all 310 unique tests**, not 310 discovery-lane passes |
| Vendor scripts / schema-2 checker | **58 passed**; checker passed at **87 files / 66 Rust sources / 1,972,891 bytes** (65 upstream + one local; eight modified / 57 unchanged upstream) |
| Source inventory | **261 paths passed** |
| Offline checkout consumer | Passed: fresh **105-package** lock, **one native TypeScript public-API test**, five contained Ruff crates, ABI **0.1.5**, source hashes rechecked |
| Guarded cache cleanup | Passed: **1,360,498,688 estimated allocated bytes (~1.27 GiB)** removed; target absent, follow-up **`already_clean`** |

**Completed F1 delivery:** the offline consumer's tested source snapshot is
`2cea3f996bf4a0e0cbbfd242b681331fb2208a3f0e6ac1fba2e4e81472869c6e`.
This is not an actual Git revision or an attestation of final documentation bytes.
Its unique owned cache `TMPDIR` was cleaned, with none left. Guarded preflight
found **zero blockers / zero protected outputs**, normal `debug`/`tmp` only;
cleanup removed **1,360,498,688 estimated allocated bytes (~1.27 GiB)**. Target is
absent and follow-up reported **`already_clean`**; **no Cargo ran after cleanup**.
No owned debug/test artifacts were retained; the root cache parent is empty.
Existing `.ideomancer/` JS artifacts and global caches were untouched. Final
source/Git/helper checks are read-only, without rebuilding.

At that handoff F1 changes were uncommitted and unstaged, with no agent commits or
pushes, following the user-committed pre-F1 `fdf4e58` checkpoint observed clean.
The user subsequently committed F1 at `805edb0`; current F2 remains uncommitted.
Existing CI's ordinary root test
lane selects the F1 tests; no public backend or new runtime Python path is introduced.

##### Example usage

Private lexical example: `b"x#\xff\ntail=1\n"` retains the comment bytes and yields
the following `tail` token. A checked text view over that comment returns
`InvalidUtf8` without stopping lexing. By contrast `b"x='#\xff'\n"` faults in
string text. Neither outcome certifies CPython file admission or exception class.

##### Related files

- [`byte_lexer_acceptance.rs`](../src/analysis/python_ruff/byte_lexer_acceptance.rs),
  [`byte_lexer_tests.rs`](../src/analysis/python_ruff/byte_lexer_tests.rs) and
  [baseline JSON](python-byte-lexer-baseline.json): ordinary root tests and frozen traces.
- [`lexer.rs`](../vendor/ruff/crates/ruff_python_parser/src/lexer.rs) and
  `lexer/{cursor,indentation,interpolated_string,byte}.rs`: shared core/state and facade.
- [`provenance.json`](../vendor/ruff/provenance.json): strict schema 2; two disjoint
  four-file patches (`ast-only-policy.patch` unchanged, plus
  `byte-lexer-experiment.patch`) and separately hashed original MIT `lexer/byte.rs`.
  The **65-source upstream pristine map is unchanged**: eight modified upstream,
  57 unchanged, plus one authored source = **66 Rust sources** in **87 vendor files /
  1,972,891 bytes**. Source inventory: **261 paths**, five additions to F0's 256.
  No manifests, dependencies or tools changed.
- Current SHA-256 anchors: provenance
  `83b701ef82cd549d1b01501520f57b9504e3decac32cdc7d151add639f892800`;
  F1 patch `4f4d3a244236a3e730ab805716f23f581483fa6e7a38060b1ea10c344fe5aac5`;
  authored facade `d8e617b7bb9401e96263997b99151cfa02e3dd0af1254a384c7569e12d2fec94`.
  Retain root MIT and Ruff licenses, plus existing PSF/Unicode notices unchanged.

#### F0 byte-input and version feasibility

**Historical F0 checkpoint:** uncompiled findings and clean-cache receipts below
are superseded only by the bounded F1 lexical evidence above, not by parser proof
or current-tree closeout. HEAD references describe that historical observation.

##### Overview

**Full replacement selected; bounded F0 investigation explicitly authorized.** The
main-owned [feasibility ADR](python-native-replacement-feasibility.md) is the design
record. **F0 investigation is complete.** Its source audit finds a **conditional GO** for proposing separately bounded
F1/F2 prototypes, not an implemented, compiled or demonstrated byte-aware Ruff.
Frontend-5/facts-7 names, private G2/G3 closure, production helper and runtime
compatibility policy remain unchanged; there is no production code or dataset refresh.

##### API / Interfaces

The proposed byte-backed lexical input plus narrow checked source views retains
Ruff's grammar. It is not a thin adapter: `TokenSource` owns a concrete `Lexer`
with lookahead/checkpoint/rewind/re-lex obligations; `Cursor` uses `Chars`/`&str`.
Spanning debug `String` ranges may require AST/API changes. This exceeds the current
four-file vendor policy surface and is not authorized as a production patch.

Version strategy is independently **proposed**: immutable full-bundle profiles,
exact patch members and an enumerated release support window. Production currently
uses the selected interpreter's grammar, stdlib, actual version token and legacy
snapshot identity, dynamically >=3.12 and not CPython-only. A fixed profile cannot
preserve all future/arbitrary interpreter behavior. Product approval is required
before any finite-policy narrowing, native wire representation or default change.
Legacy `Toolchain::Python { python }` continues through the helper; no native probe,
fallback, fake `pythonVersion`, nearest-profile substitution or old-save upgrade.

##### Data Flow

The read-only reference checker parses bounded synthetic original bytes with exact
trusted CPython 3.12.11/UCD15. Its **219 named cases** comprise **107 accepted / 112
failures**: SyntaxError at line 0 = **20**, lines 1/2/3/4 = **36/13/3/1**,
UnicodeDecodeError at line 0 = **39**. There are **53 complete AST-with-attributes
control relationships**. This is reference evidence, not comparison with a native
byte implementation. Debug f-strings admit malformed comment bytes while omitting
comments from synthesized debug constants; checked token text alone is insufficient.
See the ADR for proposed original-byte ownership, checked views and failure scheduling.

##### Edge Cases

F0 authorization does not grant expanded production vendor/AST changes, source
repair, tool installation, public selectors, finite-profile policy or cutover.
F1/F2 required separate bounded approval at F0 handoff; both have since been
authorized within their recorded scopes. G4 is no longer awaiting initial direction,
but byte proof, version policy, codecs, contextual errors, failure precedence and
resource compatibility remain open; G5/G6 are not approved.

**Completed F0 validation:**

- Reference checker: **219/219 expected outcomes, 219 `ast.parse` calls**, 107
  accepted / 112 errors, **53 AST-with-attributes controls** and **20 debug cases**.
- Isolated byte suite: **23 passed, no skips**. Global discovery: **286 tests,
  273 passed, 13 isolation-required skips**. Explicit isolated byte/visitor/codec
  lanes: **23 / 43 / 24 passed, no skips**. Combined lanes cover **all 286 unique
  tests**, not 286 discovery-lane passes.
- Source integrity: **256 paths** (253 + ADR + two scripts). Vendor integrity:
  **85 files / 65 sources / 1,882,473 bytes**, unchanged by F0. Git whitespace
  checks passed.
- Independent architecture review found no blocking correction. F1 must prove
  typed scalar/error/EOF outcomes, noncommitting lookahead and rewind of deferred
  failure state; F2 must add explicit BOM-coordinate anchors. These are future
  obligations, not implemented proof.
- F0 changed only scripts/docs/CI: no Rust/Cargo build, native-engine or vendor
  change, or dataset refresh. No Rust/consumer rerun was needed or claimed.
  The helper reported **`already_clean`**; no fresh build/cache removal was needed.
  The unique owned `TMPDIR` run was cleaned with none left and no retained artifacts.

Prior facts-7 tests and cleanup receipts remain historical; profile names and
existing uncommitted work at HEAD `523cd7b` are unchanged. After documentation
edits, final verification is pure-Python source/helper and Git inspection only,
without a Rust rebuild.

##### Example usage

Reference-only reproduction, not a native parity or cutover gate:

```sh
python3.12 -I -S -B scripts/check_python_byte_contract.py
python3.12 -I -S -B scripts/test_python_byte_contract.py
```

##### Related files

- [Feasibility ADR](python-native-replacement-feasibility.md): source audit, alternatives and staged gates.
- `scripts/check_python_byte_contract.py`, `scripts/test_python_byte_contract.py`: read-only reference/tamper checks.
- `src/python_extract.py`, `src/analysis/python_ruff.rs`: unchanged helper/private frontend.
- `vendor/ruff/crates/ruff_python_parser/src/{token_source.rs,lexer/cursor.rs}`: concrete byte-interface constraints.

#### Ruff visitor contract batch: frontend-5 / private facts-7

**Historical visitor checkpoint:** policy names/closed private G2/G3 scope remain
current; validation, HEAD, uncommitted-work and cache receipts below are historical,
not current F2 closeout.

##### Overview

Current private policies are `python-ruff-private-5-py312-visitor-patterns` and
`python-ruff-private-facts-7`. This bounded batch targets finite **private G2/G3
implementation closure for the currently admitted Python 3.12 Module-AST lane**,
not G4 replacement compatibility. It preserves uncommitted facts-5/facts-6 work at
actual HEAD `523cd7b`. Production `python-static-8-generic-facts`, the trusted
Python >=3.12 helper, public API, CLI, evidence and default are unchanged. There is
no visitor/normalizer rewrite, dependency change or new framework semantics.

##### API / Interfaces

The executable [class/field contract](python-visitor-contract.json) and
[synthetic witnesses](python-visitor-witnesses.json) use profile
`cpython-3.12.11-module-visitor-v1`. The closed inventory has **111 modern CPython
3.12 classes**, **108** in the Module domain; `Interactive`, `Expression` and
`FunctionType` roots are explicitly outside scope. There are **188 fields**
(184 in-domain), including **147 in-domain node-bearing fields**: **130 field
obligations with case-unique observable call inputs** and **17 structural
population/neutral witnesses**. These are not 130 independent proofs. Attributes
are normalized span metadata; complete source/location compatibility stays G4.

##### Data Flow

`scripts/check_python_visitor_contract.py` reads only the two fixed JSON inputs,
checks the independent hand-reviewed field-type/disposition catalog and runtime
`_fields`/`_attributes`, and AST-parses synthetic sources with `type_comments=True`.
It never executes witnesses or application code. The **10 field-order obligations**
check distinguishable input groups, **not output ordering**. That requires the
separate Rust helper/Ruff oracle comparing complete facts, IDs, diagnostics and
unsorted raw replay traces; sorted/deduplicated facts alone are insufficient.

The **20 cross-family fixtures** cover all marker classes, every function argument
annotation/default group, async/class/decorator/type-bound alias replay,
multi-generator comprehensions, interleaved call callee/star/keyword groups,
labelled hidden metadata beyond rendering caps, optional children and f-strings.
They exercise the existing bounded lowering and transactional replay, not a new
semantic framework.

##### Edge Cases

The proof surfaced a real G4 gap: Ruff's `at_pattern_start` lacked AST-only
`FStringStart` admission for class-first and later-sequence children. Singleton-first
sequence elements already accepted in both modes before this patch. The predicate
now uses the same conditional policy as the earlier mapping-key predicate.
AST-only extra admission remains default-false; previously valid default-mode
forms are unchanged. An initial root test wrongly expected default singleton
f-string patterns to reject; it was corrected to honor upstream first-element
acceptance, not to waive a failure.

A later malformed control exposed an **independent upstream sequence separator
bug**: `[1 other]` and `[f'{v()}' other]` could consume an arbitrary token before
the closing delimiter as though it were a comma. `pattern.rs` now requires
`self.at(TokenKind::Comma) && peek-closing` for that path in **both modes**.
This grammar correction intentionally rejects previously erroneously accepted
malformed default-mode inputs; it is the exception to default-behavior preservation.
Malformed inputs must produce zero validated callbacks; no diagnostics are waived.

The same four patched source files and **65-source pristine closure** remain.
Current vendor provenance is **85 files / 65 source files / 1,882,473 bytes**;
policy-patch SHA-256 is
`e79a66530f58f63371c0423f5f0469ff82f9b0193f57b6ba8672c3c33aa4e90e`,
and provenance anchor is
`b8246ec2c0911719ddd715f80dac504795c97f70ab828bd4375d18538c237ee0`.
The source inventory is **253 paths**, five additions to 248: the two JSON files,
checker, script tests and Rust visitor batch. The current source check passed at
253 paths; vendor integrity passed at the updated byte closure above. No data,
dependency or license changes accompany this batch.

**Current validation after both parser fixes:**

| Gate | Actual result |
| --- | --- |
| Full Ruff gate | **108 passed, including 17 opt-in tests** |
| Complete positive preservation | **344 prior + 20 new = 364** matching complete fact arrays/IDs/diagnostics/raw replay |
| Prior compatibility oracles | All prior failure, Unicode, codec and **787-outcome contextual** gates passed; known-difference/exclusion assertions are not parity matches |
| Product static checks | Formatting check and all-target Clippy **`--no-deps -- -D warnings`** passed |
| Global script discovery | **263 discovered: 257 passed, six skipped** for isolation requirements |
| Isolated script lanes | Visitor **43 passed**, codec **24 passed**, no skips; combined lanes cover **all 263 unique tests**, not 263 discovery-lane passes |
| Contract and focused visitor gates | Checker and all **three visitor tests**, including the 20 complete comparisons, passed |
| Parser controls | Both constructors and both AST-only modes passed singleton-sequence acceptance and malformed missing-separator/zero-callback controls |
| Vendor/source gates | **34 vendor script tests** passed; vendor integrity **85 files / 65 sources / 1,882,473 bytes** and source **253 paths** passed |
| Broader library/API preservation | **685 library passed / 191 ignored**, **18 adapter + 8 engine passed**; ignored tests are not passes |
| Explicit reference/native preservation | **165 reference + 3 native passed**; with **17 Ruff opt-ins**, **185 explicit gates passed**, including known-limit assertions—not all parity matches |
| Current offline consumer | **Passed** fresh **105-package** lock resolution and **one native TypeScript public-API test**, five-Ruff-crate containment, ABI **0.1.5** and source-hash rechecks |
| Consumer scratch | Configured unique owned cache `TMPDIR` cleaned; none left |
| Guarded cleanup | Preflight **zero blockers / zero protected outputs**, normal `debug`/`tmp` only; removed **1,374,564,352 estimated allocated bytes (~1.28 GiB)**; target absent, follow-up **`already_clean`**, no Cargo afterward |
| Source/vendor/Git before final documentation edits | **253 paths**, vendor **85 files / 65 sources / 1,882,473 bytes**, and Git diff checks passed |

The earlier singleton-sequence root-unit expectation was corrected to upstream
acceptance with both false/true AST-only settings and both constructors. The real
missing-separator grammar bug is fixed and its controls now pass in both modes and
constructors; these corrections do not weaken tests. CI includes checker/tests
with `-I -S -B`. Actual implementation differences are the narrow parser-start
predicate and separator fix plus proof files, **not rewritten visitor/normalizer
engine code**. No further code changes are planned.

**G2 and G3 PRIVATE IMPLEMENTATION COMPLETE/CLOSED.** The completed preservation
checkpoint supports the qualified conclusion: “Private implementation complete for
current admitted Python 3.12 Module-AST lane:
closed class/field inventory + full-output/raw-replay coverage; not complete Python
compatibility, G4 bytes/admission/failure/resource equivalence, or production cutover.”
G4 version parity is also open; public G5/G6 integration/cutover is not approved.
All 364 complete positives and prior failure/data/reference gates passed. Consumer
validation and guarded cleanup complete the **local macOS / Rust 1.89 delivery
closeout**; this is not hosted/platform validation or full production approval.
The tested consumer content snapshot `source_sha256` is
`0e71afaa639a38f3ca0022726dc24bb24257eee8a01845ac7f36900fe4471f60`,
**not an actual Git revision or an attestation of later documentation bytes**.
Nothing was staged, committed or pushed; actual HEAD remains `523cd7b` and prior
facts-5/6 work is preserved uncommitted. The source/vendor/Git checks above preceded
final documentation edits; final source/Git/helper checks are read-only, with no
rebuild. No Cargo ran after cleanup. No owned debug/test artifacts were retained,
the unique owned cache scratch was cleaned with none left, and `.ideomancer/` JS
artifacts/global caches were untouched. The facts-6 **1,372,758,016-byte** cleanup
is historical and separate from facts-7's **1,374,564,352-byte** removal, despite
both rounding to ~1.28 GiB.

Concrete G4 exception-class gap: contextual type-comment errors in for/with/class
suites can be `IndentationError`, while current `Error::Syntax` status/line fields
intentionally leave `failure: None`. Keep that conservative behavior: no placeholder
certificate or inferred `SyntaxError` subclass. Exact arbitrary type-comment
locations/classes are not closed by selecting another PEG parser alone and do not
reopen the completed visitor inventory.

**Prior checkpoint STOP — superseded for F0 authorization only:**
“STOP parity expansion after this bounded gate. G4 needs a user choice.” The user
has now explicitly selected contract-preserving full replacement and authorized
the recommended bounded byte-aware Ruff feasibility/version investigation. See
the [F0 record](#f0-byte-input-and-version-feasibility); this does not authorize
production expansion or close G4–G6.

##### Example usage

Maintainer gate examples, using installed trusted exact CPython 3.12.11:

```sh
python3.12 -I -S -B scripts/check_python_visitor_contract.py
python3.12 -I -S -B scripts/test_python_visitor_contract.py
RUSTUP_AUTO_INSTALL=0 IDEOMANCER_TEST_PYTHON="$(command -v python3.12)" \
  cargo test --locked --offline --jobs 2 --lib ruff_visitor_batch \
    -- --include-ignored --nocapture --test-threads=2
```

These focused gates do not replace the existing reference/native/Ruff preservation,
metadata, Unicode/codec/failure, API, static, source/vendor and consumer gates.

##### Related files

- [Visitor contract](python-visitor-contract.json), [witnesses](python-visitor-witnesses.json)
- `scripts/check_python_visitor_contract.py`, `scripts/test_python_visitor_contract.py`
- `src/analysis/python_parity/ruff_visitor_batch.rs`, `ruff_facts_batch.rs`
- `src/python_extract.py`, `src/analysis/python_ruff/{facts,expressions,metadata}.rs`
- `src/analysis/python_native/projection.rs`, `vendor/ruff/patches/ast-only-policy.patch`
- [Development gates](development-workflow.md), [source delivery](releasing.md)

#### Historical Tree-sitter reference lane and parity foundation

The following reference-lane contracts/results are not the current Ruff admission
profile. In particular, their ASCII/cookie/named-escape exclusions remain scoped to
those historical policies.

P1 has a **private captured-source AST parity harness**, a native parse-only
front-end and bounded class/function/header/body/import candidates, not a production native Python
backend. The production helper, evidence v1 serialization,
`python-static-8-generic-facts` identity, snapshot formula, scanner/module policy,
redaction and resource limits remain unchanged. There is no new CLI flag, public
toolchain variant or default migration. The private front-end adds the exactly
pinned Python grammar dependency described below.

Production extraction and the harness use the same private `extract_captured`
seam in `src/analysis.rs`. It serializes the bytes already captured by the no-follow
scanner, retains the 40 MiB helper-input gate, and invokes the existing isolated
bounded helper. It does not read target paths again. Fixtures in
`src/analysis/python_parity.rs` are independently synthetic and use automatically
cleaned temporary directories, not private application examples or new build caches.

Four ordinary unit tests check identity preimages, comparison sensitivity, limit
boundaries and fail-closed oracle selection. Eight explicit AST oracle tests pin:

- Full ordered fact tuples and IDs, encoded metadata and Unicode/surrogate escapes.
- Definitions, lexical ownership, imports, decorators and ordered parameter kinds.
- Direct local-call candidates, parameter shadowing and literal-write invalidations.
- Identical same-line call deduplication, repeatability and input-order independence.
- Direct route/prefix syntax versus dynamic boundaries and literal redaction.
- Valid/malformed-file isolation: a failed file retains only its module fact.
- Unicode identifiers/paths, CRLF, UTF-8 BOM, encoding cookies and invalid bytes.
- Captured-byte replay after source replacement/removal, nonexecution markers,
  exact production-response equivalence and unchanged persistence identity.

Two further oracle cases compare private front-end classifications/digests, not
facts, with the AST helper. They expose grammar-versus-AST acceptance differences
and intentionally unsupported encodings rather than hiding them as parity.
Five declaration-candidate oracle cases compare complete, unfiltered ordered AST
fact vectors for the supported subset, pin signature limits and metadata escaping,
and verify whole-file rejection, isolated transactions and captured-byte replay.
Seven header-expression cases add typed/defaulted parameter kinds, multiline spans,
literal spelling/redaction, exact shape budgets, hidden-call rejection, signature
limits/replay and malformed physical-newline rejection against the AST oracle.
Seven body cases compare calls, writes/invalidation, returns, clipping and statement
extents; verify hidden call retention and helper exclusions; test parser nesting;
and compare direct-call/shadowing behavior through an isolated resolver fixture.
Seven import cases add exact metadata/spelling, scope and body combinations,
absolute-alias side-output exclusions, relative-import neutrality, long targets and
clipped callees, unreviewed grammar rollback, and captured-byte replay/isolation.
Six multiline-import cases add parenthesized lists/trailing commas, comment and
implicit-continuation handling, closing-delimiter spans, unchanged alias exclusions,
metadata capacity boundaries and replay. A CPython-valid nested dedent that the
pinned grammar rejects remains an explicit baseline-only classification difference.
Eight alias-warning cases compare full ordered facts **and diagnostics**, including
direct/aliased dynamic calls, suppression/overwrite, persistent scope names,
fresh-callee clipping, full targets, hidden calls, duplicate warnings, lexical sorting,
transaction isolation, retained constructor exclusions and captured-byte replay.
Seven class cases add plain declarations/methods, exact signatures, mixed lexical
ownership, class-suite writes, closing spans, class-inclusive alias lookup, excluded
header/return forms, transactions and replay. Comparisons retain every fact and warning.
Eight base/assignment-annotation cases add ordered/deduplicated base syntax, direct
class attribute annotations, annotation-only nonwrites, supported RHS contexts,
whole-statement spans, unclipped field symbols, shape limits, alias warnings,
metadata exclusions, malformed comma-only base lists, isolation and replay.
Eight core-expression cases add container/operator/index/slice shapes, broad
call-free defaults, opaque-node rendering budgets, hidden descendants, malformed
grammar corrections, cross-family writes and replay. Seven ordinary-suite cases
add conditionals, loops/context managers including async forms, neutral binders,
owner/end restoration, alias visitation order, jumps, rollback and replay.
Eight exception/neutral-statement cases add ordinary/starred handlers, assertions,
raise/cause traversal, global/nonlocal, narrow delete and all augmented operators,
alias order, malformed grammar, hidden calls, metadata guards, isolation and replay.
Ten generalized-target cases add chained/destructuring assignments, AST-root write
eligibility, grouped annotations, neutral target traversal, shallow metadata guards,
arbitrary callees/receivers, argument grouping/unpacks, malformed forms and replay.
Ten closure-expression cases add lambda parameter roles and defaults, list/set/dict
comprehensions, generator expressions and direct generator arguments, neutral
binders/aliases, opaque budgets, hidden descendants, malformed operand roles,
exception aliases, resource isolation and replay.
Ten suspension/named-expression cases add exact Await/Yield/YieldFrom/NamedExpr
shapes, syntax roles versus grouping, AST-only contexts, await/power precedence,
nonwrites and alias neutrality, opaque budgets, defaults, guards and replay.
Twenty-two larger-batch cases compare matching/pattern families and guards, generic
declarations/type aliases, call-free broad headers, star/future imports, semicolons,
continuations, reviewed tabs, combined ownership/aliases, grammar boundaries and replay.
Twenty-two lexical cases compare ordinary/numeric spellings and f-string structure,
PEP 701 fields/specifications, decoded-payload redaction, decimal conversion limits,
pattern boundaries, malformed inputs, hidden calls, resource rollback and replay.

All one hundred and sixty-two oracle cases are **ignored in the ordinary suite**. Run the gate explicitly
with an absolute path to an installed, trusted Python >=3.12:

```sh
RUSTUP_AUTO_INSTALL=0 IDEOMANCER_TEST_PYTHON="$(command -v python3.12)" \
  cargo test --locked --offline --jobs 2 --lib analysis::python_parity \
  -- --ignored --nocapture --test-threads=2
```

An unset, missing, relative, old or non-Python selection fails rather than silently
skipping acceptance. The gate reports the actual interpreter version. Semantic
comparison keeps every fact field, ID, encoded value, diagnostic and array order;
interpreter metadata is checked separately and is never stripped from real evidence.
Fixture expectations are reviewed code, not automatically regenerated goldens.

### Private parse-only front-end

The parse-only entry point in `src/analysis/python_native.rs` operates on borrowed captured bytes. It has
no production caller, discovery switch or evidence-publication path. Dependency
pins are Tree-sitter **0.25.10**, Python grammar **0.25.0**, and language ABI bridge
**0.1.5**. The normal dependency compiles generated C parser/scanner code and adds
build cost; it is not a target Python runtime or an automatically installed tool.
The [retained grammar notice](third-party-notices.md) covers its reviewed MIT text.

Its private parse report contains parser identity, path/module, original-byte SHA-256,
bounded traversal counters and one classification/diagnostic per input. It returns
no tree, source text, fact records, Python runtime version, source-completeness flag
or trusted snapshot identity. `SyntaxAccepted` means the pinned CST has no error or
missing nodes and its visible-node traversal finished within bounds. It does **not**
establish CPython AST acceptance: for example, the grammar accepts Python 2 print
syntax which the Python 3 AST oracle rejects.

The front-end accepts UTF-8, optionally with a leading UTF-8 BOM. Digests always
cover original bytes, including that BOM. Effective encoding declarations on the
first two physical lines (LF, CRLF or bare CR) yield `UnsupportedEncoding`, even
when declaring UTF-8 or containing only ASCII. Cookie detection precedes UTF-8
validation; invalid UTF-8 without an effective cookie is also explicitly unsupported.
There is no silent Latin-1 decoding, transcoding or encoding-parity claim.

Input gates retain 5,000 files, 1 MiB/file and 16 MiB total source, reject invalid or
duplicate relative paths, and bound path/module metadata to 4,096 bytes each. A
1 MiB compact-JSON report allowance is reserved before parsing, including escaped
metadata and worst-case summaries. The file-count maximum does not guarantee that
every metadata set fits that separate report allowance.

One cooperative 60-second invocation budget covers validation, hashing, parser
input/progress callbacks, immediate post-parse checks and traversal. Cancellation
is latched independently of whether a tree was returned: EOF caused by a cancelled
input callback cannot become accepted partial syntax. A cursor walk counts visible
CST nodes, including punctuation/comments/error/missing nodes, with 200,000 nodes
per file and depth 256 (root depth zero). Trees are dropped between files. These
are not hard native-allocation or process-RSS limits: the parser may allocate
before traversal, and bounded digest/report finalization can continue after expiry.

Ordinary Rust tests exercise the parser without an interpreter:

```sh
RUSTUP_AUTO_INSTALL=0 cargo test --locked --offline --jobs 2 --lib analysis::python_native -- --test-threads=2
```

### Private declaration-fact candidates

A separate private candidate entry point uses
`src/analysis/python_native/facts.rs`. It observes the same counted CST enter/exit
events as the front-end: one parse and one walk per file, with no fresh deadline,
node allowance, second scan or second source read. Production extraction never
calls it. Its output has per-file outcomes and candidate facts, not `Evidence`,
source-completeness authority, a Python runtime version or a trusted snapshot.

The accepted file subset is deliberately small:

- Modules containing supported declarations, `pass`, comments and the limited
  expression/assignment and import statements described in the slices below.
- Ordinary `if/elif/else`, `while/else`, `for`/`async for`/`else`, and
  `with`/`async with` suites, now with reviewed general target binders. These do not
  create lexical scopes, binder-write facts or control-flow proof.
- Exception suites, assert/raise/global/nonlocal, and narrowly admitted del/augmented
  statements as described below. These preserve traversal without invented writes.
- Undecorated synchronous/asynchronous functions, including nested declarations,
  with bodies containing supported statements. Async declarations do not imply
  support for `await` or asynchronous execution analysis.
- Plain undecorated classes with single-line `class Name:` or explicitly empty
  `class Name():` headers, plus reviewed multiline/generic call-free headers, ordinary methods,
  and mixed nested class/function declarations. Admitted statements use their
  innermost lexical definition as owner. Supported annotated assignments use
  the bounded annotation grammar without inferring types or new runtime bindings.
- Positional, positional-only, keyword-only, `*args` and `**kwargs` parameters,
  with validated separators/order and no duplicate names. The bounded header
  annotations/defaults described below are optional; signatures still contain
  names/order/kinds only.
- ASCII class/function/parameter names. Unicode paths and supplied module metadata are
  preserved exactly; identifier normalization is not approximated.
- Space-only or pure-tab indentation lanes, LF/CRLF, token-separator tabs, reviewed
  explicit continuations and an optional UTF-8 BOM. Simple semicolon lists and
  multiline declaration headers with inline simple bodies are admitted.

Decorators, call-bearing declaration headers/bounds, type comments, later-version
type-parameter defaults, unreviewed lexical/layout and other syntax forms, and
all other unmodeled forms reject the **whole file**. Calls/writes/returns are
accepted only through the documented body slice; calls in declaration headers
remain unsupported. Calls in admitted statement conditions/iterables/contexts are supported.
So do non-ASCII identifiers,
NUL, bare CR formatting, mixed indentation styles and unsupported
whitespace outside comments. Some rejected forms are valid Python; rejection means
this candidate policy cannot prove whole-file fact parity, not that the AST helper
must reject them. Later syntax/resource errors are not hidden by an earlier
unsupported form.

`AcceptedFacts` is distinct from parse-only `SyntaxAccepted`. Each rejected file
retains only the path-stable module baseline, never an accepted declaration prefix.
Accepted candidates match every AST fact field and global ordering, including
Python's spaced ASCII-escaped JSON identity preimages, surrogate pairs, signature
strings, parameter spans and function ends excluding trailing comments. More than
128 counted parameters or a signature exceeding 16,384 bytes yields the helper's
exact `{"truncated":true}` signature value; parameter facts remain subject to the
ordinary transaction/resource gates. Variadic names are not counted in that 128 limit.

Candidate files retain their original-byte digest and borrowed path/module data.
Parser and collector implementation identities remain separate from production
evidence identity. The candidate identity also fingerprints the collector policy
and implementation; equal declaration facts do not erase differing captured inputs.

Existing input, 1 MiB summary, node/depth and cooperative invocation bounds remain.
Candidate output is separately capped at **100,000 facts including baselines**,
**100,000 warnings** and **32 MiB combined encoded output**, with another
**32 MiB pending working allowance** for owned frame text, parameter/signature
storage, persistent file-local aliases, retained warning storage and temporary construction. Admission
and borrowed baseline reservation precede allocation. A file that exhausts its
allowance rolls back to its module baseline; invocation cancellation also clears
earlier declaration candidates and warnings. These allowances do not bound total process RSS or
native parser allocation. Tests inject small limits and deterministic cancellation
checkpoints rather than relying on wall-clock timing.

This foundation does **not** establish full Python parity or a production native
backend. Broader expression/control-flow and encoding parity, full import/alias semantics, extended class forms,
constructor forwarding, FastAPI semantics, capability/identity design and default
replacement remain later gates. No existing AST expectations were relaxed.

### Bounded header annotations and literal defaults

The private `python_native/expressions.rs` helper normalizes only expressions
admitted by a narrow structural policy. It builds borrowed-span descriptors from
the same counted walk, not a second CST traversal or Python evaluation. Arena
growth, deferred parameter metadata and renderer scratch are charged before
allocation to the existing pending-work budget. Final rendered values are compacted
before entering output facts; literal contents are never retained as owned values.
The header expansion introduced the private candidate policy's second generation;
the body expansion introduced `python-native-private-facts-3`, and the import slice
introduced `python-native-private-facts-4`. Its parenthesized/multiline expansion
introduced `python-native-private-facts-5`; alias-aware warnings advance it to
`python-native-private-facts-6`. Plain classes/methods advance the policy to
`python-native-private-facts-7`; named bases and annotated assignments advance it to
`python-native-private-facts-8`. G1 core expressions and ordinary suites advance it
to `python-native-private-facts-9`; the G2 exception/neutral-statement slice advances
it to `python-native-private-facts-10`. Generalized targets/unpacking/calls advance
it to `python-native-private-facts-11`; lambda/comprehension/generator-expression
traversal advances it to `python-native-private-facts-12`; await/yield/named-expression
traversal advances it to `python-native-private-facts-13`. The larger match/generic/
import-layout batch advances it to `python-native-private-facts-14`; ordinary-literal
and f-string traversal advances it to `python-native-private-facts-15`. Expressions,
patterns and `literals.rs` participate in its fingerprint. Production identity is unchanged.

The initial annotation subset used ASCII names/dotted names, safe quoted text, `None`,
ellipsis, and reference-based generics with nested annotations or tuple slices.
For example, `list[Item]`, `dict[str, list[Item]]` and `tuple[Item, ...]` describe
syntax only, not resolved types or runtime identities. Grouping is normalized:
`T[A,]` renders `T[[A]]`, whereas `T[(A)]` renders `T[A]`. Standalone tuples,
unions, slices, starred arguments and other core expressions were initially
excluded. Policy 14 broadens call-free header/annotation normalization below;
raw grammar discrepancies and lexical restrictions remain explicit.

The original literal-default slice admitted only reviewed constants and one numeric
sign. G1 now admits call-free versions of the core expressions below, including
names such as `DEFAULT`, references, containers, operators and indexing. Constants
still render `<literal>`; unary expressions render `<UnaryOp>`, not their values.
Policy 15 removes the earlier 1,024-byte/512-digit subset limits. Borrowed scans
check Python-compatible bases, underscores and exponents without converting values.
The isolated Python 3.12 baseline's 4,300-digit conversion limit applies only to
nonzero decimal integers; all-zero integers and base-prefixed/float/imaginary forms
take their separately tested lanes. Existing source, traversal and working limits
still apply, and long scans are cancellable.

Policy 15 broadens strings/bytes to reviewed escaped and raw spellings, ordinary
and triple delimiters, physical joins, and f-strings described below. Bytes source
payloads remain ASCII; text/bytes mixing and later-version template strings reject.
Named Unicode escapes still need separately approved versioned name data. No new
literal-retention exception or runtime decoding/evaluation is introduced.

Each shape invocation uses the helper's shared 80-node expression allowance,
depth 12, first 16 tuple elements and 512-byte UTF-8 clipping at every rendered
node. These are rendering limits, not validation limits: every descriptor/CST
descendant is still validated. In declaration headers, calls hidden after a tuple's
16th item, beyond a truncated shape or beneath an exhausted expression budget still
reject the file. Admitted body expressions instead retain those calls independently.

Parameter and `parameter_annotation` facts share the AST argument extent, from
the name through its annotation, including annotation grouping but excluding any
default. Default/return facts use normalized AST-expression extents, excluding
redundant outer grouping. Return header tracking uses the last non-comment syntax
token, and physical line breaks require implicit bracket continuation; literal
payloads cannot spoof bracket depth. Positional defaults remain a suffix across
`/`; required keyword-only parameters may follow defaulted keyword-only parameters.
Variadic defaults and duplicate typed/untyped names remain rejected.

### Private body calls and lexical-write facts

The third private candidate policy adds a deliberately small body/module subset:

- Expression statements containing names/dotted references, reviewed scalar
  literals, supported calls, grouping or the G1 core expressions below. Plain
  docstrings are evidence-neutral.
- The original single-target subset used ASCII names and `self`/`cls` attribute
  chains. Policy 11 generalizes target syntax while keeping binding eligibility
  structural; neither is proof of a receiver type or dependency injection.
- Function-only bare/value returns. No `return` fact or return-dataflow edge is
  invented; contained calls are retained and statement ends extend function spans.
- The original name/dotted call subset is generalized by policy 11 to arbitrary
  admitted callees/receivers and reviewed argument unpacking, described below.

Assignments with normalized name/attribute/call RHS produce `binding` with compact
sorted-key `source`/`target` shapes. Other admitted RHS roots produce a
`binding_invalidation` containing **only** the target. Target shapes, including
plain names, follow the helper's 512-byte clipping. Binding ownership is the
enclosing module/class/function symbol, never a manufactured target declaration.

Calls render the callee first, then at most 16 positional and 16 keyword arguments,
with separate overflow ellipses. Every nested admitted call still gets its own
fact even when omitted/clipped in its parent's shape. Each independent call or
assignment-shape invocation has its own 80-node/depth-12/512-byte allowance; this
does not reset extraction's shared deadline, traversal, output or working limits.
Grouping preserves AST expression spans separately from complete statement spans:
an assignment can end after its nested call's closing parenthesis.

Unreviewed target/augmented/delete and other syntax forms remain unsupported.
Await/yield/named expressions follow the role-sensitive policy below, not a blanket
expression allowance. Calls in annotations/defaults still reject
the file. Whole-file rollback and later syntax/resource-error precedence remain.
Annotated assignments are admitted only through the bounded policy below, not as
an exception to target, expression or special-metadata guards.

Accepted files must also preserve the helper's complete fact/diagnostic contract.
Until dedicated support exists, the candidate rejects possible `FastAPI`/`APIRouter`
constructor calls, `include_router` attribute calls and router/prefix attribute-mutation
targets. Dynamic-discovery calls now produce the warnings described below. Constructor
guards check raw names **and**
fresh standalone callee shapes: clipping can itself create a special terminal name.
Ordinary converter-registration spellings remain ordinary call/binding evidence,
without registration interpretation or extra literal retention.

An additional 200-level structural delimiter gate accounts for enclosing function
parameters and call/generic arguments, not strings/comments or normalized rendering
depth. It prevents grouping accepted by the grammar from exceeding the Python
oracle's parser limit; existing CST/deadline gates can reject earlier. New state,
argument links, scratch, pending statement metadata and ID/JSON construction are
charged before allocation. Capture digests, single-parse/single-walk behavior and
transactional limits remain unchanged.

The oracle tests compare complete ordered AST facts, not selected call/binding
kinds. A **test-only** resolver fixture is constructed only after exact fact
equality, to compare direct-call links and unresolved/shadowed cases. It is never
persisted and supplies no production native-to-Evidence conversion. This preserves
current static resolver semantics, not general function-alias resolution, complete
whole-function local analysis, execution order or control-flow proof.

### Private bounded import facts

The import subset started with single-physical-line ASCII `import` and `from`
statements in module/function suites. The fifth candidate policy also admits
parenthesized `from` lists, on one or more physical lines. Dotted module names, absolute/relative
`from` levels, ordered comma-separated names and optional `as` aliases retain
their exact AST metadata. Each statement emits one `import`/`from_import` fact,
owned by its lexical module/function, with compact sorted-key JSON, explicit
`asname: null`, untruncated names and source-order duplicates. Imports extend
function spans but are not call, runtime-loading or binding facts. Parenthesized
statements end on the closing `)` line, even when the last name appears earlier;
trailing comments do not extend the span or enter metadata.

A parenthesized list must be nonempty, with exactly one enclosing pair and an
optional trailing comma. Spaces, LF/CRLF, blank lines and ordinary comments may
separate tokens inside the pair, including around `as`. Comment payloads are
opaque and nonsemantic, even when they contain punctuation, Unicode or backslashes.
Recognized type comments still reject the file. Before the opening delimiter,
the prefix remains on one physical line with the existing space-only rules;
implicit continuation is not a general whitespace relaxation. The shared walk
tracks the previous observed leaf independently from semantic token descriptors,
so comment contents cannot be reinterpreted as gaps or aliases.

The candidate now reproduces the helper's narrow imported-alias lookup for dynamic
warnings, not general name/type resolution. Ordinary calls/bindings keep unexpanded
shapes. Constructor metadata remains unsupported: every absolute import whose helper-
stored target ends in `FastAPI` or `APIRouter` rejects the whole file, even if unused,
shadowed or overwritten.
This is an exact, case-sensitive terminal test on the full target, not a truncated
shape or a library-identity claim. An unaliased `import a.b` stores only `a`; with
`as`, it stores `a.b`. A `from a import b` stores `a.b`. Relative imports never
populate the helper's alias table, so this extra target exclusion does not apply
to them. Existing raw/fresh-rendered special-callee guards still apply everywhere.

This conservative subset permits supported imports and calls together while
keeping constructor/framework side outputs outside the admitted boundary.
Policy 14 adds star/future imports, inline suites, semicolons and reviewed explicit
continuations. Unparenthesized import trailing commas, non-ASCII identifiers and
other unreviewed forms remain excluded. Token descriptors come from the same counted observer
walk; there is no second parse, source read, module import or source tokenizer.
Descriptor capacity, canonical text, name lists and JSON/ID temporaries are charged
before allocation, with shared cancellation and transactional limits unchanged.
Parser errors are never waived: the pinned grammar can reject CPython-valid
zero-indented list contents within a function's parenthesized import. An oracle
fixture records that difference explicitly as `SyntaxError` with module-only output,
rather than treating every Python-valid formatting choice as supported.

Oracle fixtures compare complete ordered fact and diagnostic vectors; earlier
warning-free cases additionally retain their empty-diagnostics assertions. Native
tests cover resource/cancellation rollback, exact walk counters and per-file
state/budget isolation. Full alias-dependent constructor/framework behavior remains
a later gate, not implied by retaining import syntax.

### Private alias-aware dynamic warnings

The sixth policy adds a separate private report `diagnostics` vector with the
helper's `dynamic_discovery_unresolved` records. This is distinct from each file's
failure classification. A supported dynamic call does not fail the file, execute a
module or infer a runtime target. Its message is exactly
`line N: EXPANDED_CALLEE; runtime targets are not inferred`.

For every admitted call, a **fresh** callee-shape rendering uses the existing
80-node/depth-12/512-byte-per-node limits. The helper's lookup substitutes only the
head before the first dot, once; the full imported target is not clipped again.
Warnings use the resulting terminal name: `__import__`, `import_module`,
`iter_modules`, `walk_packages`, `entry_points`, `load_entry_point`, `find_spec`,
`exec` or `eval`. This is a spelling rule, not proof of a specific library.
A safe import can suppress a raw `eval` warning; a long identifier can clip to a
different imported alias. Ordinary call/binding facts remain unexpanded/redacted.
Nested calls still warn even when their parent's shape omits or clips them.

Aliases are keyed by explicit class/function-name scope components, independent of
supplied module text or declaration identity. Lookup checks the nearest scope,
enclosing prefixes, then module scope. Entries persist until file end, so repeated
same-named definitions reuse earlier aliases, including class/function names that
coincide. Imports update entries in visitor
order; parameters, assignments, literal invalidations and definitions do **not**
invalidate them. Relative imports do not update or erase them. These are deliberate
AST-helper compatibility rules—not Python runtime binding semantics or an upgrade
to the focused resolver's separate lexical proof rules. Calls in headers remain
unsupported, avoiding a claim about their additional AST visitation-order effects.

Warnings sort globally by `(path, code, message)`, retaining duplicates even when
identical call facts deduplicate. Line numbers sort as message text (`10` before
`2`), exactly like the helper. Full targets, interned scopes, alias map capacity,
replacement storage, warning-vector high-water capacity, strings and renderer
scratch are charged before allocation. Hashed alias keys retain their full spelling
and fail closed on a digest collision; long copies/comparisons are cancellable.
Per-file rejection rolls back facts and warnings together. Invocation cancellation
or final output exhaustion clears all warnings and non-module facts. No production
Evidence conversion, completeness authority or public backend switch is introduced.

### Private plain classes and methods

The seventh policy admits undecorated ASCII classes with single-physical-line
`class Name:` or explicitly empty `class Name():` headers. Classes are lexical
containers only. They emit the existing `class` fact, with the raw class name,
full dotted lexical symbol and complete statement-derived source span. Methods,
including `__init__` and async definitions, emit ordinary function/signature/header
facts. There is no new `method` fact, implicit `self`, class signature, inferred
constructor edge or receiver type. Empty class parentheses add no base fact.

Class suites reuse the admitted docstring/pass/expression/import/simple-write and
nested-declaration subset. Ordinary class assignments emit existing bindings or
target-only invalidations owned by the class, not manufactured attribute declarations.
Class, method, local-function and local-class nesting preserve every lexical name
component, without inserting `<locals>`. The shared definition stack restores the
parent owner after each child. Class-inclusive alias prefixes reproduce helper
warnings even where Python runtime class-name lookup differs.

The final body statement determines each declaration's end; nested declarations,
evidence-neutral statements and multiline imports propagate their exact ends to
the parent, while trailing comments do not extend them. Each class frame, retained
symbol and persistent alias scope is charged before allocation. Classes never
allocate the function-signature buffer or bypass the counted traversal/deadline.

The initial class slice excluded bases and annotated assignments; the next slice
below admits only named-reference bases and supported annotations. Metaclass
keywords and type parameters are generalized by policy 14 below. Decorators and
class-header calls still reject the entire
file. Returns require an immediately enclosing function; a class nested in a
function does not inherit return permission. This is the candidate's deliberately
narrow policy, not a claim that `ast.parse` performs compilation validation.
Existing constructor/router exclusions and all expression/control-flow boundaries
remain. Full ordered fact-and-warning parity, resource rollback and captured-byte
replay do not imply complete class semantics or production-native availability.

### Private named bases and annotated assignments

The eighth policy adds `base` facts for ASCII names/dotted references, optionally
grouped, in the existing single-physical-line class headers. Comma-separated bases
and a final comma are supported; an empty list must be exactly `()`, never `(,)`.
Each base fact belongs to the newly declared class and uses the normalized base
expression's span, excluding redundant outer grouping. Identical same-span facts
deduplicate and final ordering follows the helper, not source-list order. Base
names are not resolved through imports or treated as proof of runtime inheritance,
method resolution, constructor forwarding or receiver types.

Annotated assignments admit direct ASCII names and the existing `self`/`cls`
attribute-chain targets, with the bounded call-free header-annotation grammar.
Optional values use the existing body-expression grammar, not the narrower
parameter-default grammar. A direct name under the immediately enclosing class
emits `attribute_annotation`, with the **raw, unclipped** field name appended to the
class symbol. Its span covers the entire annotated statement, including a grouped
annotation and optional multiline RHS. Name annotations in a module/function and
attribute targets such as `self.field` do not emit class-attribute facts.

An annotation without an RHS emits **no binding or invalidation**. It still extends
the enclosing declaration's span, and a direct class name still emits its attribute
annotation. With an RHS, binding/invalidation shapes and complete-statement spans
remain unchanged; binding targets follow their existing 512-byte clipping even
when the attribute symbol retains the full identifier. Annotated RHS calls retain
their own normalized spans and dynamic warnings. Annotations/writes do not erase
the helper-compatible persistent import aliases. Literal values remain redacted.

Before allocation, the collector charges bounded annotation storage, raw-symbol
construction and rendering scratch to the shared working/output allowances. Bases
and assignment annotations use separate implicit-continuation depths; assignment
newlines require actual brackets, not the presence of a colon. Every descendant
is validated even if rendering clips or exhausts its shape budget.

Policy 14 generalizes call-free bases/keywords and annotation forms, including
reviewed multiline headers. Call-valued bases and calls anywhere inside annotations
remain excluded. Constructor,
include-router and router-mutation guards apply to annotated statements too:
annotation-only `self.router: T` or `self.prefix: T` cannot silently lose the helper's
extra metadata. Unsupported syntax, later errors and resource exhaustion roll back
the whole file's facts and warnings, with no production backend or schema change.

### G1 bounded generic expressions and ordinary bodies

Policy 9 separates expression validation/descendant collection from bounded shape
rendering. Body values admit tuple/list/set/dict displays, bare comma tuples, all
ordinary binary operators, boolean/comparison/unary/not expressions, conditionals,
and subscripts/slices/multidimensional indices. Defaults admit their call-free forms;
bases and annotations retain their narrower reviewed policies. No expression is
evaluated, and broader acceptance does not infer types or execution.

Tuple/list/set shapes render the first 16 elements with no overflow ellipsis.
Dictionaries, boolean/comparison/unary/conditional expressions and slices use the
helper's opaque AST-node placeholders without spending their descendants' rendering
budget. Binary operators retain AST operator names and recursive budget accounting.
Every admitted descendant is nevertheless validated, and every body call/warning
is retained independently—even after clipping, depth/budget exhaustion or item 16.
Bindings still depend on the RHS AST root: containers/operators/subscripts invalidate
eligible targets instead of being promoted to bindings by their rendered appearance.

Ordinary `if/elif/else`, `while/else`, `for`/`async for`/`else`, and
`with`/`async with` suites traverse headers and bodies in helper-equivalent order.
Multiple context items are supported. Loop targets and `with as` binders are
initially direct ASCII names only and are generalized by policy 11 below;
parenthesized context-item lists remain excluded.
These constructs create neither definition scopes nor binding/invalidation facts
for their binders. Branches and loop-else bodies all contribute observed syntax;
none is claimed to execute. Imports keep the helper's persistent alias behavior.

`break`/`continue` are evidence-neutral and require an enclosing loop body within
the current definition boundary; a loop's own else suite is not that loop's body.
Compound ends propagate through clauses and nested declarations, excluding trailing
comments. New frame high-water storage is charged before allocation and reset per
file. Physical keyword/colon placement and clause attachment remain checked rather
than assumed from grammar acceptance; implicit continuation requires actual brackets.

G1 alone did not close G2; the sections below track the later target, unpacking,
closure and suspension-expression expansions. Remaining statements/import forms,
full strings/identifiers and declaration-header calls are still open, as are G3
metadata and G4 compatibility. Grammar-only invalid forms such as comma-only dictionaries and ungrouped
conditionals in a conditional's test reject transactionally. Bare tuple statements
are validated as complete value/comma sequences, not by silently ignoring punctuation.

### G2 exception paths and evidence-neutral statements

Policy 10 adds `try` with ordinary or starred handlers, optional `else`/`finally`,
and `try/finally`. Handler families cannot mix; starred handlers require a type,
and `else` requires a handler. Explicit per-frame progress validates clause order,
attachment, indentation and header shape independently of grammar acceptance.
Python 3.14's unparenthesized multi-type handler form is outside the development
3.12 lane; parenthesized exception tuples use the shared core-expression policy.

The helper visits try body, handlers, else and finally in that order. Each handler's
type is visited before its body. The candidate preserves that order, including
imports that affect later alias warnings. Handler names are binding strings in
the AST, not expression descendants or new lexical scopes. They do not invalidate
or redirect the helper's persistent import aliases. A handler's conditional type
may place its alias on the CST's final-else chain; bounded descriptors normalize
that wrapper without visiting the alias as an expression or losing nested calls.

`assert` admits one test and an optional message; `raise` admits a bare statement,
one exception, and an optional `from` cause. Every admitted operand contributes its
descendant calls/warnings, even in opaque shapes or paths that may not execute.
`global`/`nonlocal` admit nonempty direct ASCII identifier lists, including duplicates.
They neither emit facts nor change alias lookup. Bare raise and unresolved/conflicting
scope declarations are not rejected merely for failing compile-time/runtime checks:
the oracle is `ast.parse`, not compilation or execution.

`del` admits one existing direct-name or `self`/`cls` attribute-chain target.
Augmented assignments admit that same subset with any ordinary augmented operator
and a supported body-value RHS. A validation-only `NeutralTarget` path emits **no
binding or invalidation**, and neither statement erases imported aliases. The
helper only adds router-mutation metadata for these statements; affected targets
remain whole-file exclusions until G3 rather than silently losing those facts.
Chained/destructuring/multiple deletion, subscript/arbitrary-receiver targets,
target-side calls and recursive assignment RHS forms remain excluded.

All new statements extend enclosing declaration/suite spans through their actual
last syntax statement, not trailing comments. Exception paths retain existing
function-only return and loop-body jump boundaries. New progress/normalization
state is charged through the counted frame/descriptor arenas; cancellation, fact/
warning/output limits, per-file rollback and later-error precedence remain shared.
This closed one cohesive part of G2; subsequent policies expand targets/callees,
closures and suspension/named expressions. The remaining inventory includes `match`,
imports, declaration headers and literal/identifier compatibility.

### G2 generalized targets, unpacking and call forms

Policy 11 separates valid target syntax, binding eligibility and top-level metadata
guards. Ordinary assignment admits chains and nested tuple/list/starred targets,
grouped scalars, arbitrary attribute receivers and subscript targets. The final RHS
is shared by every target, and every write fact uses the full outer statement span.
Chains do not grant physical line joining after `=`; grouped targets require their
own actual delimiters for continuation.

Only a Name or an Attribute chain reaching the name `self`/`cls` by peeling
**attributes alone** is binding-eligible. Other targets emit no writes but retain
all descendant calls/warnings. Entering Tuple/List/Starred makes the destructured
state sticky: eligible leaves invalidate rather than bind. Scalar parentheses are
transparent. Non-destructured eligible targets bind only for RHS AST roots Name,
Attribute or Call; rendered appearance is not a substitute for this rule.
Class annotation facts recognize normalized grouped Name targets and retain raw
unclipped field symbols; annotation-only statements still invent no write.

For/with binders use general reviewed Store targets without binder facts or alias
invalidation. Augmented assignment accepts scalar Name/Attribute/Subscript targets;
deletion accepts multiple/nested tuple/list targets but no Starred. Their target
descendant calls are visited, with no generic binding/invalidation facts. Exception
handler aliases remain direct names, not general targets.

Router mutation checking follows the helper's **shallow top-level** target list.
An actual top-level attribute requiring that metadata rejects the file until G3,
regardless of binding eligibility. Destructuring leaves are not promoted to
top-level mutation targets, and for/with binders invoke no mutation hook. The
candidate also conservatively rejects raw interior-router chains on top-level
attributes. Existing constructor and structural `include_router` exclusions apply
to arbitrary receiver/callee shapes, not just name/dotted references.

Calls now admit arbitrary supported callees and attribute receivers. Shapes and
warnings continue to use independent fresh rendering budgets. Starred positional
arguments are grouped before all keywords/double-stars, even when source order
interleaves them. Double-star keywords render `**=VALUE`; positional and keyword
groups retain separate 16-item caps/overflow markers. Duplicate explicit keywords
are admitted because the oracle parses ASTs rather than compiles calls. Invalid
plain-positional-after-keyword and iterable-unpack-after-keyword-unpack orders reject.
Tuple/list/set Starred displays and opaque dictionary unpacking retain all descendant
calls, including beyond rendered items. Starred subscript indices form an AST tuple
even for one element without a comma.

Unparenthesized Load-Starred roots follow AST `star_expressions` roles, including
assignment/annotated/augmented RHS, expression statements, returns and for iterables;
they are not generally permitted in conditions, asserts, raises, keyword values or
defaults. Compilation may reject some AST-only forms. Descriptor normalization
preserves nested call spans while lifting CST splats over receivers/calls/operators.
The documented standalone starred-conditional grammar discrepancy remains explicit.

Target records, strings and temporary traversal state are charged before allocation;
argument grouping reuses descriptor links instead of allocating group vectors.
One parse/one counted walk, deadlines, per-file facts/warnings rollback and source-
deleted replay remain unchanged. G2 is still open for the remaining expression,
statement, declaration-header, import and lexical inventory; production is unchanged.

### G2 lambdas, comprehensions and generator expressions

Policy 12 adds `Lambda`, `ListComp`, `SetComp`, `DictComp` and `GeneratorExp`.
Each uses the helper's exact opaque `<ASTClass>` shape and consumes just its own
render node, not its descendants' shape budget. All descendant syntax is still
validated; every call/warning in lambda defaults/body and comprehension result,
key/value, target receiver/index, iterable and filters is collected independently.
An opaque root produces invalidation for an eligible assignment target, while
calling it or selecting an attribute preserves the existing Call/Attribute-root
binding rule. No closure is evaluated or inferred to run.

Lambda arguments have their own parameter-role validator: no annotations or tuple
parameters, direct ASCII names for variadics, valid `/`/`*`/`**` phase ordering and
positional-default suffixes. Duplicate argument names remain AST-parse-compatible
rather than being rejected by a compiler-only check. No function, signature,
parameter/default fact, `<lambda>` owner or alias scope is manufactured. Nested
defaults stay inside the active expression arena instead of entering the enclosing
declaration's parameter collector. A surrounding Default mode remains recursively
call-free, including through every new opaque subtree.

Comprehension targets reuse neutral Store validation and add no binding,
invalidation or router-mutation hook. Multiple generators, filters and `async for`
clauses are admitted without runtime async-scope validation. Lambda parameters
and comprehension binders do not shadow/invalidate the helper's persistent import
aliases. Their calls retain the enclosing module/class/function owner. This
preserves helper behavior, not Python runtime closure/comprehension name resolution.

Raw CST wrappers distinguish grouping before aliases are collapsed: unparenthesized
lambda/conditional iterables or filters, comma-list iterables, bare-star results,
and unpacking dict-comprehension results remain invalid. Bare lambda operands also
require grouping in boolean/not operand roles and conditional tests. Legal lambda
bodies/final-else expressions and explicitly grouped alternatives stay admitted.

A direct generator argument, `sink(item for item in source())`, normalizes to one
positional `<GeneratorExp>` argument without an ordinary argument-list wrapper or
extra allocation. It must be the sole unparenthesized argument, with no trailing
comma. Explicitly grouped generators permit ordinary sibling arguments. Outer
call spans include the closing delimiter; nested calls retain their own AST spans.
Conditional/lambda trailing exception-type aliases are normalized without treating
the handler's name as an expression or visiting aliases inside explicit grouping.

Helper lambda-default/comprehension field order is not runtime order. For the
currently admitted expression families it cannot change import aliases; independent
calls and warnings are globally sorted. Source-order descriptor enumeration is
therefore observationally equivalent here, not approval to enable call-bearing
declaration headers without their separate scheduling work.

Structural parameter/clause state uses the existing precharged descriptor arena;
no per-lambda scope, subtree CST traversal, parser invocation or literal copying is
added. Shared deadlines, rendering/working/output limits, hidden metadata guards,
whole-file rollback and captured-source replay remain. The following slice adds
await/yield/walrus; `match`, remaining headers/imports and lexical coverage still
belong to G2, while G3–G6 are open.

### G2 await, yield and named expressions

Policy 13 adds exact opaque `<Await>`, `<Yield>`, `<YieldFrom>` and `<NamedExpr>`
shapes. Each consumes one rendering node, without rendering its operands, but all
descendant calls/warnings remain independently validated and retained. Opaque RHS
roots invalidate eligible ordinary assignment targets; enclosing Call/Attribute
roots retain their existing binding rule. No generator, asynchronous execution,
resumption, or new runtime responsibility is inferred.

The collector supplies finite syntax roles, and descriptors validate raw CST
wrappers before grouping aliases are resolved. A bare named expression is admitted
in named-expression roles such as if/while tests, positional arguments, display
elements, selected comprehension results and subscript items. Ordinary expression
roles—assignment RHS, return/assert/raise/default/lambda operands, keyword values,
dict pairs, comprehension iterables/filters, operator operands and slice bounds—
require grouping. The walrus target is one unparenthesized ASCII name, never a
general Store target. Its AST traversal adds **no binding, invalidation, attribute,
router-mutation fact, alias update or lexical scope**; even an imported alias
rebound by walrus keeps the helper's later diagnostic behavior.

Bare yield is admitted for expression statements and ordinary/annotated/augmented
assignment RHS. Other expression positions require grouping. Yield has an optional
star-expression value; yield-from requires one ordinary expression, and its `from`
is recognized as syntax rather than literal text. These roles do not impose
compiler/runtime context checks: selected module/synchronous/lambda/comprehension
and call-free default forms can construct ASTs even if they cannot compile or run.
Existing private return/loop-jump restrictions remain unchanged.

Await takes a primary operand; bare await/unary/starred and other wider operands
need grouping where Python requires it. The pinned grammar associates power inside
await, unlike Python. Bounded descriptor rotation normalizes
`await left ** right` as `<Await> Pow right`, while `await (left ** right)` stays
`<Await>`. Right-associative chains, signed exponents, nested await and multiline
call spans retain the oracle's depth/node-budget behavior. Rotation reuses a charged
descriptor without another CST walk, synthetic call duplication or reparse.

Defaults stay recursively call-free through all new opaque nodes; bases and
annotations retain their narrower policies. Hidden constructor/include-router and
ordinary write-mutation guards remain active. Syntax-role errors roll back the
file's facts and warnings; admission, counters, shared deadlines, pending/output
limits, cancellation and captured-source replay remain unchanged. G2 still needs
`match`, remaining declaration/header/import forms and lexical coverage. G3–G6,
including the documented parser/encoding blockers and production migration, are open.

### Integrated G2 matching, declarations, imports and layout batch

Policy 14 integrates several coverage families in one validation/handoff batch.
Structural matching admits all eight pattern AST classes—MatchValue, MatchSingleton,
MatchSequence, MatchMapping, MatchClass, MatchStar, MatchAs and MatchOr—and their
reviewed composition. The separately fingerprinted `python_native/patterns.rs`
validator consumes the same counted events and borrowed spans. Patterns emit no
facts, bindings, alias changes or scopes. A class pattern is not a call. Subject
and guard descendants retain ordinary calls/warnings, and case bodies keep the
current explicit definition owner. Earlier case-body imports affect later guards
in helper visitation order; captures do not shadow those aliases.

Pattern grammar validation is distinct from Store targets and compiler checks.
Open sequences require their comma structure, mapping rest and class keyword
patterns obey their syntactic roles, and signed/complex/string literals retain the
reviewed lexical policy. A starred match subject must form a comma-bearing tuple;
named-expression subjects/guards keep their appropriate raw syntax permissions.
The existing function-only return and definition-bounded loop-jump subset remains.

Python 3.12 `type` aliases and declaration type parameters are now admitted.
TypeAlias emits no declaration, binding, invalidation, class attribute or alias-table
update; its RHS uses ordinary body traversal and may contain admitted calls.
Generic functions/classes retain their usual declaration/signature/header facts,
with no extra type-parameter facts or scopes. TypeVar bounds/constraints and
TypeVarTuple/ParamSpec names are validated separately from subscription slices;
later-version type-parameter defaults remain excluded. Bounds remain recursively
call-free because function/class bound calls require deferred-header scheduling.

Parameter/return/assignment annotations, class bases and class keyword values use
broader normalization over the already admitted expression and literal families,
while rejecting every call descendant. Keyword/metaclass/double-star values emit
no base facts; only positional bases, including Starred, do. Positional class
arguments preserve NamedExpr and argument-specific unpacking permissions without
relaxing keyword values or display unpacking. Multiline headers and inline simple
bodies preserve exact argument, expression and declaration spans. Grouping is not
a repair applied to target source: passing grouped annotation fixtures and native-
rejected ungrouped grammar discrepancies are recorded as different inputs.

Star imports and `__future__` imports emit the existing exact import JSON, including
literal `*` entries and ordinary absolute spelling-based alias entries. They neither
expand imported bindings nor stringify future annotations. Inline simple imports,
parenthesized/continued import lists, simple semicolon lists and a trailing semicolon
are supported; empty/leading/double semicolons and inline compounds still reject.
Observed continuation tokens must be exactly backslash-LF or backslash-CRLF. They
bridge logical syntax rows without extending AST spans or authorizing unrelated
newlines; the grammar's NUL continuation alternative is never admitted.

Token-separator tabs and pure-tab indentation join the existing pure-space lane.
Mixed indentation/style files remain explicit subset rejections: the pinned
scanner's tab handling is not claimed to equal CPython tab-stop/ambiguity behavior.
Non-ASCII identifiers and encoding changes remain outside this batch. F-strings
were not admitted by policy 14 merely because a renderer could describe them;
the following lexical batch adds explicit structural validation and traversal.

Patterns, declaration progress and layout state are charged before allocation,
share cancellation/deadline/node limits, and reset per file. Unknown nodes still
fail closed; later syntax/resource errors retain precedence and failed files lose
facts and warnings together. New oracle modules are independent synthetic source,
not consumer fixtures. Header calls, decorators/G3 side outputs, remaining lexical
coverage, parser/encoding decisions and production integration are still open.

### G2/G4 ordinary literals and f-string traversal

Policy 15 shares a borrowed-token lexical validator between expressions and
pattern literals. Numeric categories are checked without allocating numeric values.
Ordinary text/bytes validate prefixes, quote/backslash parity, raw/triple forms,
hex/Unicode widths, physical joins and implicit concatenation. Escaped surrogate
code points are accepted without converting them to Rust `char`. Unknown escapes
and oversized octal spellings follow AST acceptance rather than being promoted
from warnings to errors. Nonraw text `\N{...}` requiring name lookup remains an
explicit unsupported-data boundary; balanced braces never imply a valid name.
Raw text and bytes have distinct, tested `\N` behavior. No decoded literal bodies
enter facts, warnings, identifiers or owned pending payload storage.

Formatted prefixes are classified from validated starts, so `f''` and plain f-string
text remain `JoinedStr`. Adjacent text/f-string literals promote to `<JoinedStr>`;
bytes mixing rejects. The renderer consumes one opaque node without visiting its
children for shape budget, while counted traversal retains every call/warning in
replacement values, nested f-strings and `format_expression` specification fields.
Conversions admit only `!s`, `!r`, `!a`; debug/conversion/specification progress is
validated independently of the grammar's broader token choices.

PEP 701 quote reuse, comments and multiline replacement expressions are covered
without treating the entire f-string span as an ordinary literal. Short literal
segments retain their newline rules. Format text is not parsed as code, whitespace
or delimiters, and field braces are separate from the global expression delimiter
allowance. Literal segments are validated once through the observed events. A
lambda colon at raw field lexical depth rejects even when hidden under an implicit
tuple/conditional; actual expression delimiters preserve valid grouped lambdas.

Call-free headers/defaults remain recursively call-free across every value and
format specification. JoinedStr RHS roots invalidate eligible ordinary targets;
enclosing Call/Attribute roots preserve their usual binding eligibility. No f-string
scope, alias update or literal-retention permission is introduced. Hidden G3
constructor/include/mutation guards, shared counters/budgets, per-file rollback
and deleted-source replay remain intact.

Two further boundaries stay explicit rather than being counted as accepted parity:

- For `f'{x:=eval()}'`, Python treats `=eval()` as format text, but the pinned CST
  constructs a NamedExpr with a spurious call. `f'{x:={eval()}}'` also loses field
  boundaries. Native rejects these transactionally; it never emits the wrong calls.
  Correctly structured control `f'{x: ={eval()}}'` is separately tested as accepted.
- `ast.parse` can construct formatted-string MatchValue patterns that compilation
  rejects. Native formatted-pattern expression traversal is still a G2 subset gap;
  its rejection is not described as an AST syntax failure.

Unicode identifier/NFKC coverage requires consistent versioned normalization across
names, shapes, scopes, aliases, guards and embedded JSON—not an ASCII-predicate
relaxation. Neither it, Unicode-name tables, source decoding nor existing parser
compatibility blockers are closed by this lexical batch. The production helper,
public requests, schemas, saved evidence and default selection are unchanged.

## Current extraction boundary

```sh
ideomancer analyze /path/app
```

This is the advanced agent path: no separate manual interpretation is needed. Default
output is `.ideomancer/analyses` relative to the invocation cwd; containers and
readable application-named current run directories are created automatically.
`--out BASE` changes the container, not the exact run path. `mmdc` is required by
default; `--no-render` saves the draft manifest, Mermaid source, legend, and HTML
without generating SVG.
`--extract-only` extracts locally with no agent or renderer. Lower-level `inspect`
and `interpret` remain debugging/recovery tools; only `inspect --out RUN` needs an
existing output parent and selects an exact run directory.

The explicitly supplied root must be an
existing non-symlink directory. Filesystem extraction currently supports Unix
(Linux/macOS) only; other operating systems fail explicitly without an insecure
pathname-open fallback. The scanner recursively selects `.py` files under
`ROOT/src` when that directory exists, otherwise under `ROOT`. It does not scan
other root-level Python files alongside an existing `src` tree.

Excluded entry names are `.git`, `.venv`, `venv`, `__pycache__`, `node_modules`,
`.ideomancer`, `caches`, `.cache`, `.pytest_cache`, `.mypy_cache`, `.ruff_cache`,
`build`, `dist`, `scripts`, `migrations`, `shadow`, `tests`, `alembic`, `env`,
`data`, and `db`. Non-Python contents, such as `.env` and database files, are not
read. These are fixed name-based exclusions, not a general secret detector;
operator scripts with other names can still be selected. There are no include/
exclude flags or separate operator-script opt-in mode yet.

Traversal and reads are anchored to directory descriptors, opening each untrusted
path component with `O_NOFOLLOW` and nonblocking flags, then checking the opened
descriptor's file type. This avoids following swapped symlinks or blocking on a
FIFO substituted for a source file. Symlinks are not followed.
Relevant skipped symlinks, non-regular Python entries,
filesystem failures, and parse failures mark evidence `complete: false`.
An excluded symlink can be reported without making the scan incomplete.
`dynamic_discovery_unresolved` reports a static-analysis limitation, not a failed
scan: it does not by itself change completeness. Complete means the selected
source was available and parsed, not that all runtime behavior was resolved.

Limits are 5,000 files, 1 MiB per file, and 16 MiB total source. Hard resource
limits fail extraction rather than return a successful partial snapshot. When
eligible files exist, incomplete extraction can save diagnostic artifacts but
`inspect` exits 1. `analyze` reports `status: "extracted"`, `complete: false`, and
an error and exits 1 without an agent call; interpretation and acceptance reject
incomplete evidence.
No eligible Python files is an error.

## Evidence and projection

`evidence.json` uses `ideomancer.evidence.v1`, separate from the graph schema.
Python retains that schema: legacy `language: None` omits the language field on
serialization, preserving existing serialized evidence and old snapshot validation.
JS/TS instead uses evidence v2 with explicit parser/runtime metadata; its native
Tree-sitter migration does not repurpose `pythonVersion`. Python Tree-sitter is a
roadmap milestone, not a replacement for this Python >=3.12 AST helper today.
See [JS/TS evidence](javascript-typescript-analysis.md#data-flow).
It records extractor/Python versions, file hashes, facts, diagnostics, completeness,
and `snapshotId`. Facts have root-relative paths, line/end-line ranges, symbols,
and stable IDs; file-content hashes live in the file inventory. Rust reads each
file once and hashes the same bytes passed to the parser.

The extractor version is `python-static-8-generic-facts`. Alongside route/entrypoint
metadata described below, it emits `binding` facts for
plain and annotated assignments whose source is a name, attribute reference, or
call, and whose target is a simple name or an attribute chain rooted at `self` or
`cls`. A binding's `value` is a JSON string with `target` and `source` expression
shapes, for example `{"target":"self.repo","source":"repo"}`. Call literals
remain redacted except the route metadata described below. Unsupported targets
such as destructuring and subscripts are not modeled as bindings. These facts
record safe static assignment syntax, not
alias/type inference, guaranteed receiver identity, or proof of DI/runtime wiring.

Call expression rendering visits the callee **before** arguments can exhaust the
shared expression-shape budget. This preserves ordinary call-target evidence for
converter-registration guards without auxiliary call facts or a public fact-type
change. Existing limits remain: 80 expression nodes, depth 12, up to 16 positional
and 16 keyword arguments, and 512 UTF-8 bytes per rendered expression. Ordinary
literals, including converter-registration keys, remain `<literal>`; truncated
argument shapes are not complete call/runtime proof.

`signature` facts preserve bounded parameter order/kinds, without evaluating
defaults, to validate supported constructor argument forwarding. They are
support-only in global selection, not standalone anchors.
`parameter` facts record lexical parameters (typed or untyped) so shadowing does
not falsely resolve a same-named global helper or import. `binding_invalidation`
facts record supported targets assigned unsupported right-hand-side expressions
or written through destructuring, preventing stale receiver bindings from being
reused. In global bounded selection,
these and the new `api_route` / `entrypoint` metadata are support/context facts,
never standalone global anchors. Direct FastAPI context metadata (`router_prefix`,
`router_include`, `router_host`, `router_mutation`) is also support-only, not new
global anchors. Parameter and invalidation facts also inform
the focused resolver's conservative lexical guards.
These additions keep the public evidence/packet types unchanged and do not mutate
analyzed application source. Assignment handling covers `Assign`/`AnnAssign`, not
`AugAssign`, `NamedExpr`, or `del`; it is not complete control-flow analysis.

Snapshot identity includes scan policy/extractor versions, Python version,
package context, and sorted paths/content hashes, not just Git HEAD or timestamps.
Dirty and untracked selected files count. Root location is recorded separately
in run state. Scope policy is currently versioned internally, not a configurable
policy manifest in the evidence.

The `analyze` run key also includes a fingerprint of the full evidence, including
diagnostics and completeness, as well as source root and tool/model selections.
It is not just `snapshotId`: repairing an incomplete scan replaces the current run
even if the snapshot ID is unchanged. Extractor upgrades also change identity for
unchanged source. Valid completed current runs can be replaced, resetting
acceptance; failed/running/indeterminate work must first be reconciled and explicitly
retried, not discarded via changed inputs. Identity hashes are metadata, not folders.

`modules.json` and `modules.mmd` contain one node per module and conservative local
import edges. Exact unique local names, including supported relative imports, can
resolve; external, ambiguous, or unresolved imports produce no guessed target edge.
There is no whole-program call graph or complete DI/framework resolver. Ambiguous
imports are omitted, not currently given a dedicated ambiguity diagnostic.

## API / Interfaces

```sh
ideomancer diagram CATALOG --entry API_ID --view network --no-render
ideomancer diagram CATALOG --entry API_ID --view services --openapi /path/to/export.yaml --focus-hops 3 --focus-facts 600
ideomancer diagram CATALOG --entry WORKFLOW_ID --view services --no-render
```

Explicit views require one API or callable workflow entry, not a class or batch.
Functions, async functions, methods, CLI commands, and jobs are callable candidates.
Use `--kind workflow --entry SYMBOL` when an API entry duplicates the symbol;
exact IDs stay exact, and native views reject kind/ID mismatches. Expansion uses
`--focus-hops 0..5` and `--focus-facts 1..2000`, defaulting to 3 and 600. Unlike
workflow interpretation without `--view`, they never invoke Python, rescan, execute
the application, or contact an agent/model. `--no-render` avoids `mmdc`; only SVG
rendering requires it. `--extract-only` is invalid with an explicit view but remains
valid for workflow agent preparation without `--view`. Without `--view`,
`--kind workflow --entry API_ID` retains its agent override, and `--no-render`
alone does not disable the agent.

Callable legends use `ideomancer.callable-view.v1`, report code
`STATIC_CALLABLE_CANDIDATES`, `contract: null`, and `not-applicable` statuses for
`contractMatch` and `routerContext`. No HTTP inbound node is fabricated. CLI/job
metadata and citations remain within shared fact/byte budgets. Mode follows the
item kind, not role: a workflow `http_handler` is still callable-only; select its
API ID for contract enrichment. This reuses the historically named
`src/render/endpoint.rs`, with no new flags, catalog kinds, or extractor version.

Endpoint legends add `routerContext` with cited candidates, status, warnings, and
unknown boundaries. Catalog items are unchanged: `routePath` remains a fragment
and `pathIsFragment` remains true.

`routerContext.converterProjection` adds `status`, `framework`, `profile`, and
`reason`. Supported-context `contractMatch` adds `converterProjections[]` with
`originalPath`, `projectedPath`, ordered `parameters` (`parameter`, `converter`),
`status`, and `reason`, plus `converterProjectionContext` containing `eligibility`,
`evidenceIds`, and `sourceRefs`. See [endpoint metadata](discovery.md#endpoint-views)
for statuses. Catalog fragments and context `composedPath` remain unchanged.

### Data Flow

Saved evidence feeds shared bounded breadth-first callable expansion and a network
or services projection, producing Mermaid, legend, HTML, and optional SVG.
For API entries only, an optional local OpenAPI
3.0/3.1 or Swagger 2 JSON/YAML file (at most 4 MiB) supplies method/path, security,
request/response, and server declarations. No fetching or target execution occurs;
external references are rejected. Associations remain candidates, not runtime
security enforcement, activation, execution-order, or deployment proofs.

Router context supports a module-level directly imported FastAPI
`APIRouter(prefix=literal)` with at most one same-module `include_router` mount.
Canonical identity and lexical guards apply without executing imports or target
code. Class names do not supply prefixes and generated `operationId` values are
not decoded. Custom registration/factory recipes belong to consumer adapters,
not public Core acceptance.

Only complete, budgeted proof narrows method/composed-path suffix candidates.
`fullPathProven` remains false: outer mounts and dynamic activation are UNKNOWN.
Unsupported context uses old fragment/exact-name rules; supported context that
contradicts the export yields `context-mismatch`, not a generic fallback.
Insufficient budget yields context `budget-unknown` and association `unknown`.

Only eligible supported FastAPI context can additionally project `{name:converter}`
to `{name}` for `str`, `path`, `int`, `float`, and `uuid`. A bounded strict parser
allows at most 2048 UTF-8 bytes and 64 parameters per candidate and preserves names,
order, literal text, and trailing slashes. Literal and projected operation matches
are combined with per-operation deduplication, retaining ambiguity. No method/type
enforcement, activation, runtime routing, or full-path proof is added.

Any observed known or suspected `register_url_convertor` call anywhere in saved
evidence blocks projection globally. Possible-name closure covers import aliases,
re-exports, class-qualified binding aliases, and binding chains without executing
them. Since registration key literals are redacted, the guard cannot know which
built-in converter might be overridden. Alias-closure overflow fails closed;
all blocking guard proof bundles/citations are retained before the existing endpoint
cap, not trimmed to leave an eligible result. Hidden runtime converter changes
remain UNKNOWN even when no registration is observed.

Endpoint factory provenance accepts one complete direct callee-call initializer,
not a chain, subscript, or truncated call shape. With the existing fully cited
factory parameter/class/direct-method/return-annotation proof, a direct PEP 604
union (`A | B`, extracted as `A BitOr B`) supports up to four plain named members
(counted before deduplication). Branches resolve independently and deterministically,
including aliased imports and reversed member order. A branch with a known SDK
operation yields a dashed **declared SDK return branch candidate; runtime selection
UNKNOWN**; the whole union receiver is never classified as SDK. Local wrappers
remain UNKNOWN, with no `__getattr__` interpretation.

Receiver `branches` and `resolutionTrace` retain `branchCoverage`, `stoppingReason`,
citations (`sourceRefs`), and budget diagnostics. Complete coverage describes static
proof retention, not runtime selection. All branch proof and route attachments
count against the fact limit and exact consolidated compact UTF-8 JSON limit of
196608 bytes; incomplete or over-budget proof cannot support a partial accepted SDK
claim. Network grouping separates branch-candidate provenance from ordinary SDK
provenance, while existing legend summaries and diagram labels show unresolved
alternatives. Runtime selection, URL, HTTP verb, request occurrence, and runtime
security remain UNKNOWN.

### Edge Cases

Unknown/custom converters, mixed known/custom placeholders, malformed braces,
repeated colons, invalid ASCII parameter names, and parser limits reject the entire
candidate projection, never a partial rewrite. Literal matching still works.
Supported-context contradictions cannot fall back to handler-name/`operationId`
matching. Complete guard proof must fit the unchanged fact/byte limits or narrowing
fails closed. Saved `python-static-6-router-context` evidence still permits literal
router-context associations, but converter eligibility is unknown because older
call shapes may have lost targets; rediscover with the updated extractor.

Known empty route `''` is distinct from dynamic/null; it can compose with supported
prefix context but never drives an empty-suffix match-all. Dynamic prefixes,
splats, shadowing, alias escapes, and relevant mutations block unsafe prefix claims;
unknown context can leave legacy fragment matching ambiguous.

Callable views never inspect conventional root OpenAPI/Swagger documents, so
malformed or multiple files cannot break them. Explicit callable `--openapi` fails
as API-only before contract-file access. API behavior is unchanged:
a single root `openapi.{json,yaml,yml}` or `swagger.{json,yaml,yml}` is auto-detected;
none yields source-only views, multiple candidates require `--openapi FILE`.
An app's runtime-generated spec is not a local export: do not import/start the app;
use a user-provided export if available. Known HTTP/SDK operations need provenance
before appearing as network edges. Unknowns remain explicit legend entries, not
network guesses. Unsupported generic, `typing.Union`, `Optional`, `Any`, `None`,
quoted forward, variadic, or truncated return annotations, more than four union
members, and incomplete/ambiguous provenance remain UNKNOWN with a `stoppingReason`.
Local relative imports can identify a union alternative's class but cannot prove external
SDK provenance or wrapper delegation. Endpoint selection reserves complete supported
context facts/files and fact count before focus, beyond the existing 16 KiB
provenance, route-attachment/file bytes, and 2 KiB envelope headroom. All retained
references count in the final consolidated input within the unchanged 196608-byte limit;
agent-focused selection retains its existing policy. Services are bounded to
40 call nodes and 20 callables (network: 20 network groups), in addition to focused
hop/fact/byte limits. Unresolved and omitted relationships are known limits, not
proof that no additional behavior exists.

### Example usage

For a non-web, standard-library-only source example, see
[Python worker](../examples/python-worker/README.md):

```sh
ideomancer discover examples/python-worker
ideomancer diagram .ideomancer/catalogs/python-worker --kind workflow --entry run_batch --view services --no-render
ideomancer diagram .ideomancer/catalogs/python-worker --kind workflow --entry run_batch --view network --no-render
```

Callable and API views share current `views/{services,network}/index.html` paths.
The script-free `views/index.html` uses generic network/service call-candidate labels,
not endpoint-only labels. Changed selections replace the current view.

A supported eligible `/items/{name:path}` context can associate with a declared
GET `/api/items/{name}` by suffix while keeping `/items/{name:path}` in context and
`fullPathProven: false`. `/api/items/{other}` or an added trailing slash does not
match. If the export also declares `/api/items/{name:path}`, both operation
candidates remain ambiguous. Use the endpoint commands above; no new flags or UI
controls are required.

For `CATALOG=.ideomancer/catalogs/sample-app`, endpoint viewers are
`.ideomancer/catalogs/sample-app/views/{network,services}/index.html`; API/class
viewers use sibling `api`/`class` directories. Each holds only its current view.
The single current analysis viewer is
`.ideomancer/analyses/sample-app/presentation/index.html`; changing focus replaces
the previous completed analysis. There is no automatic legacy migration: inspect
and explicitly clear legacy hash storage before using the new layout. Successful
replacement retains no old hashes as folders. Manual `inspect --out RUN` remains
exact-path and no-clobber.

## Agent evidence selection

Full `evidence.json` stays local. Without focus, policy `architecture-packet.v2-relations` keeps
the existing 192 KiB limit (196608 bytes), measured from actual compact serialized
UTF-8 JSON including escaping and selection metadata. If the full input fits, it
is supplied unchanged. Larger inputs receive a deterministic subset of original
facts; file inventory, diagnostics, and snapshot identity remain present.

Selection uses package/file/lexical-scope fair ordering and seeds available
relationship fact kinds when they fit before bulk filling. The fact budget has
anchor-byte shares of 20% declarations (modules/classes/functions), 15% imports,
35% wiring (bindings, decorators, bases, annotations/defaults), and 30% calls.
An anchor's bounded lexical context contains at most 10 original facts, potentially
linking enclosing declarations, a receiver assignment, a constructor parameter
annotation, and a representative call. Newly added context is charged to its
anchor category; shared context is paid once. Smaller owner/anchor and anchor-only
fallbacks allow selection when the full neighborhood cannot fit. Unused shares
are redistributed, relationships first. These shares are not guaranteed final
kind percentages or fact-count quotas, and context is not guaranteed for every
selected anchor. All selected facts retain original contents and hash-based IDs;
the policy does not invent edges or infer runtime bindings.

Subset input adds `selection`: `policyVersion`, `totalFacts`, `includedFacts`,
`omittedFacts`, `maxBytes`, `byKind`, `warnings`, and a coverage `note`. Coverage is
also computed for unchanged full inputs. `evidence-coverage.json` records
`policyVersion`, `selectionApplied`, actual `inputBytes`, `maxBytes`, fact totals,
`totalFiles`, `includedFiles`, per-kind total/included/omitted counts, and warnings
for limitations such as partial selection or unavailable relationship evidence.
These counts and warnings describe coverage, not confidence or architectural truth.

Initial `inspect` and `analyze --extract-only` persist `evidence-packet.json` and
`evidence-coverage.json` with state hashes before any agent call, when preparation
succeeds. `interpret` uses that hash-verified stored packet, not a regenerated
selection. Proposal evidence IDs must be in the actual sent input, not merely the
full inventory; this also applies to cached validation, draft generation, and
acceptance. Review the packet, coverage, and immutable attempt request locally.
If metadata or oversized facts leave no useful packet, the full inventory is
preserved with `packetError`. Complete-source no-focus `--extract-only` succeeds with that
diagnostic; normal analysis errors before dispatch. `complete: false` always
blocks the agent and makes analysis fail, even in extraction-only mode.

`complete: true` describes source scan completeness, not packet exhaustiveness or
resolution of all graph relationships. Omitted facts may contain important
relationships. The byte bound excludes the rest of the request and provider
messages and is not a token/context-window fit guarantee. Accepted interpretations
still need human review for omissions.

The version-2 interpretation skill asks labels and rationales to distinguish
provider wiring, construction, injection, delegation, data/view composition, and
association. Imports remain imports, not runtime calls, and binding assignments
are not DI proof. The proposal remains `ideomancer.architecture.v1`, without a
typed relationship-kind field or extra proposal fields. `analyze --focus` changes
the input scope and adds focused guidance, not the proposal schema.

## Focused workflow scope

```sh
ideomancer analyze /path/app --focus OrderService.submit
ideomancer analyze /path/app --focus OrderService.submit --focus-hops 0 --focus-facts 200 --extract-only
ideomancer skill --focus
```

Focus produces an operation-centered workflow graph rather than a broad
application-composition overview. `--focus SYMBOL` resolves an exact fully
qualified callable symbol or fact ID first, otherwise a unique dot-suffix such as
`OrderService.submit`. Only function/async-function facts, including methods, can
anchor a view. There is no path/colon query or HTTP method/path query. Missing,
ambiguous, and non-callable anchors are local preparation errors before an agent
call; diagnostics suggest callable names, locations, and IDs. Inventory can still
be persisted with `packetError`. Invalid focused preparation exits 1 even with
`--extract-only`, unlike the no-focus packet-preparation diagnostic behavior above.

`--focus-hops` accepts 0 through 5, default 3. `--focus-facts` accepts 1 through
2000, default 600, counting every selected fact including lexical context. Both
require `--focus`; missing focus or invalid ranges are usage errors (exit 2).
Depth 0 retains only the anchor's body facts and relevant context, without
expanding candidate callee bodies. Limits can omit body/context facts even there.

Deterministic breadth-first expansion follows unambiguous local helpers and
`self` methods, supported relative/aliased imports, typed constructor field
bindings such as `self.repo = repo`, and locally constructed receivers. Supported
single-base inherited constructor wiring through `super().__init__` is validated
against signature facts and argument mapping. Nested handlers can retain an
unshadowed lexical `self`; these resolve supported nested handlers and service
handoffs, not general inheritance/MRO or runtime DI. These
links are **static candidates**, not runtime receiver/dispatch proof. Direct calls
on typed parameters remain unresolved; annotations alone do not activate DI.
Parameter shadowing and unsupported-RHS invalidation block unsafe name/binding
fallbacks. Same-line ambiguous assignments to `self`, its methods, or a receiver
stay unresolved rather than reusing a stale binding or falling back to the
original local method. Lexical guards distinguish actual declaration instances;
constructor-field context must belong to the same class, not a nested or repeated
class. Ambiguous names, external SDKs, unsupported nested/dynamic receivers, redacted
annotations, and missing local method bodies remain explicit boundaries rather
than guessed targets. There is no complete inheritance/MRO resolution, caller
discovery, registry/plugin evaluation, or framework DI inference.
`AugAssign`, `NamedExpr`, and `del` mutations are unsupported, as is complete
control-flow analysis. All resolved links remain static candidates despite these
lexical guards.

Focused packets use `architecture-focus.v1` even when the inventory is small.
Input `focus` contains `policyVersion`, `requestedSymbol`, resolved `anchor`
(`id`, `symbol`, `path`, `line`, `endLine`), `maxHops`, `maxFacts`,
`visitedSymbols`, candidate `links`, `unresolved`, `truncated`, and `boundaries`.
Links carry `sourceFactId`, `targetFactId`, candidate `kind`, and `evidenceIds`;
all retained link IDs refer to selected facts. These input candidate kinds do not
add typed relationship kinds to the proposal. Unresolved metadata is capped at
100 entries, with an explicit boundary when more entries are omitted.

The maximum remains 192 KiB (196608 bytes) of actual compact UTF-8 JSON, including
focus and selection metadata. Fact/byte trimming can omit bodies, context, and
links; retained declarations are not proof their bodies are complete. Missing
bodies and depth/fact/byte boundaries must be explained in proposal uncertainties.
The full inventory remains local in `evidence.json`; the scoped packet and coverage
use `evidence-packet.json` and `evidence-coverage.json` with persisted hashes.
Coverage totals describe full inventory versus included focused facts/files, not
runtime reachability or confidence. Source `complete` still describes the full scan.

`skill --focus` prints the exact global skill plus focused workflow guidance.
`interpret RUN` automatically uses the persisted focused scope and instructions;
it has no focus flag. Output stays `ideomancer.architecture.v1`, with no extra
proposal fields. Labels/rationales describe supported responsibilities and handoffs,
not proven execution order, branches, atomicity, rollback, or failure policy.
Agent/model/timeout/render controls and the explicit acceptance gate are unchanged;
there is no automatic live retry.

## Parsing and privacy

The Rust controller invokes its bundled standard-library `ast` helper through a
trusted Python >=3.12 interpreter, default `python3.12`. It installs no runtime,
activates no target virtual environment, and imports or executes no target code.
The helper runs with `-I -S`, a neutral temporary cwd, and a cleared environment
except platform/path essentials. It receives source bytes, not target files to
open, through bounded JSON input. Its deadline is 60 seconds, with 40 MiB input
and 32 MiB stdout limits. Isolation is not an operating-system security sandbox.

Literal values are replaced by `<literal>` in expression descriptions; quoted
forward-reference annotations are consequently redacted too. The deliberate
exception in `python-static-8-generic-facts` is whitelisted route/context metadata:
direct empty or slash-prefixed route-path literals of at most 2048 characters,
recognized HTTP methods and router/include
prefix literals. Prefixes use a bounded lowercase slash-segment whitelist (at most
eight segments and 128 characters). This is an explicit identifier-metadata privacy boundary, not a secret
filter. Payload, credential, configuration, description, and legacy-service literals
remain redacted. Dynamic paths/methods remain unknown with diagnostics, never
evaluated. `api_route` and `entrypoint` facts support cataloging and focused context;
they and direct router-context facts are not standalone global packet anchors.
Native endpoint views derive only the supported prefix conventions above, never
runtime activation. Evidence retains
source paths, symbol/import names, expression shapes, and hashes, which can expose
proprietary structure. Redaction does not make evidence public or guarantee the
absence of secrets embedded in identifiers or paths.

`discover`, `catalog`, API/class/network/services source diagrams, `inspect`, and
`analyze --extract-only` are local. A workflow diagram selected without `--view` (unless
`--extract-only`) explicitly authorizes the focused agent path; its selected
callable's route metadata can be included in the packet. Its live extraction must
match the catalog snapshot before any model call; stale catalogs require
rediscovery and explicit reselection, not a silent refocus. Static views can still
show saved evidence without rescanning until rediscovery replaces it. Explicit `analyze` otherwise
opts into passing evidence to the configured agent/provider, as does `interpret`;
raw source is not included by default. Review the evidence policy, provider endpoint,
credentials, and adapter before invoking an agent path. Keep catalog/view/run
outputs private in ignored `.ideomancer/` directories; target repositories need
their own ignore policy.

## Draft review and reuse

The `analyze` JSON report includes `runDirectory`, `status`, `snapshotId`,
`proposalSha256`, `requiresAcceptance`, `complete`, `draftManifest`, `draftMermaid`,
`draftSvg`, `draftLegend`, `draftViewer`, `presentationVersion`, `evidencePacket`,
`coverageReport`, `coverage`, `packetError`, `focus`, and `error`; unavailable fields
are null.
`focus` is `{"symbol":"OrderService.submit","hops":3,"maxFacts":600}` for
that configuration, or null without focus. The packet/coverage fields provide paths
to the saved artifacts and the coverage object itself. Open
`draftViewer` first and review `proposal.json` and evidence before choosing
`ideomancer accept RUN --proposal-sha256 HASH` with that exact run and fingerprint.
First acceptance requires a fresh extraction matching the proposal's snapshot and
writes accepted `architecture.json` / `diagram.mmd`. Draft files remain DRAFT.
`requiresAcceptance` is true only for `proposal_ready` with a proposal fingerprint,
and false for `extracted`, `failed`, `indeterminate`, and `accepted`.

`analyze` automatically selects the current presentation, `readable-v2`.
`draftManifest` points to `presentation/draft.architecture.json`; `draftMermaid`, `draftSvg`,
`draftLegend`, and `draftViewer` refer to `diagram.mmd`, `diagram.svg`, `legend.json`,
and `index.html` under `RUN/presentation/`. The version remains receipt metadata,
not a folder name. There are no legacy root draft files, render blobs, or pending
render journals in the current presentation layout.

```sh
ideomancer present RUN --no-render
ideomancer present RUN --mmdc mmdc
```

`present RUN [--no-render] [--mmdc PROGRAM]` verifies and presents a saved
`proposal_ready` or `accepted` proposal and citation evidence. An `extracted` run
has no reviewable proposal and is not supported. Unlike `analyze`, `present` needs
no Python or source extraction; it uses no agent, model, or authentication, never
accepts, and never updates workflow state. `--no-render` still produces Mermaid,
legend, and HTML and reports `draftSvg: null`, even if a matching current-version
SVG is retained. A version upgrade with `--no-render` replaces the older bundle
with a source-only bundle. The
HTML references the SVG once rendered, but its full text is readable without SVG.

The preferred offline HTML viewer shares pan/zoom controls with API/class/network/
services source views. SVG remains an inert `<img>`, never inline SVG, an object,
or canvas; full labels, rationales, citations, evidence details, and uncertainties
stay outside the viewport. Initial 100% preserves readable native-size scrolling,
not a tiny default fit. Buttons provide `+`, `-`, Fit, Reset 100%, and Fullscreen
when available. Left-drag pans; ordinary wheel and touch use native scrolling
(no custom touch pinch), while Ctrl/Meta+wheel zooms at the cursor. Focus the
viewport for `+`/`-`, arrows, `F` to fit, and `0` to reset. Scale spans 0.1%–800%;
viewport resizing preserves zoom.

The trusted embedded static controller is authorized by its exact SHA-256 CSP hash,
not unsafe-inline scripts or eval. Styles are inline; source/model/spec content
never enters JavaScript. There are no CDNs, fetches, or viewer network calls.
Missing SVG leaves controls disabled and details usable; with JavaScript disabled,
an available SVG keeps original-size native scrolling and controls remain disabled.
The separate user views index remains **script-free**, linking all verified
generated views and artifacts. See [viewer interfaces](discovery.md#offline-diagram-viewer).

Diagram keys such as `E001` identify full relationship entries. Short labels are
excerpts, not semantic paraphrases; solid `observed` and dashed `inferred` arrows
preserve proposal basis rather than asserting runtime proof. Citation paths and
line ranges describe the saved snapshot, not live source. Presentation does not
change the full model, proposal/evidence hashes, or acceptance fingerprints, and
remains DRAFT even after acceptance, separate from accepted-graph authority.

Presentations are staged bundles published to the single current `presentation/`
directory. Receipts bind exact hashes and internal builder versions. Cached
`present` invokes neither agent nor renderer; changing `--mmdc` does not replace
a recorded SVG. A valid source-only bundle can be replaced by a rendered bundle;
tampering, missing recorded files, and unrecorded artifacts fail validation rather
than being restored from hidden blobs. See [readable presentations](agent-workflow.md#readable-presentations).
The internal `VERSION` bump from `readable-v1` to `readable-v2` regenerates a
verified older bundle in the same `presentation/` directory without another model
call or proposal/evidence/acceptance changes. Source-view HTML changes likewise
replace each verified current per-kind bundle, not create history folders.

Unchanged `analyze` calls reuse the validated proposal and any recorded SVG,
avoiding agent/render calls; accepted repeats report `requiresAcceptance: false`.
Source, full evidence (including extractor version), interpreter, packet policy,
bundled skill, agent, or requested-model key changes select
a replacement current run, resetting acceptance. Renderer settings are excluded from
the key, so changing `--mmdc` does not rerender a saved SVG. Deadline budgets also
do not participate in the cache key: changing the timeout reuses a matching proposal
without an agent call or budget consumption. Fresh model output may
vary; cached repeatability does not imply deterministic independent model calls.
To use a separate container, explicitly choose a different `--out BASE`.
Focus options, combined skill fingerprint, and focused policy are conditional in
run identity. Different anchors/hops/fact caps replace previous current views and
accepted models after validation. No-focus global guidance, packet selection, and cached-repeat
behavior remain unchanged for the current configuration, not identical to older
extractor-version run keys across upgrades.

Run state records `packetPolicyVersion`, `packetSha256`, and `coverageSha256`;
these fields are optional on legacy load, so `status` can still read old proposals.
Current `interpret` refuses a missing/old packet policy before dispatch and
requires a new run, without replacing saved proposals. First acceptance of an
old-extractor proposal requires generating and reviewing a new run with the
updated tool because current extraction cannot check old extraction semantics
for freshness. Already accepted runs retain their original artifact-reuse behavior.

Set `IDEOMANCER_AGENT`, `IDEOMANCER_MODEL`, `IDEOMANCER_PYTHON`, and
`IDEOMANCER_MMDC` once for `analyze`, or override with `--agent`, `--model`,
`--python`, and `--mmdc`. The default agent is Djinn. Ideomancer has no file-based
configuration or automatic arbitrary chat-CLI discovery; other agents require a
protocol-compatible wrapper. Updated Djinn reuses supported global model/auth,
including OpenAI OAuth/Codex and Copilot token exchange, without a login/browser,
UI, sessions, tools, or workspace config/instruction discovery. Only OpenAI,
Copilot, and unprefixed OpenAI model routes are supported, not every interactive
provider. OpenAI OAuth needs a configured Codex-compatible model; valid supported
stored auth needs no extra API key. Active external OpenCode OAuth is reused, but
only Djinn-owned expired OAuth auto-refreshes. Expired external auth requires
`djinn auth login` or refresh via its owning harness; Djinn never rotates or copies
it. Native Rust headless and interactive refresh/login writers share a lock.
Before refresh dispatch, the private native store durably records the SHA-256
refresh-token marker `_djinn_openai_refresh_inflight_sha256` to block replay after
cancellation/provider error. It is cleared after durable credential commit or a
separate explicit login. Reauthenticate/reconcile, not blindly delete markers/locks.
Even failed calls can modify the native auth store and leave an owner-only lockfile,
not app/session state; global access is not entirely read-only.
See [Djinn setup](agent-workflow.md#djinn-setup) for stored/inline Copilot precedence
and GitHub OAuth semantics (`refresh`, including `expires: 0`, not OpenAI expiry),
global JSON/JSONC model merging in the selected XDG root without HOME inheritance,
stow support, trusted endpoint overrides, incremental Codex SSE returning on valid
terminal completion before remote EOF, and the shared request-selected auth/model budget.
Model token/context limits still apply.
Global OpenCode `provider.models.<key>.id` aliases resolve by exact key once after
selection across merged JSON/JSONC maps, preserving provider-prefix dispatch and
excluding provider options, endpoints, and secrets. There is no dynamic model
discovery or automatic fallback. An unsupported configured model needs a compatible
`--model` or `IDEOMANCER_MODEL`, not an extra API key. Model errors retain the route
and selected model, with only validated identifiers/static reasons from bounded
HTTP-error JSON, not freeform provider bodies. Codex SSE allows benign
`response.metadata` and explicitly empty terminal output only with an explicit
completed terminal status, actual model identity, and validated nonempty
single-assistant stream text. Limit violations, preceding tools/refusals, multiple
outputs, and conflicting done text are still rejected; remote EOF is not required.

Agent/render failures normally return a JSON report with `error` and exit 1;
failures before a report can be formed instead go to stderr. Render failures keep
the proposal and draft sources: fix the renderer and use `present RUN` without
`--retry` for saved-artifact recovery, or repeat analysis to reuse the agent result.
Reserve `--retry` for reconciled failed or uncertain agent
work, not render recovery. Saved receipts and per-file publication support reuse
and conflict detection, not an all-files atomic transaction.
For an existing authentication-failed run, rebuild/update the configured Djinn
binary, ensure `PATH` or `IDEOMANCER_AGENT` selects it, and rerun the same `analyze`
command with `--retry` after reconciliation. Pre-dispatch auth timeouts are
configuration failures; model transport/deadline failures remain indeterminate.
No automatic provider retry is implied.
If `PATH` selects a stale installed binary, explicitly configure the updated
executable through `--agent` or `IDEOMANCER_AGENT`; there is no automatic
executable/provider fallback and no need to change global model preferences.

Both `analyze` and `interpret` default to a 300-second controller wall timeout,
configurable with `--timeout-seconds` from 1 through 600. New requests forward
`timeoutMs = wallMs - min(1000, wallMs / 10)` to updated Djinn: 299000 ms at 300
seconds, 599000 ms at 600 seconds, or 900 ms at 1 second. Djinn accepts optional
`timeoutMs` from 100 through 600000; explicit Djinn CLI `--timeout-seconds` (1 through
600) overrides it, and only standalone calls without either use 120 seconds.
Auth/model resolution consumes the selected total budget before the model call;
auth network/connect/`gh` subcaps are unchanged. The controller still hard-kills
the local child at its outer limit, without guaranteeing remote cancellation.

Legacy builds could time out at Djinn's inner 120 seconds despite an outer 180-second
limit. Update both binaries: older Djinn rejects `timeoutMs` as an unknown field,
with no fallback. An existing uncertain run is left untouched unless explicitly
retried after reconciliation. Only then, a new potentially billable call can use:

```sh
ideomancer analyze /path/app --retry --timeout-seconds 600
```

Each explicit retry creates a new immutable attempt request carrying `timeoutMs`;
new result receipts record `timeoutMs` and `elapsedMs`. State has optional
`agentTimeoutMs` and `elapsedMs`, so older state remains readable. No deadline
increase or model retry is automatic. Timeout reports have `requiresAcceptance:
false`. More time does not guarantee success or reduce context, and timeout alone
does not establish model latency as the sole cause. Changing the deadline does
not change the 192 KiB limit, extraction budgets, source selection, or bundled skill.

Manual initial inspection is different: its complete artifact set is staged in a sibling
`.ideomancer-init-*` directory and published with an atomic no-replace rename.
Abandoned staging may remain after interruption but does not occupy the final run
path and is never automatically deleted during recovery. Managed current analysis
also stages replacement runs, then exchanges and removes previous contents.
Unix output-container
creation checks every component using anchored directory descriptors without
following symlinks, starting relative paths at the canonical invocation cwd;
only root-level macOS `/var` and `/tmp` system aliases are specially supported.

Draft SVG rendering is bounded to 60 seconds and 8 MiB. Unix cleanup sends TERM
to its owned process group, waits up to one second for graceful shutdown, then
escalates to KILL and reaps the renderer. This is not a sandbox against malicious
renderers or detached helpers, and SVG output is not sanitized.

## Validation and follow-ons

Synthetic extraction/workflow tests cover no target execution, literal redaction,
Python syntax, local imports, exclusions, symlinks, bounds, deterministic snapshots,
incomplete scans, protocol validation, proposal references, freshness, and reuse.
Packet unit and integration tests use synthetic evidence/sources and offline agent
stubs to cover bindings, relation-kind retention, fair selection, lexical context
and smaller fallbacks, actual compact-byte bounds, unchanged small inputs,
coverage, persisted hashes, sent-only references, and legacy-run safety.
CLI tests cover repairing incomplete scans by replacing the current run, including
when `snapshotId` is unchanged, and resetting acceptance after source changes.
Offline CLI tests in `tests/focus_workflow.rs` cover focus flag validation,
combined guidance, local extraction/defaults, zero hops, fact/byte caps, invalid
anchors, acceptance/cache reuse, persisted-scope interpretation, and separation
from global/accepted runs. Focus and lexical-extractor unit tests cover candidate
resolution, imports, shadowing, invalidation, ambiguity, and deterministic bounds.
CI installs Python 3.12; default tests require neither production providers nor
Mermaid CLI. Passing structural validation does not prove an interpretation correct.
Offline presentation tests in `tests/presentation.rs` and the presentation builder
cover saved-run generation/reuse, full-text preservation, escaping, basis styling,
integrity conflicts, and interrupted render recovery with synthetic inputs and
renderer stubs. Optional real-Mermaid smoke checks are listed in the
[README](../README.md#development); they are not live-model quality validation.
The optional offline browser regression is
`IDEOMANCER_PUPPETEER_MODULE=/absolute/existing/puppeteer cargo test offline_chromium_regression -- --ignored`.
It requires an existing Puppeteer module and installed Chromium, downloads nothing,
and checks viewer interaction and fallbacks. `tests/viewer_browser.cjs --smoke HTML ...`
also checks generated diagram pages with the same module setting.
Optional ignored [Djinn bridge tests](../README.md#development) use real binaries
with loopback fake providers, covering the lower-level workflow,
`analyze --no-render`, stored OAuth/Codex SSE, and focused analysis, not an external
provider or live model. The focused fixture checks exact combined skill guidance,
request input equal to the stored focused packet, and cached reuse without another
provider call. These are not automatic live-provider loops. An optional
`cargo test --locked --test analyze -- --ignored` uses synthetic source and a fake
agent with real `mmdc` and its browser runtime to check the visible DRAFT SVG.
No live-provider or private-application quality validation was performed for this
documentation update; private local application checks are separate. Synthetic or bridge
coverage is not a claim of live-model architecture quality.

Still unresolved: general framework-aware route/DI resolution beyond the bounded
source conventions above, richer ambiguity diagnostics,
configurable source roots/operator scope, multiple abstraction levels, editable
curated-view reconciliation, and proposed-change overlays. Current and proposed
architecture must remain distinct. The first JS/TS analyzer shares the evidence/view
boundary while documenting language-specific limits; JS/TS local relative imports
and runtime DI remain bounded as documented. Rust analysis is also future work.
A Rust-native Python parser remains an option if distribution/isolation costs
justify it, subject to grammar and source-range fidelity checks.

## Related files

- [JavaScript/TypeScript analysis](javascript-typescript-analysis.md): separate language
  schema, trusted tool selection, and local-only first-slice behavior.
- `src/analysis.rs`, `src/python_extract.py`: evidence types, extraction, signature facts.
- `src/focus.rs`, `src/packet.rs`: conservative resolution and bounded evidence selection.
- `src/openapi.rs`, `src/render/endpoint.rs`: local contract declarations and endpoint views.
- `tests/callable_views.rs`: native callable selection, contract isolation, and shared bounds.
- [Python worker](../examples/python-worker/README.md), `examples/python-worker/worker.py`:
  non-web source-only example.
- `src/router_context.rs`, `src/adapters/fastapi.rs`: generic context interface and direct FastAPI adapter.
- `tests/converter_matching.rs`: offline CLI converter projection, identity,
  ambiguity, literal matching, no-fallback, registration guards, and redaction.
- Tests in `src/analysis.rs`, `src/router_context.rs`, and `src/render/endpoint.rs`:
  call-target preservation, alias/re-export/class guards, closure overflow,
  legacy eligibility, retained citations, and proof-budget failure.
- `tests/provenance.rs`, `tests/network_provenance.rs`: synthetic offline factory
  union, initializer-shape, citation, and budget regressions, not private application results.
- `src/analyze.rs`, `src/presentation.rs`, `src/workflow.rs`: current runs, receipts, and review state.
- `src/render/viewer.{rs,js,css}`, `tests/viewer_browser.cjs`: shared offline viewer and optional browser checks.
- [Discovery](discovery.md) and [agent workflow](agent-workflow.md): selection and recovery.
