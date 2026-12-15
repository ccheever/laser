# Contract syntax expression group findings

## Ownership and assembly

The four files have 54 parser-visible methods or module functions.
None is exported by the Rust crate. The group uses the lexer's token
ABI, cursor helpers, checked tree writer, member vocabulary and the
lead's copy of base snapshot 004. There are no direct exact-motion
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
call the result must match Rust and a K binding must have completed.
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
18 batched edits with distinct failure witnesses. Isolation comes
from a separate kmutate sweep, one sampled fault per production
file. This sample leaves substantial untested mutation space. A
surviving fault is a coverage gap even when whole-file suites pass.
The earlier failures and reruns are recorded in the lane report.

The sweep results in oracle/mutations.tsv retain the sampled
condition and outcome per file. The template and free-call faults are
also in the primary batched check. The fixed seed and fault limit
are in oracle/sweep.sh.

## Results at the pin

The group build certified 3,171/4,961 sites on both targets. The
remaining 1,790 sites retain runtime checks. The K-only build also
passed with RUST_TREE unset in a clean archive. The three-arm replay
passed 296 checks including 55 distinct streams from 75 input rows,
151 grammar vectors, 74 surface projections and 16 private tests.
Wasm matched 2,165 lookahead observations, 225 primary grammar and
surface cases and 1,016 supplementary cases.
The native comparison matched 38 million calls and the byte check
matched one million inputs. Each of the 38 early returns was detected.
All 18 targeted faults failed their designated test. Each of the
16 sampled faults was rejected, including the individual rerun of
store.lsrk. The sweep before that rerun exited with one survivor.

The archived check ran 167 syntax tests and one contract-validate
test successfully on Linux x86-64. The nine syntax test files,
dependent test and inline test module matched the reference bytes.
All 61 files in the archived expr directory had the same hashes
before and after the check. macOS arm64 was unavailable for this run.
