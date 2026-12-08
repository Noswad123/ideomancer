# Reviewed Ruff Source Snapshot

This Git-distributed subset is derived from Ruff tag `0.12.0`, commit
`87f0feb21a1af67195bebf94d811770393f9f447`. It is not a registry publication,
submodule, nested Git repository or independent Cargo workspace.

The schema-23 closure contains 65 selected upstream Rust source files from five unpublished
crates, plus two original Ideomancer-authored sources, for 67 selected Rust sources
in a 109-file vendor snapshot (108 inventory records plus `provenance.json`).
Fixtures, snapshots, examples, benches, test resources and the standalone
`ruff_python_parser/src/parser/tests.rs` are omitted. Mixed production/test files
remain intact. Adapted manifests disable library tests, doctests, benchmarks and
automatic targets; the upstream `#[cfg(test)] mod tests` declaration is unchanged.
The checked-in AST `src/generated.rs` is a required source input; regeneration is
not part of a build. No local crate needs a build script or external generated input.

## Maintenance And Integrity

### Practical Construction And Depth Diagnostics

Schema 23 adds `patches/practical-construction-experiment.patch`, one combined
canonical zero-context delta for `byte.rs`, `lexer.rs`, `parser/expression.rs`, `parser/mod.rs`,
`parser/statement.rs` and `token_source.rs` under `crates/ruff_python_parser/src`,
in that order. Its predecessor is the dirty completed schema-22 snapshot, NOT
schema 21 at Git HEAD. Independent anchors pin all six predecessor sizes/hashes,
outputs, artifact and the exact 48,891-byte schema-22 sidecar (SHA-256
`3794d204bbcdbb4e5449fb5c3199e910af8decbc2575782a90eb5190a0023db7`),
including its original README record. Reverse 23 FIRST, restoring ALL six paths
before any older source check or reversal, including overlapping Barry/resource/F2
`parser/mod.rs`. Reverse 22 next. All twenty-two older artifacts/maps, 65 pristine
pins, authored `previous_sha256` and historical sidecar anchors remain frozen.
Only the exact inventory cap rises from 107 to 108; other bounds are unchanged.
`lexer/byte.rs` is unchanged from schema 22.

The practical-only closed regions fork child construction accounting and join the
maximum before enclosing adoption: compound-statement fields, whole clauses and
their fields, flat boolean/comparison operands, subscript items, string/f-string
parts/elements, whole with/type-parameter items, and comprehension generators and
target/iterator/filter fields. Dictionary fields are captured before the first
key. Prospective `AdoptionScope` captures B before building the LHS/primary/head;
only moved, exclusively owned post-capture guard entries contribute credit k,
validated by entry serial provenance (including absorbed guards), owner and LIFO
scope identity. Each new wrapper is paid on the old JOINED LHS before its independent
child starts at B+k; maxima join before each further adoption. Comprehension heads
fork only through their paid helper wrapper. Real Pratt/binary/postfix chains
still grow and remain limited; these are not arbitrary construction resets.
Public opt-in policy is
`python-native-practical-controls-2`; strict private controls-5, frozen
normative JSON, default behavior and quotas (including depth 256) are unchanged. There are no cap raises,
fallbacks or Python execution in this layer.

Only `CheckpointPolicy::Live` skips a proven no-op initial Pratt helper when
there is no operator, binding power stops, or `in` is excluded. `Is`/`Not` always
retain the old helper to avoid changing lookahead-fault timing. The practical
postfix helper is skipped only when no `(`/`[`/`.` suffix is present. These paths
perform a zero-debit control poll and finish the captured LHS scope without a
helper entry that builds no AST; real wrapper charges are not skipped. This is
not an arbitrary reduction of the 512-byte entry debit. Strict/default helper
guard timing, depth 256 and existing 32 MiB caps remain unchanged.

Only `CheckpointPolicy::Live` avoids the unused 256-byte potential-diagnostic
reservation before every token. Strict/default retain that unconditional
pre-token guard and its exact timing. A closed `NumericDiagnostic` helper covers
all five numeric heap-error construction sites: Live precharges 256 BEFORE
constructing fixed literal or fixed `ParseIntError` Debug String/Box payloads,
never after receiving an allocated message. Successful tokens no longer pay an
empty diagnostic envelope; actual `push_error` diagnostic-count checking,
256-byte retention debit and fallible reserve are unchanged. Name, literal,
buffer, working-allocation accounting and all caps remain unchanged. A hidden
fixed numeric-diagnostic observation API lets root tests exercise all five sites,
including defensive conversion branches unreachable through current grammar.
This bounded guard-placement audit is not allocator/RSS or full resource proof.

The hidden opt-in `DepthFailure` observer reports the first actual depth guard
observation, parser-input byte coordinates, token kind, call site and ledger
counts before the rejected debit. These are not original-encoding or AST-origin
coordinates. Observation alone adds no source plaintext, polling or allocation;
callback work belongs to the caller. Hidden fixed-size adoption-credit and
cancellation observations expose bounded synthetic ownership/control probes
through production guard/scope/TokenSource operations so root tests can exercise
them despite disabled vendored library test targets. They do not export source
plaintext or an arbitrary ledger-reset API. Integrity checks do not establish runtime
compatibility, full resource/RSS proof, hard deadlines, G4 closure or private-target
acceptance.

