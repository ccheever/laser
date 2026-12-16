# Memory directories study

[observed] K uses a packed directory list and sorted row merge, with explicit
lease slots and identity checks. This differs from the Rust trees and
Rc counts. Each callback observes a pinned directory. sm_next resolves
its base anew because a nested call can move an unrelated prefix.
Reverse visits scan for a predecessor, so a long reverse range has
quadratic worst-case cost. The merge loan can be as large as the table.
Full is a prepublication refusal. The K private-state tests check
pinning, an old token after reuse and rollback of a failed admission.
An early adapter reserved a slot for every past open. K now requests
more storage only when no free lease slot remains.

The Rust inline tests cover nested creation, a competing creation and
empty rejection. The oracle also varies epochs, validation order, reads,
early stop, deletion, repeated commits and cleanup. Conformance includes
a comparison against SQLite. As both in-memory sides can be K during
integration, the independent stock-Rust replay remains important.
Use the local store/api sources, including sapi_utf8 and packed rows.
The path component helper implements the Unix semantics of this host.
No Windows path or parallel process execution was tested.

## Audit rerun

[Audit response](AUDIT-RESPONSE.md) lists the new failure cases and
ownership boundaries. The portable Lean counts below exclude the
separate native owner build. The timings measure the portable replay,
including observation. They do not measure the integrated Rust adapter
or establish performance for large stores.

## Checks

[observed] [Evidence](evidence.json) records 9 K tests with
490 commands in the frozen Rust trace. Optimized native,
ASan/UBSan with forced checks and Pilot agreed. The separate native
and Wasm runs each matched 490 debug and
490 release commands. Tests rejected 26 source mutations.
The Rust adapter runs passed 34 tests with 3 ignored.
These counts include dependent tests.

On compiler 3214567e Lean approved 392/797 sites on
each target, leaving 405 checked. The joined module includes the
trace entry and adapter ABI. Lean does not establish output equality.
The integrated build joins its private types with the ABI. No base
snapshot is vendored in this crate.

## Third audit

[observed] The [audit response](AUDIT-RESPONSE.md) describes the
runtime call probes and seeded comparisons recorded under
`rungs.3.adapter` in the evidence. Earlier timing results below predate
these probes. The timing binary runs without instrumentation.

## One bench run before round 2

50 replays of a small registry with shared handles, commits and nested reads.
Three alternating pairs follow one warmup. Each process runs the same
release harness and checks its final digest against the other arm.
Elapsed time excludes process startup. Peak RSS includes it. The printed
range is the smallest and largest paired ratio on this shared arm64
machine. Use ./check.sh bench to repeat after ./check.sh.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 2.5657 | 1.5332 | 2523136 | 2277376
2 | 2.2880 | 1.3366 | 2490368 | 2277376
3 | 2.4961 | 1.3021 | 2506752 | 2277376

449 frames per replay. K/Rust median 0.584, range 0.522 to 0.598.

[inferred] The K run reuses fixed work buffers. Rust clones returned values and
creates vectors. This is a hostless integration baseline for the trace.
The sample is too small for a shipping decision.

## Larger integrated run

[observed] The second workload in ./check.sh bench constructs a batch of
4,096 distinct four-byte keys with 512-byte values before timing. Both
executables use the original Rust Batch. One links stock memory and
the other calls K through the adapter. Each commits once, fetches 256
keys, then verifies every byte and the order in both directions.
Each arm ran once to warm up and three more times in alternating order.
Elapsed times in microseconds include marshaling and result checks.

| Arm | Commit | 256 gets | Forward | Reverse |
|---|---:|---:|---:|---:|
| Rust | 675 | 51 | 81 | 81 |
| K | 19899 | 3843 | 345 | 36983 |
| K | 6710 | 4209 | 339 | 30630 |
| Rust | 725 | 54 | 80 | 79 |
| Rust | 786 | 61 | 72 | 70 |
| K | 8780 | 3715 | 345 | 42279 |

[inferred] The 449-frame replay masks scaling costs. K took longer
in every column here. The packed lookup scans from the first key.
Reverse visits repeatedly scan earlier rows for a predecessor. The
median reverse scan took 36,983 µs through K and 79 µs through Rust.
Arena initialization, batch marshaling and merging all fall inside
the first commit. This measurement cannot separate those costs.
