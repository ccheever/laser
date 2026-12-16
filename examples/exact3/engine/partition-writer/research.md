# Partition writer experiment

## Admission

The writer consumes a recovered checkpoint. The collection dependency
validates and hashes submitted rows. K asks for that comparison only on
a candidate retry. This preserves precondition errors on malformed rows
that were never eligible. The Rust observer in a disposable tree calls
the original private function on page test traffic and seeded edge cases.
A row stores the input metadata and comparison completion, decision and
acknowledgement. Deduplication loses frequency. The recorder also computes
the comparison for irrelevant inputs, outside the measured operation.

The K scratch block is 15 u64s. A request returns before changing the
checkpoint. Only retry and stage publish an acknowledgement. The tests
join sources so record ABI support is unnecessary. The comparison and
acknowledgement mutation checks catch a changed reload threshold and a
reversed final flag. Rust still owns the other operations at this step.

## Pages and worker

On a held commit the new sequence is tentative. The action after the
commit either reads the held head, publishes the successor or retains
the attempted first page. K keeps these in eight u64s. The adapter lends
a separate three-word slot array. On a worker handoff, a queued read
becomes free while other kinds remain taken until answered. The worker
stores the six states and the FIFO in twelve u32s. Its host still owns
the synchronization, generic payloads, panic isolation and callback calls.
The trace records actual FIFO changes under the original lock. Race order
and hence the set of observed transitions can vary between runs.

The initial nine optimized samples alternated the call
order. A loop of 4.5 million admissions took roughly 5 to 6 ms in Rust
and 52 to 54 ms through the generated K ABI. Both reached 2048 KiB
maximum RSS. This is a material slowdown in the scalar call experiment.
It includes dispatch and binding overhead and says little about a whole
worker under contention. No replacement decision follows.

## Expanding the adapter

The combined run initially gave the following output.

```
served_lost_tests::seeded_an_unknown_record_kept_past_its_answer_fails_the_check
called `Result::unwrap_err()` on an `Ok` value: ()
served_settles_tests::seeded_an_open_parked_in_the_replace_slot_fails_the_check
called `Option::unwrap()` on a `None` value
test result: FAILED. 201 passed; 2 failed; 20 ignored; 0 measured; 0 filtered out
```

The first fault needed an unknown record retained after an answer but
ignored during admission. The second needed the parked payload moved with
the wrong slot marker. Both original negative tests passed after changing
the test-only adapter injection. The first debug sweep of ignored tests
was stopped after the single-failure walk so the entire sweep could run
with the later adapter in release mode.

Adding the launch selection to the admission callback initially gave
`error[E0507]: cannot move out of selection, a captured variable in an FnMut closure`
and `error[E0382]: use of moved value: selection`. The selection is only IDs
and an optional rank slot, so the callback can copy it. A replay helper
named `out` also failed with `invalid lowered Beam [LSR0002] expected binding name; found out`.
The binding is now `verdict`.

On inspection, the flat writer's normal open/read path includes a
NotServed arm, but its replace slot actually dispatches to a served-only
path. A stock Rust probe recorded a panic for this misuse. K returns
request 28 to the adapter to reproduce it. This matters when comparing
the writer with a port deduced from API descriptions alone.

## State, dependencies and limits

The K interface uses private slices to keep state across generated ABI
calls. The early plain-record import update helps K callers share field
names, but it does not let Rust lend a generic capability, a store lease
or a borrowed view to K as a plain record. This port uses no shared
record definitions of its own. The join selects declarations from
unchanged copies of the defining modules and normalizes indentation in
scratch. The list is in order. There is no build-time extraction of Rust
constants into K.

* Engine API collections and types supply operation and reply kind
  handling for the collection door. The writer maps these to its slots.
* Store API supplies the batch limit, byte copy and decimal rendering.
* Collection API supplies UTF-8 checking and collection IDs. Collection
  checkpoint and storage supply row digest matching and byte equality.
  The SHA-256 core and UTF-8 validation are from base snapshot 007.
* No substitute dependency algorithm is kept locally. The typed calls
  in the integration are genuine calls into the other crates. For example
  the collection API writes a Row to Wire bytes, and the K checkpoint
  code compares those bytes with the recovered digest. A full Rust
  descriptor or engine is never represented by a fake success. The
  borrowed host payloads are essential to this test.

