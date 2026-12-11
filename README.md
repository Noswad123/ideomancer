# Ideomancer

![Ideomancer](./img/ideomancer.png)

## Overview

Ideomancer is a Rust engine and CLI for understanding existing Python and
JavaScript/TypeScript software through static facts and source-grounded views.
The current workflow is **`extract SOURCE` → optional `interpret SAVED_INPUT` →
`explore INPUT`**. Extract locally, browse saved candidates, optionally authorize
draft naming/descriptions, then explore a verified producer-owned view document.

This is progressive exploration through explicit commands, not a background job
stream or an all-view generator. Public callables are workflow **candidates**, not
automatically discovered complete business workflows or a whole-program graph.
Python framework-aware work is FastAPI-only; basic Python callable discovery and
views remain supported. Django and Flask support is not promised. The JS/TS slice provides
**offline source navigation**: API/class/callable views, syntax-proven same-file
calls, bounded selected relative named-function call candidates, and named-class UML
relations from saved evidence.
It is not runtime/DI proof, JS network proof, broad semantic architecture analysis, complete framework coverage,
or completion of a whole application. Organizational interpretation belongs to
consumer adapters; public framework/vendor support is separated into adapters,
not hidden company profiles in Core.
Standard FastAPI and generic Python analysis remain supported; custom router
registration, pluralization, and factory conventions are no longer interpreted
by the engine. See [adapter ownership and migration](docs/adapters.md).

## Getting Started

### Team presentation and synthetic application

The [guided presentation](demo/presentation/README.md) explains architecture
assessment through **extract → AST and raw evidence → optional interpret → explore**.
Open `/presentation` on the viewer's local URL, or use its **Presentation** link.
It embeds the real Explorer with checked-in native-extracted OrderDesk snapshots,
a clearly labelled offline curated interpretation, bounded evidence/source previews
and future-workbench concepts. No live provider, private codebase or application
startup is needed. The accompanying standard-library Python application has manual
run instructions; authored runtime tests were not executed by the authoring agent.

### Explore a saved application

Use a current binary and the trusted checkout's viewer with Node 24+ and existing
viewer dependencies:

```sh
ideomancer extract /path/to/app
ideomancer explore .ideomancer/extractions/APP
```

