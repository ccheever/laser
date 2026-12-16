# Explore engine study

The host policy slice uses two literal guarded comparisons and a bounded
copy. Rust supplies the actual parse result, including the error spelling.
The oracle uses the two policies selected in tests/differential.rs, invalid
UTF-8-safe strings and deterministic bit flips. Base snapshot 003 supplied
byte comparison at the first checkpoint. At the first checkpoint 21 cases agreed on three builds
and Wasm. Six edits to tags and output bytes were refused. Lean approved
51 sites and left 32 runtime checks including the vendored module. Lean
alone does not prove that a tag selects the right policy. No Rust test
file is replayed on that evidence.

The initial compiler rejected fn parameters with LSR0005. Backend calls need an
explicit request interface. A preliminary unmodified test run stopped on
six census failures, including an unmapped resize method and a malformed
TOML seed. Keep these visible in the integrated comparison.

## Schedules and fixtures

K builds the complete unmerged sequence in its own output, keeping a
read cursor at the current frontier. The caller grows storage and retries
on a zero result. K replays every parent through vendored model and
explore_alphabet. At bound two the ten independent Rust digests cover
7,582 histories in order. A digest can collide. The integrated test also
consumes the schedules as commands. An initial edit to the setup predicate
hit model_setup instead of the BFS and passed. The retained edit names
the assignment and requires one hit. Both the setup and session changes
were then refused. Extracting one child copy and binding the read offset
resolved a Lean cutpoint failure. No new syntax seems necessary here.

data.lsrk contains the ten Contracts and the pinned catalogue bytes.
Both stream pairs are tested byte for byte. known.toml contains an empty
finding array and ignored gap rows. At the first merge only the base
TOML interface was available. The original ee_empty_findings recognized
the pinned production. The e1c90be60 merge supplied base/toml/reader.
ee_findings now traverses the real event graph, including nonempty arrays,
decoded strings, missing keys and wrong types. A private test checks
documents the immutable public catalogue cannot supply. Capacity and syntax
errors now have separate sentinels. This does not reproduce
the Rust diagnostic for arbitrary documents. ee_decode_schedule now uses
the vendored K model reader and publishes six-word commands. Rust converts
typed commands, holds opaque images and materializes the returned lists.
There are no checkpoint images in this embedded catalogue.

## Dependencies and local code

The vendor tree mirrors available production K from contract/{syntax,
types,analyze,lower}, engine/{api,core-engine}, explore, kernel/style,
model, plan and scene. It omits nested vendors, oracle code and test
trees. At the audit checkpoint, 593 vendored files
matched the providers or base snapshot 006. The update below records
the new provider and snapshot counts.
The TOML modules are from base/toml. oracle/order selects only the
reachable providers. The K build joins those files once and strips
resolved imports in memory. This graph must work for explicit Wasm too.
The shared base fields are declared once. Native plain record imports
do not transport the model's private structures or callbacks.

Local replacements for Rust containers are a ring buffer and sorted runs
in subject.lsrk, the history frontier and command translation in bfs.lsrk,
and the offset lists and slot mask in check.lsrk. These are specific to
this crate. The K model replays BFS commands, which are translated from
the six-word alphabet to nine-word model rows. Only the owner and capability
columns needed by explore_alphabet are projected. ee_prepare and ee_drive
issue provider requests. They cannot implement the missing compiler and
CoreEngine providers themselves. The adapter still uses real Rust
providers for syntax, checking, lowering, plans, engine, style, scene
and typed capabilities. This is a blocker for full replacement. No placeholder
returns success for an unimplemented backend.

## Timing and memory

The policy sample in oracle/baseline.txt measured 400,000 parses per
side including allocated errors. Ten alternating pairs put Rust between
7.64 and 7.89 ms and K between 10.11 and 10.69 ms. Linux reported 2,528
KiB peak RSS for both together. The control repeats Rust. FFI and the
extra error copy are included. This is a loss on a small workload and
does not estimate integrated performance.

