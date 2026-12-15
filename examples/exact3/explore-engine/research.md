# Explore engine study

The host policy slice uses two literal guarded comparisons and a bounded
copy. Rust supplies the actual parse result, including the error spelling.
The oracle uses the two policies selected in tests/differential.rs, invalid
UTF-8-safe strings and deterministic bit flips. Base snapshot 003 supplies
byte comparison. At the first checkpoint 21 cases agreed on three builds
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
documents the immutable public catalogue cannot supply. The reader's
capacity and syntax errors share one sentinel. This does not reproduce
the Rust diagnostic for arbitrary documents. ee_decode_schedule now uses
the vendored K model reader and publishes six-word commands. Rust converts
typed commands, holds opaque images and materializes the returned lists.
There are no checkpoint images in this embedded catalogue.

## Dependencies and local code

The vendor tree mirrors available production K from contract/{syntax,
types,analyze,lower}, engine/{api,core-engine}, explore, kernel/style,
model, plan and scene. It omits nested vendors, oracle code and test
trees. The four base modules are from snapshot 005. All 406 vendored
K files match their corresponding providers at d45a2a5d3 byte for byte.
The TOML modules are from base/toml. oracle/order selects only the
reachable providers. The K build joins those files once and strips
resolved imports in memory. This graph must work for explicit Wasm too.
The shared base fields are declared once. Native plain record imports
do not transport the model's private structures or callbacks.

Local replacements for Rust containers are the queue and sorted pairs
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

The independent kmutate pass uses seed 1, three faults per implementation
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
one byte short with a canary, and exact fit. Two range edits selected by kmutate change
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
The sorted ticket table associates each index with its issuing session.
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
| host.rs | ce_take_revision to read and acknowledge scene revisions | 264–284 (7.3%) |
| lib.rs | ce_deliver to submit a real capability to the receiver | 357–387 (5.3%) |
| check.rs | ce_turns to read independent engine effects | 672–685 (2.0%) |

These fractions describe the narrow affected blocks, including any
logic already in K. They are lower bounds on exposure to missing
providers. They cannot be used to give partial line credit.

## Audit on 378c10b8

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

## Integrated result

The final ./check.sh ran from a standalone copy with pinned Cargo in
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
