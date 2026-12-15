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
the Rust diagnostic for arbitrary documents. Schedule parsing in the
bridge still belongs to the Rust model.

## Dependencies and local code

The vendor tree mirrors available production K from contract/{syntax,
types,analyze,lower}, engine/{api,core-engine}, explore, kernel/style,
model, plan and scene. It omits nested vendors, oracle code and test
trees. The four base modules from snapshot 003 also match 004 byte for
byte. The TOML modules are from base/toml. oracle/order selects only the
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
and model objects. This is a blocker for full replacement. No placeholder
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

## Runtime boundary and private state

K receives the six-word command and offsets from the explore packer.
The adapter keeps opaque Rust model, snapshot, plan, engine and capability
objects. The control names, queue order, settlement directory, slot
updates, timer identity, reply encoding and revision changes run in K.
A typed Rust view remains necessary for direct mutation by the unit
tests. The compiler cannot call the generic Engine callback. The first
integrated run passed 95, failed the same six census cases and ignored the
same reader test as stock. That run still had Rust queue and barrier
storage. The subsequent build moved posted queue ordering, settlement
and turn publication into K. The pending capability FIFO and binding
objects remain typed Rust containers. I stopped that intermediate debug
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
these cases. The remaining visibility initializer is overwritten before
use in iteration zero and unread on an empty slice. See
mutation-survivors.tsv. Two range edits selected by kmutate change
`..<` to `..<=`. Compiler rejection counts in kmutate. The targeted
mutation driver separately requires behavioral failures.

The Rust suite uses identical commands for reference and scratch. It
compares sorted test names and outcomes as well as counts. Results
are gathered in stages so Cargo compilation can overlap independent
replays. The wrapper follows the same stages serially. Test coverage
uses a conservative rule. Where an entire Rust test file calls the K
adapter, replay refers to the native adapter run. There is no separate
rung claim for those test files. Direct compiler probes, census, pure
Rust helpers, ignored inputs and mixed files receive no replay credit.

## Refreshed results

The compiler pin came from compiler-pin (378c10b8), which differed from
the value still exported as K_PIN. Rust reported 1.100.1. Lean approved
1,846 sites and left 1,863 runtime checks on the joined library. The
public oracle generated 69 cases. The internal oracle generated 158.
Nine K checks cover private state, refusal and misuse. All 236 passed
on native O3, forced ASan/UBSan, Pilot and Wasm32. The earlier combined
Wasm check reported "wasm32 Lean certify gate failed (1877/3758 sites
Lean-certified)" before the payload-cursor split. All 61 targeted K edits
produced test failures. After adding oracle/edges.lsrk the independent
rerun refused 20 of 21 samples. The reviewed equivalent is the only
survivor. The six supplemental boundary tests run with the relevant
kmutate groups and are separate from the 236 main cases.

## Integrated result

Using Cargo's host-dev profile, both complete runs returned 101. Across
ten suites each passed 95, failed six and ignored one. The sorted names,
outcomes and captured diagnostic excerpts agree. Cargo metadata lists no
real dependent. The Rust test sources and fixture data matched byte for
byte. The debug reference also produced the same named outcomes.

All six failures are in tests/census.rs. Five include the unclassified
EnvViewport::resize_with_sample method. The seeded durable input test
fails TOML parsing with "unexpected content, expected nothing". The stock
reader test direct_reply_leaves_independent_poll_behind_press is ignored.
The two full Cargo logs are retained in the build directory. The evidence
collector returns 1 and records the failing names and diagnostics.
Five test rows reach the adapter for all their cases. Fourteen receive
no full replay credit. No complete source row or rung 3 is claimed.
