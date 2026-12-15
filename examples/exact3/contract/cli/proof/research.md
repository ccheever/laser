# Proof emitter experiment

## Scope and ownership

This experiment replaces Lean term generation for the three assigned
modules. The adapter removes the original lean.rs, components.rs and
sharing.rs from a scratch copy before compiling the K-backed tests.
Shipping Rust and all tests stay unchanged. [The interface](README.md)
describes the loans and [the join](NOTES.md) describes the group boundary.

A Rust string writer was the first slice. The first development probe
extracted that function to test the link while Cargo built. All retained
differentials link the pinned contract crate. The final implementation
validates input, counts escapes and copies once into caller storage.
Capacity refusal leaves the literal loan unchanged. For compound terms
only the returned successful prefix may be observed.

The directory and layout graph examples informed the ownership design.
No source came from those examples. [Snapshot 006](vendor/base/text.lsrk)
provides byte ordering, UTF-8 validation and scalar decoding. The paths
group's [root module](vendor/paths/root.lsrk) supplies cli_parent. These copies are unchanged. The separate native query
library stages unchanged source from the lower group, its syntax
dependencies, plan types, plan source predicates and base 006.
It resolves argument slots, attribute targets and runner-owned sources.
Its build approved 585 sites with 362 residuals. The 172 packets and
reference answers remained byte-identical when those Rust calls moved
to the K library. K uses local code for decimal and raw-bit hexadecimal
printing, format substitutions, list separators, framed pairs, lossy path
display, shape traversal and ordered insertion. No platform floating-point
calculation is involved.

The checked projection borrows the type checker's facts. K reverses each
new suffix of an arena of pending jobs to visit children in source order.
It validates references as they enter the worklist. It emits a trial body
to learn about localization and shape use, searches that body for the
same quoted names Rust uses, follows types transitively, orders visible
rows, then writes the header and body. Payloads take precedence over a
same-named shape. Component declarations reset their preorder counters.
A separate walk computes typed zeros for inactive enum fields. The first
refused row identifies the source span via the adapter. Mutable state is
call-local. No global cache, borrowed pointer or live job crosses an
effect. Native shared record imports would still leave the mutable arena
and private state in one compilation unit, so the source join remains.

Rust supplies checked AST and expansion rows, span associations, prop and
field type queries, the standard library signatures, format records,
and the semantics of the compiler callbacks.
These operations use contract-syntax, contract-types, contract-lower,
exact-plan and the CLI driver. Their full K interfaces are not joined
here. The projection is large and visits more input than some writers
need. The OS performs requested reads and canonicalization. The host
provides error reasons, grows initialized buffers and owns the returned
Rust collections. The K request history stops on the first failure. The
adapter's synchronous calls do not model a cancellable filesystem lease.
The packet format assumes a checked producer. Malformed-row tests cover
several invariants without constituting validation of arbitrary bytecode.

## Correctness and limits

[check.sh](check.sh) rebuilds the oracle, re-harvests the cases, compares
the decompressed vector contents, builds K with Lean, runs all three
Laser test arms and exercises the Wasm exports through Node. Commands
and outcomes are in [evidence.json](evidence.json). The 259 tests include
26 strings, 31 types, 20 raw paths, 164 successful projections, eight
compiler refusals and ten private checks. The 41 positive documents
cover expanded, plain, component and sharing results. The negative
harness mutates checked syntax while retaining its type judgment, then
compares Rust messages, pass, ID and spans with K's code, message and
fault offset. The node and path probes also exercise failures that do
not arise in a well-formed expansion. Pilot has a 200 million fuel limit.
All 172 document vectors pass on Wasm. Standalone verification approved
801 sites with 123 residuals. Native and Wasm builds each report 931
approved and 196 residual sites including imported modules. Runtime
checks remain at residual sites.

The separate native sweep matched 1,172 successful answers. Ten inputs
need other context, including property scripts and external modules.
For two more documents the plain and component source entries refused
before emission, twice for an app-relative sound and twice for a missing
design axis. These four calls do not count as successful comparisons.
The public probe separately tests the driver path and compares successes
and errors together. It exercises eight APIs on 324 inputs plus four
missing-path calls. The final comparison with all three K dependency queries linked
matched 2,494 successes and 102 errors. The corresponding stock and
adapted output digests are recorded in the evidence. The compiler-suite failures are recorded separately
from the emitter comparisons.

The first mutation sample exposed untested conditions in type row
lengths, prop coercion, timers, statement dispatch, modal routes, record
shadowing, enum arms, raw identifiers, short sharing frames and cyclic
type references. The replay now includes the missing fixtures and private
misuse cases. The final audit samples three faults per implementation
file with seed 63. It also changes one observable behavior per file
and requires a test failure without fuel exhaustion. A build error
alone cannot pass this second test. Sampling leaves untested conditions,
particularly hypothetical malformed inputs and very large capacities.
This is partial evidence.

All twelve source fixtures and generated inputs in shared_derives are
included. The generator uses the Rust closures at the pin. Those eight
tests observe plan size, runner actions, ownership and call depth. None
goes through Lean. Replaying the inputs in the four proof writers does
not establish their runner assertions. The driver and runner are outside
this assignment.

## Cost

The named workload quotes the same 240 bytes of ASCII, controls and
multibyte input 10,000 times per sample. Each operation returns an owned
418-byte result. The release reference and optimized K use identical
input, checked for equal output before timing. Order alternates each
pair. The [initial measurements](oracle/baseline.txt) have median times
of 7.70 ms for Rust and 16.17 ms for K. In the [repeat](oracle/paired.txt)
Rust ranged from 7.79 to 13.00 ms with median 8.99 ms. K ranged from
11.54 to 19.29 ms with median 13.55 ms. K was slower in all 14 pairs.
The repeated run on a shared machine shows substantial variation. These
measurements include dispatch and the host-side copy. They do not isolate
the compiler from the algorithm or demonstrate integrated performance.

The Rust string reserves 484 bytes. K uses a reusable initialized 962-byte
loan and copies the successful 418 bytes into owned host storage. The
literal routine allocates nothing internally. The document walker uses
eight bytes per live job and four per shape index, plus arena overhead.
The largest input packet in this replay is 408,388 bytes. The projection,
span map, growing destination, and two visits to the body are additional
costs. Whole-program peak memory and timings remain unmeasured. Keep
shipping Rust. A future integrated measurement should reuse checked views
and compare direct emission against the cost of building the projection.

## Authoring friction

The known recursion limit led to an explicit stack. Combining name scans
and transitive closure in one loop nest failed the Lean cutpoint check.
Separating seed discovery from the worklist passed. Named arguments are
required for adjacent like-typed parameters. Arena writes use indexed
assignment. The native SDK needed a Darwin linker selection shim, and
the release oracle needs Cargo LTO disabled and the abort panic strategy
when linked with rustc. The fixes keep all checks enabled. No compiler
change or independent review is claimed.