The repeat with the refreshed compiler and same workload is in
oracle/benchmark-378c10b8.txt. Rust and K medians were 8.54 and 11.14 ms
respectively. Peak RSS was 2,504 KiB for the combined process. The samples
were taken on a shared machine. A slow Rust repeat coincided with one of
the slowest pairs. Treat these as raw baselines, with no attribution of
memory to either arm.

The run using Cargo artifact paths from JSON is recorded in
oracle/benchmark-steer.txt. The medians for 400,000 parses were
6.43 ms Rust, 8.14 ms K and 6.46 ms Rust control. Combined peak RSS
was 2,500 KiB. Shared machine load affected early pairs. The K median
was about 27% slower in this sample.

## Runtime boundary and private state

K receives the six-word command and offsets from the explore packer.
The adapter keeps the typed snapshot, plan, engine and capability
objects. K drives two independent model sessions for comparison. The control names, queue order, settlement directory, slot
updates, timer identity, reply encoding and revision changes run in K.
A typed Rust view remains necessary for direct mutation by the unit
tests. The compiler cannot call the generic Engine callback. The first
integrated run passed 95, failed the same six census cases and ignored the
same reader test as stock. That run still had Rust queue and barrier
storage. The subsequent build moved posted queue ordering, settlement
and turn publication into K. At that stage the pending capability FIFO
and binding objects still lived in typed Rust containers. I stopped that intermediate debug
search with SIGTERM after the provider refresh and reran the full suite
on the refreshed build. The interrupted run cannot establish parity. When changing the link
directory Cargo reused the previous build script output. The resulting
undefined laser_ee_queue and related symbols disappeared after invalidating
the script cache and tracking K_DIR in build.rs.

The reference projection uses a relocatable region in check.lsrk. Reserve
two work rows before a step. Reuse the waiting node as a binding when
the model releases its ticket. A discard clears the binding list head.
Keep retains old session tags. The public WrongSession verdict survived
a swapped cleanup predicate. The retention test now inspects private
binding and FIFO heads directly. This does not show reclamation of the
engine's own resources. The oracle grows monotonically until comparison
return. The caller loans 96 words plus ten per scheduled command.

The private harness opens a child of check.rs around the original Rust
implementation to observe expectation channels. It also evaluates the
original control builder and action formatter. The separate public
oracle links exact-explore-engine unchanged. The projection vectors
include verdict, releases, pending occupancy through later choices, call
order, writes, deadline and content. The gate vectors compare the
diagnostic on the real explorer alphabet and selected additional inputs.
They cover all regression and stream files as comparison prefixes, not
every variation generated inside every engine test. The adapter suites
supply the much larger population of actual backend calls.

## Mutation method and misses

The main driver first runs the joined library and every test unchanged.
For each targeted mutation the check requires a unique source match and
a nonzero failed-test count in the compiler JSON. It retains the selected
test functions, their transitively called functions and all declarations.
This reduces compilation cost but misses interactions with unselected
cases. Neither this list nor the independent sample exhausts the possible
edits.

The independent kmutate pass uses seed 1, eight faults per implementation
file, one worker and a corresponding group of committed vectors. The
selected groups also exercise the capacity and private state checks in
oracle/edges.lsrk. The first sample exposed five holes. An exact byte
loan went untested. Changing only the deadline could leave an arm stale.
The compiler stage tests missed invalid requests and normal termination.
A missing host could return the wrong refusal. Added small tests for
these cases. An earlier survivor changed a visibility initializer overwritten
on the first iteration and unread on an empty slice. The next sample on
the expanded code found a real miss. Removing the short state-key output
guard survived because only valid capacities were tested. The new edge case checks empty,
one byte short with a canary, and exact fit. Two range edits in an earlier sample changed
`..<` to `..<=`. Compiler rejection counts in kmutate. The targeted
mutation driver separately requires behavioral failures.

