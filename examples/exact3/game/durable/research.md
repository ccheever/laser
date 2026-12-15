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

[observed] [Evidence](evidence.json) records 18 K tests with
1,259 commands in the frozen Rust trace. Optimized native,
ASan/UBSan with forced checks and Pilot agreed. The separate native
and Wasm runs each matched 1,259 debug and
1,112 release commands. Tests rejected 22 source mutations.
The Rust adapter runs passed 46 tests with 0 ignored.
These counts include dependent tests.

On compiler 378c10b8 Lean approved 232/343 sites on
each target, leaving 111 checked. The joined module includes the
trace entry and adapter ABI. Lean does not establish output equality.
Update 1 supports public integer record declarations. The functions
here exchange records by value and some records have boolean fields.
The update removes no join or duplicated type. See the LSR0203 probe
in lane BLOCKERS.md. Shared declarations live in types.lsrk. The base
directory at the merge had no numbered snapshot for vendoring.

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
