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
Use the local store/api sources, including sa_utf8 and packed rows.
The path component helper implements the Unix semantics of this host.
No Windows path or parallel process execution was tested.

## Checks

[observed] [Evidence](evidence.json) records 3 K tests with
468 commands in the frozen Rust trace. Optimized native,
ASan/UBSan with forced checks and Pilot agreed. The separate native
and Wasm runs each matched 468 debug and
468 release commands. Tests rejected 14 source mutations.
The Rust adapter runs passed 32 tests with 3 ignored.
These counts include dependent tests.

On compiler dc92ac9b Lean approved 319/611 sites on
each target, leaving 292 checked. The joined module includes the
trace entry and adapter ABI. Lean does not establish output equality.
Update 1 supports public integer record declarations. The functions
here exchange records by value and some records have boolean fields.
The update removes no join or duplicated type. See the LSR0203 probe
in lane BLOCKERS.md. Shared declarations live in types.lsrk. The base
directory at the merge had no numbered snapshot for vendoring.

## One bench run

50 replays of a small registry with shared handles, commits and nested reads.
Three alternating pairs follow one warmup. Each process runs the same
release harness and checks its final digest against the other arm.
Elapsed time excludes process startup. Peak RSS includes it. The printed
range is the smallest and largest paired ratio on this shared arm64
machine. Use ./check.sh bench to repeat after ./check.sh.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 2.0996 | 1.2931 | 2490368 | 2277376
2 | 2.1269 | 1.2044 | 2490368 | 2277376
3 | 2.2142 | 1.2343 | 2506752 | 2277376

449 frames per replay. K/Rust median 0.566, range 0.557 to 0.616.

[inferred] The K run reuses fixed work buffers. Rust clones returned values and
creates vectors. This is a hostless integration baseline for the trace.
Large registries remain unmeasured. The timing predates moving the epoch
message and lease capacity request into K. Neither is on the timed path. The sample is too small for a shipping decision.