The Rust suite uses identical commands for reference and scratch. It
compares sorted test names and outcomes as well as counts. Results
are gathered in stages so Cargo compilation can overlap independent
replays. The wrapper waits for both runs before writing evidence. Test coverage
uses a conservative rule. Where an entire Rust test file calls the K
adapter, replay refers to the native adapter run. There is no separate
rung claim for those test files. Direct compiler probes, census, pure
Rust helpers, ignored inputs and mixed files receive no replay credit.

## Changes after the provider refresh

The callback reduction still gives LSR0005. The closed choices here
need no callback syntax. ee_mount uses a phase sum and returns the next
request to the host. ee_delivery_request uses a tagged record for
timer and direct completion, delivery, rearm and drain. Shown controls
carry offsets into a byte loan and engine node IDs. The waiting FIFO
owns a free list of stable indices into the typed capability array.
The ticket directory associates each index with its issuing session.
K selects retention on host end. Keeping capabilities preserves their
old session, so a foreign reply stays distinguishable after restore.

The subject and comparator now advance model_session in vendor/model.
The session and scratch loans grow on capacity refusal. A comparison
previews a copy and commits it only after the reference gate accepts.
Rust marshals commands and snapshots, including parsing the requests
section of a serialized observation, and supplies the original opaque
image when decoding RestoreFrom. Reconstructing a DurableState directly
hit private fields. The branch that reuses the image assumes waited
inputs are presses. The new Rust oracle records setup, a posted call, a
synchronous call, drain, end and restore on ten fixtures in both modes.
It compares the exact formatted record history. It does not exercise
arbitrary user images.

ee_sides and ee_finish_step track the first refusal independently on
each side. ee_report compares the Debug bytes of each supplied pair,
formats the channel and detail, and stores the step and text offsets.
Capacity refusal leaves the published prefix unchanged. Rust still
selects typed channel inputs, produces Debug text and builds the public
result. The adapter does substantial work in addition to conversion.

### Missing operations

Each production file still needs at least one external K operation.
The standalone probes use provisional handles to demonstrate missing
names. probe.py also checks the complete vendor inventory for each name.
No mock result replaces an unavailable operation.

| Source | Required provider | First affected Rust region |
|---|---|---|
| prepared.rs | cl_lower to produce a Plan from the checked Contract | 63–76 (8.0%) |
| fixture.rs | ce_new to build a platform-backed engine | 34–45 (8.1%) |
| host.rs | ce_take_calls to obtain real issued calls and capabilities | 138–144 (2.4%) |
| lib.rs | ce_deliver to submit a real capability to the receiver | 357–387 (5.3%) |
| check.rs | ce_turns to read independent engine effects | 672–685 (2.0%) |

These fractions describe the narrow affected blocks, including any
logic already in K. They are lower bounds on exposure to missing
providers. They cannot be used to give partial line credit.

## Previous evidence on 378c10b8

The build checks K_PIN against LASER_PIN when set and hashes the compiler
and Lean checker before and after the run. rustc reported 1.100.1.
The Rust harness finds libraries in Cargo's JSON output even when the
profile has no deps directory. The joined K needs no transcribed tables
at build time. The compiler enforces call resolution. The test and
production graphs are checked for duplicate declarations, nonliteral
eq_at needles, Slice[i64], arena_new and large local arrays. All needles
were literals. ee_measure multiplies two f32 variables. The new bit
test exercises rounding, signed zero and NaN by class. There is no
platform math dependency. The largest test function reserves 694,336
bytes of fixed arrays by source count. Wasm uses a 4 MiB stack. This
count excludes call depth and does not prove general stack safety.
The earlier combined Wasm check reported "wasm32 Lean certify gate
failed (1877/3758 sites Lean-certified)" before the payload-cursor split.

Lean approved 2,048 of 4,063 sites in the production graph. The other
2,015 checks remain at runtime. The audit found 376 declarations and
eight literal needles in that graph, with at most 27,240 bytes of fixed
arrays per function. With tests these counts became 653 and 15. The
standalone provider probes are intentionally outside both graphs.

