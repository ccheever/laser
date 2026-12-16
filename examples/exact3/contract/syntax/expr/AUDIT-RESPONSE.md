# Expression parser audit response

## Third audit of 0b618a2e6

The reviewer confirmed the four rung-3 rows and the five corrections
from round two. Finding F identified three mutations that changed
results while passing the check. The original implementation agreed
with Rust on the witnesses. The changes below extend the tests.

### F. Retired operators, indentation and a trailing dollar

| Fault | Mandatory replay | Isolated failures |
|---|---|---|
| A1 narrows the retired `or` check to precedence 1 | ast_193, `a ?? b or c` | 193, 194, 197 |
| A3 skips newlines but leaves indentation before the colon | ast_198, `c ? a\n  : b` | 198 |
| B2 reads past a final dollar | ast_203, a template containing `a$` | 203–206 |
| A4 drops the semicolon from percent followers | ast_210, `50%;` | 210 |

* A1 changes the right operand of coalescing at precedence 2.
  Cases 193–197 include retired and current operators in different
  orders. The native audit checks the let header and public function
  error, including the `syntax-legacy-boolean-op` diagnostic.
* A3 changes the error text. Cases 198–202 include an indented
  colon, a flush-left colon, a missing colon, a same-line expression
  and a parenthesized expression. The public view example checks
  the dedicated next-line diagnostic with its source span.
* B2 traps where Rust produces template text. Cases 203–209 include
  a lone dollar, a dollar following ordinary text or an interpolation,
  two dollars, a following non-brace byte and an interpolation opener.
  The public function containing a trailing dollar must parse successfully.
* A4 had already failed the native mixed comparison. Cases 210–215
  now catch it directly in replay. The spaced percent exercises the
  remainder path. The native audit checks the public newline error.

The normal grammar replay uses Rust answers on native, sanitized
native, Pilot and Wasm. The generated inputs now include these forms.
The check seeds the new faults in a second batch because R1 in the
original batch changes the operand precedence needed to expose A1.

### Duplicate names

The reviewer also flagged a nonliteral eq_at needle in cs_ex_equal.
The current comparison checks length and then each byte. Surface
cases 81–88 compare field, variant and parameter names, including
a differing last byte, a longer name with the same prefix and exact
duplicates. A mutation that accepts differing bytes as equal must
fail surface_82. The native audit includes the corresponding Slate
declarations. The change requires no shared ABI update.

### Third audit verification

The clean Linux x86-64 archive at e9fb341e2 passed the full check
on compiler 91ed8193. The 382 three-arm tests and Wasm replay agreed
with Rust. All 33 mandatory mutations failed their designated cases.
The 82 audit comparisons, 1.2 million mixed inputs, 38 million direct
calls, one million UTF-8 comparisons and 168 Cargo tests passed.
Both targets built without RUST_TREE. The four vendor files already
matched snapshot 006. The separate sweep rejected all 32 sampled
changes with no timeouts. All four coverage rows remain at rung 3.

## Second audit of 49a000de2

I reopened expr.rs and vnext.rs at rung 2. The earlier adapter differed
from Rust on 20 of the 56 directed inputs. With the new vectors and
the old implementation, 341 of 351 three-arm tests passed. The ten
failures were the style shorthand test and grammar cases 172–176 and
189–192. The changes below address all five findings.

### A. A percent suffix after nullish coalescing

After reducing `??`, K records the new match node and calls the
ternary continuation. The right operand already completed its binary
loop. Starting that loop again with a match as the left operand took
a numeric unit suffix for a remainder operator.

Grammar cases 172–179 compare the tree, stopping token, ranges and
refusals for positive and negative numbers, templates, chained
coalescing, modulo and a following conditional. The native audit
includes the let header, attribute, parenthesized expression, function
and template examples. It compares the full public parse results.
The nullish completion fault must fail ast_172.

### B. Unary state on a misplaced discard

A precedence-9 child represents a unary operand. It now returns to
its prefix before testing for binary operators or a misplaced `/-`.
Cases 189–192 compare the recorded depth and expression ranges on
refusal for minus, negation, nested prefixes and a field. Reinstating
the premature check must fail ast_189.

