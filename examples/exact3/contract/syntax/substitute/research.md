# Expansion study

The first slice used the four action names from the numbering regression,
seven boundaries and 24 seeded names. The 35 prefix lengths agree on
three builds. Flipping the separator test failed the replay. A zero-residual
native build omits the residual field entirely. The first harness also
searched for the Wasm LEAN spelling in the native log and exited early.
The corrected check reads the native CheckIr line.

[Paired samples](oracle/bench.csv) include a repeated Rust control.
Both paths borrow the same 321 bytes and allocate no per-call heap
storage by inspection. Median elapsed times for 350,000 calls were
934458 ns in Rust and 687042 ns in K. The control varies widely on
this shared machine. No shipping or parity conclusion follows.

## Expressions

The checked document loans support iterative scope entry and scratch
rollback. Substitution uses an explicit binder log, with free-name
queries on demand. The call predicate can observe every evaluation.
K asks for individual decisions and can recompute from the immutable
input and the replies. This avoids storing a host callback. It also
repeats work at the boundary and makes long lists expensive.

The first integrated substitution run passed 167 syntax tests and the
validation regression. Its initial projection failed to compile with
E0283 on a range endpoint and E0609 on the old items field. The codec
now uses typed u32 endpoints and the shared edges array. The combined
expression replay matched 30 substitution and 15 sharing vectors, plus
the 35 prefix cases on all arms and Wasm. Predicate decisions and call
count are recorded alongside the tree. The replay compares the shape
and cells of the result, preserving source coordinates.

## Derive resolution

The graph uses six words per declaration and one word per ordered pair,
plus depth-first scratch. Direct aliases are chased in a loop. A
placement frame reserves all mandatory lets before evaluating any of
their values. A strictness bit and a count saturated at two distinguish
exclusive branches from short circuits. The 57-tree replay and a
separate 168-case adapter run passed. The adapter constructs component
projections, while K decides which of the supplied fields count as reads.
The graph remains quadratic even for long sparse chains.

## Call expansion

The local pass reads a snapshot of the original actions, selecting the
first declaration on duplicate names. The lifted pass follows the marked
call path, tracking captures, curried reads and the outermost occurrence
of a repeated action. The collection search maintains separate block
and callee stacks. Both stages return their diagnostic list in first
encounter order. The host translates known static IDs and constructs
Cow, user-visible vectors and maps.

The four-file scratch replacement passed the syntax suite and validation
regression. A second run tapped eight group boundaries on both the stock
and adapted copies, leaving the tests unchanged. The 32,177 records
matched byte for byte. With calls to write during debug formatting the
stock unit tests took 174 seconds and the adapter unit tests took 117
seconds on this machine. The harness now formats a record in memory
before writing. These times measure tracing overhead and shared load.

## What the final checks cover

The [four rows](coverage.csv) use the existing grammar table, numbered
syntax types, tree field descriptors and walk cursors. No motion calls
occur here. store.lsrk implements the local document allocator, clone
queue and spelling builder. compare.lsrk compares the structure Rust
canonicalizes by removing spans and formatting the expression. It
collapses NaN payloads for that comparison only. The document carries
floating values as bits. There is no platform math call or external
Rust helper to replace. The runtime check uses the lead's two-module
build as a separate compilation gate. The adapter links the group
library. No other syntax group's Rust implementation is claimed here.

The [vectors](oracle/vectors.txt) cover 30 substitutions, 17 shared
calls, 12 derive cases and 21 action or diagnostic cases. One
additional K test runs all 35 [names](oracle/names.txt). Four
private K controls exercise storage, binder lookup, stack failure
and dispatch. The Node run covers the 115 vectors. The native oracle
also checks exactly 1024 and 1025 statements, derive depths 100 and
101, and lists with 4095 and 4096 elements plus their parent. For
every shared call case it compares the next requested spelling and
reply offset before supplying each answer. This catches two different
predicate arguments with equal answers.

The external Rust harness has no access to the private expression
occurrence in Span. It uses zero there and preserves all four public
coordinates. The in-crate adapter carries all five fields. The
[trace comparison](oracle/trace.py) records the selected inputs and
replies with Rust Debug, which omits the private occurrence. All
cases run in the integrated check. The full trace stays in scratch
and the [evidence](evidence.json) stores its hash and counts. This
does not turn every recorded call into a separate Pilot case.

The original suite called the resource builder just once per
environment. A [separate probe](oracle/private.rs) found that an
empty resource map attached after a nonempty one replaced the
earlier loan in the first adapter. The expected outcome name was
`resource#2` and the observed one was `value`. K now selects the
last nonempty table in attachment order. The same seven-case
comparison exercises marked calls with authored, curried and captured
arguments, an absent target, a cycle and both free-name projections.
The initial private probe build reported E0463 for exact_motion.
Passing the dependency search directories from Cargo fixed the link.

## Faults and remaining risks

The [seeded sweep](oracle/sweep.tsv) uses one fault per production
file, seed 1. It runs the unmodified copy first, then checks the
mutant with forced checks against the same vectors. Sampling leaves
many branches untested. Five directed source changes run separately
in check.sh. Bypasses at the adapter entry leave a selected operation
undone. The original test or private probe must detect the missing
work. These bypasses are confined to scratch builds.

The first sweep accepted four changes. They suppressed a failed row
allocation, skipped an argument count comparison, ignored a partial
statement count, and treated lifted actions as a file before dispatch.
The new controls use a full row loan, unequal argument counts, a
three-word stack for a four-word frame, and a file and an action list
with the same numeric ID. A forced positive free-name lookup ran
indefinitely in freshening. I stopped that trial and added a direct
negative lookup before traversal plus a timeout for the vector child.
The subsequent trial failed normally. After the resource change the
same seed in entry.lsrk suppressed the final failure guard. The new
test exhausts the range loan and requires the previous result to stay
untouched. All sampled changes were refused on rerun.

The adapter grows all backing buffers together and starts each retry
from the original tree. The derive matrix and the repeated predicate
walks can make large or sparse inputs expensive. A document exceeding
the portable handle or memory limits cannot be staged. Peak memory
and latency for complete expansions remain unmeasured. The prefix
benchmark above is the only paired timing result.

The final native run matched 32,177 trace records (93,095,101 bytes).
All 167 syntax tests and the contract-validate regression passed on
both copies. All eight skipped operations in the original suite and
three in the private probe were detected. The group build certified
832 of 2,264 sites with 1,432 residual. The joined modules certified
2,240 of 4,622 with 2,382 residual. Both targets built with RUST_TREE
unset. The extra refusal assertion was replayed separately on the
same build and reproduced the complete rung 1 and 2 evidence.