A writer request borrows its capability and operation until a terminal
reply or requeue. A first-page loss is separate from durable progress.
A retry can acknowledge the held head without another write. A served
replacement can be unknown even while another request succeeds. The
step traces therefore include separate refusal counts, pending sequence,
maintenance credit, grant counter and ordered dependency completions.
A stopped inbox has different obligations for a waiting caller, an
async closer, a later observer and an ordinary drop. A repeated stop
must preserve the first close's cancellation count.

The original Rust capture calls the private bodies with probes around
their inputs and results in a scratch copy. It also includes 1,024 seeded
checkpoint samples. It skips deliberate fault injections where their
wrong transitions would become the expected result. The unchanged Rust
tests check those faults against the adapter. The vector set keeps
distinct transitions, so its size is neither a count of cases nor a
measure of scheduling probabilities. The adapter runs the complete test
inputs, including full row values, delivery ordering and real host
failures. A vector of a failed call alone cannot reproduce a crash or a
race. Device-host integration and the dependent are exercised directly.
Only the portable writer decision library and replay run on Wasm.

The most expensive part of the adapter is the generic Rust surface.
The generated calls keep the queue and transitions in K, while actual
mutex operations, closures and store borrows have to stay valid across
a call. ABI word positions are private and unchecked for hostile inputs.
The integrated tests are the safeguard against a misnumbered action.
The per-module mutation samples are finite. They cannot demonstrate
exhaustiveness or platform portability.

## Mutation history

The first writer sample accepted seven changes. Preserving an occupied
slot's retry count is observable even when post returns Full. A trace of
the earlier tag alone did not check that count. The other changes reached
untested branches of Display. The new vectors compare bytes and lengths
from Rust, including maximum integer widths. The first grant sample
accepted a restore completion sent after a failed begin. A misuse check
now asserts refusal. Two device mutations changed which fields were
written to zero. Prefilling the descriptor with a nonzero sentinel
detected both omissions.

The first complete sample covers 40 changes in each of
nine files. Of 360 seeded changes 358 were refused, with no timeouts.
The two remaining changes and their equivalence arguments are in
[mutation-survivors.tsv](mutation-survivors.tsv). The entire sample
was repeated on compiler 9d7587d8 with the same two survivors. This version of the check also included 16 hand-seeded changes.

## Provenance of the dependency copies

Nine files under vendor compare byte for byte with their defining ports
at aa4e82d684. The collection API was refreshed after review. Its name
check calls base_validate. The two base files match snapshot 007.
The digest also matches 006 and text also matches 005 and 006. The
runner compares against the newest snapshot by content. Every command
checks these copies before joining declarations.

## Compiler change during the long sweep

The Rust-only release run completed 230 tests in 10,974.11 seconds.
That includes all 223 unit tests and seven observer probes. For the new
compiler run I used the same observations and rebuilt the K artifacts.
The version of the compiler executable is checked again after the
replay and the build records SHA-256 for both compiler and archive.
The new archive differed from the old one despite matching Lean counts.

The old integration and the new one briefly shared a Cargo target.
Both logs name the same debug test executable. The two tests that
respawn the executable with current_exe failed on the old run while the
new executable was being built. The output was

```
repairs_tests::a_reopen_finds_its_store_after_the_working_directory_moves
repairs_tests::seeded_a_launch_that_keeps_a_relative_path
engine/partition-writer/src/repairs_tests.rs:755:10:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
test result: FAILED. 201 passed; 2 failed; 20 ignored; 0 measured; 0 filtered out
```

Both passed unchanged on the new run. Neither a test change nor an
adapter change was needed. Run the default check sequentially. Use
separate Cargo targets when comparing two concurrent debug builds.
The failed run did not publish evidence.

## Initial admission benchmark after the compiler update

This earlier benchmark used the release archive from compiler 9d7587d8. The loop alternates which executable mode runs first
in nine pairs. Each measures 500,000 iterations of an open, replace, page
commit and six reads with limits 0, 1, 255, 256, 257 and usize::MAX.
All 18 checksums equal 14,000,000.

| 4.5 million decisions | Median elapsed | Highest process RSS |
|---|---:|---:|
| Rust | 5.87 ms | 2,048 KiB |
| K through the generated binding | 54.14 ms | 2,176 KiB |

The median paired slowdown was 9.22×. The shared machine was also
running the extended tests and mutation checks. The loop calls K once
per admission. A batch interface would measure a different workload.

## First integrated result