Both Rust snapshots regenerated byte for byte. The 93 public cases,
158 internal cases and 19 private-state and misuse checks passed on
native O3, forced ASan/UBSan, Pilot and Wasm32. The intermediate graph
without live sessions passed 249 cases and refused 71 targeted edits.
The expanded graph refused 72 targeted edits by failed tests. All 21
independent samples were refused with zero timeouts and zero survivors.
The sample includes the two invalid range edits discussed above. The
seven supplemental edge tests are selected by the relevant mutation
groups and are separate from the 270 main cases.

## Previous integrated result

The pre-audit ./check.sh ran from a standalone copy with pinned Cargo in
offline, locked mode. The adapter had its own copy of the crate in
a scratch workspace. The check verified all copied test sources and
fixture bytes. Running the collector from the repository generated
identical evidence.json bytes. The earlier run that used Rust model
sessions and the final K session run both returned 1 at integration.

In the host-dev profile, reference and adapter each returned 101. Across
ten suites each passed 95, failed six and ignored one. Sorted names,
outcomes and diagnostic excerpts agreed. The missing step mapping for
EnvViewport::resize_with_sample appears in five census failures. In
a_durable_input_recorded_as_a_gap_is_refused the TOML parser reports
"unexpected content, expected nothing". The stock case
direct_reply_leaves_independent_poll_behind_press remains ignored.
The adapter imports Fixture for the unmodified unit tests, which
produces an unused import warning in the library build.

Cargo metadata returned zero dependent packages. The missing provider
operations, substantial Rust bridge, stock failures and absent dependent
prevent rung 3. Five test files have complete native input replay.
Fourteen have mixed, ignored, helper-only or direct Rust inputs. All
five production rows remain partial at rung 2.

## Audit changes on 2f0700f0

All seven new counterexamples failed before the fixes. The failing cases
covered one checkpoint schedule, one public refusal, one 600-byte finding,
one unterminated state key and three empty loans. The first three-arm
run reported 0/7 with bounds traps on ee_end, ee_activity and ee_timer.
The fixed graph passed all seven. The observed input domain is broader
than the production catalogue, which still contains no checkpoint image.

The checkpoint is now validated in model_schedule and re-encoded by
model_checkpoint_text. Success publishes six words per command. Image
rows carry offsets into the caller's model storage. Errors use the model
message table and preserve the offending tag. The remaining typed
conversion invokes Rust DurableState::from_text on canonical K output
because the model keeps its fields private. The generator compares the
K bytes with Rust's original parsed image before this conversion.

The K TOML entry takes caller-provided event and text regions. The
small immutable catalogue supplies exactly its own size. Testing includes
the audited long comment, multiline strings, nested values, empty arrays,
duplicate keys, invalid documents and exact or insufficient storage.
The generated comparison checks finding field outcomes. It does not
establish that every base TOML diagnostic matches Rust.

### Storage costs

The post ring uses three header words and triples of owner, action and
refusal. It advances the head on pop and copies in logical order only
when capacity doubles. Both insert and remove are amortized constant
time. The directories split a dense prefix into sorted runs whose lengths
are the set bits of its count. An insertion that brings the count to a
multiple of 2^k sorts the merged low run by in-place heapsort. A run of
length 2^k costs O(k 2^k) comparisons and is rebuilt at most n / 2^k
times over n inserts. Total cost is O(n log² n) comparisons including
lookups. Text comparison also costs the examined prefix length.
Turn publication sorts the final rows. The typed adapter keeps provider
objects and K stores their stable indices.

To reproduce oracle/scaling.csv after the main build, run these commands
from this directory.

```sh
work="$CARGO_TARGET_DIR/ee_sessions"
K_BINDINGS="$work/ee.rs" rustc --edition=2024 -O oracle/storage.rs -L "$work" -lstatic=ee -o "$work/storage"
"$work/storage"
```