### Historical Native Parser Reuse Layer

Schema 22 adds `patches/native-parser-reuse-experiment.patch`, one combined,
canonical zero-context performance delta for `byte.rs`, `lexer.rs`, `lexer/byte.rs`,
`parser/expression.rs`, `parser/statement.rs` and `token_source.rs` under
`crates/ruff_python_parser/src`, in that order. Its inputs are the exact schema-21
bytes at actual Git HEAD `e5986d33be3886a8e8447c84147f4ee09c1787d2` (`redesign ui`).
Independent anchors pin all six original sizes/hashes, outputs, patch and the
47,026-byte schema-21 sidecar. Reverse 22 FIRST and supply restored schema-21
bytes to every older direct check, mapping and reversal. All twenty-one older
artifacts/maps, 65 pristine pins and historical authored `previous_sha256` and
sidecar reconstruction anchors remain frozen. Only the inventory cap rises from
106 to 107; other integrity bounds and all source counts remain unchanged.

The byte lane avoids unnecessary lookahead and journals retained-token mutations
for owned rewind, including divergent branches and recovery re-lex. The practical
opt-in reuses at most two lookahead futures with owned lexer state, bounds live
checkpoint count/storage, and adds practical-only whole-import-alias construction
accounting. Snapshot debits follow owned names, string/f-string payloads, boxed
large-integer spelling, stacks and diagnostics, not the current token range.
Live lease observations distinguish checkpoint-owned debits from state adopted
on rewind; adopted state remains covered by cumulative allocation accounting.
Strict/default imports, checkpoint charging, quota settings and cumulative
checkpoint policy remain frozen. The separate practical profile uses 64 live
checkpoints, a 4 MiB snapshot debit cap and 2,000,000 parser-work units;
actual work/allocation charges remain cumulative. Legacy text lookahead timing is
preserved. The practical profile is outside the frozen strict G4 contract, not a
strict compatibility/resource-proof closure. These conservative representation
debits are not allocator/RSS measurements. Integrity checks are not runtime
verification, hard timeout guarantees or evidence of private-target parity.

### Nested-Star Expression Compatibility Layer

Schema 21 adds `patches/nested-star-expression-compatibility-experiment.patch`,
one zero-context hunk adding exactly four lines (including a blank) after the
`parsed_expr` match in `parse_starred_expression`. AST-only parsing rejects a
directly starred operand before constructing `ExprStarred`; default-false behavior
and all other schema-20 runtime bytes remain unchanged. Independent anchors pin
the 127,069-byte schema-20 expression predecessor, output and patch. Reverse 21
FIRST, then grouping 20, 19 and all older layers using restored expression bytes.
All twenty older patches/maps, 65 pristine pins and historical inputs stay frozen;
tests reconstruct the exact 46,503-byte schema-20 sidecar. Only the inventory cap
rises from 105 to 106. Integrity checks are not runtime compatibility verification.

### Grouping-Precedence Compatibility Layer

Schema 20 adds `patches/grouping-precedence-compatibility-experiment.patch`, a
one-path zero-context delta containing only five added lines in `expression.rs`.
The `grouping_precedence_compatibility_experiment` mapping and independent checker
anchors pin the exact schema-19 expression predecessor, output, patch and sidecar,
not Git HEAD. Reverse 20 FIRST, then 19/18/17/16 and all older layers, supplying
restored expression bytes to named-target, Barry and policy checks. All nineteen
older patches/maps, 65 pristine records and historical WORKTREE inputs stay frozen.
Only the inventory cap rises from 104 to 105; source counts and other bounds stay.

AST-only Pratt reductions clear left-operand grouping; only whole-expression
parentheses restore grouping. Default-false behavior is unchanged. Integrity is
not runtime verification or comprehensive Python compiler-semantic compatibility.

### Statement-Production Compatibility Layer

Schema 19 adds `patches/statement-production-compatibility-experiment.patch`, an
exact one-source zero-context delta for parser `statement.rs`. The
`statement_production_compatibility_experiment` mapping records `original_bytes`,
`original_sha256` and `patched_sha256`; independent checker anchors pin the exact
schema-18 inventory predecessor, output, patch and sidecar, not HEAD. Reverse 19
FIRST, then 18/17/16 and the older layers, feeding restored statement bytes into
Barry, class-field, F2 and policy reversal. All eighteen older patches/maps, 65
pristine records and historical WORKTREE inputs, especially dirty 15-18, stay frozen.
Only the inventory cap rises from 103 to 104; source counts and other bounds stay.

AST-only parsing diagnoses `else` on a try without handlers and directly nested
starred assignment targets, retaining bounded target recursion. Default-false
behavior, quotas and APIs are unchanged. Integrity is not runtime verification
or comprehensive Python compiler-semantic compatibility.

### Pattern-Production Compatibility Layer

