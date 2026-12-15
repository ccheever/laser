# Contract syntax expression group findings

## Ownership and assembly

The four files have 54 parser-visible methods or module functions.
None is exported by the Rust crate. The group uses the lexer's token
ABI, cursor helpers, checked tree writer, member vocabulary and the
published base snapshot 006 in a disposable copy of the lead's join. There are no direct exact-motion
calls in these modules. No private copy of that library is needed.
The syntax join still needs nested records and boolean fields after
the compiler's flat shared-record update. The 86-source checkout
join including walk, decl and view checked with zero diagnostics.

An explicit stack replaces recursive expression descent. Frames cost
25 u32 words each. A stack floor keeps error unwinding separate from
pending list elements, including when a loan fills before a child
starts. Nesting costs apply to groups, arguments and unary work.
Precedence alone does not spend a source level. Occurrence IDs use a
single sequence across interpolations, with separate binder counters
and skipped CST events for fragments. Expansion runs in K and appends
tokens to a suffix. This avoids host recursion but retains those
extra tokens for the parse. A disabled item can leave unreachable
rows in the scratch generation. Rollback restores the live counters
and discards its effects. A short loan requires retry from the original
input. No attempt exports a partial root on storage failure.

The second interface suspends at children owned by other productions.
K controls the branch, error, token movement, constructor tags and
ordered effects. A parent lends child IDs and applies returned
constructors to its tree. Each active production has its own frame.
The integration adapter drives these requests and translates data
to the original parser containers. It keeps Rust for other groups'
methods such as type_expr, attr_value, view_block and heading_tag.
The combined source check and the group-specific integrated run give
different evidence. The latter does not exercise every group in K
simultaneously. The lead owns that assembly.

## Observations

The arrow workload harvests token fragments from Rust tests, adds
boundaries and deterministic pseudo-random token sequences, and checks
token counts against the stock release library. The grammar harness
adds accessors to a disposable copy with the original bodies intact.
It captures preorder fields, exact number bits, spans, occurrence IDs,
ranges, CST records, side-effect counts, depth, position and exact
errors. It compares observable fields independent of storage order.
The surface corpus checks progress, projected results and refusals
with one-token child fixtures. Surface projections alone cannot
distinguish every child permutation. Private tests check request
order, short loans, depth boundaries and checked row construction.

The Wasm driver invokes the production exports. It also compares 500
generated expressions, 500 token mixtures and 16 deep expressions
against fresh Rust answers. Those 1,016 extra cases use larger loans
and are counted separately from three-arm tests. The syntax suites
and contract-validate run in a second disposable tree. The install
step replaces the four modules' production implementations and keeps
the inline interpolation test intact. Its 10, 100 and 1,000 fragment
cases check the work bound and reject the old repeated-merge cost.
Full suite inputs run in the integrated test, while the independent
vector corpus is targeted. The parse_cases group owns the crate test
file inventory.

## Native differential comparison

A separate native program builds the same probes twice, once against
the original parser and once against the adapter. Both scratch builds
derive Debug for the private Edit payload. The probes compare the
returned data or diagnostic, partially filled caller buffers, position,
source depth, last tree height, binder sequence, view depth, CST events,
ranges, name tables, method calls and edits. The generated inputs vary
the source ID, start line, parser flags and grammar choices. Some
entries have few legal spellings. The comparison count includes calls
with the same spelling and a different origin or argument. Rust Debug
gives round-trippable float strings including the sign of zero and
ignores NaN payloads. The fixed tree replay separately checks raw bits
for non-NaNs.

The fixed seed is 0x5ca1e1196000f00d. Every 65,536th index provides
a 4,096-byte identifier to the productions using a generated name.
Other cases include empty and nested interpolations, control characters,
Unicode, multiline input, missing separators, discarded items and
the two sides of the view and operation depth guards. Tokenization
failures are retried. Since this group's inputs are already tokenized,
the byte probe calls the joined lexer directly and checks the UTF-8
refusal and first invalid offset against Rust. The byte probe visits
all 256 values. Full lexer equivalence belongs to the lex group.

The trial installer discovers the actual adapter entries and inserts
a switch at the start of each in the test copy only. An enabled switch
returns a placeholder before any child or K call. Each direct probe
must find a differing result with this switch enabled. On every regular
call the result must match Rust. Each invocation checks its own K
binding and mode. An inner call can only satisfy its own check.
The integrated Cargo suites use a separate uninstrumented copy.
Sixteen parser-visible methods have been folded into the K grammar.
They have no separate Rust adapter entry. The count of 38 probes
covers the remaining boundaries, including the two free functions.

