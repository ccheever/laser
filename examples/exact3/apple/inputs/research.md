# Apple inputs study

## Deadline

The first differential uses the exact Deadline declaration and arm
function extracted into a scratch Rust unit. The harness harvests the
four explicit arm calls in tests.rs and adds suspension readings,
boundary values and a deterministic 32-sample sequence. The linked
comparison separately resolves exact-apple-inputs with Cargo. The K build
uses the unedited engine/api types and no Rust source.

The first seed run reported `4 seeded, 3 refused, 0 timed out, 1 SURVIVED`
for wait >= 0 changed to >. A new input (-0, -1, +0) then gave
`FAIL test_ai_deadline_11: pilot=Ok(0) arm1=...0 0 arm2=...0 0`,
49/50 passed. Rust's leeway was positive zero. The strict comparison
now selects positive zero for either sign of zero. The same edge is
covered for tolerance. Both optimized and debug reference copies agree.
Nonfinite readings exercise the unordered branch. NaN bit conversions
in K canonicalize payloads. Input NaN due times are outside this sample.

Lean checks the two stores. The caller loans two output words and
unpublished cells stay untouched on absence or short capacity. The
output pair, unlike the optional Rust value, needs a capacity check
at the ABI. There is no heap allocation in either deadline computation.

Nine alternating pairs of 500,000 calls each follow (Rust ns, K ns,
digest after the call count). Rust inlines the extracted function.
K includes the generated FFI boundary. The first benchmark's rotating
XOR cancelled to zero over a repeated cycle. This rerun uses a rolling
multiplicative hash. Neither shared-host scheduling nor a combined RSS
measurement isolates a speed or memory difference.

```
500000 4600333 92683417 17700575094605021184
500000 30949167 28385416 17700575094605021184
500000 4554833 73684459 17700575094605021184
500000 70483750 15795333 17700575094605021184
500000 72361375 60169500 17700575094605021184
500000 74384209 56668792 17700575094605021184
500000 40848291 36557375 17700575094605021184
500000 69051083 86760000 17700575094605021184
500000 71118541 106047791 17700575094605021184
             1949696  maximum resident set size
             1196392  peak memory footprint
```

## Captured operation boundary

The isolated engine supplies the first verdict, returns Idle on the
second run and can advance the recorded index independently. Rust runs
the original run_recorded, run_captured, drain and run_wake bodies.
The trace includes settle counts. Dialog vectors run the original batch
validator with a collecting callback and all pairs of action tags. This
is weaker than the production engine. It cannot prove the loader's clock
behavior or callback lifetime. The archive still owns C objects, error
formatting and macro expansion. Construction and field checks have
limited direct tests. The adapter overlay only replaces named bodies.

The fixed join uses API types and base 006 text validation. The scene
and loader type declarations and worker sources are unchanged dependency
snapshots. Only files listed in order are in the current K binary.
Apple session has no K sibling. The isolated Probe and SessionLoader
in oracle/edge.rs provide deterministic completions only in the oracle.
The crate still needs a real session, loader and worker for integration.

## Worker state and callbacks

The worker oracle reuses the original KeyCompletion, Recovery, Publisher,
Projection, receive_requests, admit_signal and publish_haptics code with
local typed payloads. It takes the key steps from worker_tests.rs, includes
zero and u64::MAX requests and varies cancellation overlap, retries and
the order of start, drain and cancel. The two queue classes have separate
ownership. A haptic batch is lent as bytes only for the append. A reply is
an opaque Rust value, so K returns a retention mask to apply before
publication. The cancellation scan uses quadratic worst-case comparisons
rather than the BTreeSet cost in Rust. There is no performance claim.

The K module projection has explicit capacity failure and ordered
compaction. The exact_mac_modules configuration still needs registration,
pending lease collection, Swift delivery and foreign payload destruction.
It has no default Rust test. The Mac identifier helper compares the
concatenated name bytes and slot boundaries. The Rust scene still owns
the frames. The wider worker retains mailbox and engine objects. Only
named adapter fragments execute in the mixed run.

## Fixture decoder and debug JSON