One-time setup requires Node **24+** and
`npm --prefix viewer ci --ignore-scripts --registry=https://registry.npmjs.org`
(this replaces `viewer/node_modules`; do not rerun over user-owned work).
Use the actual reported `catalogDirectory` if its name differs. Extraction is
static and local; it saves a baseline `views/view-model-v4/model.json`
(`ideomancer.view-model.v4` / `view-model-4`) alongside unchanged v1 catalog/
structural bundle artifacts. Python relationship observations sit outside the
frozen `ideomancer.explorer.v1` bundle; existing v1 view documents remain readable
and v1–v3 portable documents, canonical producers and old slots are retained without
rewrite. V4 inherits frozen v3 relationships and separates explicit saved class-body
annotations from **Assignment class-callee candidates**. Primitive/generic declarations
need no class target; declaration-only properties appear separately without adding
bundle fields. Producer labels can show declared shapes while saved `UNKNOWN`
signatures remain unchanged; candidates never infer instance types. No new extractor,
re-extraction, runtime execution or AI is needed when the saved proof suffices.
See the [v4 property contract and limits](docs/pipeline-contract.md#saved-property-type-evidence-v4).
Python helper remains the default;
JS/TS requires explicit `--lang js`. The Rust `explore` command starts trusted Node
with `--no-build` and the **current executable**, not a checkout rebuild. The
advanced npm launcher builds the trusted checkout offline by default instead.
No application install/build/test/start/import is performed.

Keep the command running; **Ctrl-C** closes its private loopback session. Browse
classes, callables and API handlers; **Show diagram** loads the renderer on demand,
without `mmdc`, a rescan or an agent. The session is saved data, not a live watch.
See [source views](docs/discovery.md), [explorer privacy](docs/explorer.md) and
[interpretation](docs/agent-workflow.md). The browser accepts the new producer-owned
document, not raw legacy JSON; old saved catalogs remain usable through `explore`.

### Partial and large saved inputs

Fresh interpretation runs automatically admit verified incomplete source; there
is no `--allow-incomplete` flag. They annotate available facts in bounded local
batches, never recover missing source or change `complete: false`. Plan against
an existing saved extraction first (`PROJECT` is a placeholder):

```sh
ideomancer interpret .ideomancer/extractions/PROJECT --out .ideomancer/interpretations/PROJECT --plan
ideomancer interpret .ideomancer/extractions/PROJECT --out .ideomancer/interpretations/PROJECT --max-batches 2
```

Prepare the output parent outside input/source before execution. `--plan` validates/
plans without agent executable resolution, provider calls or output writes.
Execution defaults to at most 32 new attempts (range 1–256); the timeout is **per
batch**, so one invocation may incur multiple calls. Successful batches are reused;
pending work resumes without `--retry`. Failed/running/indeterminate work requires
remote-outcome reconciliation and explicit `--retry`; execution stops at first failure.

The viewer separates source completeness, processed available targets and actual
annotation counts. Mixed partial checkpoints retain baseline labels for unprocessed
targets; remaining work returns nonzero. All available targets can be processed
successfully while source remains partial. Fresh directory-backed runs use outer
view-model v4. Existing single/batched v1–v3-baseline runs pin and reground their old
version against verified saved inputs without rewriting SHAs, packets or requests.
Old drafts gain no new evidence or automatic rebase; draft labels on a new v4 baseline
require a new explicit interpretation run, never an automatic provider call.
Resume compatibility requires the unchanged old input tree: publishing a new
derived slot changes its full-tree fingerprint even when old files are preserved.
See [batch limits/recovery](docs/interpretation-batching.md).

Current UI row/diagram/source laziness and semantic batching are **not lazy parsing**.
[Incremental and on-demand producer extraction](docs/lazy-extraction.md) is a
**future, not implemented proposal**; default exploration remains saved-data-only.

### Breaking CLI migration

The old public verbs are **removed, not aliases**. Only current commands appear
in runnable examples in these guides.

| Removed verb | Current action |
| --- | --- |
| `discover` | `extract SOURCE` (default container `.ideomancer/extractions`). |
| `inspect` | `extract SOURCE` saves static facts and baseline view. |
| `analyze` | Separate `extract`, then optional saved-input `interpret`. |
| `catalog` | `explore SAVEDDIR --list`. |
| `diagram` | `explore SAVEDDIR --kind class/api` or `--entry ID --view services/network`. |
| `present` | `explore` the new composed document; no old presentation alias. |
| `explorer` | `explore INPUT` or `explore INPUT --export`. |

`init`, `validate`, `emit`, `render` and hidden `plan` remain orthogonal utilities;
legacy `accept`, `status` and `skill` remain separate, not aliases or a new-draft
approval pipeline. Rust `ideomancer_core::engine::v1` names and wire contracts are
unchanged independent APIs. See the [pipeline contract](docs/pipeline-contract.md).

## Native Python: Practical Opt-in

Use the experimental embedded Ruff backend without a Python executable:

```sh
ideomancer extract /path/to/app --python-backend native
ideomancer explore .ideomancer/extractions/APP --list --kind class
ideomancer explore .ideomancer/extractions/APP --kind class --no-render
```

Use a binary built from this checkout (normally `./target/debug/ideomancer`);
rebuild through the normal development workflow if an installed binary is stale.
Native provides static generic facts, catalogs, classes, and workflows, not target
execution or CPython AST-object export. It never discovers or launches Python or
falls back to a helper; unused `--python PATH` is ignored. The default remains the
trusted Python >=3.12 helper with unchanged executable selection and legacy data.
Saved local/source-only views need neither Python nor a rescan.

The user explicitly approved this practical public opt-in milestone independently
of strict replacement. Exact CPython G4 remains **OPEN and DEFERRED** as a separate
compatibility project; private target G5/G6 and default gates are unchanged, not
claimed passed. Full resource proof remains pending, not a hard timeout/RSS guarantee.
See the [native Python guide](docs/python-native-backend.md) for API, metadata,
diagnostics, saved-backend behavior, and examples. No validation is asserted here.

## Development Roadmap

The checkpoints below preserve historical receipts, hashes, and authorization at
each checkpoint; they are not current integration status or new validation.

**Historical: [Native v1 independent semantic-working budget](docs/python-analysis.md#native-v1-independent-semantic-working-budget).**
Private policy `python-native-target-312-v1-private-controls-2` adds a per-file
32 MiB live reservation ledger separate from sink capacity. Known `SemanticWorking`
quotas in Semantic/Context retain only that file's module baseline and continue
siblings; actual sink capacity and sticky cancellation remain invocation-terminal.
Existing conservative ownership formulas are preserved, not exact allocator/RSS
measurement or a new cumulative work quota; legitimate releases enable reuse.
Legacy byte-facts-22 / text facts-7 / frontend-5 / production static-8 are unchanged.
Only this bounded adapter gap is implemented: full G4 audit NOT_ENUMERATED;
six OPEN / resources IN_PROGRESS / initialization CLOSED (`openObligations=7`).
Initialization COMPLETE/STOPS; no normative JSON/vendor/parser/default-limit/public
schema/G5/G6 changes. **Bounded semantic-working IMPLEMENTATION + DELIVERY PASS**:
main reports
**639 Ruff ordinary PASS / 36 ignored**, 26 API, all 204 explicit gates (includes
known non-parity), 526 unique Python across discovery/isolation lanes, final
fmt/Clippy/source/vendor/target checks PASS. Not a full-project library run or
inherited historical validation. Fresh consumer/guarded cleanup **PASS**, exact
SOURCE snapshot/limits centrally; target ABSENT, already_clean/Git diff check PASS,
no Cargo after cleanup, no owned run retained. Initially clean at user-committed `88551e5`
(`Native v1 typed resource/control slice`); current work unstaged/uncommitted.
Exact receipts centrally; snapshot is not a Git commit or later-prose attestation.
Docs **FROZEN for final read-only source/vendor/target/helper/Git checks without
rebuilding**; no new-feature authorization. This bounded PASS is not G4/resources closure.

**HISTORICAL typed-boundary checkpoint at `88551e5` follows**, not current validation
or cache state; original HEAD/WORKTREE statements and receipts are preserved.
The user has explicitly approved the finite **private Native v1 target**, distinct
from the unchanged selected Python >=3.12 legacy helper. Its normative
[contract](docs/python-native-target-312-v1.json) targets full Python 3.12 file
grammar, CPython 3.12.11 / UCD 15.0.0 observations, frozen codecs and native quotas;
it does not waive unsupported syntax or malformed payloads. The
[Native v1 typed resource/control boundary](docs/python-analysis.md#native-v1-typed-resourcecontrol-boundary)
has **bounded IMPLEMENTATION + DELIVERY PASS**, not G4/resources closure.
The private entrypoint returns typed local controls or terminal invocation errors,
with policy `python-native-target-312-v1-private-controls-1`. Known local quotas
retain only the affected module baseline and continue siblings; terminal failures
publish no successful partial result, replay or Evidence. Opaque bounds remain
terminal; the full counter/debit/poll audit and semantic file-working adapter are
open. G4 has six OPEN, resources IN_PROGRESS, initialization CLOSED
(`openObligations=7`); initialization COMPLETE/STOPS. Target ADOPTED/PRIVATE,
implementation Pending / G4 OPEN and `nativeTargetPending` remain unchanged.
Broad Rust/API/oracles/Python PASS: 1,222 library / 26 API / 204 explicit gates,
524 unique Python across discovery/isolation lanes; exact receipts and initial
test/lint corrections centrally, not first-try-all-validation. Fresh consumer and
guarded cleanup PASS with SOURCE snapshot limits centrally; target ABSENT,
already_clean/Git diff check PASS, no Cargo after cleanup, no artifacts retained.
Docs **FROZEN for final read-only source/target/vendor/helper/Git checks without
rebuilding**; no new-feature authorization. Current work remains unstaged/uncommitted
over initial dirty HEAD `dea9b0c`; delivery PASS does not attest a Git commit.

**HISTORICAL target-adoption validation:** the
[approval and implementation ledger](docs/python-analysis.md#approved-finite-native-v1-target)
records **implementation + DELIVERY PASS** for the target-adoption/private-identity
and streaming codec normalization: 1,172 library, 26 API, 204 explicit gates,
521 unique Python tests across discovery/isolation lanes, fmt/Clippy/source/vendor.
An initial Python provenance-anchor failure was corrected, not a runtime fix or
first-try-all-validation PASS. Byte-facts-22 / facts-7 / frontend-5 / production static-8.
At that checkpoint G4 remained OPEN (seven of eight obligation categories), generic grammar witness
NO-GO, initialization COMPLETE/STOPS. No G5/G6, default, public schema, evidence,
toolchain or actual `pythonVersion` change. HEAD `dea9b0c`, dirty work uncommitted;
fresh consumer and guarded cleanup PASS with snapshot limits centrally. Target
ABSENT, follow-up already_clean, no Cargo after cleanup; no owned artifacts retained.
Docs frozen for main's final read-only source/target/vendor/helper verification
without rebuilding; this bounded slice PASS is not G4/resource completion.

See [ROADMAP.md](ROADMAP.md) for ownership boundaries, milestone status, and
acceptance gates. Generic read-only facts and validated derived class relationships
are implemented locally and exercised by independent external adapter conventions.
Native JS/TS Tree-sitter has scoped acceptance for source facts, useful rendered
views and an external explicit-configuration consumer slice, in addition to the
parser regressions and extracted-package checks. This is not blanket framework,
runtime or release approval. See the [dated validation record](docs/javascript-typescript-analysis.md#validation-tooling).
Python migration now has AST parity gates, a private captured-byte Tree-sitter
front-end and native candidates for classes/methods, bounded named bases and attribute
annotations, bounded headers, simple calls/writes and a
conservative import subset, including parenthesized multiline `from` lists and
alias-aware dynamic-discovery warnings. The trusted Python >=3.12
AST helper remains the production default; a production native Python fact backend
and Rust analysis are not delivered.
The [Python completion ledger](docs/python-analysis.md#completion-contract-and-remaining-gates)
defines six completion gates. Its first broad milestone adds core containers,
operators/indexing, call-free defaults and ordinary conditional/loop/context-manager
suites; that bounded coverage is not full Python compatibility or cutover approval.
G2 work adds exception paths, generalized targets, unpacking/call forms and
lambda/comprehension/generator-expression and await/yield/walrus traversal, while
the remaining generic inventory and production migration gates stay open.
An integrated larger batch adds structural matching, Python 3.12 generic declarations
and type aliases, broad call-free headers, and reviewed import/layout forms together.
A further lexical batch adds redacted escaped strings/bytes, numeric-boundary
validation and f-string descendant traversal. A maintained vendored Ruff 0.12.0
syntax frontend is now selected privately, not as a production fact backend.
`src/analysis/python_ruff.rs` retains classification-only `parse_batch`; a separate
private `extract_fact_candidates` now lowers a validated borrowed AST within the
same single Ruff parse, only after both parse/version diagnostic channels are empty
and shared token-only compatibility admission succeeds.
Current private policy `python-ruff-private-facts-7` emits bounded generic facts, IDs
and diagnostics with a module baseline, not an AST or source-excerpt dump. Literal
retention is limited to the existing bounded API path/prefix/method metadata contract;
tags, options, descriptions and other literal payloads remain redacted. The facts-1
checkpoint covered declarations/signatures, non-decorator header calls,
imports, assignments, ordinary suites and Python 3.12 generic expression families;
opaque or clipped shapes still expose descendant calls. The facts-2 checkpoint added all eight match
pattern forms, case guards/bodies, type aliases and function/async-function/class
type parameters, without inventing capture bindings, generic scopes or alias-map
mutations. Class-pattern syntax such as `Record()` is not a constructor call.
The historical facts-3 checkpoint added helper-compatible decorator facts, function/async-function CLI/job/API
route metadata and diagnostics, FastAPI host/APIRouter prefix assignments,
`include_router` preludes and multi-target mutations. Class decorators emit facts
and calls only, not discovery. Unknown/dynamic G3 properties produce null/unsupported
metadata and diagnostics, not whole-file exclusions. A bounded source-backed text
decoder preserves Python code points (including lone surrogates); HTTP methods use
ASCII plus four exhaustively checked Unicode 15 uppercase preimages. These are G3
outputs, not new private application rules. The historical frontend-2/facts-4 batch
adds pinned Unicode **15.0.0** raw XID admission before Ruff's whole-name NFKC,
static named escapes (including 473 aliases and algorithmic CJK/Hangul names),
contextual type comments/ignores and bounded span correction, plus UTF-8/BOM/cookies
and finite Latin-1 decoding. Surrogates and literal redaction remain preserved;
router target limits count at most 128 normalized Python characters. Original-byte
hashes and 1 MiB/file, 16 MiB/run input caps remain; decoded text is capped at
2 MiB/file and 32 MiB/run. The historical four-file vendor policy patch covers:
bare f-string mapping keys are allowed only with `ast_only=true`, and all three
type-parameter default variants report PY312 version errors independently of that
option (PY313 accepts them). Other codecs remain unsupported/unresolved. Actual
type comments in f-string replacement fields and parameter-internal comments with
lexically active complex-expression prefixes remain finite exclusions. Strict
UTF-8 physical failure lines can differ from CPython's multiline opening-token
lines, and malformed comment bytes can differ in admission. Complete failure and
resource closure remain open.

The historical frontend-3/facts-5 checkpoint used
`python-ruff-private-3-py312-failure-certificates`.
After one Ruff parse, a shared token-only inspector checks raw Unicode-15 names,
the 4300-digit decimal boundary and finite literal/format failures before any
validated-AST callback. It never accesses recovery ASTs, waives diagnostics,
reparses or rewrites source. `AcceptedByRuff` is not compatibility admission.
Private optional failure certificates carry an exception class and helper line;
they are not public `parse_failure` diagnostics or complete CPython failure parity.
Malformed ordinary escapes use the opening line, f-string text the matching closing
line, and format-spec decode failures `UnicodeDecodeError` at line zero, even in raw
formats. Format-field depth is limited to three; nested f-strings reset that depth.
Contextual type-comment errors retain legacy status/line information but no
exception certificate: placement/line oracles do not prove every concrete CPython
exception subclass.

**Historical prior facts-5 checkpoint validation:** the broad run passed **670 library tests** (186
ignored), **18 adapter + 8 engine** tests, and the corrected policy assertion.
The initial focused run had 87 passes and one stale facts-4 assertion among 88 tests;
that failure is resolved, not a claim of a single full 89-test Ruff run. After the
conservative contextual-certificate fix, all **eight failure-batch tests** (including
the added ordinary regression and helper/positive oracles), all **eight type-comment
tests** (including 787 outcomes), and final product formatting/Clippy passed.
The added regression passed focused; no full 671-test library rerun is claimed.
All **165 reference + 3 native + 12 Ruff = 180** explicit opt-in gates passed across
the initial/final runs, including known-difference assertions—not all parity matches.
Passed oracles include 356 module cases (312 exact admission/certificates, 39
ambiguous, five parser-only), 64 actual helper failure cases (53 certified, six
ambiguous, five parser-only), and **44 new + 188 preserved = 232** complete positive
fact/ID/diagnostic/raw-order cases. The 32 prior negatives, 787-case contextual
oracle and exhaustive Unicode/source/HTTP checks passed, as did 192 script tests,
vendor integrity (85 files / 65 source files / 1,881,065 bytes) and the 237-path
source check. Final read-only review found no material P0–P3 findings after the
precedence fix. That checkpoint's offline consumer passed fresh 105-package lock
resolution and one native TypeScript public-API test, with all five Ruff crates
contained, ABI 0.1.5 and source hashes rechecked. Guarded cleanup removed
**1,363,083,264 estimated allocated bytes (~1.27 GiB)**; `target/` was absent and
follow-up reported `already_clean`, with no Cargo invocation afterward. The tested
snapshot is not a Git revision or an attestation of later documentation bytes.
The final 237-path source inventory and Git whitespace checks passed; read-only
helper verification still reported `already_clean`, without rebuilding.
See the [historical batch ledger](docs/python-analysis.md#ruff-failure-certificate-batch-frontend-3--private-facts-5)
for interfaces, finite exclusions and the architecture stop decision.

**Historical frontend-5/facts-7 visitor closeout (private G2/G3 scope remains closed):** syntax policy
`python-ruff-private-5-py312-visitor-patterns` targets only the current admitted
Python 3.12 Module-AST lane. The executable [inventory](docs/python-visitor-contract.json)
and [20 cross-family witnesses](docs/python-visitor-witnesses.json) cover 111 modern
classes (108 in-domain), 188 fields and 147 in-domain node-bearing fields: 130
field obligations with case-unique call inputs plus 17 structural witnesses—not
130 independent proofs. Ten ordering obligations require the separate complete
helper/Ruff output and raw-replay oracle; the script checker does not prove order.

After both parser fixes, **all 108 Ruff tests passed, including 17 opt-in tests**.
All **344 prior + 20 new = 364** positive cases matched complete fact arrays, IDs,
diagnostics and raw replay; prior failure/Unicode/codec and 787-outcome contextual
oracles passed. Product formatting and all-target Clippy (`--no-deps -- -D warnings`)
passed. Scripts: **263 discovered, 257 passed, six isolation-required skips**;
isolated visitor **43** and codec **24** passed without skips, covering all **263
unique tests across lanes**, not 263 discovery-lane passes. The checker, 34 vendor
script tests, 253-path source check and updated vendor integrity passed.

Preservation passed **685 library tests (191 ignored)**, **18 adapter + 8 engine**
tests and **165 reference + 3 native** opt-ins. With the 17 Ruff opt-ins above,
**185 explicit gates passed**, including known-limit assertions—not all parity
matches. **G2/G3 private implementation complete/closed for the current admitted
Python 3.12 Module-AST lane: closed class/field inventory + full-output/raw-replay
coverage; not complete Python compatibility, G4 bytes/admission/failure/resource/
version equivalence, or production cutover.** Local macOS / Rust 1.89 delivery
closeout passed: the offline consumer resolved a fresh **105-package** lock and
passed **one native TypeScript public-API test**, five-Ruff-crate containment,
ABI **0.1.5** and source-hash rechecks. Its unique owned cache `TMPDIR` was cleaned.
Guarded cleanup removed **1,374,564,352 estimated allocated bytes (~1.28 GiB)**;
`target/` was absent and follow-up reported `already_clean`, with no Cargo afterward.
No owned test/debug artifacts remain; `.ideomancer/` JS artifacts/global caches
were untouched. Source **253**, vendor **85/65/1,882,473 bytes** and Git diff checks
passed before final documentation edits. The consumer snapshot is not a Git revision
or later-documentation byte attestation; its hash is in the ledger. Final source/
Git/helper checks are read-only, without rebuilding. Hosted/platform validation
and G5/G6 public integration/cutover remain open. No further code changes are
planned. Actual implementation differences
are only the narrow pattern-start predicate and separator correction plus proof
files—not a visitor/normalizer rewrite. Valid default forms, data, dependencies,
licenses, framework semantics and public API/default remain unchanged; malformed
default-mode sequences previously accepted erroneously now reject. The corrected
singleton-sequence control honors pre-existing first-element acceptance in both
modes/constructors; the AST-only predicate adds class-first and later-sequence
child admission, not singleton-first admission. The independent
missing-separator controls pass in both modes/constructors, not by weakening tests.

**Historical: F3e initialization failure-policy batch closure.** The
[finite five-item contract](docs/python-analysis.md#f3e-initialization-failure-policy-batch-closure)
is frozen: **ALL FIVE EXIT ITEMS PASS; finite F3e initialization failure-policy batch COMPLETE**.
**STOP initialization substages**, not another F3e2.
Ordinary library coverage **1,157 unique PASS across broad + focused runs**, not one
full 1,157-PASS run: broad **1,156 PASS / 1 FAIL / 209 ignored**, then test-only two-NUL
expectation fix and affected module **21 PASS / 6 ignored**; runtime unchanged.
All **26 API / 203 explicit**, final fmt/Clippy/source **301**/vendor and final pinned
**292/1,503** oracle PASS. **Fresh consumer/guarded cleanup PASS**: 105 fresh-lock
packages, one native TypeScript API test, contained Ruff/ABI 0.1.5/hash rechecks;
snapshot limits and ~1.39 GiB cleanup estimate centrally. Byte-facts-21 docs frozen
for final **read-only source/vendor/Git/helper checks without rebuilding**.
HEAD remains `d33a541` (`f3 d6`), on dirty completed
uncommitted D7 + E1; closure is unstaged/uncommitted. No historical PASS is inherited.
Target **absent**, follow-up `already_clean`, no Cargo after cleanup; no owned
artifacts retained. This is not full initialization/codec success or G4 completion,
parser/vendor expansion, public/default change or production/version narrowing.

**Historical completed, uncommitted F3e1: initialization provenance and eager UTF-8.** The
[E1 ledger](docs/python-analysis.md#f3e1-initialization-provenance-and-eager-utf8)
documents private source-selection provenance and strict pre-parser validation of
effective finite-registry UTF-8 cookies. This finite category has
**bounded IMPLEMENTATION + DELIVERY PASS**, not full source-domain/F3/G4 closure.
Malformed aliases certify **SyntaxError@0 / NotParsed**, not D1–D7 payload UDE@0;
default/canonical UTF-8 and D1–D7 predicates retain their authority boundaries.
Byte-facts-20; **private source API/pre-parser flow intentionally change**, while
production/helper/public/schema/evidence/default/version contracts remain unchanged.
Final full-project library **1,145 PASS / 208 ignored**, 26 API, all **202 explicit**
gates, fmt/final Clippy/source/vendor **PASS** after final revised matrix/pins.
All **784 negative matrix / 88 outside / 364 normal / 639 byte positives PASS**;
known limits are not all parity. **585 Ruff ok = 551 ordinary + 34 opt-ins** across
commands. Source **301 PASS**; schema 13/no patch 14 unchanged. Initial test-only
corrections remain recorded centrally, not a first-try-all-validation claim.
Actual HEAD remains **`d33a541` (`f3 d6`)**: E1 builds unstaged/uncommitted on
**dirty completed uncommitted D7**, not a clean tree or D7 commit. Fresh consumer/
guarded cleanup **PASS**, with snapshot limits centrally; target absent, follow-up
`already_clean`, no Cargo after cleanup. No owned artifacts retained or inherited
D7 delivery/cache PASS. **Docs frozen for main's final read-only source/vendor/Git/
helper checks, without rebuilding.** All scratch owned runs removed;
unchanged 501 script / 249 vendor-script suites not rerun, no fresh claims.

**Historical completed, uncommitted D7 checkpoint follows**, not rebased. Its
clean-tree/cache/receipt statements describe D7 only, not E1 validation.
**At F3d7: whole-module comment-sequence TYPE_IGNORE proof.** The
[D7 ledger](docs/python-analysis.md#f3d7-comment-sequence-type-ignore-certificate)
owns the closed 2..=64-line predicate, full-module/cookie/deferred-decode proof,
resource caveat and actual receipts. Byte-facts-19; production/helper/public/
default/version contracts unchanged. Final bounded **IMPLEMENTATION + DELIVERY PASS**:
**528 ordinary Ruff**, **26 API**, all **201 explicit gates**, lint/source/vendor;
all **616 matrices/pins**, revised 64-line cases and **364 normal / 607 byte positives**
verified. Initial focus required a negative-helper-only correction, not a runtime
fix. Fresh consumer/guarded cleanup **PASS**, with snapshot limits centrally.
**Docs frozen for main's final read-only source/vendor/Git/helper checks, without rebuilding.**
Source **298 (+1) PASS**, new sequence oracle only;
schema 13 unchanged, no patch 14. Git-observed HEAD `d33a541` (`f3 d6`) contains
complete D6; initially clean, new D7 unstaged/uncommitted. Target absent,
follow-up `already_clean`, no Cargo after cleanup; no owned artifacts retained
or inherited D6 delivery/cache PASS. See the
[central obligation map](docs/python-native-replacement-feasibility.md#central-obligation-map):
bounded certificates are not full F3/G4 or cutover approval.

**Historical D6, now committed at `d33a541` (`f3 d6`):** following receipts,
HEAD/cache statements are D6 only, not D7. Preserve hashes/WORKTREE inputs.
**At F3d6: single-sign assignment-comment witness.** The
[D6 ledger](docs/python-analysis.md#f3d6-single-sign-assignment-comment-witness)
records exact unsigned-five/signed-six token/raw-byte bounds and independent
D1 actual-comment / D3 attached-ignore proofs, not signed-value computation.
Final bounded **implementation/delivery PASS**: **516 ordinary Ruff**, **26 API**, all
**200 explicit gates**, lint/source/vendor; **364 normal / 591 byte positives**
and **532 matrix cases** verified. Known-limit assertions are not all parity;
no full-project library run. Fresh consumer/guarded cleanup **PASS** with snapshot
limits centrally; target absent, follow-up `already_clean`, no Cargo after cleanup.
**Docs frozen for main's final read-only source/vendor/Git/helper checks, without rebuilding.**
Git-observed HEAD `590faab` (`f3 d5`) contains complete D5; initially clean,
D6 unstaged/uncommitted. Byte-facts-18; production/public/default unchanged.

**Historical D5, now committed at `590faab`:** following receipts/status are D5
only, not D6 validation; preserve old hashes and WORKTREE inputs.
**At F3d5: standalone TYPE_IGNORE SP/TAB-prefix extension.** The
[D5 ledger](docs/python-analysis.md#f3d5-standalone-type-ignore-leading-sptab-prefix)
records final bounded implementation/delivery PASS: 504 ordinary Ruff / all 200
explicit gates, API/lint/source/vendor and fresh consumer/guarded cleanup with
snapshot limits. Target absent, follow-up `already_clean`, no Cargo after cleanup.
Docs frozen for main's final read-only source/vendor/Git/helper checks, without rebuilding.
Git-observed HEAD `411c448` (`f3 d4`) contains completed D4; initially clean,
D5 unstaged/uncommitted. Byte-facts-17; production/public/default unchanged; no broader approval.

**Historical D4, now committed at `411c448`:** following receipts/status are D4
only, not D5 validation. Preserve old hashes and WORKTREE inputs.
**At F3d4: closed pass-attached TYPE_IGNORE certificate.** The
[central F3d4 ledger](docs/python-analysis.md#f3d4-closed-pass-attached-type-ignore-certificate)
owns the independent predicate/proof and final bounded **implementation/delivery
PASS** receipts: Rust/API, all 200 explicit gates, lint, source/vendor and fresh
consumer/guarded cleanup with snapshot limits. **Docs frozen for main's final
read-only source/vendor/Git/helper checks, without rebuilding**.
Git-observed HEAD `bc59087` (`f3 complete`) contains complete D3; initial tree clean,
new D4 unstaged/uncommitted. Target absent, follow-up `already_clean`, no Cargo after
cleanup; no historical PASS inherited. No broader/public/version/production approval.
Byte-facts-16 leaves normal facts-7/frontend-5, production/helper/API/default and
schema 13 unchanged; no vendor/parser/limit/source-API changes or fourteenth patch.

**Historical F3d3, now committed at `bc59087`:** all status/cache/authorization
statements in the following preserved checkpoint are historical, not current D4.
**At F3d3: closed simple-assignment attached TYPE_IGNORE certificate.** The
[central F3d3 ledger](docs/python-analysis.md#f3d3-closed-simple-assignment-attached-type-ignore-certificate)
owns the structural-only shared witness, separate cookie/authority premises,
deferred-decode proof and actual final bounded implementation/delivery **PASS**
receipts, including exact pins/cross-family accounting and fresh consumer/guarded
cleanup with snapshot limits. HEAD `7a3d02a`, subject **`f3 d3`**, actually contains completed **F3d2**,
not new attached logic. Initial F3d3 tree clean; new F3d3 uncommitted/unstaged.
Byte-facts-15 leaves normal facts-7/frontend-5, production static-8 / selected
Python >=3.12 helper, API/wire schema/evidence/default/versions unchanged. Schema 13
unchanged, no vendor/parser/resource/source-API expansion or fourteenth patch.
Target absent, follow-up `already_clean`, no Cargo after cleanup; no inherited F3d2
consumer/cache PASS. No broader certificate/public/version/cutover work. **Docs frozen**
for main's final read-only Python/source, Git and helper checks, without rebuilding.
Editor runs no commands/gates/cleanup or Git writes.

**Historical F3d2:** exact completed receipts remain centrally, now committed at
`7a3d02a`; its `f3 d3` subject is not a commit of new F3d3 logic. Prior HEAD/
uncommitted/cache statements and old WORKTREE inputs remain historical, not rebased.

**Historical F3d1:** exact completed receipts remain centrally, now user-committed
at `3e3e638`; earlier HEAD/uncommitted/cache statements are historical only. Old
hashes and WORKTREE predecessor inputs remain intact, not rebased by later commits.

**Historical F3c10:** exact completed receipts remain centrally, now user-committed
with F3c9 at `ec4ae2c`; earlier dirty/uncommitted/cache statements are historical
only. Old hashes and thirteenth WORKTREE input are not rebased by that commit.

**Historical F3c9 WORKTREE:** exact completed receipts remain centrally, still
uncommitted; earlier clean pre-F3c9/absent-target statements are historical only.
Preserve all working bytes and eighth/eleventh/new thirteenth WORKTREE input history.

**Historical F3c8:** exact completed receipts remain centrally, now user-committed
with F3c7 at `be61383`. Prior dirty/uncommitted/cache statements describe that
handoff only; eighth/eleventh WORKTREE patch inputs are not rebased by the commit.

**Historical F3c7 WORKTREE:** exact completed receipts remain centrally, still
uncommitted; prior clean pre-F3c7/absent-target statements are historical, not F3c8
validation. Preserve all working bytes and old patch history.

**Historical F3c6:** exact completed receipts remain in the central F3c6 ledger,
now user-committed at `bd6d0a4`; its former `7f1fc11`/uncommitted/cache statements
are historical only. All old patch history, including the eighth WORKTREE input,
remains unchanged.

**Historical F3c5:** exact completed receipts remain in the
[F3c5 ledger](docs/python-analysis.md#f3c5-narrow-whole-statement-suite-construction-accounting),
now user-committed with F3c4 at `7f1fc11`; its eighth patch still records the frozen
F3c4 WORKTREE input. Earlier handoff/cache statements below are historical only.

**Historical completed, uncommitted F3c4 WORKTREE checkpoint follows.** Its policy,
authorization, validation and absent-target receipts are preserved below, not
current F3c5 validation/cache state or a Git commit.

**At F3c4: narrow private plain list/tuple/set expression-element
continuations**, including open tuples/destructuring expression ASTs, retaining
arguments/parameters/decorators. User “continue” approves this boundary only, not
comprehensions/dicts/generators/patterns/suites/type parameters/cases or generic
resets. User-reported HEAD `85e9b40` (`decorator list accounting`) is complete
committed F3c3; F3c4 is uncommitted/unstaged, no commit/push.
Private byte policy is `python-ruff-private-byte-facts-6`; normal frontend-5/facts-7,
production static-8 / selected Python >=3.12 helper, public API/schema, saved
evidence, default and versions remain unchanged. The
[central F3c4 ledger](docs/python-analysis.md#f3c4-narrow-plain-listtupleset-expression-element-continuations)
owns architecture/exact API, conservative first-child baseline, conditional proof,
schema-7 provenance and final bounded implementation/domain-pin PASS receipts,
plus fresh post-freeze consumer and guarded-cleanup PASS with snapshot limits.
All bounded F3c4 implementation/delivery gates pass; target absent, follow-up
`already_clean`, no Cargo afterward. No historical F3c3 delivery PASS is inherited.
Docs frozen for main's final read-only Python/source, Git and helper checks,
without rebuilding. No further family/profile/public/production/version
work or cutover is authorized.

**Historical F3c3 handoff follows.** Policy, authorization, HEAD/uncommitted,
validation/domain/source/consumer/cache and future-work statements below describe
that checkpoint only, now committed at `85e9b40`; they do not validate F3c4.

**At F3c3: narrow private decorator-list accounting, retaining arguments and
parameters; all bounded implementation/delivery gates PASS.** User “continue” authorizes only
this family, not suites/type parameters/containers/cases, generic resets or
profile/public/production/version work. User-reported HEAD `25964d5` (`f3 c2`)
contains complete committed F3c2, initially clean; F3c3 is uncommitted/unstaged,
no commit/push. Byte policy is `python-ruff-private-byte-facts-5`; normal
frontend-5/facts-7, production static-8 / selected Python >=3.12 helper, public
API/schema, saved evidence, default and versions remain unchanged. The
[central F3c3 ledger](docs/python-analysis.md#f3c3-narrow-decorator-list-construction-accounting)
owns architecture/API/data flow, conditional proof, schema-6 closure and actual
final validation/domain-pin receipts, plus fresh post-freeze consumer and guarded
cleanup PASS with snapshot limits. Target absent, follow-up `already_clean`, no
Cargo afterward; no historical delivery PASS is inherited. Docs frozen for main's
final read-only Python/source, Git and helper checks, without rebuilding.

**Historical F3c2 handoff follows.** All policy, authorization, HEAD/uncommitted,
test/domain/source/consumer/cache and future-work statements below describe that
checkpoint only, now committed at `25964d5`; they do not validate F3c3.

**At F3c2: all bounded private implementation/delivery gates PASS.**
Call arguments are retained alongside function/lambda parameters; decorators,
suites, type parameters and containers are not enabled. Byte policy is
`python-ruff-private-byte-facts-4`; normal frontend-5/facts-7, production
`python-static-8-generic-facts` / selected Python >=3.12 helper, public API/schema,
saved evidence, versions and default are unchanged. User-reported HEAD `39275cf`
(`more f3 c1`) contains complete user-committed F3c1, initially clean; F3c2 is
uncommitted/unstaged, no commit/push. The [central F3c2 ledger](docs/python-analysis.md#f3c2-narrow-functionlambda-parameter-construction-accounting)
owns typed-scope API/data flow, conditional proof, schema-5 provenance and actual
final Rust/API/oracle, domain-pin, Python/Clippy and source/vendor PASS receipts.
Fresh post-freeze consumer and guarded cleanup also passed; target absent,
follow-up `already_clean`, no Cargo afterward. Exact receipts and snapshot limits
are centralized; the snapshot attests neither later receipt prose nor a Git revision.
Docs are frozen for main's final read-only checks, without rebuilding. No further
family/profile/production/version work or cutover is authorized.

**Historical F3c1 handoff follows.** Policy, HEAD/uncommitted, authorization,
validation and cache statements below describe that checkpoint only; F3c1 is now
user-committed at `39275cf`. No old PASS or absent-target receipt validates F3c2.

**At F3c1 handoff: all bounded private implementation/delivery gates PASS.**
Byte policy is `python-ruff-private-byte-facts-3`; normal
frontend-5/facts-7 and production `python-static-8-generic-facts` / selected
Python >=3.12 helper, API/schema, saved evidence, versions and default remain.
The [central F3c1 ledger](docs/python-analysis.md#f3c1-narrow-call-argument-construction-accounting)
owns architecture, conditional path proof, tests, provenance and completed receipts.
Only concrete `Parser::parse_arguments` forks whole arguments and rejoins their
maximum before parent continuation; both default depth/construction ceilings stay
256. No generic-list reset or other accounting family is enabled.
User-reported HEAD `cefd157` (message `f3c1`) contains user-committed F3b plus
design, **not** the new implementation; initially clean. Main's implementation
is uncommitted/unstaged, commit only if asked. “Continue” after F3c design approved
this narrow slice only. Broad Rust/API/oracles, final domain pins, Python/checkers,
formatting and Clippy passed; fresh consumer and guarded cleanup also passed.
Target absent, follow-up `already_clean`, no Cargo afterward. Exact receipts and
snapshot limits are centralized; the snapshot does not attest later receipt prose
or a Git revision. F3b/design receipts are historical,
not current validation. No further family/profile/product/version work or cutover
is authorized.

**Historical F3a handoff receipts follow, not current policy, authorization,
validation or cache status (byte-facts-1; 266 source paths).** A separate
private `extract_byte_fact_candidates` uses one checked F2 byte parse and the shared
fact Driver/projection/sink, without whole-source UTF-8 validation, transcoding,
repair or reparsing. Byte policy is `python-ruff-private-byte-facts-1`; normal
frontend-5/facts-7 names remain, fingerprints change. See the central
[F3a architecture and receipt ledger](docs/python-analysis.md#f3a-captured-byte-fact-integration)
for completed Rust/API/oracle, Clippy/Python and source/vendor checks, exact byte
classifications and resource non-parity. All 364 normal comparisons passed;
byte results are not 364 parity matches. Final domain-pin validation passed;
independent consumer and guarded cleanup passed, with target absent and no Cargo
afterward. Exact snapshot/cleanup receipts and their limits are in the ledger;
the tested snapshot does not attest this later receipt prose. F2 consumer/cache
passes are historical only, not F3a validation.
User-reported HEAD `1ef1f0c` contains complete F2 (initially clean); F3a is
uncommitted and unstaged, separately authorized via “continue” after the explicit
proposal. No commit/push or future implementation is authorized by this closeout.
Production `python-static-8-generic-facts`, the selected Python >=3.12 helper,
public API/schema, saved evidence and default remain unchanged. CPython
compatibility stays Pending; full G4, version policy and cutover are not approved.

**Historical F1 handoff receipts follow:** counts, hashes, cache and authorization
statements describe F1 only, not current F3b validation or authorization.

**Historical direction: contract-preserving full replacement; bounded private F1
lexer goal COMPLETE / PROVED by compiled tests; all delivery gates PASS.** One shared fallible
byte core serves legacy `Lexer(&str)` and experimental doc-hidden `ByteLexer`;
there is no independent lexer, source repair, unchecked UTF-8 or byte parser.
The coordinator reports **all 131 private Ruff tests passed**, including **23 F1
ordinary + 17 existing opt-in tests**, after fixes. All **364** complete positive
fact/ID/diagnostic/raw-replay cases matched on the unchanged normal `&str` path.
Both facades passed all thirteen pre-core frozen trace hashes (298 tokens, all
four modes); legacy `Send + Sync` compiled/passed in the baseline test. Product
formatting/all-target Clippy passed, as did **58 vendor script tests**, schema-2
vendor integrity and the **261-path** source gate. Scripts: **310 discovered,
297 passed / 13 isolated skips**; explicit byte/visitor/codec **23 / 43 / 24 passed**
with no skips, covering all 310 unique tests across lanes. See the [F1 ledger](docs/python-analysis.md#f1-shared-byte-lexer-experiment)
for exact scope, [baseline](docs/python-byte-lexer-baseline.json), tests and
provenance, and the [ADR](docs/python-native-replacement-feasibility.md) for F2.
F0's uncompiled finding is historical, superseded only for lexical proof. G2/G3
remain privately closed; parser/source/debug/admission/failure/version proof and
G4–G6 remain open. Frontend-5/facts-7 names and production behavior are unchanged;
the private implementation fingerprint changes with vendor provenance.

Immutable full-bundle native profiles with exact patch membership and a release
support window are **proposed**, not approved: no fixed profile preserves every
future/arbitrary selected Python >=3.12 interpreter. Legacy executable selection
still uses the helper. At F1 handoff F2 needed approval; F2 is now authorized as
bounded above. Version/product policy still requires separate approval;
no public selector or cutover is authorized. Current preservation passed **708
library tests (191 ignored), 18 adapter + 8 engine** and explicit **165 reference +
3 native** tests. With the 17 Ruff opt-ins, **all 185 explicit gates passed**,
including known-limit assertions—not 185 parity matches. P2 source-view accounting
is closed; final read-only review found no material P1/P2/P3 findings and schema-2
guards passed. Offline checkout consumer passed: fresh **105-package** lock,
**one native TypeScript public-API test**, five contained Ruff crates, ABI **0.1.5**
and source-hash rechecks. Its snapshot (hash in the [F1 ledger](docs/python-analysis.md#f1-shared-byte-lexer-experiment))
is not a Git revision or final-docs attestation. Its owned cache `TMPDIR` was cleaned.
Guarded cleanup removed **1,360,498,688 estimated allocated bytes (~1.27 GiB)**
after zero blockers/protected outputs; target is absent, follow-up `already_clean`,
**no Cargo afterward**. No owned debug/test artifacts remain; root cache parent
is empty; `.ideomancer/` JS artifacts/global caches were untouched. No additional
core changes are planned; provenance anchors are stable. Final source/Git/helper
checks are read-only, without rebuilding. Earlier test/cache/HEAD receipts describe historical
checkpoints, not F1. Actual pre-F1 HEAD was user-reported `fdf4e58` (facts-6 commit,
initially clean/ahead one), not `523cd7b`; F1 changes were then uncommitted and
unstaged; no agent commits or pushes were made. The completed lexer goal alone does not prove byte parser input, AST/debug
construction, CPython admission, F2 or full G4, or authorize further implementation.

**Historical frontend-4/facts-6 batch:**
`python-ruff-private-4-py312-single-byte-codecs` adds a pinned CPython 3.12.11
single-byte source profile: 62 ASCII-identity tables (including the Latin-1 family
table) out of 70 structurally audited literal tables, plus strict ASCII and the
existing UTF-8/Latin-1 fast paths. Eight nonidentity tables remain excluded;
multibyte/stateful codecs and unknown registry names are not silently admitted.
Native Rust decoding needs no Python at runtime. Generation/checking requires the
trusted exact 3.12.11 / Unicode 15 profile, isolated mode and matching stdlib
source hashes, without installation or downloads. The codec data, provenance,
full CPython license and per-module notices travel with Git source and applicable
binary distributions; they are not MIT-relicensed.

All **104 Ruff tests passed, including 16 opt-in tests**, following the initial
17 focused codec passes. New codec oracles cover **15,872 table positions + 256 ASCII positions**, **63 mixed
streams**, **112 byte/text AST-location comparisons**, **112 encoded complete
positive fact/raw-order cases**, and **84 certified actual-helper SyntaxError-at-0
negatives + 10 uncertified controls** (eight helper errors, two helper admissions).
The **232 preserved + 112 new = 344** complete positive fact/raw-order cases
passed, along with prior failure, contextual, Unicode/source/HTTP gates. Product
package formatting, all-target Clippy (`--no-deps`, warnings denied), 248-path
source and vendor integrity checks passed. Script discovery reported **216 tests:
211 passed, five skipped** for isolated-profile requirements; the explicit
`-I -S -B` codec suite passed **24, none skipped**, with generator check and
independent checker (`license_verified: true`) passing. Together the lanes cover
all 216 unique script tests, not 216 default-lane passes. Validation is local
macOS / Rust 1.89; hosted results remain unknown. Broader gates passed **682
library tests (190 ignored)**, **18 adapter + 8 engine** tests, and explicit
**165 reference + 3 native** opt-in tests. With 16 Ruff opt-ins, **184 explicit
tests** passed, including known-limit assertions—not all parity matches. Both
the full 104-test Ruff and 682-test library suites passed after the test fixes;
no engine bug was found. The current offline consumer passed fresh 105-package
lock resolution and one native TypeScript public-API test, with five Ruff crates
contained, ABI 0.1.5 verified and source hashes rechecked. Product formatting
passed before the consumer. Guarded cleanup removed **1,372,758,016 estimated
allocated bytes (~1.28 GiB)**; `target/` was absent and follow-up reported
`already_clean`. No Cargo ran after cleanup; no test/debug artifacts were retained.
The consumer's owned scratch was cleaned; existing `.ideomancer/` JS artifacts
and global caches were untouched. Its tested content snapshot is not a Git revision
or an attestation of later documentation bytes; the exact hash is in the ledger.
The 248-path source and Git whitespace checks passed before final documentation
edits. Final source/Git/cache verification is read-only, without rebuilding.
CI runs all three codec gates (generator check, independent checker and isolated
suite) with `-I -S -B`; these exact oracle pins do not narrow production Python >=3.12.
Facts-5 remains existing uncommitted work, not a committed baseline: actual HEAD
is `523cd7b`. See the [current finite batch contract](docs/python-analysis.md#ruff-single-byte-codec-batch-frontend-4--private-facts-6).

**Historical facts-4 validation:** all **75 Ruff tests**, including nine opt-in tests, passed.
All **188** positive cases matched complete facts/IDs/diagnostics and raw order;
**32** negative cases matched failure lines. The **787-case** contextual oracle
passed its asserted outcomes, including finite exclusions—not 787 parity matches.
Four strict-UTF-8 known-difference cases are asserted separately. Exhaustive
Unicode/source/HTTP-method oracles, 660 ordinary library tests (183 ignored),
18 adapter + 8 engine tests, 165 reference + 3 native opt-in tests, 192 script tests,
data/vendor/source checks and product formatting passed. The 177 explicit tests
(165 + 3 + 9) include known-difference assertions, not an all-parity claim.
After the boolean simplification, formatting, all eight type-comment tests
(including the 787-case oracle) and all-target product Clippy passed. The offline
exported-checkout consumer also passed fresh 105-package resolution and its one
independent native TypeScript public-API test, with all five Ruff crates contained,
ABI 0.1.5 and source hashes rechecked. This validates a source snapshot, not a Git
commit or these later documentation bytes. See the
[validation ledger and local closeout record](docs/python-analysis.md#current-ruff-compatibility-batch-frontend-2--private-facts-4).
The exact CPython 3.12.11/Unicode 15 generation/check and CI oracle pin does not
narrow production's trusted Python >=3.12 contract.
CPython compatibility remains Pending; G2/G3 private implementation is closed for
the admitted Python 3.12 Module-AST lane, while G4–G6 remain open despite lowering
coverage growth. Shared output/projection primitives do not
unify the collectors; Tree-sitter private policy 15 remains regression/reference
coverage. Production `python-static-8-generic-facts`, the AST helper, public API,
evidence, CLI and default are unchanged. Byte/token/depth gates and cooperative
deadlines are not hard timeout, RSS, stack or complete parser-recursion guarantees.
See the [Python parity gates](docs/python-analysis.md#native-migration-parity-foundation).
Release/history review remains separate—not a reason to add codebase-specific
rules to the engine or claim complete application understanding.
See the [Git delivery checklist](docs/releasing.md) for the reviewed source closure,
vendored dependencies, independent consumer and separate history/approval gates.
The [readiness review](docs/release-readiness.md) records hosted baseline evidence
and the remaining release/owner decisions; local acceptance is not release approval.
This is a [source-only fresh baseline](docs/lineage.md), not a continuation of
prior Git ancestry or a claim that previously distributed copies were erased.

## Reuse As An Engine

The package also exposes the `ideomancer_core` library through
`ideomancer_core::engine::v1`. Its initial public surface is deliberately small:
static discovery, verified catalog browsing, and saved-source class diagrams.
Company-specific codebase registries and framework policies belong in consuming
tools, not new special cases in this API. Internal modules remain private.

The additive [facts/claims extension](docs/adapter-contract.md) provides opaque,
snapshot-bound fact and validated-claim handles, structural factory observations,
separate saved claims, and class-model composition. It validates references and
provenance without executing adapters or approving their framework semantics.
See [adapter ownership and migration](docs/adapters.md) for retired profile behavior.

The library facade exposes no agent/model configuration, framework profile,
OpenAPI option, arbitrary command forwarding, or repository execution hooks.
Trusted extraction tools and optional SVG rendering still execute as documented;
saved-source class projection needs neither an extractor nor renderer with
`--no-render`. New CLI interpretation is separate from the versioned library seam;
legacy workflow utilities remain separately authorized compatibility operations.

See the [engine API contract](docs/engine-api.md) and
[serialization schema](docs/engine-api.schema.json). This library API is currently
local development work; do not assume an older published Git revision contains
it. Consumers can start with an explicit local path, then pin the full actual Git
revision of an approved upstream checkout or internal mirror once available.
Personal/company Git-based distribution is the approved delivery model; no
crates.io/registry publication is required (`publish = false`). The five local
Ruff source crates, notices and maintained patches travel in `vendor/ruff`
with that checkout: no external fork, submodule or published Ruff version is needed.
Historical F2 schema-3 provenance passed: **89 vendor files / 67 Rust sources / 2,219,373 bytes**
(65 upstream + two authored; 14 modified / 51 unchanged upstream),
with a third nine-file patch layered after the old policy patch. The old two
patches and 65-source pristine map remain unchanged; **264 source paths** were
verified at F2. Vendor bytes remain unchanged for F3b; integrity checks passed
with 267 source paths. Fresh consumer and guarded cleanup passed. See the
[F3b ledger](docs/python-analysis.md#f3b-prepared-byte-source-and-existing-decoder-reuse).
F2's historical snapshot, hashes and receipt limits are in the F2 ledger; they
do not validate F3a. The snapshot does not attest these final
receipt prose bytes. **Historical F1 schema-2 provenance** covered **87 vendor files / 66 Rust sources /
1,972,891 bytes**: eight modified upstream, 57 unchanged and one authored MIT byte
facade, separately hashed rather than labeled pristine upstream. The 65-source
upstream pristine map and AST-only policy patch are unchanged. The source inventory
was **261 paths** (+5 from F0's 256); F1 source and vendor checks passed.
The closure includes
codec data, scripts, manifest, provenance and notices alongside the existing
Unicode data/provenance and notices. F1 adds the lexer experiment patch without
changing manifests/dependencies or notice terms; retain root MIT, Ruff, codec and
Unicode license closures together.
Ideomancer is available under the
[MIT License](LICENSE); copies and substantial portions must retain its notices.
The scoped [native-parser third-party notices](docs/third-party-notices.md) are
included in the reviewed source closure together with [Ruff's upstream license](vendor/ruff/LICENSE)
and vendored notices. Binary distribution still needs an actual target/feature-specific
dependency and notice review; these scoped collections are not a legal audit.

## API / Interfaces

```text
extract SOURCE [--out BASE] [--lang python|javascript-typescript]
        [--python-backend helper|native] [--python PROGRAM] [--json]
interpret SAVED_INPUT [--out RUN] [--agent PROGRAM] [--model MODEL]
        [--timeout-seconds 1..600] [--max-batches 1..256] [--plan] [--retry]
explore INPUT [--no-open] [--port UINT] [--source-root PATH | --no-source]
explore INPUT --export
explore SAVEDDIR --list [--kind api|workflow|class] [--query TEXT] [--path PREFIX]
explore SAVEDDIR --kind class|api [--no-render]
explore SAVEDDIR --entry ID --view services|network [--no-render]
        [--context-hops 0..5] [--context-facts 1..2000] [--openapi FILE]
```

Extraction's `--out BASE` is a container, default `.ideomancer/extractions` relative
to invocation cwd. Interpretation's `--out RUN` is an **exact run path**, default
`.ideomancer/interpretations/current`; its parent must exist outside input/source.
Flags override `IDEOMANCER_PYTHON`/`IDEOMANCER_AGENT`/`IDEOMANCER_MODEL` where
applicable. Defaults are `python3.12`, `djinn` and `openai/gpt-6.1-sol`.
`--language` aliases `--lang`; `js`, `javascript`, `ts`, `typescript` select JS/TS.
No target configuration is executed to infer a language.

Saved catalog listing defaults to 20 items, limit 1–100, offset zero. Text query is
literal/case-insensitive; source-path prefix is case-sensitive/root-relative, not
an HTTP path or traversal. Filters do not change extraction scope. Static API/class
pages default to 12/max 30; unfiltered class requests without explicit paging
draw all saved catalog classes. Entry selection cannot combine with filters/paging.
Use actual IDs, exact symbols or unique dot-suffixes. No-view workflow selection
is rejected, not rescanned or dispatched to an agent.

## Data Flow

1. **Extract:** capture selected source and save static facts/candidates, receipts,
   a baseline `views/view-model/model.json` and separate new receipt. Unchanged
   `views/explorer/bundle.json`/receipt remain independent v1 structural artifacts.
   Source scope prefers `src` if present, otherwise root; scripts/tests/migrations,
   environments/caches/generated outputs are excluded. No include/exclude flags.
2. **Optionally interpret:** verify frozen saved catalog, uninterpreted new portable
   document or legacy workflow evidence, including verified incomplete input on
   fresh V2 runs. Send bounded local packets through a trusted `agent-execution.v1`
   executable. Validate full baseline SHA and batch-local delivered IDs/citations;
   save per-response `ideomancer.interpretation.v1` drafts and the aggregate
   `ideomancer.interpretation-batches.v1` checkpoint with composed `RUN/view-model.json`
   after some success. No live extraction or application execution occurs.
   The initial layer cannot add runtime classes, graph membership or relationships.
3. **Explore:** verify saved data and open/export a producer-owned
   `ideomancer.view-model.v1` document. Producer labels, endpoint groups, lexical
   tree, member/handler/call links and relationship classification are explicit;
   the UI does not guess missing meaning. Lexical containment, source evidence
   and interpretation basis remain separate. Optional draft badge/uncertainties
   do not turn naming into architecture inference.

`explore --export` emits an `ideomancer.view-export.v1` JSON report with
`catalogDirectory`, `bundle`, `receipt`, `viewModel`, `viewReceipt`, snapshot,
completeness, reuse and warnings. The browser/session reads the whole view document
(32 MiB max, unchanged embedded legacy bundle 16 MiB), with strict properties and
references. Raw legacy browser JSON is rejected; use the saved-catalog adapter.
There is no runtime API-context endpoint: producer groups are in the document.
API group titles use validated enclosing-class/function identities, not UI guesses.

Static `--kind class|api` and `--entry --view services|network` project saved facts
only, optionally rendering through trusted `mmdc`. Context defaults 3 hops/600 facts
bound local proof, not agent work. Full class UML and focused pages are independent;
group titles describe source organization, not runtime architecture. API paths are
fragments; local OpenAPI/Swagger enrichment is declaration matching, not activation
or security proof. See [source view details](docs/discovery.md).

## Edge Cases

- Incomplete selected-source scans can publish diagnostic catalogs/views and exit 1;
  inspect saved diagnostics/warnings. Fresh V2 interpretation admits verified partial
  input automatically and preserves its source completeness/diagnostics.
  Coverage is not confidence, whole-program completeness or absence proof.
- Interpretation success remains **draft**, including empty overlays. Invalid,
  failed, indeterminate or interrupted work is not automatically retried. Reconcile
  remote completion/cost before explicit `--retry`. Pending batches resume without
  `--retry`; matching successful batches reuse. Plans/runs retain finite row,
  attempt and storage bounds from the [batching contract](docs/interpretation-batching.md);
  changed invocation identity needs a new exact output path. No automatic calls,
  repairs, deadline increases or exactly-once provider guarantees.
- Hashes/receipts establish consistency, not authenticity against someone who can
  rewrite and rehash both. Keep generated artifacts private/ignored and never edit
  fingerprinted files to bypass verification. Source identifiers, paths, bounded
  routes/prefixes and normalized expression shapes remain proprietary information;
  redaction is not a secret detector. Review the exact packet/provider/credentials.
- Optional source viewing is read-only/on-demand, under the same capability and
  Host/Origin guards and whole-file byte hashes; `--no-source` disables it. Portable
  documents need explicit matching source root. Raw source is sent to the private
  local tab on request, never persisted in view documents; transient display and
  `no-store` do not promise zero browser/OS retention. No watch or automatic rescan.
- Show diagram is lazy, safe-subset rendering with sanitization and exact-ID
  navigation. Old generated HTML uses a separate inert-image/CSP-hashed offline
  controller. Do not confuse those lifecycles or treat a trusted renderer as a
  sandbox. See [explorer](docs/explorer.md) and [viewer boundaries](viewer/README.md).

## Example usage

```sh
ideomancer extract examples/python-worker
ideomancer explore .ideomancer/extractions/python-worker --list --kind workflow
ideomancer explore .ideomancer/extractions/python-worker --entry run_batch --view services --no-render
ideomancer extract examples/javascript-worker --lang js
ideomancer explore .ideomancer/extractions/javascript-worker --kind class --no-render
ideomancer explore .ideomancer/extractions/javascript-worker
```

For optional naming, prepare an existing output parent outside input/source and
explicitly authorize a trusted configured agent:

```sh
ideomancer interpret .ideomancer/extractions/python-worker --out .ideomancer/interpretations/worker --agent /absolute/path/to/updated/djinn
ideomancer explore .ideomancer/interpretations/worker/view-model.json --no-source
```

See [interpretation/recovery](docs/agent-workflow.md) and public
[Python](examples/python-worker/README.md) / [JS/TS](examples/javascript-worker/README.md)
fixtures. These examples assert no new validation; main owns integration gates.

## Install

Install with a Rust toolchain and a native C compiler for the pinned Tree-sitter
runtime/grammars. The declared minimum Rust version is **1.89**; full supported
toolchain/platform validation remains a release gate:

```sh
RUSTUP_AUTO_INSTALL=0 cargo install --path . --locked --jobs 2
```

Static SVG views and standalone `render` need trusted external Mermaid CLI
(`mmdc`). Use `explore SAVEDDIR --kind class --no-render` for static Mermaid,
legend and HTML without generating SVG. Optional renderer setup is separate:

```sh
npm install -g @mermaid-js/mermaid-cli
```

Source extraction currently supports Unix (Linux/macOS). Default Python extraction
requires trusted Python >=3.12 (`python3.12`); native is an explicit experimental
opt-in without Python. Other operating systems fail
explicitly rather than use an unsafe filesystem fallback.
JS/TS inspection also requires Unix, but uses compiled-in Tree-sitter and requires
neither Node nor Python. Parse/traversal limits are cooperative, not a hard memory
sandbox. Default replacement/exact CPython compatibility remains pending, and Rust
source analysis is not implemented.
Optional SVG rendering still needs external `mmdc` and its Node/Chromium toolchain.
Extraction and saved exploration stay local. Only explicit `interpret` opts into
provider transfer through the trusted configured adapter. The standalone manifest
pipeline needs neither Python nor an agent. Browser viewing separately requires
trusted Node 24+ and the checkout's existing viewer dependencies.

## Pipeline

```sh
ideomancer init --name "My Project" --id my-project --out my-project.yaml
ideomancer validate my-project.yaml
ideomancer emit my-project.yaml --out my-project.mmd
ideomancer render my-project.yaml --out my-project.svg
```

### Initialize

```text
ideomancer init --name NAME [--id ID] [--out PATH] [--format yaml|json]
```

Creates a schema `0.1.0` starter graph with one node, `app`, labeled with the
project name. Without `--out`, YAML goes to stdout by default. With `--out`,
format is inferred from `.json` versus `.yaml`/`.yml`; explicit `--format`
overrides inference. The parent directory must already exist. Output creation
atomically refuses an existing file rather than overwriting it.
If omitted, `--id` is derived from the name as lowercase alphanumeric words
joined by hyphens (including Unicode letters). Names without letters or digits
need an explicit `--id`. Use `--format` for output paths with other extensions.

### Validate

```sh
ideomancer validate examples/ideomancer.idman.yaml
ideomancer validate examples/manifest.json --json
ideomancer validate --json < examples/project.idman.yaml
```

Syntax: `validate [INPUT] [--json]`. Input defaults to `-` (stdin).
Success produces a text confirmation or JSON
`{"valid":true,"errors":[]}`. Invalid manifests produce diagnostics or JSON
`{"valid":false,"errors":["..."]}` and exit 1. I/O errors go to stderr and
exit 1; command-line usage errors from clap exit 2. Successful commands exit 0.

### Emit And Render

```sh
ideomancer emit examples/project.idman.yaml
ideomancer emit examples/manifest.json --format mermaid --out project.mmd
ideomancer emit - < examples/project.idman.yaml
ideomancer render examples/project.idman.yaml --out project.svg
ideomancer render examples/project.idman.yaml --out project.png --mmdc /path/to/mmdc
```

Both commands parse and validate before generating output. `emit INPUT`
defaults to Mermaid on stdout; `--out PATH` overwrites an existing output file.
`render INPUT --out PATH` accepts only `.svg`, `.png`, or `.pdf` output paths.
It invokes `mmdc` from `PATH` unless `--mmdc PATH` overrides it. Temporary
Mermaid input is managed with RAII and cleaned up on success or failure.

## Legacy Workflow Utilities

`status RUN` verifies legacy workflow state/artifact fingerprints without a live
scan. `accept RUN --proposal-sha256 HASH` retains its separate exact-proposal
acceptance/freshness rules; it does not accept new naming manifests. `skill` and
`skill --focus` print legacy architecture instructions, not the current naming
request instructions. Preserve old artifacts and reconcile uncertain attempts;
do not edit receipts or silently discard remote work. To use saved legacy evidence
in the new workflow, pass its directory as `interpret SAVED_INPUT` and select a
separate exact `--out`. This adapts evidence, not old proposal authority.

## Graph Model

```yaml
schemaVersion: 0.1.0
id: my-project
name: My Project
nodes:
  - id: app
    label: Application
    kind: service
  - id: database
    label: PostgreSQL
    kind: storage
edges:
  - from: app
    to: database
    label: reads and writes
```

- `schemaVersion` must be exactly the string `0.1.0`.
- Graph `id` and `name` must contain non-whitespace text.
- At least one node is required. Node IDs must match `^[A-Za-z_][A-Za-z0-9_]*$`.
- Node `label` and `kind` are optional strings or null. A supplied non-null
  `kind` must contain non-whitespace text; it is descriptive only, not a style
  or behavior selector. Missing/null node labels fall back to the node ID.
- Edges are optional (default `[]`), with required string `from` and `to`
  references and an optional string-or-null `label`.
- Unknown fields are rejected at every object level. Node IDs must be unique
  and edge endpoints must reference existing nodes.

`examples/manifest.schema.json` is a JSON Schema draft 2020-12 for editor and
external tooling use, including YAML tools that support JSON Schema. Its
`default` values are annotations, not inserted data; `nodes` is required and
nonempty. Duplicate IDs and reference integrity are checked by the Rust
semantic validator, not JSON Schema.

Mermaid generation preserves node and edge input order, prefixes generated
identifiers with `n_` to avoid reserved tokens, and escapes labels. The YAML
pipeline example is `examples/ideomancer.idman.yaml`; `examples/manifest.json`
models a web service. `examples/project.idman.yaml` is a compact component map.

## Development

Follow the [resource-bounded development workflow](docs/development-workflow.md).
Repository-local coding skills are routed by `AGENTS.md`; they are separate from
the application's bundled interpretation prompts. Use focused tests while editing,
then validate the feature and run `make cache-clean` before handoff. After retention
review, the guarded command removes only the local Cargo cache; retained outputs
belong outside it, and known study files block cleanup.

```sh
RUSTUP_AUTO_INSTALL=0 cargo test --locked --offline --jobs 2 --lib analysis::python_native -- --test-threads=2
RUSTUP_AUTO_INSTALL=0 cargo fmt --package ideomancer --check
RUSTUP_AUTO_INSTALL=0 cargo clippy --locked --offline --all-targets --jobs 2 -- -D warnings
# Broader regression gate when warranted, not after every edit:
RUSTUP_AUTO_INSTALL=0 cargo test --locked --offline --jobs 2 -- --test-threads=2
# Last build-related step after validation and retention review:
make cache-clean
```

Development/test profiles retain line tables but omit full debug data and
incremental caches. Builds may be slower; the cache is deliberately disposable.
The next feature rebuilds. Never store acceptance evidence in `target/`.

The core tests use synthetic sources and agent/renderer stubs, need no provider
credentials or `mmdc`, and need no Node/browser installation. Workflow tests use
trusted Python 3.12 and skip Python-dependent cases when it is unavailable.
`IDEOMANCER_TEST_PYTHON` selects the trusted oracle executable. Unicode-data
generation/checking requires exact CPython 3.12.11 / Unicode 15.0.0; see the
[current Python batch](docs/python-analysis.md#current-ruff-compatibility-batch-frontend-2--private-facts-4).
JS/TS extraction tests use the compiled-in pinned grammars, not an external
Node/compiler installation. CI defines Linux/macOS jobs for Rust 1.89.0 and current
stable, with pinned action revisions, Python, Rustfmt, Clippy, tests, reviewed
Git-source inventory/vendor verification, a fresh independent checkout consumer,
and the release build; it installs no Node/TypeScript prerequisite. Workflow
configuration is not evidence of a successful hosted run; current hosted results
remain unknown. Never use `cargo fmt --all`: it recursively formats vendored path
dependencies whose upstream source must stay pristine except for the reviewed patch.
Optional member
rendering validation requires existing `mmdc` and Chromium, with no downloads:

```sh
cargo test js_focus::tests::real_mermaid_accepts_javascript_members -- --ignored
```

JS/TS pages reuse the existing offline browser regression below.
An optional offline browser regression uses an existing absolute Puppeteer module
and its already-installed Chromium; it downloads nothing:

```sh
IDEOMANCER_PUPPETEER_MODULE=/absolute/existing/puppeteer cargo test offline_chromium_regression -- --ignored
```

The optional grouped-UML browser regression also requires trusted Python >=3.12
(selectable with `IDEOMANCER_TEST_PYTHON`), external Node, and an already-installed
Puppeteer/Chromium setup; nothing is downloaded:

```sh
IDEOMANCER_TEST_NODE=/absolute/trusted/node IDEOMANCER_PUPPETEER_MODULE=/absolute/installed/puppeteer cargo test --test class_uml -- --ignored --nocapture
```

`tests/viewer_browser.cjs` also supports smoke checks of generated diagram pages
(not the script-free navigation index):

```sh
IDEOMANCER_PUPPETEER_MODULE=/absolute/existing/puppeteer node tests/viewer_browser.cjs --smoke /path/to/generated/index.html
```

With `mmdc` and its browser runtime installed, optionally run the standalone SVG
escaping smoke test and the draft SVG test (synthetic source/fake agent, real `mmdc`):

```sh
cargo test --locked --test cli -- --ignored
cargo test --locked --test analyze -- --ignored
```

Optional ignored bridge tests use the actual Ideomancer and prebuilt Djinn binaries
against a loopback fake provider, with synthetic credentials and no external calls.
Historically they covered the lower-level combined workflow, stored OAuth/Codex SSE,
and focused analysis, including draft generation without automatic acceptance.
The focused fixture checks that request input equals the saved packet and
instructions equal the exact `skill --focus` output, and that cached reuse makes
no extra provider call. These are offline protocol checks, not automatic live
provider loops or live-model quality evidence:

```sh
IDEOMANCER_DJINN_BIN=/absolute/path/to/built/djinn cargo test --locked --test djinn_bridge -- --ignored
```

They require trusted Python >=3.12 and do not build Djinn or exercise a live model.
An additional optional presentation-builder smoke test checks both arrow styles
with real `mmdc` and its browser runtime:

```sh
cargo test --locked --lib render::presentation::tests::local_mmdc_accepts_both_arrow_styles -- --ignored
```

CI pins CPython 3.12.11 in each Rust/platform lane for the Unicode-15 oracle and
data check; production still supports trusted Python >=3.12. Tests do not exercise
production provider credentials. See the [release checks](docs/releasing.md) for local checkout
and independent-consumer commands and their limits.

`make` (or `make build`) performs a locked release build and copies only the
executable into `bin/`; it does not install it. `make install` explicitly builds
and installs. `make test` runs locked tests, and `make check` checks formatting
and runs clippy with warnings denied; concurrency defaults to two. `make cache-status`
preflights the local cache, and `make cache-clean` safely cleans only that fixed
cache after feature validation. `make clean` cleans Cargo build artifacts
and removes only `bin/ideomancer`, leaving other local binaries alone.
`APP_NAME`, `BIN_DIR`, `INSTALL_DIR` (default `$HOME/.local/bin`), `TARGET_DIR`,
and `CARGO` can be overridden, for example:

```sh
make install INSTALL_DIR="$HOME/.local/bin" BIN_DIR="./local bin"
```

## Migration And Scope

The Go implementation and module files are not part of this baseline; older code
belongs to prior lineages, not this repository's ancestry. Legacy resource/operation manifests (`schemaVersion: 0.2.0`)
and the old graph DSL are not supported or automatically migrated. Rewrite
those inputs as explicit nodes and edges using the current examples. This is
not GUI or event-bus feature parity with the old implementation.

A hosted exploration service, watch mode, an event bus and general auto-layout
controls remain deferred. The local Svelte session is interactive saved-data
navigation, not live analysis; generated offline HTML separately provides image pan/zoom.

## Direction

The core is understanding existing applications in chunks: local discovery,
filtered catalogs, source-grounded API/class/callable diagrams, and explicitly selected
optional draft naming/descriptive interpretation of frozen saved data. This is not automatic reproduction of a curated
architecture diagram or proof of runtime behavior. Framework-aware resolution
remains bounded: Python framework scope is FastAPI-only, while the JS/TS slice
supports offline syntax-based navigation with selected relative named-function
calls and named-class UML relations. Consumer adapters can add explicitly attributed,
validated class relationships; retired operation/query profiles are not replaced
by those claims. General module resolution, runtime/DI, JS network proof,
and broader semantic architecture inference remain deferred; Rust analysis remains future work.
Private application studies belong in ignored `.ideomancer/` directories rather
than distributable examples.

## Related files

- `src/render/class_uml.rs`, `tests/class_uml.rs`, `tests/class_uml_browser.cjs`:
  grouped UML, independent full/focus bundles, and optional browser checks.
- [Discovery](docs/discovery.md): callable/endpoint API / Interfaces, Data Flow, Edge Cases,
  and Example usage for local catalog views.
- [Python analysis](docs/python-analysis.md): extraction, signature-backed candidates, and limits.
- [JavaScript/TypeScript analysis](docs/javascript-typescript-analysis.md): trusted tools,
  fixed scope, language evidence, MVP acceptance matrix, and deferred capabilities.
- [JavaScript worker](examples/javascript-worker/README.md): public worker and module-helper fixtures.
- `src/javascript.rs`, `src/javascript_native.rs`, `src/javascript_native/optional.rs`, `src/js_focus.rs`, `src/js_modules.rs`:
   trusted syntax extraction, atomic lexical/module proofs, and selected-source resolution.
- [Agent workflow](docs/agent-workflow.md): frozen-input naming, exact-packet validation and recovery.
- [Pipeline contract](docs/pipeline-contract.md), `src/view_model/`, `src/interpretation/`:
  producer-owned view documents and bounded draft overlays; unchanged Rust v1 API is separate.
- [Python worker](examples/python-worker/README.md), `examples/python-worker/worker.py`:
  non-web source-only example with no third-party dependencies.
- `tests/callable_views.rs`: offline callable selection, contract isolation, and bounds.
- `src/cli.rs`, `src/discovery.rs`, `src/router_context.rs`, `src/openapi.rs`, `src/render/endpoint.rs`:
  CLI and local source/contract projections.
- `tests/converter_matching.rs`: offline CLI converter matching and guard regressions.
- `src/analyze.rs`, `src/presentation.rs`, `src/workflow.rs`: shared storage/execution
  and separate legacy analysis/acceptance lifecycle.
- `src/render/viewer.{rs,js,css}`, `tests/viewer_browser.cjs`: shared offline viewer and browser checks.

## License

Ideomancer's CLI and reusable engine are licensed under the [MIT License](LICENSE).
Third-party dependencies retain their respective licenses.