Schema 18 adds `patches/pattern-production-compatibility-experiment.patch`, an exact
one-source zero-context delta for parser `pattern.rs`. The
`pattern_production_compatibility_experiment` group records `original_bytes`,
`original_sha256` and `patched_sha256`; independent checker anchors pin the frozen
schema-17 predecessor, reviewed output, patch and sidecar. Reverse 18 FIRST, then
17/16 and all older layers, using restored pattern bytes for F2 and policy checks.
All seventeen older patches/maps, 65 pristine records and historical WORKTREE
inputs, including dirty 15/16/17, stay frozen, not rebased to HEAD. Only the inventory
cap rises from 102 to 103; source counts and other bounds are unchanged.

AST-only parsing separates role-specific names/captures, mapping keys, class
keywords, numeric productions and grouped-star handling. The default-false old
path is preserved. Integrity is not runtime verification or comprehensive Python
compiler-semantic compatibility.

### Named-Expression Target Compatibility Layer

Schema 17 adds `patches/named-expression-target-compatibility-experiment.patch`,
an exact two-source zero-context delta for parser `expression.rs` and `options.rs`.
The `named_expression_target_compatibility_experiment` group records `original_bytes`,
`original_sha256` and `patched_sha256`; independent checker anchors pin both schema-16
inventory predecessors, reviewed outputs, patch and sidecar. Reverse 17 FIRST, then
Barry 16 and all older layers using restored bytes. All sixteen older patches/maps,
65 pristine records and historical WORKTREE receipts, including dirty indentation 15
and Barry 16, remain frozen, not inferred from HEAD. The inventory cap alone rises
from 101 to 102; source counts and all other bounds are unchanged.

AST-only parsing rejects parenthesized named-expression targets by preserving
`ParsedExpr` grouping metadata; grouping the whole named expression remains valid.
Non-Name rejection and default-false behavior are unchanged. This bounded integrity
record is not runtime verification or comprehensive compiler-semantic compatibility.

### Barry Compatibility Layer

Schema 16 adds `patches/barry-compatibility-experiment.patch`, an exact four-source
zero-context delta for parser `mod.rs`, `expression.rs`, `statement.rs` and
`options.rs`. The `barry_compatibility_experiment` group records `original_bytes`,
`original_sha256` and `patched_sha256`; the checker independently pins all four
schema-15 predecessor records, reviewed outputs, artifact and sidecar. Reverse 16
FIRST, restoring all four paths before indentation 15, resource 14 and every older
check. The dirty layer-15 artifact and mappings are preserved, not derived from HEAD.
All fifteen old patches, maps, 65 pristine records and historical WORKTREE receipts
remain frozen. Only the inventory cap changes from 100 to 101 records; other bounds
and the 67-source / 65-upstream / 14-modified / 51-unchanged / two-authored counts stay.

AST-only parsing keeps a checkpointed parser-local Barry flag, activated by a
normalized absolute `__future__` import of `barry_as_FLUFL`. Adjacent Less/Greater
tokens become `CmpOp::NotEq`; `!=` is rejected after activation. Default-false
behavior and the lexer are unchanged. This narrow experiment is not complete
compiler-semantic compatibility; integrity alone is not runtime verification.

### Indentation Compatibility Layer

Schema 15 adds `patches/indentation-compatibility-experiment.patch`, an exact
one-source zero-context delta for `crates/ruff_python_parser/src/lexer/indentation.rs`.
The `indentation_compatibility_experiment` mapping records `original_bytes`,
`original_sha256` and `patched_sha256`. Its schema-14 predecessor is independently
frozen at 5,229 bytes, SHA-256
`9af13361dbd78142f499b5fce50218277e2ecb58209c336f1ba8404a971dbb86`,
unchanged since F1. The checker reverses layer 15 and verifies that predecessor
before reversing layer 14 and the older layers. The delta changes tab stops to
eight columns and updates the explanatory comment; no other vendor source changes.
All fourteen older patches, mappings, 65 pristine records and historical WORKTREE
receipts remain frozen. Counts stay 67 Rust sources, 14 modified and 51 unchanged
upstream sources, plus two authored sources. The 100-record inventory cap remains;
the separately pinned sidecar is additional. Integrity is not runtime verification.

### Resource-Origin Layer

Schema 14 adds `patches/resource-origin-experiment.patch`, an exact six-source
zero-context delta atop committed schema 13 at
`72ba04fdb30f1bc451c332dd171811f9890fc193`. The checker independently pins each
predecessor hash/size and reverses this layer before all thirteen frozen layers.
The old patches, mappings, pristine map and authored `previous_sha256` identities
remain unchanged, including historical WORKTREE inputs. No grammar, default quota,
codec or construction-envelope change is intended. The byte-only borrowed observer
records the first actual resource guard before legacy narrowing; a later existing
cancellation poll can still determine the returned error. Checked source views
retain the same control/observer after acceptance. Unknown origins stay Unclassified.
Legacy uses concrete function-pointer callback storage to preserve Send/Sync.
Integrity receipts do not establish runtime parity; compilation and tests remain
the integrating agent's responsibility. Vendored library test targets remain disabled.

### Historical F3c10 Class-Field Construction

