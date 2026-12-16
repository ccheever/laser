# Forma server port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-15

## Method

The primary section workload frames a short JSON transaction from a
fresh cursor and returns owned bytes. Both implementations allocate
and validate the bytes and consumed position on each iteration. Run
20,000 calls per arm, alternate first arm, keep the first pair for
warmup and report the median and range of paired ratios for the
other eleven. Compare a second Rust run for noise. Include returned
capacity and persistent cursor size. This measures the shipping reader
against K plus its Rust loan adapter. A win would also require the
integrated CLI and all primary workloads to beat noise with matching
ownership. Keep shipping Rust pending those measurements.

The section follows LLP 0041, Parallel handoff, and LLP 0041.004,
Conversions. The fast path uses u32 slice offsets. Streaming avoids
computing the sum of two unbounded byte counts. The branch on capacity
keeps retry explicit as in LLP 0037, Where writing the port took attention.

## Line reader

[observed] All 69 Rust vectors agreed on three arms. Lean approved 11/20
sites and retained nine dynamic checks. The first harness generated negative
EOF consumption for short final chunks. Capping the generator's offset at
the actual input length fixed the rejected tests without changing the oracle.
The 101-byte transaction retained 101 bytes in Rust and 102 plus 12 bytes of
cursor in the adapter. The median paired K/Rust ratio was 1.99
(range 1.50 to 4.47, see samples.txt). The second Rust arm also varied.
The adapter repeats the scan on growth, a possible contributor. No language
change follows from that additional work. Consider pre-lending space at
the integration optimization pass. No independent reviews were run under
the lane restriction. Astra, Fable and Neon seats remain open.

## Commands and protocol

[observed] The pinned CLI accepted EXACT_ROOT pointing at the isolated
reference tree. Without it the CLI exited 2 before Forma dispatch. The
harness links the original contract rlib, executes that binary, and
extracts read_line, digest and marks_only unchanged because they live in
private binary modules. Base snapshot 007 supplies UTF-8, SHA-256 and
JSON. The emitter contributes packed strings, JSON writers, command
entry points and the marks-only predicate. Stage those files only once
when joining the groups. The scalar protocol tag and fixed output loans
need no shared record changes.

[inferred] The two-word command result avoids constructing the rest
vector. The adapter still converts argv to the emitter's format. K can
scan UTF-8 and all JSON tokens to choose a method. The Rust Value consumers
still deserialize the same bytes to read method-specific fields and report
serde diagnostics. This double parse is a likely regression. The cost
has not been isolated. Keep that boundary experimental.

## Staging and recovery

[observed] The joined native build approved 982 of 1,518 sites. All
173 reference vectors and 43 private tests passed optimized native,
sanitizers, Pilot and Wasm. A separate journal run passed 32. The
vectors include 32 seeded combinations of edits and seen and required
revisions. The Rust harness uses the original stale expression and
BTreeMap iteration order. Three journal vectors include empty and
multiple rows, quotes, a newline and multibyte text. The private tests
include 27 commit traces. The overlay deletes the original commit and
complete_or_exit bodies and replaces the recovery classification.
No real crash is induced outside a test's private app.

[observed] The state machine uses 32 bytes of ticket storage per write.
K uses initialized buffers for ordered output. The first adapter used 2,048 bytes of queue scratch
plus Rust retained records. See the owner experiment below. SVG sorting inserts IDs into
the output prefix and takes quadratic moves for reverse order. The
packed comparator is lexical on OS bytes. Rust Path ordering normalizes
components, so paths with equivalent but differently spelled components
need further comparison. Required strings are already ordered by the map
at the input boundary. K makes two separate stale passes to retain the
same repeated file in both passes. There is no per-request sort in K.

