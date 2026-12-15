# Response to the gpu-wgpu audit

The reviewer confirmed the three complete logic files at rung 2 on
revision 49a000de2. Their detailed mutation table reports M01 through
M20 refused and M00, a whitespace-only change, accepted. Their edge
and generated comparisons reported no incorrect answer. The three
findings concern what a fresh run can establish.

## F1. Separate portable work from device creation

Run `./check.sh portable` with the pinned Rust and K environments.
It never requests a GPU. The Rust oracle now has separate portable and
device tests. The portable test runs all enum, binding, usage, feature,
sample and canvas cases before the first device request. It also includes
the reviewer's requested and available mask pairs with both seed values.
Every saved vector from the audited revision is still in the replay.

The portable stage regenerates the blend fixture products without drawing,
replays the five device validation cases before execution, compares
Unicode data and runs the K tests in native release, sanitized native,
Pilot and freestanding Wasm. It builds both libraries, runs the release
generators and checks the adapter's portable decisions. The default
command also samples all implementation files. If the reference reports
no adapter, the live stages are named in `not_run` and `suites_passed`
is null. Any other probe error fails the check. The 372 saved device
vectors and the recorded dispatch ranges still run in K in portable
mode. A live run also regenerates those vectors and records fresh ranges.

## F2. Prove that successful results affect the driver

The original early-return checks establish reachability. In addition,
`oracle/decisions.rs` runs the same inputs in the stock and mixed
workspaces. The check first requires equal answers. Each subsequent
process changes exactly one successful K return or initialized output
after the ABI status check. The process must exit successfully and the
specific downstream field must differ from Rust. A marker alone, an
unwrap panic or a change to another field fails the control.

The 22 portable probes observe conversions, canvas outcomes, fault
text and pending state. Eleven live probes observe attachment admission,
published width, removal, staged bytes, excess writes, submission,
remapped buffers and capacity. An inventory check compares these 33
bindings with the native adapter call sites for the three complete
files. Browser-only calls and the five partial sources are outside this
claim. Evidence records the reference and perturbed values separately.
The independent early-return and capability controls still run.

I also replaced the sample converter in scratch with a driver that calls
wg_samples, discards the result and computes the correct Rust answer. It
passed the ordinary comparison, then failed the successful-answer check
with `wg_samples: successful answer was skipped or discarded at samples`.
The original driver was restored after the probe.

## F3. Validate each mutation file in scratch

`./check.sh mutations` writes logs and samples under
`$CARGO_TARGET_DIR/wgpu-mutations`. After each file, the sampler
checks source lines, result classes and the exact explained changes.
An unknown survivor, timeout, empty file or missing expected survivor
fails immediately. The full check reads that fresh sample. The shorter
`check` and `portable` modes identify their committed archive as
historical. A deliberately changed browser report was rejected by
the standalone validator before any Rust suite ran. The new platform
module also stopped at the sampler on its first run. At equality,
returning the adapter limit or the identical default is equivalent.
That case is now documented. The final twelve sweeps rejected 474 of
480 changes, with six explained survivors and zero timeouts. With
elapsed time removed, every fresh report matched the archive exactly.
The checkout stayed clean throughout the sweep.

The second seed sampled another 440 changes in the original eleven
modules. Of the twelve survivors, five called for new tests. The new
cases check the size-only quote path, exact parser prefix, empty
diagnostic line, FIFO cancellation and refusal of an incomplete pass
without mutating a pending plan. The two comparisons at the same
excerpt line have the same explanation. The other equivalent changes
are listed by seed in [the survivor table](mutation-survivors.tsv).
Reapplying each of the five other edits to a fresh copy failed the
intended test on the three arms.

## Coverage and limitations

[The inventory](coverage.csv) has one row per original file. The example
is now partial. K selects the argument outcome and Rust keeps the path,
device creation, file read and measurement helper. The other five partial
rows identify the remaining platform work. The reviewed three complete
rows retain their rung 2 status. No new independent verification is
claimed.

A source archive containing the crate and published base snapshots ran
`./check.sh portable` on macOS. It passed the 171 three-arm and Wasm
tests, ten direct refusal tests, twelve module controls and 22 portable
successful-answer checks. Live checks were marked unrun in that invocation.
The Linux host from the review was unavailable here. In an isolated
probe I passed an instance with no enabled backends into the original
device-opening method. Its actual no-adapter error selected the skip
branch and left a null suite verdict. The native Metal suite result
is separate from portable verification.

The full command exited 1. Stock Rust passed 103 tests, failed the
pass-7 hardware timestamp assertion and ignored two. With both ignored
workloads included, the observed Rust and mixed runs each passed 105
and failed that same assertion. The split probe failed on both, and
the empty frame passed on both. All 24 active dependent tests passed.
The 110 early-return controls, 33 successful-answer controls and both
example drivers behaved as expected. [The evidence](evidence.json)
retains the failed suite verdict. Rung 3 remains open.
