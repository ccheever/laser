# Contract analysis experiment

[observed] The first slice compares root declaration priority, span and message
on 48 inputs including seeded repeats. See evidence.json. K checks UTF-8
and allocates a diagnostic prefix within a loan. Rust owns parsing and span
storage. The two inline tests cover different passes and remain stock here.
The standalone tree transport uses forward child ranges and parent offsets.
The syntax port currently supplies the lexer and shared declarations only.
Base text comes from snapshot 002. No compiler or production Rust edits.

The planned workload is repeated analysis of the page-cycle fixture, measuring
both implementations including output allocation and recording peak RSS.
Timing is descriptive and cannot establish parity on this shared machine.

[observed] Gate analysis now closes request inputs through derivatives,
walks mutation continuations, checks change cycles and searches for the
first clock origin. The five inline inputs and one task clock case match
the entire check_all error stream. Repeated scanning trades space for time.
The analysis uses parent offsets and per-row visited words in place of
maps and recursive calls. Sequence options and multi-hop sends need
additional vectors. The local scoped operand projection and free-name
walk stand in for syntax walk and request_reads.

[observed] All 38 read-after-write fixtures agree on ordered IDs, authored
span indices, complete messages and related locations. Tests reject the four
source faults. K reconstructs prior writes from the preorder stream, uses
explicit expression frames and scans authored declarations for provenance.
The unoptimized scan can revisit a derive exponentially. Branch invalidation
after a join and overlapping component provenance need stronger tests.

[observed] Eight small actions add 16 checks of send errors and mixed
assignment warnings. A shared scoped guard walk handles conjunctions,
unions of equality literals, member paths and reassignment. Reconstructing
the guards of two statements avoids copying the Rust branch maps but is
quadratic or worse. Joined histories with divergent invalidations are a risk.

[observed] Initial adapter run failed the inline prefilter assertion
`assertion failed: later_read(&body[1..], &mut written, &derives)`.
The adapter tagged a supplied write as an allowlist. Correcting that
tag to 99 passed the unmodified test. The second run passed both tests
and 205 contract-lower tests with three ignored. Test-only K variants
implement the four injected Rust faults. The ordinary entry points use
the same K as the differential build. The initial timing in
oracle/initial-bench.txt compares just the gate subset with full check_all
and measures one mixed process. Discard it for any speed comparison.

[observed] The first integrated vector run reported 135/137 tests passed.
First-error cases 117 and 119 supplied only the first message's output
length, although check builds all errors before selecting the first.
The harness now supplies the full working space for this operation.
The oracle and returned byte comparison are unchanged.

[observed] Through the check pipeline 136 Rust answers passed native,
sanitizer, Pilot and Wasm. Fifteen source edits were refused. contract-lower
ran against ca_check, ca_check_all and ca_sends. The declaration checks
now include application capabilities and URL normalization (local stand-in
for contract-types). The local event table is from types/payload.rs and
types/selection.rs. The K syntax library supplies typed_event, using its
pinned number helper. Fixed-width row access joins the vendored sources
and analysis stages because the syntax library contains sums and nested
records. Arity propagation has concrete forwarding coverage but multiple
injected contexts and event-specific arity advice need further comparison.

[observed] Shortcut checks include the printable ASCII set and shifted
variants, keys produced by component arguments and Windows reservations.
Footprint rows add full result comparisons, not just the verdict, including
order, witness chains, clocks, cycles and visit counts. Sorted intrusive
lists share node storage. Frame and locality checks accept externally
supplied tables. Input conversion traverses the supplied action table even
when the query touches one entry. The Rust representation is faster here
for repeated queries. The output protocol assumes property identifiers,
action names and call-chain entries are nonempty identifiers or phrases.

## Final implementation and evidence

[observed] The later revisions supersede the pairwise guard scan and
uncached derive walk above. history.lsrk snapshots guard lists and prior
writes at arm entry. At exit it retains the common facts, merges write
alternatives and handles mixed send/assignment warnings separately.
memo.lsrk compares which previous writes are still possible for the
same derive, source site and field. Checking all writes can miss a cache
hit that a dependency-specific key would find. It avoids a separate
per-derive closure table. The repeated-derive case doubles the references
at each of twelve levels. The arity graph visits explicit props in
declaration order and injected channels in byte order.

[observed] Suggestions use immutable literal vectors, bounded to 32
distinct values before widening. The high bit tracks numeric negation.
An explicit expression stack carries the 4,096-step and 128-depth budget.
Two generations of slot and action parameter values converge before a
property is checked. Tests cover signed zero, lists, booleans, options,
latches, calls, arithmetic, unknown writes, cycles and exact drop messages.
The footprint walk uses an explicit active stack and stores one witness
chain per slot. The same walk uses different call and unknown-target
rules for suggestion frames.

