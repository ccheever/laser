# Explorer port

## What ran

The two Rust tests supply the wire-reconstructed mutation schedule and exhaustive
Overlap search at depth one. The harness also runs a fault that drops the Delay
record, a posted prefix followed by a synchronous press and a zero-seed walk.
For each of the ten fixtures it compares one depth-one exhaustion and one
80-step walk at seed 4660 directly with the original Rust library. The latter
20 comparisons run during vector generation. Thirty ordered alphabets include
changed session IDs, owner order and generated keys. Thirteen CLI vectors cover
options, totals, a valid schedule and file failures.

A separate group checks all 52 search diagnostic strings.
The 49 groups passed optimized, ASan/UBSan, Pilot and Node wasm32. All 15
source mutations were refused, including a disabled exact-key comparison.
Lean approved 1,697 of 3,546 sites, leaving 1,849 residual checks. A 32,768-word
test arena stopped the Overlap transcript at a growth request. The fixed replay
test now supplies 65,536 words. The real adapter grows on demand.

The unmodified explorer tests pass through the adapter. The test target of
exact-model is a direct source consumer. At model/src/lib.rs line 19 it includes
explore/src/search.rs. All 58 tests passed, including all 48 seeded faults
and their single-deletion minimality checks. The depth-three exhaustive gate
counted 7,589 states and 45,652 edges. It also repeats 80 steps per fixture.
The binary comparisons check stdout bytes and status on 65 invocations, including
default model exploration, bad arguments, missing and malformed schedules and
the entire mutant report. The original CLI invokes Cargo, so a scratch launcher
adds the required offline and locked flags. The adapter invokes the same model
test via its K-linked executable. Eleven further process fixtures within
that count substitute the same missing executable, failing exit, malformed
output or boundary count for both invocations. No real test is replaced.
A separate copy containing zero Rust files passed the 49 groups on all three
arms and wasm. The 280 joined definitions were unique and all call names
were accounted for. Fixed arrays are confined to the replay scaffolding.

The ordinary Cargo reverse dependency exact-explore-engine passed 95, failed
6 and ignored 1. All failures are in tests/census.rs. The identical six fail
against the original Rust checkout. The diagnostics include a TOML parse
failure and an absent EnvViewport::resize_with_sample mapping. The full
script reports this and exits 1. The source dependency qualifies separately
as an integrated consumer. There is no claim that the engine suite is green.

## Ownership, limits and misses

The FNV-1a index, exact key comparisons, BFS queue, packed-list iterators,
explicit wait stack, alternating deletion buffers, xorshift64* and JSON
escaper are local. Command and observation storage is flat. A lifetime ends
by rewinding a scratch offset or releasing a complete loan. A large exploration
can retain a frontier, history and all distinct key bytes until root completion.
The fixed 1,024 hash buckets can develop long chains. The port uses u32 offsets
and fixed-width state words. It has not been stress-tested at the address limit.

The unchanged vendored model sources provide proposal evaluation, parsers,
canonical writers and storage helpers. The join uses oracle/order, excluding
the model library entry file. Plain integer record imports do not carry the
variable-length rows and mutable arena across calls. No external crate is
needed. The Rust host owns the generic subject, typed snapshots and its
model-facing serialization. K requests every prefix and checkpoint. The host
does not search, select a law, dispatch a retry or shrink a witness.

The transcript oracle records the K-selected dialogue with real Rust subjects.
Its final answers and failing prefixes are independently checked against the
unmodified Rust explorer. It catches changes to that dialogue after recording,
but it does not prove every intermediate call equals the Rust call order.
Text round trips compare canonical bytes and the rerun observation. They
assume the model text representation distinguishes typed values. The vectors
do not cover arbitrary malformed private buffers. A scratch CLI build exposed
a borrow across a status update. Capturing the output offsets before the
update fixed it. A second audit extended the failure detail range to keep
checkpoint decoder errors in the RecordReplay law.

## Baseline

Each pair builds 20,000 ordered command lists for the same post-setup Subscription
observation. Both return owned vectors. The K side includes packing and export.
The harness checks exact equality first and alternates execution order.
Raw nanoseconds on the shared arm64 Mac follow.

```
Rust,K
1850375,6451208
1547250,5282833
1538042,5978708
1761416,6109834
1801709,5990041
1828708,6408125
```

Combined process peak RSS was 2,293,760 bytes. Separate peaks were 2,162,688
bytes for Rust and 2,260,992 bytes for K. These measurements include startup.
This workload was slower through K. It cannot establish full-search timing
or the peak memory of a deep frontier.
