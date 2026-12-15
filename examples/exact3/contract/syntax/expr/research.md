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

The larger randomized run uses seed 1196. The primary check uses
18 batched edits with distinct failure witnesses. Isolation comes
from a separate kmutate sweep, one sampled fault per production
file. This sample leaves substantial untested mutation space. A
surviving fault is a coverage gap even when whole-file suites pass.
The earlier failures and reruns are recorded in the lane report.

The separate sweep ran in batches during development. All 16 final
samples in oracle/mutations.tsv were rejected. Four required new
checks and isolated reruns. The template and free-call faults are
also in the primary batched check. The fixed seed and fault limit
are in oracle/sweep.sh.

## Results at the pin

The group build certified 3,170/4,960 sites on both targets. The
remaining 1,790 sites retain runtime checks. The integrated run
passed 167 syntax tests and one contract-validate test. The result
uses the final production join. After adding two reserved-name
vectors and the action descriptor assertion I reran the differential
stages against the same compiled artifacts. All 280 three-arm
checks passed, including 55 distinct streams from 75 input rows,
140 grammar vectors, 74 surface projections and 11 private tests.
Wasm matched 2,165 lookahead observations, 214 primary grammar and
surface cases and 1,016 supplementary cases. All 18 batched faults
failed their designated tests.
