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
  The SHA-256 core is from base snapshot 004. Its file is byte-identical
  to snapshot 005. Commit 9a723f226 supplies all the pinned
  inputs.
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

The final [sample](oracle/mutations.tsv) covers 40 changes in each of
nine files. Of 360 seeded changes 358 were refused, with no timeouts.
The two remaining changes and their equivalence arguments are in
[mutation-survivors.tsv](mutation-survivors.tsv). The entire sample
was repeated on compiler 9d7587d8 with the same two survivors. The separate 16
hand-seeded changes in the normal check exercise named behavior on the
assembled program.

The long release sweeps run on separate directory copies. A secondary
invocation of `python3 -B oracle/extended.py` during stock capture can
overlap them. Its result is specific to the current capture directory,
Rust and compiler pins, static library, bindings, adapter contents and
command. The integration step consumes the result once. A fresh check
removes the old capture and runs the sweep itself unless a concurrent
invocation supplies that run's result. The ordinary and extended
worker tests share neither stores nor writable source files during
this overlap. The original seed harness's cwd probes run in the subprocess
launched by their parent tests.

## Provenance of the dependency copies

All ten files under vendor compare byte for byte with the corresponding
sources under examples/exact3 at 9a723f226df7ee0ff08488d9c5e9e96b24a09041.
The base source path includes snapshot/004. The following coordinator
merge changed collection-api's internal UTF-8 implementation to call
base_validate and added base snapshot 006. The writer already uses the
upstream collection-api implementation from its pinned copy. There is no
local UTF-8 stand-in to replace. Both sides of the long test run retain
the same library and generated bindings.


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

## Admission benchmark after the compiler update

[Raw pairs](samples.json) use the same release archive as the integration
on compiler 9d7587d8. The loop alternates which executable mode runs first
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

## Integrated result

The [evidence](evidence.json) and [coverage](coverage.csv) record the
result on Exact3 fa6a2bcc and Laser 9d7587d8 with Rust 1.100.1.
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