[observed] The initial port passed all 456 oracle comparisons on optimized
native, sanitizer with forced checks, Pilot and Wasm. Three refusal tests
also passed under laser test. Every one of 32 isolated source variants
differed on a vector. Both targets had 3,109 Lean-approved sites and
1,192 residual sites. These totals include the joined dependency code.
The unmodified inline tests passed in stock and integration. The integrated
contract-lower run passed 205 tests with three ignored. The integrated
oracle rerun reproduced all 456 lines, including the inputs. A row at
rung 3 denotes this integration gate. Individual lower tests do not use
all the analyzer APIs.

## Dependency boundary and weak spots

[observed] At local merge a4758abd, vendor/types contains the unaltered
frozen schema and lead files. ca_http and ca_normal now use the real
ct_normalize_http_origin. The syntax snapshot still supplies the shared
schema, grammar tables, typed event selection and lexer helpers. The
base 003 snapshot supplies fields, number and text, including integer
rendering. Native scalar record imports alone cannot assemble the syntax
sums and nested layouts across both targets. The scratch join removes
import lines and changes one older syntax argument label from signed to
is_signed. It leaves every vendor source file unchanged.

[observed] Source parsing, typechecking, call expansion for retained
components, scoped operand enumeration and the original contract-types
reexports belong to the Rust dependencies of the adapter. The local K
input tree, scopes, request walk, handler metadata, action lookup and
argument-type fallback bridge the missing K producers. The Rust adapter
copies spans and projects syntax and checked types. It does not call a
Rust analyzer. The driver retains no Rust analysis bodies alongside K.
Records and enum shells copied by run.py preserve Rust API layout.

[inferred] The evidence is strongest for the supplied read-after-write
fixtures and weakest for large nested programs. 209 vectors are chord
decodings. There is one standalone resource-clock vector and one
standalone expression-slot vector. Inputs are predominantly checked
programs, with additional constructed states. Handler advice for a
complex argument lacking a complete declared type can fall back to
`<type>` where full contract-types inference might supply more detail.
Payload control matching, debug escaping of unusual Unicode, repeated
source spans and unusual synthetic trees deserve independent checks.
Output text assumes no embedded NUL in diagnostic fields. The transport
uses u32 offsets and reserves the high bit of literal references. The
working model targets documents smaller than 2 GiB. Deep branches can
consume substantial space for cloned histories. Suggestion writes
revisit shared callees. There is no claim of exhaustive equivalence.

## Failures and fixes

[observed] With base 003 the syntax call failed with
`[LSR0109] named argument \`signed:\` does not match parameter \`is_signed\` of \`base_digits\` (possible swapped arguments!)`.
The build-only label adjustment above fixed it. The grouped mutation
run initially stopped at seed 19 with `AssertionError [ERR_ASSERTION]:
trap 3`. The intentionally wrong set head read data from a previous
Wasm case. Clearing the workspace region used by the vector made it
match the fresh native loan. The seed now fails with `MISMATCH 3 18`.
A trap alone cannot satisfy the mutation check. During authoring,
invalid oracle examples returned `syntax-method-form`,
`syntax-legacy-boolean-op` and `type-arity`. Corrected inputs use
`[1, 2].length`, `&&` and a legal number of explicitly bound arguments.
No supplied fixture or test was edited or suppressed.

## Page-clock baseline

[observed] [Raw paired samples](oracle/page-clock.txt) are from
`./check.sh bench`. Nine pairs alternate launch order in fresh processes.
Each measures 5,000 optimized check_all calls on the same checked page
whose next expression depends on the clock. Rust starts with Checked,
K with the corresponding 1,238-byte document. Output and workspace
allocation are timed. Input preparation and K-to-Rust reconstruction are
excluded. The medians were 5,660,500 ns for Rust and 5,240,208 ns for K.
Median whole-process peak RSS from wait4 was 4,571,136 bytes for
Rust and 4,210,688 bytes for K. RSS includes startup and preparation.
The first separate-process draft printed vectors before the benchmark
branch. Moving that branch to the start of main removed the extra work.
These small shared-host samples establish a baseline only.

## Pre-audit rerun

[observed] At merge e1c90be60, the compiler checkout containing the
executable reported 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe. The
environment's K_PIN was stale. rustc --version reported 1.100.1
(20ddd0171 2026-11-25). SILENT-FINDINGS has no entry for this crate.
No local or vendored K file contained f32 literals. The initial rerun
passed all 459 tests and the previous integration gates.

[observed] A full git archive of 6353d105c passed the portable check on
macOS arm64 with the lane variables unset. The archive was compared with
the original crate directory after the run. No tracked input changed.
The new compiler works with the system archive tool. Python wait4 now
collects child RSS, converting KiB to bytes on Linux. A Linux machine
was unavailable for execution here. The committed oracle/vectors is a
plain text record of the stock Rust stream. A full check reharvests it
and requires exact equality before trusting it for replay.

[observed] The K-only run from the archive passed with RUST_TREE,
CARGO_TARGET_DIR and EXACT3_BASE unset. A separate build of the generated
C backend with an entry trace recorded 201 of 204 analyzer functions.
The missing entries were ca_function_args, ca_module and ca_permitted.
After adding a user-defined identity function and twenty source/origin
pairs, all 204 ran through the original inline tests, lower tests and
adapter vector replay. The traced replay produced the original bytes.
No trace is present in the ordinary tests, timing or deployed ABI.
Reference line counts use newline counts, giving 5,438 lines.