Schema 13 adds a thirteenth fixed forward layer after the twelve historical layers
below: class-field construction accounting and closed function/class decorator
handoff. Its named group is `class_field_construction_experiment`, with exactly
three paths under `crates/ruff_python_parser/src`: authored `byte.rs`, upstream
`token_source.rs` and upstream `parser/statement.rs`. Its artifact is
`patches/class-field-construction-experiment.patch`, including authored evolution.

The exact input is the frozen, uncommitted F3c9 working tree, whose schema-12
sidecar hash is `51ccd57fc8069454bfa623595a73328e864819150ab0a889911f7f2d45941e74`.
HEAD `be61383` contains F3c8, not F3c9. Reconstruct F3c9 predecessor bytes by applying
the frozen twelfth plain-name first-call patch to those Git inputs; statement.rs
is unchanged since F3c8. A diff directly against HEAD for byte.rs or token_source.rs
would incorrectly merge the twelfth and thirteenth layers.

Verification reverses the thirteenth patch first and checks each restored F3c9
input against its independent frozen SHA-256 and byte count. Its mapping records
`original_bytes`, `original_sha256` and `patched_sha256`; the first two must equal
the frozen F3c9 record. Only then may the unchanged twelve-layer reversal below run.
Overlapping plain-name first-call outputs and the function-field statement output
are historical, not current inventory hashes. All earlier meanings remain frozen,
including the eighth and eleventh layers' original working-tree predecessors.

All twelve earlier patches, historical mappings, upstream pins and the 65-source
pristine map stay frozen, including the uncommitted twelfth artifact. The authored
parser's `local_sources.previous_sha256` still preserves its F2 identity; the
thirteenth mapping separately records F3c9. This adds one artifact, not a Rust
source: 67 sources, 65 upstream plus two authored, with 14 modified and 51 unchanged
upstream sources. Schema 13 admits no arbitrary layer or authored-path expansion.
The closure is 99 files: 98 inventory records plus the sidecar. Bounds remain
100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar. Provenance integrity
does not establish runtime behavior or compatibility.

### Historical F3c9 Contract

Schema 12 records twelve fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, F3c2 parameter accounting, F3c3 decorator
accounting, F3c4 sequence accounting, F3c5 suite accounting, F3c6 match-case
accounting, F3c7 dictionary-item accounting, F3c8 function-field accounting, then
F3c9 join-only plain-name first-call construction accounting. The twelfth named
group is `plain_name_first_call_construction_experiment`, with exactly three paths
under `crates/ruff_python_parser/src`: authored `byte.rs`, upstream `token_source.rs`
and upstream `parser/expression.rs`. Its artifact is
`patches/plain-name-first-call-construction-experiment.patch`, relative to the
exact `be61383` F3c8 inputs, including authored source evolution.

After restoring F3c9, verification reverses the twelfth patch and checks each F3c8 input
against its independent frozen SHA-256 and byte count. Its mapping records
`original_bytes`, `original_sha256` and `patched_sha256`; the first two must equal
the frozen F3c8 record. The expression predecessor is unchanged since F3c7. Only
after restoring all three paths may the unchanged eleven-layer reversal below run.
Overlapping function-field outputs and the dictionary expression output describe
historical bytes, not current inventory hashes.

F3c7 and F3c8 were subsequently committed together in `be61383`. That does not
rebase the eleventh patch: its input remains the frozen F3c7 working tree described
below. The eighth patch's frozen F3c4 working-tree predecessor also remains intact.
The authored parser's `local_sources.previous_sha256` still preserves its F2
identity; the twelfth mapping separately records F3c8. All eleven earlier patches,
historical mappings, upstream pins and the 65-source pristine map stay frozen.

This adds one artifact, not a Rust source: 67 sources, 65 upstream plus two authored,
with 14 modified and 51 unchanged upstream sources. Schema 12 permits no arbitrary
layer or authored-path expansion. Bounds remain 100 records, 2 MiB per file, 4 MiB
total and a 128 KiB sidecar. Provenance integrity does not establish runtime behavior
or compatibility; it does not authorize arbitrary construction resets.

### Historical F3c8 Contract

Schema 11 records eleven fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, F3c2 parameter accounting, F3c3 decorator
accounting, F3c4 sequence accounting, F3c5 suite accounting, F3c6 match-case
accounting, F3c7 dictionary-item accounting, then F3c8 function-only decorator
handoff and whole-function-field construction accounting. The eleventh named
group is `function_field_construction_experiment`, with exactly three paths under
`crates/ruff_python_parser/src`: authored `byte.rs`, upstream `token_source.rs`
and upstream `parser/statement.rs`. Its artifact is
`patches/function-field-construction-experiment.patch`, including authored evolution.

The exact input is the frozen, uncommitted F3c7 working tree, whose schema-10
sidecar hash is `4e54e9ba5728154ce455c8d0c440b48789eb3d53e5619993fea7f60a6dc23abe`.
HEAD `bd6d0a4` contains F3c6, not F3c7. Reconstruct F3c7 predecessor bytes by applying
the frozen tenth dictionary-item patch to those Git inputs; statement.rs is
unchanged since F3c6. A diff directly against HEAD for byte.rs or token_source.rs
would incorrectly merge the tenth and eleventh layers.