The first full run used Exact3 fa6a2bcc and Laser 9d7587d8 with Rust 1.100.1.
The native library passed Lean with 364 approved and 247 residual
sites. These counts match the previous build. The Wasm replay build
reported 833 approved sites out of 1,243. The 1,736 distinct recorded
vectors matched the saved set in this run. All 44 checks passed under
native optimization, forced checks with sanitizers, Pilot and Wasm.
The 16 targeted changes each caused a replay assertion to fail.

The scratch writer linked the generated bindings and replaced all six
implementation files and the example. All 22 Rust test files matched
the pin byte for byte. The 203 default unit cases, 10 device host cases
and three compile-fail doctests passed. All 20 optional cases passed in
a separate release run in 7,988.13 seconds. The helper file
worker_probe_tests.rs contributes private probes to other cases.
The direct-port control in cost_tests.rs deliberately bypasses the
writer. It supplies the comparison for the writer workload. The
compile-fail tests check the shape of the Rust facade. Neither the
control nor those doctests establish an additional K execution.

The exact-origin-start suite passed all 45 cases including its three
optional checks. Both the writer and the dependent had two test
executables containing 88 laser_pw_ definitions each. Linkage checks
guard against loading a stock copy of the writer. Actual calls follow
the typed adapter. Both the original and the K-driven device worker
completed on fresh directories. The two suites establish native
integration with real Rust dependencies. Wasm covers the decisions
and recorded completions only.

## Authoring friction

The join had to convert indentation in a disposable copy because K
requires the same indentation style throughout one file. Native ABI
generation could not be used with the Wasm target. The runner enumerates
the exported tests instead. A reserved name produced a lowered syntax
error during replay development. All three diagnostics are also in the
lane's BLOCKERS.md. None prevents running the complete check.

## Audit preparation

The first run used separate captures and a one-use receipt. The new
check always creates its own stock capture and waits for both release
runs. They have separate source copies and Cargo targets. This protects
the executable used by the child's working-directory test. The Linux
account work tests are checked by name. Their Rust module is conditional
on Linux and the check records their names as exclusions elsewhere.
Counts come from completed Cargo suites. The check writes generated
data and reports under PW_WORK. It can run with read-only sources.

### Runtime witnesses

A copy of the generated binding records inputs before the native call
and the returned value and mutable buffers after a successful status.
Each process writes its first sample for each function. The witness
is written once to avoid capturing the complete store trace again.
The writer and dependent test runs have separate directories. Each
must call launch, post and step, even if the test binaries link more
entry points. The combined set must match the checked-in direct call
inventory. The remaining helpers are called by other K functions.

The former negative control returned before writing a marker and then
asserted the marker was absent. The independent audit correctly
invalidated that evidence. The audit response describes the replacement
and its separate Rust-answer seed.

An early instrumented binding shadowed the argument to pw_settle.
The compiler emitted `error[E0308]: mismatched types` and
`expected u64, found Option<String>`. The observer now uses pw_before.
The first regular test run reported

```
AssertionError: ['pw_page_error', 'pw_passing']
```

A separate Rust probe sends an unopened read, valid open, wrong cut with
a large limit, oversized read, invalid first page and whole replace.
It also compares transient and terminal failures. Both implementations
run this probe separately in scratch, without
changing a test file. The results must match exactly. The regular
suites are still required independently.

During preflight I found the previous observer-count mutation matched
zero sites after widening the counter. I stopped both preliminary builds
(`died with <Signals.SIGINT: 2>`), retargeted the same increment fault
to the low word and moved anchor validation ahead of the long sweeps.

### Limits and byte inputs

The initial retry adapter concatenated every row into one Wire buffer.
That could exceed a u32 slice even when individual rows fit. It now
reuses a per-row buffer and lends at most 65,536 bytes at a time. K
retains a u64 byte count, eight SHA-256 chaining words and up to 63
unconsumed bytes. Only K decides whether the digest authorizes a retry.
The single-block and multi-block padding transitions are exercised
at 55, 56, 63, 64, 65, 119, 120 and 128 bytes. A malformed Wire row
remains a WrongShape refusal only when the retry asks for comparison.

