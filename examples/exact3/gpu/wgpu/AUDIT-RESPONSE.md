# Response to the second gpu-wgpu audit

The independent review of 87e89b5966 found no wrong result. It confirmed
four complete rows at rung 2, five partial rows and 21 replayed rows.
The scope remains unchanged. The full check passed its comparison
gate in 296 commands. The clean portable run recorded 90 commands
and agreed on every shared rung 2 field. The fixes below address the evidence gaps
and the two accepted mutations. The command for a full run is
`./check.sh`. Use `./check.sh portable` without a physical adapter.

## G1. Compare the example with Rust on a GPU-free host

[The trace harness](oracle/example_trace.py) compiles the pinned Rust
main verbatim. It observes real OS arguments and file reads, controls
the open result and checks the bytes passed to the quad checker at the
boundary of the example. It records requests, results, the requested
filename and the original argument panic payloads. Success, missing
argument, extra argument, missing file and device failure yield 20
`wg_check_example` expressions in [the vector file](oracle/vectors.txt).
The [read reproducer](repro/matched_wgpu.lsrk) comes from the same
trace. Every portable and full run regenerates and compares both.

[The three-driver comparison](oracle/platform_driver.py) also builds
the original example, the original main with the mixed library and the
K-driven main. In scratch it disables all backends at the instance
boundary for each build, then restores the sources. The three
executables must produce identical device-open panic payloads across
five argument lists, including a non-UTF-8 argument. Returning early
from either wg_example or wg_platform_reason must fail. Changing
a successful result must change the exit or error payload. This runs
before the GPU probe. The 14 live cases still exercise real devices
and the original checker.

In separate copies X07 changed the missing-argument byte count, X08
truncated the filename and X15 skipped the initial open. Each failed
the platform replay's Rust-derived tests.

## F3. Reclaim part of a backlog after disabling keep-all

X02 was accepted before this change. The new
`test_wg_toggle_keep_during_flight` enables keep-all, sends six
chunks, disables it and reclaims two. Four chunks are still in flight.
Both returned chunks must be available for reuse. The test consumes
one and checks the last return at the free-list ceiling. Replacing zero
with the outstanding count in the return guard now fails this test in
`WG_FILE=upload.lsrk ./check.sh replay`.

## F4. Exercise the exact refusal length

X12 also passed the old replay. `test_wg_refusal_loan` checks an
untouched 51-byte loan and all 52 bytes of the exact-size answer.
Changing the capacity comparison from greater-or-equal to greater now
fails `WG_FILE=convert.lsrk ./check.sh replay`. In the release generator,
every refusal among two million requests uses exactly the Rust message
length. The original feature-error answer perturbation remains active.

## G3. Bind the mutation archive to its inputs

[The manifest](oracle/mutation-pins.json) binds the compiler, source
order, joined K, shared and vendored files, runner and oracle scripts,
tests, recorded answers, generated focused programs, full replay and
individual reports by SHA-256. The verifier also checks each source
line, the sample size, each result and every survivor against the
[explanations](mutation-survivors.tsv). Stale inputs fail the check.
The verifier never writes a replacement baseline.

The six older samples for attachments, conversion, diagnostics,
directory, surfaces and upload were repeated on 3214567e. Platform
changed, and submission's focused replay now joins fewer modules, so
both were repeated too. Each run used seed 1, 40 faults, two workers,
a focused fast command and full K replay for faults it accepted. Both
commands must first pass on clean copies. Browser, execution, session
and window kept their existing samples on the same compiler. I ran
the old replay builder at 87e89b5966 and compared the generated files
byte for byte with the current builder. All four programs, their
imported modules and their reports matched. The manifest identifies
the retained records and their original runner hashes.

I also changed 12 files individually in a scratch copy and supplied a
different compiler pin. All 13 checks failed. Restoring the original
inputs restored the passing check.

The new platform survivor changes the comparison at equal inter-stage
limits. Both branches return the identical limit. The other five
equivalences remain documented. See [reproduction steps](README.md#reproduction)
for changed-file sampling and archive verification.

## G2. Separate agreement with stock from unqualified suite success

The gate now checks failure names, counts and exit statuses against
stock, including the separate split and empty probes. The observed and
adapter suites include the two ignored stock workloads. The bake suite
must pass. A different failure name with an unchanged count fails this
gate. Raw statuses and `suites_passed` remain visible in
[evidence](evidence.json). The same Metal timestamp failure in stock
and adapter still blocks rung 3. A portable run records which live
stages it skipped and leaves its suite verdict null.

## Long errors and the remaining session boundary

[The adapter](oracle/adapter/platform.rs) lends at most 1 MiB of
complete UTF-8 per call. K writes a prefix on the first piece and a
suffix on the last. Each piece is measured and filled separately.
The aggregate length stays in Rust's usize. The release comparison
uses the original Rust expressions on one million generated inputs,
including 718,576 split cases. An additional 2,097,155-byte detail
straddles the production limit inside a four-byte character. I did not
allocate a 4 GiB message.

K also chooses the callback reply, generation, loss signal and fault
text. [The deferred-event test](oracle/callback.rs) runs both actual
registration bodies, advances the session generation and compares
their error and loss replies. Changing K's signal bit changes the
observation. The physical registration, channel, atomics and resource
lifetimes remain in Rust. The session row stays partial.

## Earlier findings

The first review's portable harvest, successful-answer perturbations
and scratch survivor checks remain in the gate. All five vendored base
files match snapshot 007, and the copied device sources and adapter
match the sibling port. Build, replay and the six boundary probes run
without a Rust source tree.