Each size ran five times. Every dequeued value, stored pair and control
lookup was checked. At 5,000 entries, median reverse insertion was 1.77 ms
and median queue round trip was 0.072 ms. At 2,000 entries, median
control insertion was 3.40 ms. The machine was shared. At 10,000 entries
the pair and control timings exceeded the 20,000-entry medians. The
operation bounds above follow from the implementation, independent of
these noisy timings.

### Generator and instrumentation

The seed is fixed in oracle/grammar.rs. The Rust control and action
builders are extracted verbatim from the pinned files. The schedule,
policy, checkpoint, TOML and plan record comparisons use their public
Rust APIs. For internal slot and content readers the harness evaluates
the Rust parsing rules directly. The generator also checks invalid UTF-8
before typed conversion, NaNs by class, and signed zero by bits.
The million cases per entry include repeated boundary values. They
sample the grammar and do not exhaust arbitrary nested documents.

The integration harness instruments the generated binding immediately
after the native call returns success. The first successful return per
function and test binary prints a marker captured by libtest. The
original Rust test files stay unchanged. The guard is independent of
exit status and checks the actual suite logs before comparing results.
Replacing all adapter outcomes with the observed stock results fails
the guard. Individual missing markers are checked separately. This
confirms invocation for the required set. It cannot establish that a
partially ported module performs all of its work in K.

### Differential and integrated results on 2f0700f0

The audit rerun verified 2,186 of 4,382 sites with Lean. The remaining
2,196 checks run at runtime. The joined library contains 396 declarations
and eight literal eq_at needles. The largest fixed-array total within a
function is 22,576 bytes. The test graph has 697 declarations, 20 literal
needles and a maximum of 694,336 bytes of fixed arrays per function.
The explicit Wasm stack is 4 MiB.

All 93 public vectors, 158 internal vectors, 19 private-state and misuse
cases and 24 edge cases passed native O3, forced ASan/UBSan, Pilot and
Wasm. The two regenerated snapshots matched. The million-case generator
accepted 436,640 schedules, and 428,877 generated TOML lookups returned
a field value. K agreed with Rust in all generated comparisons. The
targeted suite required actual test failures for 103 edits. The
independent sample tried eight faults in each of seven files and refused
all 56. Two of these edits made an invalid range. The K response cases
for the nine former survivors are listed in AUDIT-RESPONSE.md.

The instrumented Cargo adapter returned from 58 different K exports.
The guard required 42 named exports and rejected the Rust-only control.
Both Cargo runs exited 101 with 95 passes, six failures and one ignored
case. Sorted test outcomes and the six captured diagnostics matched.
The script correctly returned 1. No suite was filtered or patched.

The refreshed policy benchmark is in oracle/benchmark-2f0700f0.txt.
Ten alternating pairs gave medians of 6.49 ms for Rust, 7.21 ms for K
and 6.49 ms for the Rust control, with combined peak RSS of 2,504 KiB.
K includes the ABI crossing. It was about 11 percent slower on this
workload. A single shared-machine microbenchmark cannot attribute
memory cost or predict performance of live comparisons.

### Remaining work after the audit

The merged K providers still lack all five operations in the table
above. A second inventory scan and the five negative probes confirmed
the missing names on the current compiler. The compiler now supports
cross-module records on Wasm. The absent operations are provider gaps.
A change of syntax or a more capable module linker cannot supply the
underlying engine or Contract compiler.

The fourteen test rows without full replay include mixed engine and
compiler probes, source inventory checks, record-only cases and Rust
helpers without standalone inputs. They remain unmodified. The native
integration also retains the stock reader ignore. Exercising a subset
of a file through the adapter earns no replay status. There is still no
dependent package and the Rust bridge still owns typed construction,
engine calls, turn traversal and public result materialization.

The full check took 13m31.784s with existing artifacts and 16m02.835s
in a standalone export with empty build caches and the local offline
registry. Both produced identical evidence.json bytes. The two runs
were on Linux x86-64. No macOS result is claimed.