Collection ID inputs use the same u32 length restriction as Rust. Name
equality, descriptor membership and rank lookup now stream windows.
Field slots and source cursors stay wide across calls. Observer counts
now cross the u32 carry in two words. The Rust read limit and grant
values have u64 representations. There is no parser, serde decoding,
Unicode case table or platform math routine in this crate. Invalid
UTF-8 at the byte boundary, byte equality, name hashing, raw SHA-256
and split-row comparisons still receive generated differential tests.
The fixed seed, cases and first-failure output are in oracle/bytes.rs.
The adapter supplies typed Row values to the dependency's Wire method.
The K comparison does not claim to implement that dependency's codec.

## Pre-review archive preflight and admission timing

The regular integration preflight observed 73 writer and 60 dependent
entries. The direct inventory then had 77 entries. The standalone example and
the guard probe exercised the other four. The first challenge with
the marker-only controls gave a misleading result, withdrawn after F1.

The new per-file audit stopped first with the following output.

```
kmutate: load.lsrk: 40 seeded, 39 refused, 0 timed out, 1 SURVIVED
  SURVIVED load.lsrk:32  `<` -> `<=`   let staged=same and id>1 and x[6]<x[2]
```

For the new case to be true the page has to match the saved page and
the named load has to match the saved ID. This is a retry and the
presence of a name requests row comparison. Every comparison outcome
returns from that earlier branch. The equality case never reaches the
changed comparison. This survivor is in the equivalence table.

An intermediate benchmark used the archive built with compiler 91ed8193. The benchmark and full check produced byte-identical
static libraries. In nine paired runs the median for 4.5 million
admissions was 8.98 ms in Rust and 61.82 ms in K. The median of paired
ratios was 6.75×. Peak RSS reached 2,048 KiB each. Both modes returned
14,000,000 every time. This was measured on the shared machine during
the two store sweeps. It is evidence of scalar call overhead and is
too noisy for a comparison between compiler versions.

I reran `./check.sh audit` from a fresh Git archive of eaf1eef0d with
RUST_TREE, EXACT3_BASE and LANE_ROOT unset. The harness joined each
mutated copy with the committed vectors. All nine 40-change samples
completed. Of the 360 changes, 357 were rejected. The other three match
[mutation-survivors.tsv](mutation-survivors.tsv) exactly. No sample timed
out. The generated totals match [oracle/mutations.tsv](oracle/mutations.tsv).
All 49,068 regular files in this archive had the same hashes before and
afterward. The benchmark, audit and integration built identical native
archives on the new pin.

## Compiler rollover during archive verification

The first fresh archive attempt on compiler 91ed8193 finished 230 stock
cases in 10,125.70 seconds and 20 extended cases in 10,105.74 seconds.
During these walks the installed compiler changed to 335a4d45. The
comparison driver stopped as intended before issuing evidence.

```
AssertionError: compiler changed during replay
```

The two compilers produced byte-identical native archives from the same
source. The rerun uses fixed copies of the 335a4d45 executable and the
Lean checker from the environment, compared by SHA-256 at launch.
The new shared record support still does not represent stored, capturing
Rust callbacks or borrowed engine views. The join selects dependency
functions with internal helpers. It is not needed to duplicate a local
record. All local state already crosses calls in numeric slices.

The [latest admission samples](samples.json) use that same native
archive with compiler 335a4d45. The nine paired runs measured a median
5.17 ms in Rust and 53.18 ms through the K binding for 4.5 million
admissions. The median paired ratio was 10.26×. Maximum process RSS
reached 2,176 KiB in Rust and 2,048 KiB in K. The shared machine and
the single-call workload limit the interpretation of both differences.

## Historical pre-review archive check

The pre-review evidence came from an unmodified Git archive
of eaf1eef0d70bbccaf29a201b2b367c1897ed9729. These are historical results from before the review changes. The build, quick replay, full check, audit and benchmark ran
on Linux x86-64. The build and quick replay also passed with RUST_TREE,
EXACT3_BASE and LANE_ROOT unset. The check used Rust 1.100.1, Exact3
fa6a2bcc and Laser 335a4d45. All 49,068 regular files retained their
original hashes. Base snapshot 007 landed during this run. The shared
refresh tool reports the digest matches 006 and 007 byte for byte.

