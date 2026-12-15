# Comparison and shrink experiments

The original shrink.rs implementation runs unchanged with deterministic
external driver, predicate, compiler and check responses. The harness
copies its private implementation into scratch, exposing only two
additional test functions. Each trial compares original and adapted
output, attempt count, retained indices, seen lines, callback order,
submitted events, delivered steps and error propagation. The fixtures
are oracle inputs only. They are never linked into the crate adapter.

One million jobs completed with 2,182,197 candidate decisions on
successful jobs. The sixty committed traces start with the authored
clock and inserted landing from the original unit test and also cover
empty jobs, both deletion loops, failed delivery, failed compilation,
a check error and repeated normalization. A carry test takes the K
count through the 32-bit boundary. Each of five adapter bypasses was
detected. All eleven selected mutations failed a replay. One additional
seed that replaced ceiling division by division plus one stalled at
width two. I terminated the mutant and added a timeout to the harness.
The selected width fault instead forces width one immediately.

The real driver and compiler run in the full crate check. The original
test source, fixtures and recorded digest remain in place. The shrink
controller has no OS requests and never retains a borrowed slice between
calls. One output cell identifies each original event. This representation
supports the host ABI's u32 slice lengths. Attempt counts use both words.

## Comparison

The original lib.rs is read at test time. The oracle exposes its seed,
comparison, projection, omitted-step and chunk functions verbatim, making
private functions visible in the scratch harness. The fixture collector
invokes all seven original comparison tests and records both inputs and
the Rust verdict for each call. The same cases also run through the
unmodified crate tests in the root check.

Raw element boundaries and physical lines have different meanings.
The missing-reply position, step boundaries and moved-module note use
raw elements. The first difference, unsupported comment and bound reason
use str::lines per element. Empty elements, bare CR, CRLF and trailing
newlines distinguish these cases. The earlier trapped binding is only
a fallback when no adjacent bound applies. QueueFull and TimerFireLimit
remain limits in the lead census but confer no exemption in comparison.

## Mutation follow-up

The raw forty-site samples are in oracle/shrink-mutations.tsv and
oracle/compare-mutations.tsv. Of the original shrink sample, 37 faults
were refused, two timed out and one survived. Flipping the width-one
terminal test or the initial empty-group test failed to terminate.
The survivor disabled saturation of the cursor at the event count.
A new direct high-index test exercises the last u32 index without
allocating an enormous case. The comparison sample rejected 38 with
two survivors. The added short output and non-handler prefix tests
exercise those exact cases. Each check now seeds all three survivors.
A separate selected boundary fault changed <= to < for a moved answer
at the exact missing-reply position. The added Rust vector places both
at the beginning of the first step.

The post-fix run rejected twelve shrink and fifteen comparison faults.
With the two new guards and the equality case, 62 shrink and 84
comparison tests passed per native arm and in Wasm. One million
generated jobs, one million observation pairs, one million seeds and
one million projection inputs matched. Six verdict-adapter bypasses
and five shrink-adapter bypasses failed the differential comparison.

## Property companions

The sidecar module directs stat and read requests, recognizes the exact
corpus component, computes the test filename, validates the bytes and
controls refusal matching, exploration fallback, script dispatch, failure
attribution and announcement order. The shim uses Rust to format the
selected messages, to adapt errors and to invoke the contract, property
and script APIs. contract/cli/src/properties.rs remains untouched in its
own port. Keep this row partial. No local parser substitutes for it.

The isolated test runs unmodified Rust implementations on real scratch
files, providing controlled results at the external APIs. It compares
all outputs including diagnostics, announcements and order. The Rust
path oracle revealed that corpus/..a becomes corpus/.. while the same
name with a trailing slash becomes corpus/..test.contract. Both are now
in the fixed replay. One million generated path, directive and workflow
pairs passed. The first fixed-vector pass contained a fixture collision.
The tenth successful script was using the same index as a deliberately
failed script, contaminating the read-refusal field. A distinct sentinel
keeps the original error test and separates those outcomes.

The forty-site mutation sample rejected 36 directly. Two new capacity
tests check exact-fit and short buffers, along with a leading newline
before a directive. Four selected mutations repeat all four survivors.

The separate crate-level fixture pass ran both implementations on the
16 program files in the real properties corpus with their contract
parser, compiler, observer and evaluator. Eight had successful companion
results. The harness compared 32 observation checks with and without
announcements, including empty traces. The other file outcomes were
also compared, including absent files and errors.