## Shared rows on compiler 3214567e before the retest

The initial cold run began on 335a4d45 and ended after the installed
compiler changed. The identity guard stopped the run at 62m19s. I repeated
the baseline on a stable copy of 3214567e. With the old graph and base
006, Lean approved 2,216 and left 2,166 checks, compared with 2,214 and
2,168 before the replacement. The run took 38m14s. All 294 tests passed
on all three test arms and Wasm. All 103 targeted edits failed tests.
Both Cargo suites still had six failures, with 95 passing and one ignored.

I refreshed the provider tree at 03cc742837. All 1,404 K files match
upstream or snapshot 007 byte for byte. Only the modules listed in
oracle/order and the three private writer helpers selected by oracle/join.py
enter the root. The root directly imports each shared type from fields.lsrk.
The closed comparison channels use numeric tags. There is no finite list
of Rust test engines accepted by subject_with. The foreign calls still
need the public Boundary trait.

* check.rs now uses an EeEffect table for calls in issue order and another
  for stable write groups. K formats the verdicts, options, maps, calls
  and content. The kernel style Debug implementation uses the shared
  escape table, regenerated by the pinned Rust compiler during each run.
  A short loan rolls back both report cursors before retry. Equal names
  insert after older writes. The sorted array has linear insertion cost
  and quadratic worst-case work over a step of reverse-sorted keys.
* lib.rs keeps both sender ids and publishes verdicts and release
  projections into model rows. A separate admission index allows the
  private tests to project without publishing. K formats the missing
  work set. On read it materializes the key or a projected row graph
  in scratch. The adapter still handles typed observations, provider
  calls, static messages, opaque work and the public value conversions.
* host.rs feeds receipt data directly into the same effect table.
  Numeric slot capture, state transitions and revision advancement use
  the K loans. The provider now defines ce_take_revision as a predicate
  over opened and flight. It supplies no revision payload. The new host
  probe checks the missing call drain operation, ce_take_calls.
* prepared.rs resolves source spans within immutable static backing
  bytes, assembles whole replay rows, names the fixture on errors and
  walks the BFS output in K. The compiler provider still supplies its
  diagnostics and the shared Plan. DurableState has private fields.
* fixture.rs accumulates scalar counts and the first size in EeMetrics.
  The host lends each run without concatenating text. K rounds the
  combined count and multiplies once per accumulated prefix. The final
  width is independent of later sizes.

The original sample records for data.lsrk and bfs.lsrk retain the
2f0700f0 pin. The five implementation edits received fresh eight-fault
samples with seed 1. Only the root-phase element flag survived. For an
absent root ee_harness returns 1 regardless of the element flag. For a
present root the two results are 0 and 2. The caller only tests equality
with 1. The later element check is unchanged. This equivalence is also
recorded in mutation-survivors.tsv. The sample driver hashes the file and
its selected vectors and helper tests. A matching record reuses the
original pin. The targeted suite always runs and requires actual failures.

### Timing and memory after the storage changes

The policy parser benchmark on 3214567e ran ten alternating pairs of
400,000 parses. Median times were 8.25 ms for Rust, 9.64 ms for K and
5.76 ms for the Rust control. Peak resident memory for the combined
process was 2,500 KiB. Individual Rust samples ranged from 5.34 to
19.19 ms. Machine load and the difference between the Rust passes
limit any inference about the language or the new storage. The benchmark
does not exercise the report table. See oracle/benchmark-3214567e.txt.

### Check before the independent retest

The 307 cases consist of 93 public Rust vectors, 158 private Rust vectors,
19 misuse tests and 37 edge cases. Native O3, ASan/UBSan, Pilot and Wasm
agree. The generated comparison ran 1,000,000 iterations at seed 1173233702
with 436,640 accepted schedules, 31,143 generated images and 428,877
successful finding fields. This includes generated ordered effects and
escaped Debug strings, plus multi-run measurement on the first run's
size. The new vectors exercise retry after partial channel publication,
an occupied two-sender table, first and last byte boundaries, equal
capacities, invalid encodings and duplicate write keys. They cannot
establish every public refusal for an arbitrary engine or modified
catalogue. The generated ABI and deployment still use u32 slice lengths.