## Faults and corrections

* The first encoder lacked Emit for Box. The initial Rust decoder
  split a tuple at an internal comma. Both scaffolding fixes now use
  the frozen field order.
* Replay initially passed 176/178. Tests 43 and 97 disagreed on all
  arms. The reference advances again after the Slate option arm word
  none before requiring a colon. Preserving that behavior gave 178/178.
* A spaced hash ID is rejected in lexing. The parser-only gap test
  provides a synthetic token range. The valid case goes through lexing.
* The first independent items fault reversed the nonempty free-call
  condition. The AST stayed equal while the deferred diagnostic changed.
  Added side-effect counts and seven method cases. A second fault
  returned success for a full template marker loan. Added the exact
  exhaustion boundary. Both isolated reruns rejected their faults.
* A local editing shorthand expanded part of the style-list key. The
  duplicate-attribute control caught the bad bytes on all three builds
  at 275/276. Escaping the leading byte restored 276/276.
* A fault swapping positional and named arguments preserved two counts
  on case 56. Case 57 caught it. The permanent batched check now also
  requires a failure on the first child request, before any reduction.
* A mutation treating section names as unrestricted field names
  survived. Added exact Rust refusals for `@when:` and `@if:`.
  An action-type descriptor mutation also survived because the
  parameter count still agreed. Both replay drivers now check the
  TypeExpr action descriptor on bare and parenthesized results.
* The native generator found that finalize_element lost the caller's
  children when the depth guard failed. At input 348 the diagnostic
  agreed but Rust retained an Empty child. The adapter now hands
  children back on error and transfers the list on success. It also
  restores positional arguments and attributes on a partial failure.
* The next mutation sweep found a missing check on the false return
  when an occurrence has no logged range. Another fault changed the
  kind descriptor for an element request. Separate assertions check
  the boolean and status, and both element operations plus their
  intervening request.

## Timing and memory

The first thin-slice data are in commit 6a4d8c564. The repeat in
oracle/arrow-baseline.txt uses 11 alternating pairs of optimized
200,000-call loops on a pretokenized arrow. Medians were 16.81 ms in
Rust and 63.42 ms in K, including the native call boundary each time.
Both loops reuse their input. The Rust token array occupies 704 bytes
excluding strings. Packed K words and text occupy 494 bytes excluding
vector headers. These measurements cover input storage only.
The shared host produced wide timing variation. This microbenchmark
does not measure whole-parser throughput. K was slower on this workload.

## Reproducibility

The supplementary Wasm corpus uses seed 1196. The primary check uses
33 edits in two batches with distinct failure witnesses. Isolation comes
from a separate kmutate sweep, two sampled faults per production
file. This sample leaves substantial untested mutation space. A
surviving fault is a coverage gap even when whole-file suites pass.
The earlier failures and reruns are recorded in the lane report.

The sweep results in oracle/mutations.tsv retain the sampled
condition and outcome per file. The primary check also tests the
template marker, free-call, ternary, percent and retired-edit faults. The fixed seed and fault limit
are in oracle/sweep.sh.

## Independent audit follow-up

The archived reference and trial disagreed on 14 of the 24 new
regressions before the fixes. A completed ternary must return to the
parent. Re-entering the binary loop reinterpreted an unconsumed unit
suffix as modulo. A failed interpolation must restore the ranges and
names from its own checkpoint. Deferred call and migration effects
survive a trailing-token error only when the inner expression
succeeded. An enclosing interpolation whose expression failed
discards even those effects. A single status test on all frames could
not distinguish the two paths.

The additional generator uses seed 0x1028a51c77014421 and retries
lexical errors. It varies numeric signs and spacing, follows a
percentage with punctuation or a platform attribute, nests ternaries
and interpolations, and combines them with discarded list entries,
match arms, argument lists and view headers. It compares all of the
private state observed by the main probes and checks K invocation.
The fixed public parse cases compare complete SyntaxError values.

## Results after the first audit

The final archive used the integration branch containing compiler
update 4 and snapshot 006 in the group join. The compiler and Rust
versions come from evidence.json. Both native and Wasm builds
certified 3,648 of 5,575 sites. The remaining 1,927 keep runtime
checks. A separate build with RUST_TREE unset emitted identical
joined source and Wasm bytes.