[inferred] A typed internal cursor may be more readable than a mutable
word array for commits. The shared records in PLAN.md already specify
tickets and replies. Trial conversion to that existing record once
the joined host owns outstanding request lifetimes. A new language
feature is unnecessary for this experiment. The write adapter still
combines some host operations, for example opening and syncing one
temporary file. Its holds, directory walk, error formatting and loader
are Rust. Do not replace shipping code based on these traces.

## Mutation findings

[observed] An initial sample rejected all 40 framing changes. The
command sample missed a last-path check and a redundant single-argument
import bound. An explicit early return and three flags without a path
now exercise those cases. An import with explicit null sources was
absent from the first request sample and is in the new vectors. The
initial scanner audit had to stop one nonterminating mutant. Those
results predate the final joined sources. They confer no rung on the
new build. Keep the source and vector hashes with each fresh sweep.

[observed] The final sweep used seed 173 and 40 faults per file. The
first stage refused 227 of 240. Five extra boundary tests refused 12
more. The mutation table omits column offsets, so the follow-up checked
both comparisons on the SVG line and all three disjunctions on the
admission line. These give 15 observed rejections for 12 seeded edits.
The protocol's initial object value is overwritten before use. See
mutation-survivors.tsv for the control flow proof. No timeout counted
as a refusal. All 19 initial bindings produced an observable difference
when bypassed with a default result. This checks value dependence only.
Substitution of a full Rust implementation at each call site would need
a separate ownership audit.

## Host and producer boundaries

[observed] Stock and both adapters passed 79 selected cases. The final
adapter enters K for 73. The other six go straight to library APIs.
The full suites had identical failures after retrying unreported cases.
The dependent exercises the library. No dependent test establishes a
call into the binary. The selected Rust tests use only the native
adapter. All three laser test arms compare the narrower Rust vectors.

The stand-ins in oracle/adapter use Rust for the app param loader,
walk, checked graph, retained folding, editor, views, compiling and
diagnostic presentation. The emitter's four shared helpers come from
its own files. Local K provides packed argument selection in command,
admission sequencing and tuple sorting in admission, frame consumption
in framing, protocol dispatch in protocol, staged writes in journal
and stale and inverse order in revisions. The base snapshot supplies
the byte, JSON and digest kernels. A compiler record import cannot
replace the join of executable functions used here.

[inferred] Native extension and SVG order are safe to compare on the
ordinary fixture paths. A directory with a trailing separator or dot
component can differ under Rust Path semantics. Do not extend the claim
to those paths or to packets needing more than u32 offsets. Validate
these cases against the joined loader once it supplies origins and
package roots. Use the existing shared records for outstanding leases.
This section needs library and provider work. It establishes no
language change that would warrant a sub-RFC.

## Retained inverse owner

[observed] The directory and per-slot payloads now live in K. A record
import lets the owner name receipt and payload rows without maintaining
a Rust storage schema. The generated session lends bytes just during
calls. Successful consumption and FIFO eviction destroy the released
slot. The binary still supplies the PID and hexadecimal startup time.
Its editor expects owned Rust restore operations, so reading an inverse
still copies each field out. The pinned producers emit Restore here.
This boundary is limited to that operation.

[observed] The generated oracle extracts the writer and issue code
from the pin and compares identity, eviction, exact lookup, payload
and client choice across one million iterations. Separate section
comparisons exercise framing, digest, dispatch, stale and journal.
The dispatch and journal probes use serde values and the original
marks predicate. Only the Cargo runs exercise the entire methods.
No new entry accepts a floating-point argument.

[observed] history-baseline.json records eleven alternating pairs after
one warmup. Each arm issued and read 4,096 receipts including teardown,
retaining 256. The second Rust control ranged from 0.47 to 1.78 times
the first. K with conversion took 2.10 times Rust at the median and
1.61 to 2.90 across pairs. Peak process RSS was 7,503,872 bytes for K
and 3,899,392 for Rust. These are separate process peaks. The Rust
control extracts the shipping code. The full shipping binary has no
comparative measurement.