| Check | Result |
|---|---|
| Lean, writer | 388 approved, 262 residual |
| Lean, Wasm replay | 911 approved, 436 residual |
| Stock release capture | 230 passed including 7 extra probes, 9,382.53 s |
| Unique vectors | 1,734 fresh, 1,736 replayed with the saved set |
| Native, sanitizers, Pilot, Wasm | 47 passed in each mode |
| Targeted changes | 19 refused |
| Generated comparisons | 1,000,000 cases each for pw_same, pw_collection, pw_rows and pw_feed |
| UTF-8 refusals | 566,073 invalid pairs in the generated set |
| Default writer | 203 unit, 10 device host, 3 compile-fail passed |
| Extended writer | All 20 passed, 9,363.18 s |
| Dependent exact-origin-start | 45 passed including 3 Linux syscall checks |
| Example | Both launches passed, both missing-argument panics caught |
| Entry replay and bypass | Withdrawn after review, see F1 |
| Per-file audit | 357 rejected, 3 equivalent, no timeouts |

The two saved-only vectors were inbox schedules. All generated
comparison values matched the reference. The regular writer and
dependent recorded 73 and 60 direct entries respectively. The four
linked binaries each contained 89 writer exports. The entry replay
counts direct Rust-to-K calls. Fourteen other K functions are called
internally. The entry logs are not an execution count for those helpers.

An independent check of captured inputs first compared raw JSON lines
and stopped with `AssertionError: load`. The capture prints spaces
between integers, while the saved rows have no spaces. Comparing the
decoded integer tuples, as the harness does, confirmed every live row
was present. Both overlays retained the original 22 test files exactly.
There is one coverage row per scoped path across the whole checkout.

No macOS runner was available in this lane. Darwin handling is present
for platform-specific tests, symbols and timing. It remains unverified
on that host. Native callbacks, Rust-owned payloads, engine operations,
Wire serialization and operating-system operations remain outside K.

## Independent audit follow-up on compiler 3214567e

The review reproduced the older quick run on Darwin arm64. It found no
different answers on its edge cases and confirmed the ownership table.
It stopped during the two release suites. Its three findings invalidate
the old bypass evidence, expose missing sequence-limit coverage and
identify an outdated dependency. [Audit response](AUDIT-RESPONSE.md)
gives the fixes, including the additional worker changes.

### Failures during development

* Changing every occurrence of the sequence constant first hit
  `test_pw_pending`, which exercises the paged writer. Restricting the
  edit to the served guard gave `"ok":true,"passed":47,"failed":0`.
  Adding MAX and MAX-1 led to `"test":"test_pw_exhausted"` with
  `integer overflow: 18446744073709551616 outside Scalar(U64)` under M5.
  No production edit to the correct sequence comparison was needed.
* An exploratory worker probe failed to build with
  `error[E0422]: cannot find struct, variant or union type CollectionWork`.
  It now imports the door type explicitly. Short deadlines while
  searching for individual cases excluded long native cuts and worker
  waits. An interrupted idle mutation reported `AssertionError: running 1 test`.
  The final idle probe steps an empty paged service directly. No timeout,
  signal or build error counts as consumer evidence.
* The gate rejected two inadequate probes with
  `pw_launch: consumer still passed after K result changed` and
  `pw_next: consumer still passed after K result changed`.
  A later reopen could restore authority and changing one available
  kind to another did not affect the rest predicate. The probes now
  check fencing immediately after launch and change an occupied inbox
  to empty for the predicate. A separate, intentionally wrong Rust
  adapter retained the call but counted occupied payloads itself.
  Its unperturbed result and its changed-call result both passed the
  Cargo test. The gate rejected it with
  `pw_count: consumer still passed after K result changed`.
* I stopped a preliminary sample when grant carry was added to the
  shared replay. The incomplete sample reported `FileNotFoundError`
  for load.lsrk.tsv and was discarded. The next sweep failed with
  `SURVIVED served.lsrk:111` and `SURVIVED served.lsrk:163`. Adding
  test_pw_finish_fences and test_pw_open_and_cut rejected both changes.
  The final sweep ran against the updated joined inputs on all nine files.

### Final sample and timing

[The sample](mutation-runs.tsv) covers 360 edits. Tests rejected 352
and the compiler rejected five malformed range edits with
`expected exclusive upper bound '..<'`. No sample timed out. Three
[equivalences](mutation-survivors.tsv) remain. Each receipt names the
pin and a hash covering the compiler binary, all local and vendored K,
the tests, replay scripts and vectors. The individual log digests
include wall times and can vary across runs.

The [nine paired samples](samples.json) use the same release library
as the full check. Mixed admission of 4.5 million operations took
9.25 ms median through Rust and 61.96 ms through K. The median of
the paired ratios was 6.83×. Peak RSS reached 2,176 KiB for Rust and
2,048 KiB for K. Each checksum was 14,000,000. Timings varied under
concurrent machine load. This is a scalar admission benchmark only.