All 329 three-arm checks passed, covering 55 unique lookahead streams,
171 grammar cases, 80 surface cases and 23 private checks. Wasm
matched 2,165 lookahead observations, 171 grammar cases, 80 surface
cases and 1,016 supplementary cases. All 22 targeted mutations
failed their designated tests. The native run passed 30 audit
regressions, 1.2 million mixed inputs including 952,416 refusals,
38 million direct adapter comparisons and one million UTF-8 inputs.
Each of the 38 early-return controls was detected.

The integrated adapter passed 167 syntax tests and one dependent test.
All nine syntax test files, the dependent test file and the inline
test module were byte-identical to the reference. The second sweep
rejected both sampled faults on every implementation file, 32 in
total with zero timeouts. The archived expr directory retained all
64 file hashes. This run used Linux x86-64. No macOS host was available.

## Second audit

Twenty of the 56 comparisons failed against the earlier adapter.
The 341/351 pre-fix replay exposed an incorrect stopping position
after coalescing, a missing unary reduction before a discard, and a
shorthand attribute that the continuation treated as an assignment.
AUDIT-RESPONSE.md lists the test and change for each finding.

The seeded grammar now combines nullish operators, logical operators,
percent units, unary operands before discard, lists, and explicit
and shorthand style arguments. A supplemental scratch run crossed
11 left operands, 12 operators or operator sequences, 23 right
operands and nine suffixes in 11 contexts. The comparable inputs
included 216,898 refusals. All 297,528 comparisons matched. This
scratch experiment is separate from the counts in evidence.json.

The second audit ran at 49a000de2. With the new implementation under
compiler 9d7587d8, both targets certify 3,818 of 5,783 sites. The
audited checkout had 3,816 of 5,781. The count of 1,965 residual
checks is unchanged. The shared vendor directory now matches 006.
The build with RUST_TREE unset emitted identical joined K and Wasm
bytes to the archive check. The replay passed all 351 tests and
Wasm matched 2,165 observations, 192 grammar cases, 80 surface
cases and 1,016 supplementary cases. All 28 seeded faults failed
their designated tests. I also checked R1, R2 and R11 individually.

The clean archive of b0331c011 retained all 65 expr file hashes.
All 56 audit cases agreed with Rust. The 1.2 million mixed cases
included 998,354 refusals. Each of the 38 direct comparisons passed
one million inputs and detected an early return. The two substitutions
of a Rust header were detected. One million UTF-8 comparisons passed.
Cargo passed 167 syntax tests and one contract-validate test. The ten
test files and the inline module matched the pinned checkout. The
sweep rejected both sampled mutations in each of 16 files, with no
timeouts. See oracle/mutations.tsv for the individual changes.

## Third audit

The reviewer reran the previous check on macOS arm64 at 0b618a2e6
with compiler 9d7587d8. All rung-2 and rung-3 counts matched. The
review found no discrepancies in the unmodified parser. It identified
three behaviour changes that the old tests missed.

The clean Linux x86-64 archive at e9fb341e2 uses compiler 91ed8193.
The new cases include both sides of the retired operator, indented
colon and final dollar boundaries. An additional semicolon case moves
the percent follower check into the fixed replay. Separate runs of
the reviewer's four edits failed 3, 1, 4 and 1 cases respectively.
The main check requires a failure at a named case for each of the
33 seeded faults, including the duplicate-name comparison.

Both targets certified 3,855 of 5,846 sites. The 1,991 residual
checks match the audited checkout. Shared sources have changed since
the second archive. The native and Wasm build without RUST_TREE
produced identical joined source and Wasm bytes to the full check.
All 382 three-arm tests passed. Wasm matched 2,165 observations,
215 grammar cases, 88 surface cases and 1,016 seeded cases.

The full check retained the hashes of all 66 archived group files.
All 33 targeted mutations failed their required cases. The native
audit matched 82 directed cases and 1,200,000 mixed inputs including
998,354 refusals. The original Rust header substitution was detected
directly and inside view_rest_let. All 38 probes passed one million
comparisons apiece and detected their early returns. The additional
million UTF-8 comparisons passed. Cargo passed 167 syntax tests and
one contract-validate test, with all ten test files and the inline
module unchanged from the pin.

The separate kmutate sweep rejected two samples per file, 32 in
total with zero timeouts. Its sample in flow.lsrk at line 85
independently caught the differing-byte mutation at surface_82.
The per-file record is in oracle/mutations.tsv.