[inferred] The ordered arena shifts rows on eviction and the adapter
copies strings for the editor. Profile those costs in an integrated
run and compare a ring directory before changing the language. A
closed owner plus imported records sufficed for the lifetime checks.
Keep Rust. No sub-RFC is proposed.

## Direct base check

[observed] The fifth case in forma_serve_base calls a library without
starting the server. Its body is compiled verbatim with a test-only
exact_forma module. K supplies the Design to the original check_design.
The three sources exercise a literal, a base and an expression. Each
satisfies the original diagnostic assertion. This exercises parsing
and does not move semantic checking out of Rust.

[observed] The grammar, lexer, name and condition modules, types and
Rust reader come from exact-forma. The check compares their bytes with
the provider. Staging joins the four bodies behind their shared imports.
The reader uses the public types of the linked crate and caps growth at
u32::MAX. A seeded differential compares complete syntax trees and
ordered diagnostic values against the pinned public parse. It also
compares line contents, indentation and locations against the original
private lexer. Rust already enforces UTF-8 here. K dispatch tests cover
invalid bytes at the binary boundary. No change to the shared dependency
or its language is proposed.

## Paths, diagnostics and local designs

[observed] The CLI now uses the sibling parser for standalone and
parameter-only designs and for IR input. Its formatter emits complete
bytes or an ordered diagnostic stream. The separate Rust checker,
publisher and package fold still use external types. Comparison covers
the original Rust lines, parse and format on seeded UTF-8. Another
generator exercises command dispatch, modes, extension classification,
path ordering, SVG deduplication, eval output, IR choices, formatting
choices, summaries and two diagnostic filters. The command loops and
summary and eval formatting come from the pin with output capture and
simple field providers. Path comparison uses std::path directly.
Float values arrive as CSS text. No floating argument crosses this ABI.

[observed] The first comparison on unnormalized paths was incomplete.
The new key encodes root, current and parent directories before ordinary
components and escapes the two lowest bytes. Ties preserve the spelling
of the chosen source path. Input includes invalid UTF-8 and zero bytes
in synthetic Unix paths. This tests Path ordering without opening them.
A profile detector tried eq_at on a final one-byte fragment. Checking
the available bytes fixed the trap without changing the Rust oracle.

[observed] path-baseline.json compares 2,048 rounds of 32 tuples per
arm with ordering, duplicate removal and equality checks. The direct
Rust sort and dedup are the shipping tuple stage. K with conversion
took 1.27 times Rust at the median, range 0.91 to 2.12 for 11 pairs
after warmup. The second Rust arm ranged from 0.79 to 1.12. Peak
process RSS was 3,145,728 bytes for K and 2,736,128 for Rust.
Retain Rust. Profile path-key allocation and the order of moves
separately when the origin provider can join. No language change is
proposed for this library work.

## Direct slot timing cases

[observed] The two original timing tests pass with the lower group's
unchanged K snapshot and reachability code. Their relative include_str!
resolves against an unchanged fixture copy. K builds the chain index
and selects via the touched token closure. A separate differential
checks ordered messages including base reachability, repeated names,
all chains, both chains, one chain and an unrelated name. The input
lease is the library JSON. The harness remaps strings to integer IDs
for a single call and passes an opaque Rust payload for each selected
chain to the scale and diagnostic provider. Rust still loads and folds
the app. This native replay supports the test row only. The original
time limits are correctness gates and establish no performance parity.

## Direct import cases

[observed] The three direct tests cover six imports. Their original
bodies read the pinned CSS and JSON fixtures. The K grammar builds
the design consumed by each Rust importer. The replay also compares
the parsed edited design with Rust before compilation. All original
acceptance and refusal assertions still run. Including the three
base inputs, the direct runner requires fifteen K parser successes.
Only design syntax has moved at this boundary. The importers still
interpret the stylesheet and package and make their offers. Their
own K ports and their dependencies require a separate library join.