Lean approved 2,533 sites with 2,388 residual checks on the production
graph. The larger graph includes the snapshot 007 reader. In addition
to the sampled edits, 120 targeted mutants each produced failed tests.
The standalone public probe now requires the adapter to reproduce the
93 Rust vectors. This exercises the policy parser even though catalogue
assembly now consumes the policy internally. The call guard saw 62
exports in Cargo and 10 in the public probe, 64 distinct in total.
It rejected removal of each required marker and the stock Rust log.
Markers establish execution, while the vector comparisons and mutation
tests check answers. The marker test alone cannot detect discarded
results from a call that did run.

Removing the host map import moved the compile-fail doctest from line 9
to line 8. Cargo includes that number in the test name,
so the first full comparison correctly flagged different names. A
comment restores the original location. I reran all unmodified adapter
tests and the public probe with that source, checked the generated ABI,
instrumented bindings, sources and static archive for byte identity with
the full run, then reran the integration collector with the same stock
log and differential results. The two 10-suite runs have identical test
name and outcome hashes and identical diagnostics. Each passed 95, failed
six census cases and ignored one reader. The compiler transition failure
and both integration results are documented in the lane report. There is
no dependent. No file rose to a higher rung.


## Independent retest on 3214567e

The provider refresh at 31a620780c includes new model recovery and
session code. The six shared base files match snapshot 007 byte for byte.
A scan of all 1,668 vendored K files and the five name probes found no
implementation of the operations listed under Missing operations. The
comparison still needs an independent engine, including its capability
and revision lifetimes. Simulating it with the model under test would
remove the independence of the comparison.

The state-key implementation stores the end offset of each rendered
command while traversing the record cursor. It replaces only those
delimiters. Each generated state-key comparison includes a NUL inside
one command. The short output check still precedes publication. The
source span implementation takes a scratch loan from the caller. Lookup,
comparison and substring selection stay in K. HostPolicy::as_str now
lends K's text from a OnceLock per variant. The Rust side retains the
static storage required by the return type.

The public adapter checks the release overflow behavior used by host-dev.
The private harvest also compiles check.rs with overflow checks enabled
and debug assertions disabled. A caught multiplication panic leaves p0
and the write log unchanged. With overflow checks disabled and debug
assertions enabled, the same Rust method produces the wrapped K value.
No equivalence is claimed for a checked-profile K adapter. The growing
buffers use saturating arithmetic to reach the last representable loan.
The native capacity probe covers the powers of two around that limit
without allocating multiple gigabytes. Rendering an individual value
or model that needs more than a u32 loan remains unsupported.

See AUDIT-RESPONSE.md for the mutation evidence and the distinction
between the differential check and rung 3.


### Retest timing and sweep inputs

The benchmark now requests the same host-dev Cargo artifacts as the
comparison. A separate library-only Cargo selection started rebuilding
the dependencies under a different feature set and blocked the suite's
build lock. I interrupted that build and used the stock test graph for
both. The benchmark still compiles its own paired driver and checks the
four inputs before timing them.

The result in oracle/benchmark-3214567e-retest.txt is ten alternating
pairs of 400,000 policy parses. The medians were 5.85 ms Rust, 7.03 ms K
and 5.37 ms Rust control. The combined high-water mark was 2,500 KiB.
These figures measure policy parsing and the ABI, with substantial
variation from host load. The benchmark subset has 68 Lean approvals
and 43 residual checks.

Both sampled and targeted mutations now have content signatures.
The latter require a completed comparison with failed tests. The
sampled set includes compiler refusals and one loop whose changed
termination condition can stall on an empty key. oracle/rank.py
confirms that change by a terminating comparison on an empty table.
