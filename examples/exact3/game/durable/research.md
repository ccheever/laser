# Whole-blob storage study

[observed] The hostless model keeps sorted rows in memory. A reopened
store owns a separate copy. The commit-but-error seed publishes before
returning Fault. The trace compares status, get, names and the complete
image after each operation. The early slice adds 1,042 direct name
comparisons. The row and integer helpers are a gdur-prefixed counterpart
to the ones in store/api. A fixed array can supply a caller loan to
both native and Wasm. A slice cannot be a field in the saved store.

The first Wasm run returned status 1 when the driver passed flat
parameters. Wasm passes an address for each slice descriptor. The system
archiver rejected rcsD, so the check compiles the emitted C with Clang
and archives it with rcs. The independent hosted test runs sixty frames,
saves, reopens and restores. A separate exact-game-core experiment
failed its test-registration check. Bun 1.4.2 is below the required
1.4.5. See the lane report. No test was modified to avoid that check.

## Audit rerun

[Audit response](AUDIT-RESPONSE.md) lists the new failure cases and
ownership boundaries. The portable Lean counts below exclude the
separate native owner build. The timings measure the portable replay,
including observation. They do not measure the integrated Rust adapter
or establish performance for large stores.

## Checks

[observed] [Evidence](evidence.json) records 22 K tests with
1,259 commands in the frozen Rust trace. Optimized native,
ASan/UBSan with forced checks and Pilot agreed. The separate native
and Wasm runs each matched 1,259 debug and
1,112 release commands. Tests rejected 27 source mutations.
The Rust adapter runs passed 46 tests with 0 ignored.
These counts include dependent tests.

On compiler 3214567e Lean approved 278/408 sites on
each target, leaving 130 checked. The joined module includes the
trace entry and adapter ABI. Lean does not establish output equality.
The v1 session declarations use fixed-width public records in
[shared/session.lsrk](shared/session.lsrk). The private provider still
uses boolean fields and editable loans. The manifest joins its definitions
with the consumer to make those calls available.

## Store v1 for game/core

[observed] The additional three-arm test in [oracle/archives.lsrk](oracle/archives.lsrk)
runs the archive publication and selection cursors with game/core's name
encoder and root and delta fixtures. A targeted rename failure on the
second operation leaves the delta present and the root absent. Retrying
the root succeeds. A separate test of the commit-but-error seed recovers
the published bytes even though the writer received Fault.

The portable trace retains one session across commands. The synchronous
Rust adapter borrows an already serialized provider and uses a local
session for each call. The K protocol tests cover overlapping requests,
wrong provider and stale tickets, short reads and retries. The device
callback contract is tested with supplied completions. This experiment
does not exercise a physical device or replace the consumer's host loop.
The full exact-game-core Rust suite remains outside this check.

## Third audit

[observed] The [audit response](AUDIT-RESPONSE.md) describes the
runtime call probes and seeded comparisons recorded under
`rungs.3.adapter` in the evidence. Earlier timing results below predate
these probes. The timing binary runs without instrumentation.

## One bench run before round 2

100 replays of 256 seeded put, page, drop, stop and reopen operations plus reset.
Three alternating pairs follow one warmup. Each process runs the same
release harness and checks its final digest against the other arm.
Elapsed time excludes process startup. Peak RSS includes it. The printed
range is the smallest and largest paired ratio on this shared arm64
machine. Use ./check.sh bench to repeat after ./check.sh.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 5.8116 | 2.0583 | 2736128 | 2277376
2 | 6.6924 | 2.0940 | 2736128 | 2277376
3 | 5.5546 | 2.0704 | 2785280 | 2277376

257 frames per replay. K/Rust median 0.354, range 0.313 to 0.373.

[inferred] The Rust observer clones blobs by name for its snapshot while K
copies packed rows. These times include observation and allocation.
They do not isolate the cost of a save or establish parity in a host. The sample is too small for a shipping decision.