After restoring F3c8, verification reverses the eleventh patch and checks every F3c7
input against its independent frozen SHA-256 and byte count. Its mapping records
`original_bytes`, `original_sha256` and `patched_sha256`; the first two must equal
the frozen F3c7 record. Only then may the unchanged ten-layer reversal below run.
Overlapping dictionary-item outputs and the match-case statement output are
historical, not current inventory hashes. All older mappings keep their original
meaning, including the eighth layer's frozen F3c4 working-tree predecessor.

All ten earlier patches, historical mappings, upstream pins and the 65-source
pristine map stay frozen, including the uncommitted tenth artifact. The authored
parser's `local_sources.previous_sha256` still preserves its historical F2 identity;
the eleventh mapping separately records F3c7. This adds one artifact, not a Rust
source: 67 sources, 65 upstream plus two authored, with 14 modified and 51 unchanged
upstream sources. Schema 11 permits no arbitrary layer or authored-path expansion.
Bounds remain 100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar.
Provenance integrity does not establish runtime behavior or compatibility.

### Historical F3c7 Contract

Schema 10 records ten fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, F3c2 parameter accounting, F3c3 decorator
accounting, F3c4 sequence accounting, F3c5 suite accounting, F3c6 match-case
accounting, then F3c7 plain dictionary-item continuation accounting.
The tenth named group is `dictionary_item_construction_experiment`, with exactly
three paths under `crates/ruff_python_parser/src`: authored `byte.rs`, upstream
`token_source.rs` and upstream `parser/expression.rs`. Its artifact is
`patches/dictionary-item-construction-experiment.patch`, relative to the exact
`bd6d0a4` F3c6 inputs, including authored source evolution.

After restoring F3c7, verification reverses the tenth patch and checks every F3c6
predecessor against its independent frozen SHA-256 and byte count. Its mapping
records `original_bytes`, `original_sha256` and `patched_sha256`; the first two
must equal the frozen F3c6 record. The expression predecessor is unchanged since
F3c4. Only after restoring all three paths may the unchanged nine-layer reversal
below run. Overlapping match-case outputs and the sequence expression output are
historical, not current inventory hashes. All older mappings keep their original
meaning, including the eighth layer's frozen F3c4 working-tree predecessor.

All nine earlier patches, historical mappings, upstream pins and the 65-source
pristine map stay frozen. The authored parser's `local_sources.previous_sha256`
still preserves its historical F2 identity; the tenth mapping separately records
its F3c6 predecessor. This adds one artifact, not a Rust source: 67 sources,
65 upstream plus two authored, with 14 modified and 51 unchanged upstream sources.
Schema 10 permits no arbitrary layer or authored-path expansion. Bounds remain
100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar. Provenance integrity
does not establish runtime behavior or compatibility.

### Historical F3c6 Contract

Schema 9 records nine fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, F3c2 parameter accounting, F3c3 decorator
accounting, F3c4 sequence accounting, F3c5 suite accounting, then F3c6 match-case
construction accounting. The ninth named group is
`match_case_construction_experiment`, with exactly three paths under
`crates/ruff_python_parser/src`: authored `byte.rs`, upstream `token_source.rs`
and upstream `parser/statement.rs`. Its artifact is
`patches/match-case-construction-experiment.patch`, relative to the exact
`7f1fc11` F3c5 inputs, including authored source evolution.

After restoring F3c6, verification reverses the ninth patch and checks every F3c5
predecessor against its independent frozen SHA-256 and byte count. Its mapping
records `original_bytes`, `original_sha256` and `patched_sha256`; the first two
must equal the frozen F3c5 record. Only then may the unchanged eight-layer reversal
below run. Suite-layer outputs now describe historical F3c5 bytes, not current
inventory hashes. Earlier historical mappings remain unchanged too.

F3c4 and F3c5 were subsequently committed together in `7f1fc11`. That does not
rebase the eighth patch: its recorded input remains the frozen F3c4 working tree
described below, not a newly claimed Git predecessor. The authored parser's
`local_sources.previous_sha256` still preserves its historical F2 identity; the
ninth mapping separately records its F3c5 predecessor.

All eight earlier patches, historical mappings, upstream pins and the 65-source
pristine map stay frozen. This adds one artifact, not a Rust source: 67 sources,
65 upstream plus two authored, with 14 modified and 51 unchanged upstream sources.
Schema 9 permits no arbitrary layer or authored-path expansion. Bounds remain
100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar. Provenance integrity
does not establish runtime behavior or compatibility.

### Historical F3c5 Contract

Schema 8 records eight fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, F3c2 parameter accounting, F3c3 decorator
accounting, F3c4 sequence accounting, then F3c5 suite construction accounting.
The eighth named group is `suite_construction_experiment`, with exactly three
paths under `crates/ruff_python_parser/src`: authored `byte.rs`, upstream
`token_source.rs` and upstream `parser/statement.rs`. Its artifact is
`patches/suite-construction-experiment.patch`, including authored source evolution.

