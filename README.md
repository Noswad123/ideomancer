# Ideomancer

## Overview

Ideomancer is a Rust engine and CLI for developers who want to understand existing software
through readable, source-grounded diagrams in manageable chunks. Discover a Python or JavaScript/TypeScript
application locally, browse API/class/workflow candidates, draw a small source
view, then select one workflow for focused agent interpretation when useful.

This is progressive exploration through explicit commands, not a background job
stream or an all-view generator. Public callables are workflow **candidates**, not
automatically discovered complete business workflows or a whole-program graph.
Python framework-aware work is FastAPI-only; basic Python callable discovery and
views remain supported. Django and Flask support is not promised. The JS/TS slice provides
**offline source navigation**: API/class/callable views, syntax-proven same-file
calls, bounded selected relative named-function call candidates, and named-class UML
relations from saved evidence.
It is not runtime, DI, network, or JS/TS agent analysis, complete framework coverage,
or completion of a whole application. Organizational interpretation belongs to
consumer adapters; public framework/vendor support is separated into adapters,
not hidden company profiles in Core.
Standard FastAPI and generic Python analysis remain supported; custom router
registration, pluralization, and factory conventions are no longer interpreted
by the engine. See [adapter ownership and migration](docs/adapters.md).

## Getting Started: Local Explorer

From this trusted checkout, open an existing saved catalog with one command:

```sh
npm --prefix viewer run explore -- .ideomancer/catalogs/PROJECT
```

One-time setup requires Node **24+** and
`npm --prefix viewer ci --ignore-scripts --registry=https://registry.npmjs.org`
(this replaces `viewer/node_modules`; do not rerun over user-owned work).
The launcher builds this checkout with existing offline Rust dependencies, exports
the saved catalog and opens a private loopback browser session. No manual export,
file picker or separate UI startup is needed. Keep it running; **Ctrl-C** closes
the session. Browse classes, callables, API handlers and modules; **Show diagram**
loads the renderer only on demand, without `mmdc`, a rescan or an agent.
See the [explorer guide](docs/explorer.md) for options, privacy, partial snapshots
and advanced standalone JSON import. The session is a saved snapshot, not a live watch.
Existing [discovery and source views](docs/discovery.md) remain available.

## Native Python: Practical Opt-in

Use the experimental embedded Ruff backend without a Python executable:

```sh
ideomancer discover /path/to/app --python-backend native
ideomancer inspect /path/to/app --out /existing/parent/run --python-backend native
ideomancer analyze /path/to/app --extract-only --python-backend native --focus app.serve --no-render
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
source-only class rendering needs neither. The legacy executable retains its
existing, separately authorized agent workflow commands.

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

## Explore In Waves

### 1. Discover Locally

```sh
ideomancer discover /path/to/app
```

Python AST inspection imports or executes no application code and contacts no
agent. It saves the current catalog/evidence snapshot under `.ideomancer/catalogs/APP`
relative to the invocation directory and shows the first 20 candidates. Use the
reported catalog directory as `SAVEDDIR` below. Default source scope selects
`.py` files under `src` when present, otherwise the root, and excludes names including `scripts`,
`shadow`, `tests`, and `migrations`.

For JavaScript/TypeScript, explicitly select the native Tree-sitter backend:

```sh
ideomancer discover /path/to/app --lang js
```

`--language` aliases `--lang`; `js`, `javascript`, `ts`, and `typescript` select
the same backend. Discovery needs no Node runtime or TypeScript compiler. Hidden
obsolete `--node` / `--typescript` flags and `IDEOMANCER_NODE` /
`IDEOMANCER_TYPESCRIPT` settings cause actionable errors for JS/TS discovery;
remove the flags and unset the variables rather than expecting silent fallback.
There is no target `node_modules`, tsconfig/plugin/script loading, module execution,
or type checker/project resolver. Tree-sitter **0.25.10**, JavaScript grammar
**0.25.0**, and TypeScript/TSX grammar **0.23.2** are exactly pinned, compiled native
C with Rust bindings. The language ABI bridge is directly pinned to **0.1.5** to
preserve Rust 1.89-compatible downstream resolutions, not just the local lockfile.
See [JS/TS analysis](docs/javascript-typescript-analysis.md)
for fixed scope, trust boundaries, evidence metadata, and limits.

### 2. Browse A Subset

```sh
ideomancer catalog SAVEDDIR --kind workflow --query submit --limit 20
ideomancer catalog SAVEDDIR --kind api --path src/app --offset 20
ideomancer catalog SAVEDDIR --kind class --json
```

Browsing never rescans source or calls an agent. `--kind api|workflow|class`,
literal case-insensitive text `--query`, root-relative prefix `--path`, and
`--limit 1..100` / `--offset` select a page. Human-readable Markdown is the
default; `--json` exposes page metadata. Inspect warnings and saved evidence
diagnostics: an incomplete scan can still save a catalog but exits 1. A partial
or empty page is not proof that all workflows have been discovered.

### 3. Draw A Source Chunk

```sh
ideomancer diagram SAVEDDIR --kind class --no-render
ideomancer diagram SAVEDDIR --kind class --query Order --limit 12 --no-render
ideomancer diagram SAVEDDIR --kind api --path src/app --limit 12
```

Start with grouped UML at `SAVEDDIR/views/class/index.html`. With no entry, query,
path, or explicit limit/offset, `--kind class` draws **all saved catalog classes**
as actual Mermaid `classDiagram` groups. Every selected class has exactly one home
group, with at most 12 home classes per diagram. Packing considers up to 24 boundary
and 8 context nodes; titles use source folder and stable class ranges, not inferred
runtime architecture. Class boxes show up to 12 methods / 8 fields; full observed
members and modeled relationships remain in secondary details and JSON metadata.
All catalog classes does **not** mean all repository classes: scope and exclusions
(including scripts) are unchanged.

Focus with `--entry CLASS_ID`, `--query`, `--path`, or explicit paging. Even
`--limit 12` or `--offset 0` selects `views/class-focus` (default 12 entries,
maximum 30). Focus is independent: it neither generates a full class bundle nor
an inventory. Without a full bundle, it offers a plain-text command to generate
one, not a dead backlink. Catalog browsing/paging is unchanged. See
[class UML interfaces](docs/discovery.md#class-uml).

Hollow-triangle generalizations point to declared bases; dashed dependencies label
source observations: **stores argument**, **uses factory binding**, or **creates**.
They do not imply DI, composition, or provider identity. Static-4/5 JS/TS evidence
can resolve guarded direct same-file local-class inheritance; static-5 also resolves
explicit relative ESM/CommonJS named-class imports for aliased `extends` and `new`,
including method-local creation. Targets are actual top-level named class declarations,
not filename guesses. A factory-parameter
base stays a scoped unresolved boundary, never a filename-matched provider.
Type annotations are not implementations; JSDoc is not interpreted. Anonymous
classes may use filename aliases explicitly labeled as not declared class names.

Storage-only arguments appear as fields and constructor parameters rather than
invented dependency boxes, unless a class/nonprimitive named declared type or
explicit receiver/creation/factory-binding use supports a dependency candidate.
This projection makes no data/service identity claim. Direct constructor `this.field`
assignments include conditional and literal-RHS observations, not values or definite
initialization. Static/instance slots remain separate. Represented callable signatures
show rest/optional/default-presence flags, generics and canonical declared types;
literal types/default values remain redacted. See [class semantics](docs/javascript-typescript-analysis.md#grouped-class-uml).

These native Mermaid class and API-to-handler flowchart views use only
the saved snapshot: no extraction Node/compiler/Python, rescan, agent, model, or
authentication, and no target-source reads. SVG rendering separately uses trusted
`mmdc` and its toolchain. API pages and focused class pages default to 12 entries,
at most 30, with `--query`, `--path`, and `--offset` for more chunks.
`--no-render` needs no `mmdc`; otherwise it adds SVG. A fresh source-only page is
explicitly labelled and links to Mermaid source and details, without a missing-image
viewer. An unchanged validated rendered bundle may still be reused by `--no-render`;
it does not invoke the renderer or discard existing images. Open the reported `viewer`
alongside its legend. Source views are static candidates, not architecture proposals,
and have no acceptance state. API paths remain fragments, not actual full URLs.
Python native endpoint network/services views can derive cited router-prefix context from
bounded source conventions; outer mounts and runtime activation remain UNKNOWN.
JS/TS API enrichment matches literal method/path fragments only: no FastAPI prefix
or converter projection, SDK inference, or proven JS network edges.

For one callable's local service or network candidates:

```sh
ideomancer diagram SAVEDDIR --entry WORKFLOW_ID --view services --no-render
ideomancer diagram SAVEDDIR --kind workflow --entry run_batch --view network --no-render
```

Explicit `--view services|network` uses saved source calls for one function, async
function, method, CLI command, or job candidate. It needs no HTTP endpoint,
OpenAPI document, Python interpreter, rescan, application execution, model, or agent.
`--no-render` avoids `mmdc`; rendering SVG is the only step that needs it.
Use `--kind workflow --entry SYMBOL` when an API entry duplicates the symbol;
IDs remain exact. Classes and kind/ID mismatches are rejected for explicit views.
`--extract-only` is invalid with `--view` (use `--no-render` instead).

Callable views never inspect conventional root OpenAPI/Swagger documents, so
malformed or multiple documents cannot break them. Explicit `--openapi` is API-only
and is rejected for a workflow entry before contract-file access. Even a workflow
item with role `http_handler` stays in callable mode; select its API ID for enrichment.
The callable legend uses `ideomancer.callable-view.v1`, report code
`STATIC_CALLABLE_CANDIDATES`, `contract: null`, and `not-applicable` statuses for
`contractMatch` and `routerContext`, with no fabricated HTTP inbound node.
CLI/job metadata remains cited within the shared fact/byte budgets and bounded
breadth-first expansion (20 callables, 40 calls, 20 network groups).

JS/TS module navigation accepts direct ESM named imports/aliases to stable named
functions or local export aliases, and top-level CommonJS `const` destructured
requires to named functions in a single plain `module.exports` object. A
factory-export importer can call an imported helper, but the factory is not a
module target. Type-only bindings are not runtime targets. Module links use
`js_module_call_candidate` and `resolutionPolicy: selected-relative-functions-1`;
same-file links remain `js_local_call_candidate`.

Resolution uses selected saved files only: exact explicit `.js`/`.jsx`/`.ts`/`.tsx`
extensions or one unambiguous extension expansion. No index/package/config alias,
extension remap, interop, default/namespace target, or re-export resolution occurs.
Dependency summaries suppress cycles; missing/invalid summaries disable module
promotion. Atomic proof and receipt-bound negative assertions must fit the focus
budgets; unresolved or omitted links are not absence proofs. No target code,
module, or configuration loading is involved. Current extraction is
`javascript-typescript-tree-sitter-1` within unchanged `ideomancer.evidence.v2`;
legacy static-1 through static-6 remain accepted for generic browsing, not silently
upgraded to new fact capabilities. Rediscovery changes identity and invalidates old
snapshot-bound claims. Static-2 and newer support
module links, and
static-1 remains same-file only. Older static-1/2/3 class
snapshots still show members and declared-base boundaries without new relation facts;
static-4/5/6 promote class relations; static-5/6 resolve named-class modules.
Static-5/6 helper summaries use `selected-relative-classes-1`; older static-2/3/4 use
`selected-relative-functions-1`. The function-call resolver remains separate and
function-only. CommonJS class export/import initialization order is checked against
export capture and the independent reference start; ESM uses hoisted live-binding
candidates with conservative cycle suppression. Reached class proof retains guards,
summaries and source/target closures, and records its dependency on the whole verified
selected snapshot. Saved views require
no extractor. See the [MVP acceptance matrix and deferred capabilities](docs/javascript-typescript-analysis.md#bounded-mvp-acceptance-matrix).

Try the standard-library-only [Python worker example](examples/python-worker/README.md):

```sh
ideomancer discover examples/python-worker
ideomancer diagram .ideomancer/catalogs/python-worker --kind workflow --entry run_batch --view services --no-render
ideomancer diagram .ideomancer/catalogs/python-worker --kind workflow --entry run_batch --view network --no-render
```

For public JS/TS worker and module-helper fixtures, see
[JavaScript worker](examples/javascript-worker/README.md). No extraction runtime setup is needed:

```sh
ideomancer discover examples/javascript-worker --lang js
ideomancer diagram .ideomancer/catalogs/javascript-worker --kind workflow --entry prepareBatch --view services --no-render
```

The module example pairs `batch.ts` with `normalize.ts` (exporting `normalize`,
which calls a same-file helper), and factory importer `routes.js` with
`cjs-helper.js` (exporting `helper`, which also calls a same-file helper).

### Generic JS source views

JS services views use saved syntax-backed callable and module candidates. Generic
factory facts describe exported functions, parameters, direct returns, and class
identity, not provider discovery, request injection, or query semantics. Framework
interpretation belongs to consumer adapters under the
[adapter contract](docs/adapter-contract.md); the class extension does not replace
retired operation/query views. The legacy `--js-profile` option is removed and
returns an actionable error rather than selecting a profile or silently falling back.

Optional class relations, constructor fields (`js_constructor_field`), and callable
signatures (`js_callable_signature`) share a 4 MiB / 12000-fact class budget;
none requires source execution.

Default JS services views also use friendlier labels and group repeated resolved
candidate calls into direct owner-to-target edges with source-site counts. Each
unresolved call has one implementation-unresolved node, rather than a guessed target.
This presentation change does not alter Python or network semantics.

For one API endpoint, optional contract enrichment remains unchanged:

```sh
ideomancer diagram SAVEDDIR --entry API_ID --view network --no-render
ideomancer diagram SAVEDDIR --entry API_ID --view services --openapi /path/to/export.yaml --focus-hops 3 --focus-facts 600
```

These API views require one API entry and use saved evidence, never an agent or Python
rescan. `--focus-hops 0..5` and `--focus-facts 1..2000` bound static expansion.
Optional local OpenAPI 3.0/3.1 or Swagger 2 JSON/YAML exports must be at most 4 MiB;
no fetching occurs and external references are rejected. A single conventional
root `openapi.{json,yaml,yml}` or `swagger.{json,yaml,yml}` is auto-detected; none
means source-only, while multiple files require `--openapi FILE`. Contract method,
path, security, request/response, and server declarations are displayed, not runtime
security or activation proofs. Associations are explicitly candidates, not call order.
Network views show only provenance-backed known HTTP/SDK operations; unknowns stay
explicit in the legend, not guessed network edges. Service graphs show at most
40 calls and 20 callables, with omissions and resolution limits recorded.

Endpoint legends expose `routerContext`. Only complete, budgeted source proof can
narrow contract candidates by a composed prefix/fragment suffix; contradictory
supported context reports `context-mismatch`, not a generic fallback. Unsupported
context uses existing fragment rules; insufficient proof budget stays unknown.
Eligible supported FastAPI context also compares `{name:converter}` as `{name}`
for built-in `str`, `path`, `int`, `float`, and `uuid` declarations only. Literal
and projected operation candidates are combined, preserving ambiguity; source
route fragments and composed paths are never rewritten. Unknown/custom or malformed
placeholders reject the entire candidate projection, not literal matching.
Observed or suspected `register_url_convertor` calls anywhere in saved evidence
block projection, including supported alias/re-export chains, because redacted
registration keys cannot rule out built-in overrides. Complete guard proof must
fit the existing endpoint caps. This is neither runtime routing/parameter-type
proof nor a full-path claim; hidden runtime converter changes remain UNKNOWN.
See [router context and limits](docs/discovery.md#endpoint-views).

For an app named `sample-app`, current viewers are
`.ideomancer/catalogs/sample-app/views/{api,class,class-focus,network,services}/index.html`.
Start at `.ideomancer/catalogs/sample-app/views/index.html` for links to all generated
views, source files, legends, and available SVGs. Diagram commands keep it updated.
Callable and API selections share the current `views/services` and `views/network`
paths; the index labels them “Service and call candidates” and “Network call candidates”.
This navigation index remains **script-free**; individual API/class/network/services
and workflow diagram pages share an offline pan/zoom viewer. Diagrams start at
readable 100% with scrolling, not a tiny fit-to-window default. Use `+`, `-`, Fit,
Reset 100%, or Fullscreen when available; left-drag pans, ordinary wheel and touch
use native scrolling, and Ctrl/Meta+wheel zooms at the cursor. Focus the viewport
for `+`/`-`, arrow-key pan, `F` to fit, and `0` to reset. Zoom spans 0.1%–800%;
viewport resizing preserves zoom. No custom touch pinch is promised.

SVG stays an inert `<img>`, never inline SVG, an object, or canvas. Only the
trusted embedded static controller runs, authorized by its exact SHA-256 CSP hash;
there are no unsafe-inline scripts, eval, CDNs, fetches, or viewer network calls.
Styles are inline; source/model/spec content never enters JavaScript. Legends and
source details stay outside the viewport and remain usable without SVG or JavaScript.
With JavaScript disabled, an available SVG retains original-size native scrolling;
controls stay disabled without JavaScript or a valid image. See
[viewer interfaces and fallbacks](docs/discovery.md#offline-diagram-viewer).

Each purpose has one current view; changed selections replace it. Full class UML
and class focus are independent current bundles, not archives or hash/version
folders. Class HTML presents multiple UML images first, each with independent
pan/zoom from one shared CSP-authorized static controller; a class index/details
and JSON link follow. Reports use `diagrams[]` with absolute Mermaid/SVG paths,
not a fictitious singular diagram: top-level `mermaid` and `svg` are null.
Coverage distinguishes home/catalog/selected classes and groups. Modeled relations
equal shown + omitted + represented-as-fields; projected fields report visible/hidden
subsets (for example nine retained fields, eight visible, one hidden by the cap).
All observations remain in metadata; member/relationship caps never omit home classes.
Reduced boundary clutter may change groups without changing the 12-home / 24-boundary /
8-context limits. The legend uses `modelVersion: class-uml-semantics-2`; source and
presentation v2 receipts are unchanged.

Class receipts use `source-views.v2-class-uml`; their canonical `manifestHash`
binds identity, explicit flat artifact hashes, titles, renderer, and diagram order.
This detects un-rehashed changes, not authentication. All groups stage and publish
atomically once, preserving the previous bundle on failure. Limits are 128 groups,
8 MiB combined metadata, 8 MiB per SVG / 64 MiB total SVG, and 180 seconds aggregate
render time. `--no-render` works entirely from saved evidence and never calls `mmdc`.
Valid v1 class bundles can upgrade; v2 without `manifestHash` is rejected.
`class-overview` is recognized safely as legacy only, not a new command flag or
primary view. Changed rediscovery removes stale views; older-binary downgrade is
unsupported. Do not run/import an app to generate its contract;
provide an export explicitly if available. Fully cited factory-call provenance can
retain up to four direct PEP 604 named return alternatives (`A | B`). A known SDK
operation is a dashed **declared SDK return branch candidate**, not classification
of the whole union as SDK: runtime selection, URL, verb, request occurrence, and
runtime security remain UNKNOWN. Local wrappers remain UNKNOWN; `__getattr__` is
not interpreted. This is source-backed provenance, not confirmation that any
network request occurred.

### 4. Select One Workflow

Configure an explicitly selected, updated native Djinn executable and supported
global model/auth before authorizing provider access:

```sh
export IDEOMANCER_AGENT=/absolute/path/to/updated/djinn
ideomancer diagram SAVEDDIR --entry WORKFLOW_ID --no-render
ideomancer diagram SAVEDDIR --kind workflow --entry API_ID --no-render
```

Replace the IDs with exact catalog IDs. `--entry` also accepts an exact symbol or
unique dot-suffix; `--kind` narrows ambiguous symbol lookup. Exact IDs remain exact,
allowing `--kind workflow --entry API_ID` to focus an endpoint's handler. Classes
cannot anchor workflows. Do not combine `--entry` with filters or paging.

For Python, without `--view`, this selected workflow retains the existing focused `analyze` agent path,
including the `--kind workflow --entry API_ID` override shown above.
A live extraction must match the catalog snapshot before model dispatch; stale
selection fails without a silent refocus or agent call. Rediscover to replace the
current catalog, review the new selection, and explicitly request it. Until then,
static views describe the saved snapshot. No command automatically analyzes every workflow.
JS/TS workflow analysis without `--view`, including `--extract-only`, is rejected
before Python or model dispatch. Use `--view services|network`; JS/TS agent analysis
is not supported in this MVP. The existing Python agent path is unchanged.
The default model remains `openai/gpt-6.1-sol`; flags override `IDEOMANCER_*` settings.
`--extract-only` prepares a selected workflow locally; `--no-render` alone does not
disable its agent. Review the resulting DRAFT proposal separately from static views.

See [discovery and diagram chunks](docs/discovery.md) for selection, privacy,
snapshot integrity, output fields, and cache behavior. The hidden manual `plan`
experiment is outside this core exploration workflow.

Catalogs and views still contain sensitive source structure. Extractor
`python-static-8-generic-facts` deliberately retains direct route-path literals
(empty or slash-prefixed, at most 2048 characters), recognized HTTP methods, and
router/include prefixes as route-context
identifier metadata. This is an explicit privacy boundary, not a secret filter;
payload, credential, configuration, description, and legacy-service literals remain redacted. Dynamic route
paths/methods stay unknown with diagnostics. Selected workflow packets can include
this metadata. Keep artifacts private and ignored, and review evidence before
authorizing an agent/provider.

The extractor renders call targets before arguments can exhaust the expression
budget, with no auxiliary call facts, broader literal retention, or increased caps.
Saved `python-static-6-router-context` evidence can still support literal router
associations, but converter eligibility is unknown: rediscover before requesting
converter-aware matching. The CLI and offline viewer UI are unchanged.

## Install

Install with a Rust toolchain and a native C compiler for the pinned Tree-sitter
runtime/grammars. The declared minimum Rust version is **1.89**; full supported
toolchain/platform validation remains a release gate:

```sh
RUSTUP_AUTO_INSTALL=0 cargo install --path . --locked --jobs 2
```

Rendered `diagram` views, default `analyze`, and standalone `render` need external
Mermaid CLI (`mmdc`). Use `diagram ... --no-render` or `analyze --no-render` for
Mermaid/legend/HTML output without generating SVG:

```sh
npm install -g @mermaid-js/mermaid-cli
```

Python inspection currently supports Unix (Linux/macOS) and requires a trusted
Python >=3.12 interpreter (default `python3.12`); other operating systems fail
explicitly rather than use an unsafe filesystem fallback.
JS/TS inspection also requires Unix, but uses compiled-in Tree-sitter and requires
neither Node nor Python. Parse/traversal limits are cooperative, not a hard memory
sandbox. Python still uses its trusted Python >=3.12 AST helper; Python's
production native fact-backend migration remains pending despite the private Ruff
generic fact candidate, and Rust source analysis is not implemented.
Optional SVG rendering still needs external `mmdc` and its Node/Chromium toolchain.
`discover`, `catalog`, and explicit source views are local. A workflow selected without `--view` or
explicit `analyze` opts into sending evidence through Djinn or a protocol-compatible
adapter unless `--extract-only` is supplied. `inspect` never contacts an agent or
provider; explicit `interpret` also opts into provider access. The standalone
manifest pipeline needs neither Python nor an agent.

## Advanced Analysis

Use `analyze --focus` as the direct advanced fallback when you already know the
callable, or omit focus for a broad responsibility-level proposal. Prefer the
catalog-first workflow above to choose and understand a bounded subset.

With trusted, updated Djinn and `mmdc` executables on `PATH` and supported global
model/auth configuration (including supported stored OAuth):

```sh
ideomancer analyze /path/app
```

No manual interpretation step is needed. The command automatically extracts,
invokes the agent, validates its proposal, and saves `draft.architecture.json`
plus a current presentation under `RUN/presentation/`:
`diagram.mmd`, `diagram.svg`, `legend.json`, and `index.html`. Open the reported
`draftViewer` first to review the **DRAFT** diagram alongside full labels,
rationales, citations, and uncertainties before acceptance.

To present an existing saved proposal without Python, source extraction, an agent,
model, or authentication access:

```sh
ideomancer present RUN --no-render
ideomancer present RUN --mmdc mmdc
```

`present RUN [--no-render] [--mmdc PROGRAM]` supports `proposal_ready` and `accepted`
runs, not extraction-only (`extracted`) runs. It verifies the saved proposal and
citation evidence, never calls acceptance, and never updates workflow state.
The viewer remains DRAFT even for accepted runs: it projects the saved proposal,
not the current accepted graph. `analyze` automatically selects the current
presentation version. See [presentation details](docs/agent-workflow.md#readable-presentations)
for cache integrity and recovery.

For one operation's workflow rather than a broad application-composition map:

```sh
ideomancer analyze /path/app --focus OrderService.submit
ideomancer analyze /path/app --focus OrderService.submit --focus-hops 2 --focus-facts 400 --extract-only
ideomancer skill --focus
```

`--focus SYMBOL` accepts an exact fully qualified callable symbol, a unique
dot-suffix such as `OrderService.submit`, or a callable fact ID from `evidence.json`.
Only function/async-function declarations (including methods) are anchors, not
classes, `path:line` queries, or HTTP method/path queries. `--focus-hops` accepts
0 through 5 (default 3); `--focus-facts` accepts 1 through 2000 (default 600),
including all selected context. Both limit flags require `--focus`; invalid
ranges or missing focus are usage errors (exit 2). Missing, ambiguous, or
non-callable anchors fail locally before an agent call (exit 1), including with
`--extract-only`; the inventory can still be saved with `packetError`.

Focused expansion follows bounded static candidates, not runtime dispatch, caller
discovery, complete inheritance/MRO, or framework DI. It uses the same agent,
model, timeout, rendering, retry, and explicit acceptance controls as the overview.
Supported inherited `super().__init__` forwarding and nested lexical `self`
handlers use signature facts to resolve static constructor-forwarding candidates,
not general MRO or DI. Depth 0 retains the anchor's body facts and context without expanding callees.
Review unresolved receivers, missing bodies, and depth/fact/byte boundaries rather
than treating the graph as execution order, branch coverage, or rollback proof.
`AugAssign`, `NamedExpr`, `del`, complete control-flow analysis, and registry
resolution are unsupported. Same-line ambiguous receiver writes stay unresolved,
not a fallback to the original local method.
See [focused scope](docs/python-analysis.md#focused-workflow-scope) for resolution
and packet details.

Output defaults to `.ideomancer/analyses` relative to the **invocation working
directory**, not the target app. Parents and a readable application-named current run
subdirectory are created automatically. `--out BASE` changes that container, not
the exact run directory. Keep it private and ignored in the invoking repository.
Choose a different `--out BASE` explicitly to use a separate container.

The JSON report includes `runDirectory`, `status`, `snapshotId`, `proposalSha256`,
`requiresAcceptance`, `complete`, `draftManifest`, `draftMermaid`, `draftSvg`,
`draftLegend`, `draftViewer`, `presentationVersion`, `evidencePacket`,
`coverageReport`, `coverage`, `packetError`, `focus`, and `error`.
`draftManifest` and visual paths point into `presentation/`.
`presentationVersion` is `readable-v2`, an internal receipt version, not a folder name.
The upgrade from `readable-v1` regenerates a verified older bundle in the same
`presentation/` folder without model calls or proposal/acceptance changes.
`focus` is `{"symbol":"OrderService.submit","hops":3,"maxFacts":600}` for
that focused configuration, or null for an overview.
The packet/coverage paths point to local `evidence-packet.json` and
`evidence-coverage.json`; `coverage` includes counts and warnings, not confidence.
Unavailable fields are null; `complete` describes source
extraction, not architectural correctness. A normal draft has
`status: "proposal_ready"` and `requiresAcceptance: true`. The flag is true only
for `proposal_ready` with a proposal fingerprint; it is false for `extracted`,
`failed`, `indeterminate`, and `accepted`. Use its exact run path
and proposal fingerprint when you choose to accept:

```sh
ideomancer accept RUN --proposal-sha256 HASH
```

First acceptance checks source freshness and promotes the exact reviewed proposal
to `architecture.json` and `diagram.mmd`, without another agent call. It does not
rename the draft SVG into an accepted diagram. Draft artifacts remain a DRAFT
proposal view even after acceptance.

Configure tools once in your shell, with per-invocation CLI flags taking precedence:

```sh
export IDEOMANCER_AGENT=/absolute/path/to/updated/djinn
export IDEOMANCER_PYTHON=python3.12
export IDEOMANCER_MMDC=mmdc
# Optional: export IDEOMANCER_MODEL=your-provider-model
ideomancer analyze /path/app --no-render
ideomancer analyze /path/app --extract-only
```

The corresponding flags are `--agent`, `--python`, `--mmdc`, and `--model`.
The default analysis model is `openai/gpt-6.1-sol`; `IDEOMANCER_MODEL` overrides
that default, and an explicit `--model` takes precedence over both.
Ideomancer has no file-based configuration or automatic discovery of a preferred
chat CLI; non-Djinn agents need a protocol-compatible wrapper. Djinn `execute`
reuses supported global model/auth configuration without starting a UI, browser,
login, session, tools, or workspace-config/instruction discovery. Only OpenAI
(including OAuth/Codex), Copilot, and unprefixed OpenAI models are supported, not
every interactive provider. See [Djinn setup](docs/agent-workflow.md#djinn-setup)
for precedence, refresh writes, and deadline details.
If the configured model is unsupported, select a compatible `--model` or
`IDEOMANCER_MODEL`; adding an API key is not a model-compatibility workaround.
Global OpenCode model-ID aliases are honored once after selection from merged
JSON/JSONC maps, preserving provider dispatch without importing provider options,
endpoints, or secrets. No dynamic model discovery or automatic fallback occurs.
Model failures retain route/selected-model context and sanitized identifiers/static
reasons from bounded HTTP-error JSON, never freeform provider bodies.

`--extract-only` invokes neither agent nor renderer. `--no-render` still invokes
the agent when needed and saves the draft manifest, Mermaid source, legend, and
HTML, but does not generate an SVG (a matching current-version SVG is retained). With
`--no-render`, `draftSvg` is null even if a recorded SVG exists. The HTML's diagram
points to the SVG once rendered; its full text/legend is readable without it.
Unchanged runs reuse a validated proposal and any recorded SVG without another
agent/render call. The run key includes the full evidence fingerprint, including
diagnostics and completeness, not just `snapshotId`: repairing an incomplete scan
replaces the current run even if its snapshot ID stays the same. Source, evidence,
interpreter, extractor version, packet policy, bundled skill, agent, or
requested-model key changes replace a validated completed run and reset acceptance. Renderer configuration is
not part of that key: changing `--mmdc` does not rerender a cached SVG. Fresh agent
output can vary; repeatability comes from reusing the saved proposal/artifacts.
After acceptance, a cached repeat reports `requiresAcceptance: false`, while the
draft remains visibly DRAFT.

Focus settings, the focused skill, and focused packet policy participate only for
focused runs. Different anchors or limits replace the single current analysis target,
including earlier views and accepted outputs. For `sample-app`, its viewer is
`.ideomancer/analyses/sample-app/presentation/index.html`. Internal hashes and
versions remain in receipts, not directory names. Failed, running, or indeterminate
work cannot be discarded by changing configuration: reconcile it and explicitly
retry the saved run first. There is no automatic migration of legacy hash storage;
inspect and explicitly clear old legacy artifacts before using the current layout.
Successful replacement retains no old hash folders or snapshot history.

Incomplete extraction, including source parse failures, saves an `extracted`
report with `complete: false` and blocks the agent. If extraction is complete but
no useful packet fits, the full inventory is preserved with `packetError`:
without focus, `--extract-only` succeeds, while normal analysis reports an error and exits 1
before an agent call. Agent or renderer failures
normally return the run's JSON report with `error` and exit 1; failures before a
report can be formed go to stderr. A render failure preserves the proposal and
draft sources: fix/install `mmdc` and use `present RUN`, or rerun the same analysis
without `--retry`. `present` recovers without a source scan or agent retry.
Use `--retry` only after reconciling failed or indeterminate/interrupted agent
work and deliberately authorizing another possible provider call.
Both `analyze` and `interpret` default to a 300-second controller wall timeout;
`--timeout-seconds` accepts 1 through 600. The caller's timeout now reaches updated
Djinn through request `timeoutMs`, with a small margin before the controller's
local hard kill: normally 299000 ms at 300 seconds, or 599000 ms at 600 seconds.
Djinn shares that budget between auth/model resolution and the model call; its
standalone 120-second default no longer caps these requests. Local termination
does not guarantee remote cancellation. No deadline increase or model retry is
automatic, and a timeout report has `requiresAcceptance: false`.

After reconciling a failed or indeterminate attempt, an explicit longer-budget
retry can be authorized with:

```sh
ideomancer analyze /path/app --retry --timeout-seconds 600
```

This new call may incur cost; more time does not guarantee success or reduce the
evidence/context size. Changing the timeout alone does not bypass a saved proposal
or retry uncertain work. Update both Ideomancer and the configured Djinn binary:
legacy Djinn builds reject `timeoutMs` as an unknown request field, with no fallback.
See [deadline details](docs/agent-workflow.md#djinn-setup) for budget precedence.

For an existing authentication-failed run, rebuild/update the configured Djinn
binary, ensure `PATH` or `IDEOMANCER_AGENT` points to it, and rerun the same
`analyze` command with `--retry`. Valid supported stored auth needs no extra API
key; OAuth also needs a configured Codex-compatible model. Updating source alone
does not update an already configured agent binary.
If `PATH` still selects a stale installed Djinn, explicitly select the updated
executable with `--agent` or `IDEOMANCER_AGENT`; there is no automatic executable
or provider fallback, and no global preference change is required.

On Unix, output-container creation checks every path component through anchored
directory descriptors without following symlinks. Relative paths start from the
canonical invocation cwd; only root-level macOS `/var` and `/tmp` system aliases
are specially supported. Manual initial inspection is staged in a sibling
`.ideomancer-init-*` directory and atomically renamed without replacing an existing
run. Managed current-run replacement stages a new run before exchanging directories.
A crash can leave staging behind, but it does not occupy the final run path
and is never automatically deleted on recovery. Later draft/acceptance updates
are not an all-files atomic transaction.

Draft SVG rendering has a 60-second deadline and an 8 MiB SVG limit. Unix cleanup
sends TERM to the renderer's owned process group, allows up to one second for
graceful shutdown, then escalates to KILL and reaps the renderer. This is not a
sandbox against malicious executables or detached helpers; trust `mmdc` and its
browser/network policy.

See [agent workflow](docs/agent-workflow.md) for setup, protocol, recovery, and
freshness semantics, and [Python analysis](docs/python-analysis.md) for scope and limits.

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

## Lower-Level Inspection And Recovery

Use `inspect` and `interpret` separately for advanced analysis when
debugging, recovering a run, or reviewing evidence before authorizing a provider.

Create the output parent yourself; `inspect` creates the run directory, not its
parents. Keep private runs in ignored `.ideomancer/` (check ignore rules when
working in another repository).

```sh
mkdir -p .ideomancer
ideomancer inspect /path/to/example-project --out .ideomancer/example-run --python python3.12
ideomancer status .ideomancer/example-run
ideomancer skill
```

Review `evidence.json`, diagnostics, the prepared `evidence-packet.json` and
`evidence-coverage.json`, and the static module/import projection
`modules.json` / `modules.mmd` before approving provider access and credentials.
Initial inspection (including `analyze --extract-only`) saves the packet and
coverage with hashes before any agent call, when packet preparation succeeds.
No raw source is included in the agent packet by default, but paths, symbols, and
extracted expression shapes remain sensitive proprietary evidence. Incomplete scans block
interpretation. Dynamic-discovery diagnostics alone do not make a scan incomplete.
Full evidence remains local; the extractor includes parameter-shadowing
and unsupported-assignment invalidation facts alongside assignment syntax, not
runtime type or dependency-injection proof. The `parameter`,
`signature`, `binding_invalidation`, `api_route`, and `entrypoint` kinds are support-only in
global bounded selection, never standalone anchors; direct router-context metadata
is likewise support-only. These are fact additions, not public packet-type changes or
mutations of the analyzed application. Larger no-focus inputs use
`architecture-packet.v2-relations`: a deterministic, relation-aware subset at the
unchanged 192 KiB compact-JSON limit, with bounded lexical context and explicit
coverage. Small inputs remain unchanged and also get a coverage report.
Interpretation uses the hash-verified stored packet, not a regenerated selection;
proposal references must occur in the actual sent packet, not just the inventory.
Scan completeness does not mean all graph relationships are resolved, the packet
is exhaustive, or it fits a model's token/context limit.

Legacy state and stored proposals remain readable through `status`, but current
`interpret` refuses a missing/old packet policy before dispatch and requires a new
run. First acceptance of an old-extractor proposal also requires a newly generated
and reviewed run because freshness cannot be checked under old extraction semantics.
Already accepted runs retain their original artifact-reuse behavior.

With a trusted, updated Djinn executable on `PATH` and supported global model/auth
configured:

```sh
ideomancer interpret .ideomancer/example-run --agent djinn
```

For a run created by `analyze --focus ... --extract-only`, `interpret RUN`
automatically uses its persisted focused packet and combined guidance. There is
no `--focus` flag on `interpret`; `skill --focus` prints the exact global plus
focused instructions, while `skill` prints only the global instructions.

This headless `execute` path can reuse supported stored OAuth without interactive
login. Active external OpenCode OAuth can be reused, but only Djinn-owned expired
OAuth auto-refreshes. Expired external auth requires `djinn auth login` or refresh
via its owning harness; Djinn never rotates or copies it. Native Rust headless and
interactive refresh/login writers share a lock. Before refresh dispatch, the
private Djinn store records `_djinn_openai_refresh_inflight_sha256`, a SHA-256
refresh-token hash that blocks unsafe replay after cancellation/provider error.
It is cleared after durable credential commit or a separate explicit login;
reauthenticate/reconcile, do not blindly delete markers/locks. Even failed calls
can modify the native auth store and leave an owner-only lockfile, not app/session
state. See [Djinn setup](docs/agent-workflow.md#djinn-setup) for stored Copilot
precedence, JSON/JSONC model merging in the selected XDG config root, and incremental
SSE completion without waiting for remote EOF.

This returns JSON state with `status: "proposal_ready"` and `proposalSha256`.
Review `proposal.json`, including evidence references, rationales, and uncertainties;
then substitute its exact reported hash below. Acceptance is a separate human decision.

```sh
ideomancer accept .ideomancer/example-run --proposal-sha256 HASH
ideomancer render .ideomancer/example-run/architecture.json --out .ideomancer/example-run/diagram.svg
```

Acceptance writes `architecture.json` and `diagram.mmd`; this optional separate
render produces an accepted view through the manifest pipeline. Repeating
inspection with unchanged inputs reuses the run without rewriting artifacts;
changed source/configuration requires a new manual run path. Managed `analyze`
instead replaces its valid completed current run and resets acceptance. A cached proposal for the same
agent/model makes no new model call.
Failed or uncertain calls require explicit `--retry` after reconciliation, not an
automatic retry. This is not an exactly-once provider guarantee.
Immutable `attempt-NNNN.request.json` files and result receipts preserve attempt
history; `request.json` is only a convenience copy, never adapter execution input.
Interrupted acceptance can reuse identical outputs; conflicting files are refused.

See [agent workflow](docs/agent-workflow.md) for setup, protocol, timeout, and
freshness semantics, and [Python analysis](docs/python-analysis.md) for scope and limits.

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
They cover the lower-level workflow, `analyze --no-render`, stored OAuth/Codex SSE,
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

An interactive exploration service, watch mode, an event bus, and auto-layout
controls remain deferred. Generated HTML provides local image pan/zoom, not live
analysis or an interactive exploration service.

## Direction

The core is understanding existing applications in chunks: local discovery,
filtered catalogs, source-grounded API/class/callable diagrams, and explicitly selected
agent-interpreted workflows. This is not automatic reproduction of a curated
architecture diagram or proof of runtime behavior. Framework-aware resolution
remains bounded: Python framework scope is FastAPI-only, while the JS/TS slice
supports offline syntax-based navigation with selected relative named-function
calls and named-class UML relations. Consumer adapters can add explicitly attributed,
validated class relationships; retired operation/query profiles are not replaced
by those claims. General module resolution, runtime/DI, JS network proof,
and JS/TS agent analysis remain deferred; Rust analysis remains future work.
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
- [Agent workflow](docs/agent-workflow.md): current bundles, acceptance, and recovery.
- [Python worker](examples/python-worker/README.md), `examples/python-worker/worker.py`:
  non-web source-only example with no third-party dependencies.
- `tests/callable_views.rs`: offline callable selection, contract isolation, and bounds.
- `src/cli.rs`, `src/discovery.rs`, `src/router_context.rs`, `src/openapi.rs`, `src/render/endpoint.rs`:
  CLI and local source/contract projections.
- `tests/converter_matching.rs`: offline CLI converter matching and guard regressions.
- `src/analyze.rs`, `src/presentation.rs`, `src/workflow.rs`: current analysis lifecycle.
- `src/render/viewer.{rs,js,css}`, `tests/viewer_browser.cjs`: shared offline viewer and browser checks.

## License

Ideomancer's CLI and reusable engine are licensed under the [MIT License](LICENSE).
Third-party dependencies retain their respective licenses.