The parser consumes the base 006 pull stream. The source is a Vec of
serde_json Value, so every field, including ignored fields, is parsed,
and the last decoded spelling of a key wins. Prefix, method and body
occupy three spans per row. Only a terminal successful read publishes
them. Faults::new remains a loader operation. The decoder reports
missing field order, invalid input and capacity. It collapses JSON
syntax errors to one category. The private worker ignores failed
parses, so this loses diagnostics at the private function boundary.

An early run failed on `[{}]` with `left: Err(-1), right: Err(-3)`.
A four-byte scratch loan held fewer than six words. The caller now
reserves the input length plus one complete provisional row. The first
million-input run used the pinned serde_json library and unmodified
parser body with local Row and Reply carriers. It accepted 134686 of
1000017 documents, matching all successes, string bytes, row order
and refusal classes. Separate differential checks compared 1000000
field offsets and 1000000 image ranges. An early link of the debug
probe failed with E0277, multiple serde_core versions, when a build
dependency supplied serde_json. Using the matching target library
resolved it. All 24 debug cases matched the Rust JSON expression with
exact-model capability metadata, including u64 limits and escaped text.
The full check uses Cargo's artifacts and the actual loader types.

The initial worker mutation run reported `SURVIVED worker.lsrk:119
kind==2 -> false` for the maximum-content width. The added measure
case covers all three width variants. The JSON build stages sibling
modules under the build root because repository-relative imports fail.

## Apple session and worker integration

The shared branch gained a partial Apple dependency during this trial.
The original oracle has test-only stand-ins for SessionLoader, Engine,
Notice and CapabilityInfo. They control completion traces without
executing user code. The mixed pass uses the real Rust types. The new
dependency supersedes the absence noted above. Its unchanged link
selectors now choose registry opening and list flags. Rust installs the
row matcher. The formatter and header construction come from the K
engine API. Engine worker has its own port. A second pass uses its K
queue and unmodified host driver. The first keeps the Rust dependency
to isolate input changes.

The fixture stage initially failed with
`TypeError: 'NoneType' object is not subscriptable` because I searched
for a closing brace in a K function. Both JSON mutation runs consequently
printed `the command does not pass on the unchanged copy`. The extractor
now stops at the block separator. The update also caused
`AssertionError: vendor/engine/worker/capacity.lsrk` until the new worker
sources were copied unchanged. The first module fault run reported
`SURVIVED worker_modules.lsrk:71 or -> and`. The added short state and
empty stamp checks reject that fault. Separate queue tests cover drains,
live stream stamps, multiple starts and cancellation before delivery.

The Mac projection compares complete identifier sequences in borrowed
buffers. This preserves prefix and Arc reuse decisions but copies even
a fully shared sequence. The module adapter uses triples for live rows
and notices and moves typed capabilities into the order selected by K.
Compaction is linear, including stamp relocation. The original stores
live IDs in a BTreeMap. These choices favor a simple testable ABI and
may regress allocation cost. Time and memory were measured only for
the deadline workload. No measurements cover an interactive window.

## Scheduling, diagnostics and seeded faults

The input worker's run, open and resize operations now drive a K cursor.
It requests a new-input reset where applicable, fixtures, a clock sample,
the engine operation, settlement, forgetting and a final metadata refresh.
A failed open skips settlement. A resize skips forgetting. A reused wake
counter wraps on publication. Close detaches the wake before the optional
join. Tests check the effect order for each configuration including
module and window hooks. These order tests are private K tests. The
Rust tests check externally visible effects of the linked paths.

The fixture mutation changing the event comparison in
`if event==2 and depth==0` survived. Only the root closing bracket has
depth zero at that point. I removed the redundant comparison. Debug
mutations at lines 27 and 45 let malformed packets through. The new
cases check descending and out-of-range offsets, shape and tag failures.
The first try used a reserved binding name and failed with
`[LSR0002] expected binding name; found out`. It now uses packet.
The comparison of the cursor against zero at line 74 also survived.
See mutation-survivors.tsv for the prefix-length argument and the exact
mutation. The check rejects all other survivors and all timeouts.

A compiler update during the port changed the proof counts. The
remaining run-time checks include slice reads through caller-supplied
lengths, JSON offsets and additional imported worker operations. A
site count is not an assertion of semantic equivalence. The command
records use the actual compiler environment and Rust toolchain.