The exact baseline is the frozen, uncommitted F3c4 working tree, whose schema-7
sidecar hash is `ac568c044b19b78b4dd90adb6a71348684512653954dbe07a2b167db5eb4c13c`.
HEAD `85e9b40` is F3c3, not F3c4. Reconstruct F3c4 predecessor bytes by applying
the frozen seventh sequence patch to those Git inputs; statement.rs is unchanged
since F3c3. A diff directly against HEAD for byte.rs or token_source.rs would
incorrectly merge the seventh and eighth layers.

After restoring F3c5, verification reverses the eighth patch and checks each F3c4 input
against an independent frozen SHA-256 and byte count. Its mapping records
`original_bytes`, `original_sha256` and `patched_sha256`; the first two must match
the frozen F3c4 record. Only then may the unchanged seven-layer reversal below run.
Overlapping sequence outputs and the decorator statement output are historical,
not current inventory hashes. The authored parser's `local_sources.previous_sha256`
still preserves its historical F2 identity; the eighth mapping separately records
its F3c4 predecessor.

All seven earlier patches, historical mappings, upstream pins and the 65-source
pristine map stay frozen, including the uncommitted seventh patch. This adds one
artifact, not a Rust source: 67 sources, 65 upstream plus two authored, with 14
modified and 51 unchanged upstream sources. Schema 8 permits no arbitrary layer
or authored-path expansion. Bounds remain 100 records, 2 MiB per file, 4 MiB total
and a 128 KiB sidecar. Provenance integrity does not establish runtime behavior or
compatibility.

### Historical F3c4 Contract

Schema 7 records seven fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, F3c2 parameter accounting, F3c3 decorator
accounting, then F3c4 sequence construction accounting. The seventh named group is
`sequence_construction_experiment`, with exactly three paths under
`crates/ruff_python_parser/src`: authored `byte.rs`, upstream `token_source.rs`
and upstream `parser/expression.rs`. Its artifact is
`patches/sequence-construction-experiment.patch`, relative to the exact
`85e9b40` F3c3 inputs, including authored source evolution.

After restoring F3c4, verification reverses the seventh patch and checks every F3c3
predecessor against its independent frozen SHA-256 and byte count. The new mapping
records `original_bytes`, `original_sha256` and `patched_sha256`; the first two
must equal the frozen F3c3 record. The expression predecessor is unchanged since
F3c1. Only after restoring all three files may the unchanged six-layer reversal
below run. Overlapping decorator outputs and the argument-layer expression output
are historical, not current inventory hashes. All earlier layer mappings retain
their historical meaning. The authored parser's `local_sources.previous_sha256`
still preserves its F2 identity; the seventh mapping separately records F3c3.

All six earlier patches, historical mappings, upstream pins and the 65-source
pristine map stay frozen. This adds one artifact, not a Rust source: there are
still 67 sources, 65 upstream plus two authored, with 14 modified and 51 unchanged
upstream sources. Schema 7 allows no arbitrary layer or authored-path expansion.
Bounds remain 100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar.
Provenance integrity does not establish runtime behavior or compatibility.

### Historical F3c3 Contract

Schema 6 records six fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, F3c2 parameter accounting, then F3c3
decorator construction accounting. The sixth named group is
`decorator_construction_experiment`, with exactly three paths under
`crates/ruff_python_parser/src`: authored `byte.rs`, upstream `token_source.rs`
and upstream `parser/statement.rs`. Its artifact is
`patches/decorator-construction-experiment.patch`, relative to the exact
`25964d5` F3c2 inputs, including authored source evolution.

After restoring F3c3, verification reverses the sixth patch and checks every F3c2
predecessor against its independent frozen SHA-256 and byte count. The new mapping
records `original_bytes`, `original_sha256` and `patched_sha256`; the first two
must equal the frozen F3c2 record. Only then may the unchanged five-layer reversal
below run. The parameter-layer output mappings now describe historical F3c2 bytes,
not current inventory hashes. Earlier F2 and F3c1 mappings remain historical too.
The authored parser's `local_sources.previous_sha256` still preserves its F2
identity; the sixth mapping separately records its F3c2 predecessor.

All five earlier patches, historical mappings, upstream pins and the 65-source
pristine map stay frozen. This adds one artifact, not a Rust source: there are
still 67 sources, 65 upstream plus two authored, with 14 modified and 51 unchanged
upstream sources. Schema 6 allows no arbitrary layer or authored-path expansion.
Bounds remain 100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar.
Provenance integrity does not establish runtime behavior or compatibility.

### Historical F3c2 Contract

Schema 5 records five fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, F3c1 call-argument accounting, then F3c2 parameter construction
accounting. The fifth named group is `parameter_construction_experiment`, with
exactly three paths under `crates/ruff_python_parser/src`: authored `byte.rs`,
upstream `token_source.rs` and upstream `parser/statement.rs`. The artifact is
`patches/parameter-construction-experiment.patch`, a delta against the exact
`39275cf` F3c1 inputs, including authored source evolution rather than introduction.