### Verifying the retained sample

The full launcher checks the [nine stored logs](oracle/mutations) and
the input hashes before invoking the Rust suites. The two extra columns
in [the report](mutation-runs.tsv) expose the compiler binary and
generated replay digests that went into the original input hash. I
recovered them from that sweep and checked that every original input
and log hash still matches. This check can run on a different host.
It validates the saved Linux sample and never attributes it to a new
compiler binary. The targeted mutations run separately on the live build.

In scratch, the launcher refused seven individual edits to worker K, a
saved load vector, base text, collection API K, a device log, a refusal
count and the survivor list. The first negative test expected the wrong
diagnostic for base text. The existing base check stopped earlier with
`save edited files outside vendor/base before using --write --replace-edited`.
After correcting that expectation all seven checks passed.

### Archive run and recovery

I ran the writer from a Git archive of 38f1a2b28a with Rust 1.100.1,
Exact3 fa6a2bcc and Laser 3214567e on Linux x86-64. The release stock
capture finished in 10,172.08 seconds with 230 passes, including seven
extra probes. The K-backed extended suite finished in 10,133.76 seconds
with all 20 passes and the expected 203 filtered tests. They used
separate scratch workspaces and Cargo targets.

The first full invocation stopped on targeted mutation 16. The device
completion disjunction had been changed to a conjunction. Laser reported
`'passed': 0, 'failed': 0`, `'entry_errors': 1` and
`'status': 'invalidated'`. The harness stopped at
`assert report['entry_errors']==0,report`. The output did not identify
the cause. I gave the invalidated run no credit. Rerunning the same
source gave 52 passes and one failure in test_pw_device_requests on
all three arms.

I resumed the check in scratch using the completed release logs,
captured inputs and K entry traces. I checked the SHA-256 digests of
both logs, all ten capture files, joined source, library, normal and
instrumented bindings and replay source. The recovery driver parsed
the successful test totals from the existing logs. It used the archive's
check.py for the rebuild, generated comparisons, replay and integration.
The rebuilt library and replay matched the first run byte for byte.
All 24 targeted edits ran again, each with a complete three-arm result
and at least one failing test. The evidence combines those stages of
one fresh comparison. There was no uninterrupted full invocation.

The later launcher addition in 274b393c14 verifies the saved sample.
I exercised that verification separately in a fresh archive of the
crate and its ports and reran quick replay without a Rust source tree.
All 53 tests passed. The library bytes and generated replay matched the
full build and mutation sweep respectively. No implementation, binding,
vector, replay test or integration code changed between these archives.

| Check | Result |
|---|---|
| Lean, writer | 392 approved and 266 residual |
| Lean, Wasm replay | 973 approved and 440 residual |
| Distinct vectors | 1,734 fresh plus two saved inbox schedules |
| Native, ASan/UBSan, Pilot and Wasm | 53 passed on each |
| pw_collection, pw_same, pw_rows and pw_feed | 1,000,000 Rust comparisons each, including 566,073 invalid UTF-8 pairs for pw_collection |
| Overflow behavior | 37 cases in each of four compiler configurations, 148 total |
| K-backed writer | 203 unit, 10 device host, 3 compile-fail and 20 extended passed |
| Dependent exact-origin-start | 45 passed including the three ignored Linux strace cases |
| Example and precedence | Both launches passed, both missing-argument panics caught, identical guard output |
| Entry challenges | 23 stock consumers covered 76 entries, all 76 changed answers failed the consumer |
| Bypass controls | All 76 early returns and all 76 overrides failed the gate, as did the Rust pw_count fallback |

The four integration binaries each contained 88 writer exports. The
ordinary writer suite reached 72 direct entries and exact-origin-start
reached 59. Across the complete run all 76 direct entries were observed.
Separate checks read the challenge logs, verified the failed and
successful consumer outputs and matched the compiler, library and
dependency hashes in [evidence](evidence.json). I compared all 68,725
archive files with their initial hashes after integration. They were
unchanged. Both overlays retained all 22 Rust test files and installed
the seven replacement files byte for byte. All 29 paths have exactly
one coverage row across the checkout.

The current run covers Linux x86-64. I could not test the updated
adapter on macOS arm64. Typed Rust payloads, callbacks, host operations
and native dependency implementations remain as listed in the README.
