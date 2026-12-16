# Response to the Apple origin audit

## Second review at 31a620780c

The reviewer confirmed the four complete request machines at rung 2.
All eight independent mutations failed. The reviewer reported no wrong
answer on the generated and boundary comparisons. The earlier wrapping
fault remains covered. These results below are my subsequent checks on
macOS arm64, K 3214567e and Exact3 fa6a2bcc.

### F1. Restore the upstream inputs

The first audit run stopped with `ValueError: vendor/engine/api/types.lsrk
differs from ../../engine/api/types.lsrk`. Commit 1a24c94a0e copied that
file, engine/origin/links.lsrk and location/url.lsrk byte for byte. The
audit counted 30 files. Both `git ls-tree -r 31a620780c -- vendor` from
this directory and the clean run count 27. All 27 matched, including the
three base files at snapshot 007. No local fork was needed.

### F2. Key the sampled faults by compiler

[The cache](oracle/mutations.py) now hashes K_PIN, runner scripts, provider
files and each focused source and test input. It also compares the stored
compiler explicitly and checks each set of result rows. Changing only
K_PIN in a scratch check invalidated all eleven digests.

I verified the old focused hashes and row hashes before migrating the
four current-pin samples for diagnostic, lib, owner and queue. I reran
attempt, begin, clock, collection, directory, location and presentation.
Those seven runs replaced 272 results on 9d7587d8. The [runner](oracle/mutate.sh)
uses two workers, seed 1, at most 40 faults per file, a focused Wasm
check first and native, sanitizer and Pilot replay for candidates that
pass it. All 432 rows now belong to 3214567e. There were 431 refusals.
The sign bit of a u64 shifted right by 32 is clear, so the remaining
signed rendering at diagnostic.lsrk line 38 produces identical bytes.
Line 35 in [the explanations](mutation-survivors.tsv) is historical.

### F3. Reproduce the Cargo stages

I checked out db5c2eb735 in a fresh local clone with empty git status.
With RUST_TREE and EXACT3_BASE unset and a fresh output directory,
`./check.sh build` built all three K archives. The full `./check.sh`
then used the pinned Rust copy, locked offline Cargo and cached dependencies.
It passed 255 tests per portable target, the generated comparisons,
1,000 owner rows, 60 named faults, 51 local and 12 owner early returns,
the skipped boot, the answer controls and all ten coverage assertions.
The five configurations ran 28, 28, 28, 14 and 28 original cases per
side. Each adapter test thread called K. Five stock and one mixed doctest
passed. Fourteen probes reproduced 219 observations. The native image and
dialog probes also passed. The reverse tree still contains only this crate.
The prior reviewer stopped in Cargo. These are local reruns with no device
or Linux claim.

### F4. Challenge every clock use

[The controls](oracle/controls.py) inventory the installed clock source
and use Rust caller locations to change one successful return at a time.
The gate requires four ao_live, four ao_open and two ao_offset sites.
[A fixed launch](oracle/product.rs) gives open_wall a nonzero offset of
73 ms and 27 ms elapsed. At db5c2eb735 the ten new challenges and 64
binding controls changed 22 observations and triggered 52 consumer
rejections. The test fails if the selected consumer ignores the change.

In a disposable overlay I discarded ao_wall (A1) and the open_wall
ao_live answer (A2). The gate reported both as unconfirmed and failed.
A first version also bypassed the nested offset and caught a third missed
answer. Keeping the K offset in the calculation isolated the two intended
faults. This covers the ten named sites. Other bindings have a witness
per binding and may have additional callers.

### C paths beyond the slice limit

[The carrier](oracle/adapter/window.rs) lends at most 64 KiB at a time
for both paths and refusal messages. K sees the u64 remaining length,
chooses a cut that retains a possible UTF-8 prefix, and sizes and renders
each part. Only the last message terminator remains. The output loan
also fits u32 even at three bytes per input byte. The host owns the final
allocation. Tests cover remaining lengths below, at and above 2^32,
twelve boundary placements at production width and a million generated
inputs with small windows against Rust. I did not allocate a 4 GiB
string. Other provider and queue arenas have their own limits.

### Follow-up on the two partial files

The [final evidence](evidence.json) comes from a clean checkout of
173b8463e4 after the audit fixes. K now combines plan facts over
individual names and batches of up to 256 node kinds. Image validation
uses a u64 arena length and only the requested source. Both revised
files refused 40 of 40 new faults. The first integration compile hit
E0599 because the plan provides a Rows iterator. Filling the bounded
loan from that iterator fixed it. The final full run passed 257 tests per
target, 126 original cases per side, 52 local and 12 owner skip controls
and all 75 answer controls, including the new plan scan. All ten clock
sites are still required. The [ledger](coverage.csv) keeps the same
rungs. External registry layout and revision and C pointer lifetimes
still prevent full replacement.

## First review at 74a884c05

The sections below describe that earlier revision and its measurements.

The review at 74a884c05 found no discrepancy in the unmodified K in
6,200,533 comparisons. It left three gaps in the evidence and found one
missed arithmetic mutation. The results below are lane reruns. The Linux
review did not certify the integrated counts.

### F1. Reproduce the integrated counts separately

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

### F2. Generate the mutation table during the check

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

### F3. Check that the installed adapter consumes K answers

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

### F4. Exercise wrapping multiplication and addition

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

### Coverage and remaining work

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