After restoring F3c2, verification reverses the fifth patch and checks each F3c1 input
against an independent frozen byte count and SHA-256. The new mapping records
`original_bytes`, `original_sha256` and `patched_sha256`; the first two must equal
the frozen F3c1 record. The statement predecessor is the F2 output, unchanged by
F3c1. Only after restoring all three files may the unchanged four-layer reversal
below run. Overlapping F2 and F3c1 mappings describe historical outputs, not current
inventory hashes. The authored parser's `local_sources.previous_sha256` continues
to mean its historical F2 identity, not the immediately preceding layer; the new
fifth mapping separately records the F3c1 predecessor.

All four earlier patches, historical mappings and the entire 65-source pristine
map remain frozen. The fifth artifact adds no Rust source: there are still 67
sources, 65 upstream plus two authored, with 14 modified and 51 unchanged upstream
sources. Schema 5 admits neither arbitrary patch groups nor arbitrary authored
paths. Bounds remain 100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar.
Integrity verification does not establish runtime behavior or compatibility.

### Historical F3c1 Contract

Schema 4 records four fixed forward layers: old AST-only policy, F1 lexer, F2
parser/AST, then F3c1 call-argument construction accounting. The fourth layer is
relative to the exact F2 predecessor `cefd1574a3a4bfa8d917982105de79618cba1e81`.
It includes the fixed Budget/Rc owner-precharge assertion in authored `byte.rs`.
Integrity verification does not establish runtime behavior or compatibility.

The fourth named group is `argument_construction_experiment`, with exactly these
three paths under `crates/ruff_python_parser/src`: authored `byte.rs`, upstream
`token_source.rs` and upstream `parser/expression.rs`. Its artifact is
`patches/argument-construction-experiment.patch`, including authored evolution,
not just upstream edits. It adds one artifact, not a source: the closure
has 90 files (89 records plus sidecar), still 67 Rust sources, 65 upstream
plus two authored, with 14 modified and 51 unchanged upstream sources.

After restoring F3c1, verification reverses that fourth patch and checks the exact `cefd157` F2
predecessor byte count and SHA-256 for each of the three paths. Only then may the
unchanged F2 parser patch, old policy and F1 lexer reversal run against restored
intermediates. F2 mappings for the two overlapping upstream paths retain their
historical output hashes, not the F3c1 inventory hashes. The authored parser's
current identity is separately pinned, with `previous_sha256` preserving its F2
identity; it is never included in the 65-source pristine map. The lexer bridge's
current hash and previous F1 metadata do not change.

All three existing patches and the entire 65-source pristine map remain frozen.
Schema 4 does not admit generic patch groups or arbitrary authored paths. Existing
limits remain 100 records, 2 MiB per file, 4 MiB total and a 128 KiB sidecar.

### Historical F2 Contract

`upstream/` preserves the original workspace manifest, lockfile and five crate
manifests as provenance, not ancestor Cargo configuration. `LICENSE` is the complete
upstream license, including RustPython attribution. `provenance.json` records the
immutable pin, retrieval hashes, pristine source hashes and closed file inventory.
`patches/ast-only-policy.patch` retains the byte-unchanged reviewed
four-file AST-only/target-version compatibility patch in parser `options.rs`,
`expression.rs`, `statement.rs` and `pattern.rs`. Adapted manifests are reviewed
local changes, not upstream originals. The separate
`patches/byte-lexer-experiment.patch` modifies exactly `lexer.rs`,
`lexer/cursor.rs`, `lexer/indentation.rs` and `lexer/interpolated_string.rs` in
`ruff_python_parser/src`. These two four-file patch artifacts and the original
65-source pristine map remain byte-identical to the F1 checkpoint `805edb0`.

The third artifact, `patches/byte-parser-experiment.patch`, records exactly nine
upstream files relative to that post-policy checkpoint: AST `src/nodes.rs` and
`src/comparable.rs`, and parser `src/lib.rs`, `src/token_source.rs` and
`src/parser/{mod,expression,statement,pattern,progress}.rs`. The three parser
`expression.rs`, `statement.rs` and `pattern.rs` paths overlap the old policy.
Fourteen distinct upstream sources are modified; 51 remain unmodified.

Historical schema 3 defined three fixed forward layers: old AST-only policy, F1
lexer, then F2 parser/AST. After restoring F2, verification reverses its patch and
checks all nine intermediate
hashes. On the three overlaps these must equal the frozen old-policy output hashes,
not the pristine or current-source hashes. The other six inputs are pristine.
Only then does the checker reverse the old policy and apply its unchanged exact
four-file edit model to that intermediate state. The separate F1 four-file reversal
is unchanged. Together they restore all 65 original pristine byte counts and hashes.
No fuzzy application or additional source edits are allowed.

`crates/ruff_python_parser/src/lexer/byte.rs` and `src/byte.rs` in the same crate are
original Ideomancer-authored MIT code, recorded separately in `local_sources`, not
claimed as upstream pristine. Their F2 introduction is not part of an upstream
patch; F3c1 now records authored parser evolution in the fourth patch. Both current hashes
are independently pinned. The lexer bridge deliberately changes for F2; its metadata
also preserves `previous_sha256`, the authored F1 hash
`d8e617b7bb9401e96263997b99151cfa02e3dd0af1254a384c7569e12d2fec94`.
That historical authored hash is not an upstream pristine reference. Retain
Ideomancer's root `LICENSE` notice alongside the unchanged upstream
`vendor/ruff/LICENSE` and notices.