### C. A Rust parent calling a K child

The instrumented build gives each active entry its own expected ABI
function and mode. A child saves and restores the parent's pending
call. A missing call stays visible after unwinding, including through
a successful outer request. Expanding the token stream cannot discharge
a parser call. All 38 entry points retain their early-return controls.
For physical units the adapter now sends the value's numeric tag to K
even for non-numbers. K decides whether the value stays unchanged.

In the test build only, a switch runs the original Rust let header
body with its ordinary K-backed expression child. Both the direct
header and view_rest_let probes require the same result as Rust and
a missing parse_view_let_header call when that switch is on. The
corresponding positive controls require mode 18 of cs_ex_next. Cargo
uses the uninstrumented adapter.

### D. Mutations that passed the earlier check

| Mutation | New witness | What changes |
|---|---|---|
| R1 raises the right precedence of `??` | ast_180, `a ?? b \|\| c` | The match fallback must include the disjunction. |
| R2 ties conjunction with disjunction | ast_181, `a \|\| b && c` | The conjunction must be the right child. |
| R11 removes the closing bracket follower | ast_186, `[50%]` | Rust reports the percent as the unexpected token. |

The three faults are mandatory in oracle/mutate.py. I also ran each
alone on the 351-test program. R1 failed case 180, R2 failed 181
and 185, and R11 failed 186 and 187. The replay also
checks a nested list in a call, modulo inside a list, the opposite
operator order and a longer precedence chain. The native audit includes
both public function ASTs. R4, the reviewer's equivalent mutation,
is explained in mutation-survivors.tsv.

### E. Bare style arguments

An explicit assignment resumes at step 3. A shorthand request now
resumes at step 8. Both paths use the same duplicate check, but only
step 3 can translate a non-text style value to `@style-list`.
test_cs_ex_style_shorthand drives the request and its reply, checking
the written name against both possible previous keys. test_cs_ex_attr_reply
checks explicit assignments. The native audit compares both argument
orders, strings, templates, repeated names and public view parsing.
The bare style fault must fail style_shorthand.

### Second audit verification

The clean archive of b0331c011 passed on Linux x86-64 with compiler
9d7587d8 and Rust 1.100.1. All 65 files under expr kept their hashes.
The native and Wasm builds also passed without RUST_TREE. The shared
base files matched 006 without replacements. macOS arm64 was unavailable.

The replay passed 351/351. All 28 targeted faults and all 32 sampled
mutations across 16 files were rejected with zero timeouts. The 56
directed comparisons, 1,200,000 mixed cases including 998,354 refusals,
38 million direct calls and one million UTF-8 cases matched Rust.
All 38 early returns and both Rust header substitutions were detected.
Cargo passed 167 syntax tests and one contract-validate test. The two
reopened rows returned to rung 3 following these checks.

## First audit of f871cbfb9

The original verdict was REFUTED. Before changing the parser, I ran
the new inputs against the earlier adapter. Fourteen of 24 comparisons
differed, including all three public parse errors. The pre-fix K replay
with the reviewer's M8 fault passed only 303 of 316 tests. The smallest
adjacency witness, ast_158, failed on all three backends.

### 1. Ternaries followed by percent

In expr.lsrk the else reduction now records the completed node and
returns to its caller. The outer binary loop can no longer reinterpret
an unconsumed unit suffix as a remainder operator on the ternary.

- Grammar cases 152–154 and 164 check the tree, stopping token,
  occurrence ranges and exact errors for a property, a platform key,
  a parenthesized negative number and nested ternaries.
- oracle/audit.txt also covers the braced view let header and both
  complete component and function inputs. The public parser now
  diagnoses the percent token at the same location as Rust.
- The targeted fault named **ternary completion** reinstates the old
  transition and must fail ast_152.

### 2. Template error effects

template.lsrk now commits deferred method, free-call and migration
effects only at the fragment whose expression succeeded before a
trailing-token refusal. Its names, holes and occurrence ranges are
rolled back. driver.lsrk restores every enclosing fragment's own
checkpoint when its child failed. This preserves earlier successful
siblings and prevents a nested free call from overriding the public
template diagnostic.