## Refusals and precedence

[observed] The adapter previously narrowed span identities and visit
counts. Span IDs and serialized lengths now require checked conversions.
The sign bit used by the value analysis limits document offsets to
0x7fffffff. K tests cover the largest accepted value for each buffer,
the first value above it, a malformed document combined with a short
workspace, and an unsupported operation with and without workspace.
Action visits use the low and high words of a 64-bit count. A caller
footprint with usize::MAX visits round trips through the verdict API.

[observed] Eighteen stock calls on malformed public Checked values
captured the panic text for both entry points. These include missing
tables, two missing fields together, missing action props and a
reference to an absent component during arity analysis. K signals
the failure and the adapter raises it. Ten more pairs cover diagnostic
order, including root props, a live sequence clock, duplicate arguments,
bad handler shapes and types, unknown components and misplaced controls.
The full stream now includes every diagnostic ID in the K analyzer.

[observed] Handler arguments uncovered a mismatch at vector 33 during
development. The hint for 1 + n was <type> instead of number. The K
fallback now follows the left operand of a checked addition. Nested
additions and string concatenation have regression vectors. The broader
type-inference limitation described above still applies.

## Mutation campaign

[observed] Ran kmutate on each of the 36 local implementation files,
seed 1, default maximum 40. lib.lsrk had 39 candidates. The initial
1,439 edits yielded 982 refusals, two outer timeouts and 455 survivors
with the then-committed 495 vectors. Of the 982, 931 differed on bytes,
13 tripped an execution assertion, 14 failed compilation and 24 hit
the inner process timeout. A second 40-edit run on the updated advice
module with 547 vectors yielded 31 mismatches, one inner timeout and
eight survivors. Treat timeouts as inconclusive for output equality.

For a direct independent run from this directory, use the following
command for each file. The replay command joins the copy, compiles it
under Lean for Wasm and compares oracle/vectors. If it matches, the
command runs the private K tests too.

```sh
kmutate actions.lsrk --root . --run 'python3 -B oracle/replay.py'
```

[observed] To share compilation during the survey, a preliminary pass
collected each edit in scratch. This pass was excluded from the counts.
The batch builds carried an explicit selector through K calls. Each
variant used the corresponding changed function body or tag constant.
Unchanged functions were shared. Each batch had to pass at selector
zero. The replay command joined each kmutate copy and keyed the compiled
variant by SHA-256 of the complete join. The cache contained modules
and selector numbers only. Each copy ran Node against its own committed
vectors. Uncached edits built individually, including malformed range
operators. The first grouped builds reported "expected exclusive upper
bound '..<'", "group mixed and/or expressions in indexed while conditions"
and a failed Lean cutpoint in ca_merge_values. Those edits were routed
to individual compilation. The default replay requires no batch cache.

[observed] The [follow-up table](oracle/mutation-followup.tsv) records
the initial survivors, both outer timeouts and the follow-up advice run.
Three edits are equivalent at the public API. See
[mutation-survivors.tsv](mutation-survivors.tsv). Each other row points
to a test. This is follow-up testing, not a claim of a second exhaustive
kmutate sweep. The tests include all wire tags, negative literal equality,
guard cloning, memo links, witnessed writes, set order, identifier rules,
requested capabilities and HTTP normalization with insufficient output.

[observed] The private decision fixtures are white-box regression cases.
Each JSON line names a module, source line, lookup or operand names and
rows of expected boolean followed by operand values. They were derived
from the pre-edit conditions, sampling lookup alternatives and values at
and around comparison boundaries. The harness substitutes these values
in the current K predicate and executes it on the three test arms.
These isolate the decision from its input producers. They supply no
independent evidence of Rust equivalence or reachability. Update their
line locations when moving code. In a separate sensitivity run, three
initial matrices missed combinations in basic, shortcuts and walk.
Adding joint cases and the negative signed count from base_digits
resolved these misses. All 425 changed predicates tested in isolation
then differed, including multiple placements of repeated operators.
A separate private test build rejected 39 changes to tags, return
values, indexing and shifts. The two callback dispatch changes and the
keypad order change each differed on focused Rust vectors with a passing
unmodified control.

## Clean archive result

[observed] At 6da84f4f5 the full, K-only, standalone replay and benchmark
commands passed on macOS arm64. The final archive matched a second
extraction byte for byte under diff -qr. The K-only and standalone
runs had RUST_TREE, EXACT3_BASE and CARGO_TARGET_DIR unset. Both Lean
targets checked 3,141 of 4,339 sites, leaving 1,198 residual checks.
The 567 vectors and 345 private tests passed all three native test
arms. Wasm and the ordinary and traced adapters matched the same 567
vectors. The trace recorded all 208 local K functions. Both original
crate tests and 205 dependent tests passed, with three ignored upstream.
All 32 built-in mutations produced byte mismatches. Linux x86-64 was
unavailable for testing in this lane.