F1's bounded byte-lexer proof remains separate from F2 parser/source/debug work.
F2 changes private vendored interfaces, including a doc-hidden parser `byte` module
and AST debug metadata; it does not change the root engine v1 public API, production
helper or default backend. Neither provenance integrity nor F1's lexer proof
establishes F2 behavior, CPython admission, complete compatibility or cutover approval.
Frontend-5/facts-7 policy identifiers are unchanged; the reviewed inventory changes
the transitive development fingerprint.

Run `python3.12 -B scripts/check_ruff_vendor.py` from the repository root for
read-only integrity, path, metadata, manifest and policy checks. The verifier
anchors the reviewed inventory, pristine hashes, all thirteen patches, old-policy
intermediate outputs, all three F2, F3c1, F3c2, F3c3, F3c4, F3c5, F3c6, F3c7, F3c8 and F3c9
predecessor records and both current authored source hashes in script constants.
All thirteen artifacts are independently pinned.
Schema 13 keeps layer input/output references separate from the current file inventory
and authored-source metadata. It checks
the reviewed working snapshot, not GitHub or archive retrieval again. This is a review
and accidental-tampering guard, not an attacker-controlled-checkout sandbox.
Any intentional update requires review of the source pin, inventories, checker
anchors, manifest assumptions, notices and policy diff together.

## Dependency Policy

The crates are edition 2024, declared MSRV 1.85, unpublished version 0.0.0,
without optional features or dev dependencies. Local edges are sibling paths.
Original upstream registry requirements are retained for dependencies shared with
the product, allowing its existing selections rather than downgrading them.
Unshared dependencies are pinned to the inventoried upstream lock versions.
The root product lockfile determines the actual merged registry closure; the
retained upstream lockfile is provenance, not a claim about that resolution.
In particular newer product proc-macro dependencies must not be forced to the
older probe versions. Different semver compatibility lines may resolve in parallel;
renaming does not guarantee coexistence of incompatible exact pins within one line.

Unused upstream optional feature names are recognized by `unexpected_cfgs`, not
advertised as nonfunctional Cargo features. No Salsa Git dependency, cache/macros
crate, optional serialization/schema feature or upstream dev dependency is enabled.

## Narrow Parser Policy

`ParseOptions::with_ast_only(true)` omits duplicate call/class-header keyword
validation before its diagnostic is emitted and admits bare f-string patterns and
mapping-pattern keys through the existing literal/string parser, matching the CPython AST contract
rather than compiled-code validation. It defaults to false in both option
constructors; default-false f-string pattern, mapping-key and duplicate-keyword
admission behavior is unchanged.
The generic pattern-start predicate covers first/later class arguments, keyword
patterns and sequence items, including grouped forms. Both pattern-start predicates
gate only `FStringStart` on `ast_only`; the shared token sets are unchanged and these
entry paths do not admit t-strings.
It is not a general Python AST-versus-compiler semantic mode. Generator and
argument-order validation remain unchanged.

An independent sequence-pattern grammar correction applies in both AST modes:
the single-element shortcut allows a closing delimiter directly, or a comma
followed by that delimiter, not an arbitrary token before the delimiter. Missing
separators such as `[1 other]`, `[first _]` and `[f'{call()}' other]` must report
syntax errors. This intentionally corrects pre-existing invalid-syntax acceptance
in default mode too; it does not broaden default-false f-string admission. Valid
single-element and comma-separated list/tuple patterns retain their behavior.

TypeVarTuple and ParamSpec defaults now use the same unsupported-version diagnostic
and `=`-through-default range as TypeVar defaults, independently of AST-only policy.
Python 3.12 rejects all three defaults through that channel; Python 3.13 allows valid
defaults. Python 3.12 type parameters without defaults remain allowed.

Consumers must select the intended Python version and require BOTH `errors()` and
`unsupported_syntax_errors()` to be empty before inspecting a tree, equivalently
`has_no_syntax_errors()`. `parse(...).is_ok()` alone does not check the separate
unsupported-version channel. No diagnostic filtering or recovery-tree admission
is authorized by this patch.

## Notices And Compatibility

`LICENSE` retains Charles Marsh's MIT terms and the RustPython Team 2020 MIT
notice, as well as upstream's other attributions. Baseline `unicode_names2 1.3.0`
notices are preserved under `notices/`; this pinned registry crate embeds Unicode
16 name/alias data. PY312 targeting does not make those tables Unicode 15.
`unicode-ident` is deliberately not exact-pinned: preserve the applicable Unicode
notice for the ACTUAL root-selected version when distributing binaries. Registry
sources remain external Cargo dependencies, not copied source in this snapshot.

Declared MSRV/license screening is not proof of lower-MSRV, platform, grammar,
Unicode, decoding or fact compatibility, or legal clearance. This snapshot alone
does not switch the production Python backend or establish replacement parity.
