# Response to the Apple origin audit

The review at 74a884c05 found no discrepancy in the unmodified K in
6,200,533 comparisons. It left three gaps in the evidence and found one
missed arithmetic mutation. The results below are lane reruns. The Linux
review did not certify the integrated counts.

## F1. Reproduce the integrated counts separately

Run `./check.sh integrated` with the environment in [README](README.md).
This builds three K archives, verifies vendor copies and exercises the
queue owner. Cargo selects exact-apple-origin and its dependency graph
with locked, offline resolution and no test debug information. The command
omits the workspace reverse lookup, the generated-input workload, portable
replay and mutation sampling. The full check still does each of them.

The dedicated stage runs the same five stock and adapted test selections,
verifies intact test sources, compares the additional probe outputs with
the committed Rust answers and exercises F3. It prints the per-selection
counts. Its commands, outcomes and case trace remain in the target
directory. The native-image configuration requires a separate compilation
of dependencies with the Apple tool's flags. A cold build still depends
on machine load. The Linux probe needs the host equivalent of Darwin's
pthread_main_np. [linux.c](oracle/linux.c) compares thread and process
IDs for both builds. Linux's stock random-key test fixture bypasses the
Apple secure-source status, which the controls report separately.

The first cold run on macOS arm64 took 15 min 2 s with two build jobs.
It passed 126 original unit runs per implementation across the five
selections. This was timed before the final reply perturbations and
presentation diagnostics landed. The later full check exercised those
changes. A repeat of the dedicated stage with those changes and cached
dependencies passed in 3 min 31 s. Its five counts, 61 answer checks and
219 adapter observations agreed with the full gate. The full gate took
11 min 40 s with dependencies cached in its own target directory. These
are local observations on a busy machine. No Linux timing is inferred.

## F2. Generate the mutation table during the check

Update 7 changed the replay rule after this audit. The default gate and
`./check.sh mutate` now [hash each focused input](oracle/mutations.py) and
compare the recorded TSV rows with their [hashes and pins](mutation-pins.json).
They run [mutate.sh](oracle/mutate.sh) only for changed inputs. The original
audit response below describes the full sweep on 9d7587d8.

Each fresh sweep starts with empty output paths. kmutate copies the crate separately for each fault and
requires an unmodified baseline for each of the eleven implementation
files. The seed is 1 with up to 40 changes per file and two workers.
The generated owner runs natively. The other copies join the relevant
source, compile Lean-checked Wasm and execute the focused replay in Node.
Both queue paths include the arrival order harvested from Rust.

[The validator](oracle/seeds.py) requires all implementation files, checks
each sampled source line and refuses timeouts, unknown outcomes and any
surviving change without a matching line, edit and reason. Only a successful
run replaces [the table](mutation-sweep.tsv). The full run also executes
the separate named faults on the three Laser test arms. An edited historical
row cannot make a new run pass. This run refused 401 of 403 samples.
The two [equivalent changes](mutation-survivors.tsv) flip the signedness
of a zero-extended 32-bit quantity. They leave the sign bit clear for
every input. All 55 named faults were rejected.

## F3. Check that the installed adapter consumes K answers

[controls.py](oracle/controls.py) injects a change after the real native
call and its status check, leaving tracing enabled. It changes one return
value or a filled buffer per child. For each selected case the unmodified
adapter must first pass. A faulted child must reach that exact binding
and then either emit different observations or reject the changed answer
inside the consumer. A missing marker, an unchanged success, an unrelated
exit or a timeout fails the gate. An isolated panic hook identifies consumer
rejection before any panic can unwind through an extern C entry.

The update 4 matrix exercised 61 bindings. In 22 children an answer
changed. In 39 the consumer rejected the altered response. Initially
the deadline probe never called ao_accept. The control stopped on the
missing marker. It now uses the timed-press test, which rejects a false
acceptance result. The separate dialog probe covers all five typed
actions even though that timer fixture emits no dialog commands.

The check compares these witnesses against the union of bindings actually
observed across original tests and probes. For instance a changed timer
verdict must affect the timed-press fixture. Merely logging the call and
using an independent Rust answer leaves the same successful observation
and fails this check. The original bypass of the range check and the
separate standalone binding controls remain in place. This demonstrates
a dependency per binding, not coverage of every possible caller or input.

On update 7 the registry edits and plan checks each use one ABI call.
Four named faults now replace the old separate calls inside K. The
installed adapter controls perturb the combined replies and all four
new error methods. See [the current run](evidence.json).

## F4. Exercise wrapping multiplication and addition

[The Rust probe](oracle/attempt.rs) records eight Duration conversions.
At 18,446,744,073 seconds the answers for 709,551,615 through 709,551,617
nanoseconds are u64::MAX, zero and one. The next whole second also crosses
the multiplication bound. The remaining samples include 2^40 and u64::MAX
seconds. All values are produced by the narrowing in the Rust deadline
entry. The adapter uses the same helper as the live deadline.

In a disposable copy I changed both wrapping operations to checked ones
as in M1. The new `./check.sh replay` rejected it with five failures,
including overflow at exactly 2^64 nanoseconds. The original K already
returned zero there. No change to the wrapping operators was needed.
The named faults now remove wrapping from each operator independently.
The public two-second silence budget is unchanged.

## Coverage and remaining work

[Coverage](coverage.csv) retains the four confirmed source rows at rung 2.
The product fixtures now consume the same K reader and writer selection
as the public projected entry. K also assembles presentation messages.
The offset-zero callable registry and Collection forwarders in lib.rs
and the retained revision, error address and engine loans in presentation.rs
keep both files partial. The unchanged thread_probe.rs is measurement
and synchronization support with no standalone tests. The startup-probe
selection executes it, including the edit-door test. It stays at rung 0.
No real dependent exists at the pin. No file advances to rung 3.

The vendor check compared fields, number and text to the newest base
snapshot byte for byte. No refresh was required. The K-only build uses
vendored declarations and local K source with no Rust tree.