Grammar cases 155–157 and 165–170 compare side effects and diagnostics
on both sides of the commit point. The native audit compares the
actual data, including the failing function with nested length(x).
The public error is syntax-template-expr at line 1, columns 38–39.
The targeted **fragment holes** fault must fail ast_155.

### 3. Percent adjacency and M8

Grammar cases 158–163 cover a space before percent, adjacent percent,
a negative operand, platform and ordinary attributes, and spaced
modulo inside an else operand. The **percent column adjacency** fault
removes precisely the column check in cs_p_at_percent_unit. It must
fail ast_158. The normal native generator now emits these shapes in
expression mode as well as running separate physical-unit tests.

### 4. Shared base snapshot

The input directory contract/syntax/vendor/base belongs to the lead.
The lead refreshed the shared checkout between audits. The 006
marker and all four published files match in 49a000de2.

Both build and mutate use oracle/base.sh before joining. The group's
scratch copy uses the repository's base/refresh.py to recognize the
input files, upgrade published old copies, verify the newest snapshot
byte for byte and set the scratch SNAPSHOT marker. The first run
replaced text, radix and number. Fields was already identical.
The check prints the matches and records the verified snapshot and
hashes in evidence.json. Altering number.lsrk in a scratch fixture
caused the refresh tool to reject the unknown copy. The second audit
confirmed that the group join now needs zero copies.

### Adapter ownership and independent inputs

enums.lsrk supplies the diagnostic and replacement text for retired
else arms in the expression log. The Rust adapter reads the two
returned ranges. Grammar and Wasm replay check their contents,
the native probe compares the resulting edit and diagnostic,
and the **retired arm edit** mutation must fail ast_171.

The first rerun compared 30 directed cases and an additional 1.2 million
seeded mixed inputs. The latter combine percentages and failed
interpolations with calls, lists, matches, attributes and view lets.
They supplement the 38 direct adapter probes and the UTF-8 test.
Each direct probe still requires a K call and rejects an early return.
The generated stream is independent of the reviewer's unpublished
fuzzer.

### Further mutation witnesses

Two samples per implementation file use seed 20261215. The first
sweep found nine gaps. The table names each changed expression and
the test added for it.

| Source | Change | Witness |
| --- | --- | --- |
| store.lsrk 71 | Return false after writing an event | event_loan checks the boolean, payload and exhausted retry |
| frames.lsrk 100 | Return false after saving a discard frame | discard_checkpoint verifies save and restore |
| flow.lsrk 118 | Skip the request for a discard scope | discard_request checks the command and cursor |
| vnext.lsrk 44 | Accept an unknown identifier as a unit | identifier_units tests adjacent px, unknown pq and gaps |
| annotations.lsrk 91 | Accept a field name instead of a binding | surface_75–80 compare reserved and valid inline parameters |
| arguments.lsrk 33 | Invert the tag condition on shorthand arguments | shorthand_modes and six native comparisons |
| nodes.lsrk 2 | Skip the discarded child | discard_node checks the child request and CST interval |
| nodes.lsrk 83 | Request a second style body | style_completion checks the final constructor |
| dispatch.lsrk 69 | Drop the field descriptor | K and Wasm check the field and variant descriptors |

### First audit verification

A fresh archive of 6005bfd4a passed the complete check on Linux
x86-64. All 64 files in the archived group kept their hashes.
The native and Wasm builds also passed without RUST_TREE. The
full run used Rust 1.100.1 and compiler 9d7587d8. See evidence.json
for the recorded pins, hashes and counts.

All 329 three-arm checks and 22 targeted faults passed. The native
comparison matched every directed case, all 1.2 million mixed inputs
and 38 million direct calls. The Cargo suites passed 167 syntax tests
and one contract-validate test. The complete repeated mutation sweep
rejected all 32 changes with zero timeouts. Its per-file results are
in oracle/mutations.tsv. No sampled mutation remains unexplained.
macOS arm64 was unavailable for this run.
