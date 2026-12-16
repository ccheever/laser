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
The 82 groups passed optimized, ASan/UBSan, Pilot and Node wasm32. All 19
hand-picked source mutations were refused, including a disabled exact-key comparison.
Lean approved 1,600 of 3,630 sites, leaving 2,030 residual checks. The earlier
1,722 approvals were over the older model copy; the refreshed join has more
sites and fewer proofs. A 32,768-word
test arena stopped the Overlap transcript at a growth request. The fixed replay
test now supplies 65,536 words. The real adapter grows on demand.

The unmodified explorer tests pass through the adapter. The test target of
exact-model is a direct source consumer. At model/src/lib.rs line 19 it includes
explore/src/search.rs. All 58 tests passed, including all 48 seeded faults
and their single-deletion minimality checks. The depth-three exhaustive gate
counted 7,589 states and 45,652 edges. It also repeats 80 steps per fixture.
The binary comparisons check stdout bytes and status on 67 invocations, including
default model exploration, bad arguments, missing and malformed schedules and
the entire mutant report. The original CLI invokes Cargo, so a scratch launcher
adds the required offline and locked flags. The adapter invokes the same model
test via its K-linked executable. Thirteen further process fixtures within
that count substitute the same missing executable, failing exit, malformed
output or boundary count for both invocations. No real test is replaced.
A separate copy containing zero Rust files passed the 82 groups on all three
arms and wasm. The 320 joined definitions were unique and all call names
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

The vendored model sources equal the published model port byte for byte;
the check fails when they drift. Until this round they were an older copy
(taken at 4a7973358). The refreshed copy adds app.lsrk, which engine.lsrk
now calls, and every replay vector still passes. They provide proposal evaluation, parsers,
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

## Compiler updates 4 and 5 and independent checks

The compiler at 91ed8193 approved 25 more sites. Residual checks cover
1,036 bounds, 784 arithmetic operations and four division checks. The
largest groups are in ex_eval, ex_before and breadth-first exploration.
These checks remain active. There are no dynamic eq_at calls, signed
slices, floating-point expressions or large fixed library arrays.

The checked Pilot rejected 237 of 239 mutations across all six local
sources. At an exactly exhausted destination, six words cannot fit.
For the diagnostic selector, both divisors select exactly 1252 through
1299 after the modulo guard. See mutation-survivors.tsv. The new tests
exercise partial stores, retired owners, spent ticket positions, queue
and recovery failures, nested trace lookup and alternate search roots.

Each of the four binding bypasses broke the adapter comparison. Seed 731
generated a million examples each of option lists, schedule files,
mutant-test output, traces and request records. The harness uses the
original option and process parsing blocks, stopping before expensive
model execution and supplying the captured output directly. It compares
schedule text, metadata and exact error JSON. Trace and request tests
resume the real replay controller at its input completions and compare
against the Rust parsers and canonical writers. Cases include malformed
UTF-8, whitespace, controls, numeric overflow, truncated fields, nested
waits and missing counts. No serde derive or vendored base file is used.

## Audit response and compiler update 7

An outside audit (AUDIT-RESPONSE.md) found no wrong answer. It did find
test gaps: a region guard tested on one side only, and a refusal vector
that checked fewer words than its comment claimed. On 3214567e the check
passed 264 groups on three arms and wasm32 (207 Rust vectors and 57
transcripts of the model's own tests). Lean approval is unchanged at
1,600 sites, with 2,030 residual. [observed, evidence.json]

The default kmutate sample of 40 per file hid most gaps. Its result
stayed at 237 of 239, while a 150-mutant sample began at 88 survivors.
Rust-answered vectors cut this to 26. Twenty-two are law clauses or
scratch requests that no generated subject reaches. Four are recorded
as equivalent. The largest single source of new vectors is a
perturbation harness. Its subject bends one reply in one of 44 ways, in
chosen press modes or subjects. In 40,920 runs K equaled the stock
explorer. [observed] A one-word scratch offered before each request
made K trap. The explorer relies on a scratch size checked in an
earlier call. This is safe under the adapter, which only grows regions.
A caller that shrinks a region between calls gets a trap instead of a
request. [observed trap; inferred contract]

Schedule validation remains quadratic (AUDIT F2) in the vendored model
port. The vendor gate rightly prevents a local fix. [inferred cause from
reading model_row and model_last]

## Baseline

Each pair builds 20,000 ordered command lists for the same post-setup Subscription
observation. Both return owned vectors. The K side includes packing and export.
The harness checks exact equality first and alternates execution order.
Raw nanoseconds on the shared arm64 Mac follow.

```
Rust,K
2230000,31389125
2198833,13539000
8904458,10611500
2278708,8081958
19945583,7734000
2276125,14788458
```

Combined process peak RSS was 2,392,064 bytes. Separate peaks were 2,211,840
bytes for Rust and 2,342,912 bytes for K. These measurements include startup.
This workload was slower through K. It cannot establish full-search timing
or the peak memory of a deep frontier.

Scheduling noise was substantial. Median times in nanoseconds were 2,277,417 for Rust and 12,075,250 for K.
