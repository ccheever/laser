# Hourly storage and logs

This group implements the storage interface in [PLAN](../PLAN.md). The table
gives the intended owners. See coverage.csv for what has landed. Every name
in the K column starts with `lo_storage_` except constants (`LO_STORAGE_`).

| Rust item | K counterpart | State and transfer |
|---|---|---|
| storage::MIN_FREE_BYTES | MIN_FREE_BYTES, minimum | Immutable 32 GiB floor |
| storage::lock | step 1 | The job checks Git's two lines and controls lock retry. A successful lock transfers to the caller until run exit. |
| storage::open | step 2 open mode | The job descends from target, retaining only a same-volume hourly handle for its caller. |
| storage::prune_before_run | step 2 run mode | The run supplies live names, root, cache and configured directories. K decides when to skip and builds the protection list. |
| storage::prune | step 2 walk mode | The traversal consumes the hourly descriptor. K owns pending identities, the path walk, postorder deletion and boundary stops. |
| storage::Pruned, Pruned::partial | step 2 report | K commits ordered left and partial paths, counts and work. Caller retains the report after cleanup. |
| storage::check_free_space | step 3, available | K selects the volume, saturates its byte count, releases descriptors and enforces the floor. |
| logs::Capture | capture_row, step 4 range | A row retains an anonymous spool reference and either an extent or the last save error. |
| logs::start_capture | step 4 start | One anonymous file per batch, shared until its last row retires. |
| logs::Capture::save | step 4 append, window | K selects UTF-8 ranges and notice, then records the written extent under the spool lock. |
| logs::publish | step 5 | The publisher serializes record writers, persists named failure files and transfers log paths to commands before record publication. |
| logs::LOG_LIMIT | LOG_LIMIT | Immutable 8,000 scalar display budget |
| logs::failure_log | failure_log | The caller lends UTF-8. K finds the first diagnostic and writes an excerpt and tail. |
| logs::remove_logs (private) | step 6 | K checks ownership and keeps foreign files. Only an empty owned directory loses its marker. |

## Boundaries

K controls the six jobs, allocates slots and descent frames in growable
loans, validates completions, and decides the order of effects and cleanup.
It formats the storage diagnostics. See [NOTES.md](NOTES.md) for word
layouts and resource transfers. The host provides initialized buffers and
executes filesystem and clock calls. It holds the Rust command, report
and record types, references to the shared locked file, filesystem handles,
directory entries and IO errors. Rust also projects paths, debug strings
and process arguments. Process capture, subset naming and record serialization
cross into other groups. The adapter mirrors LOG_LIMIT for hourly.rs.

The adapter targets Unix. One input, including its mode and tables, must
fit a u32 loan. Full Rust-sized inputs, arbitrary concurrent filesystem
changes and the cross-group owner lifetimes have no parity claim. Two
test files also exercise dispatch and planning without storage.
The workspace has no dependent of exact-loop at this pin.

## Checks

Set LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR, LASER_CACHE_DIR
and the pinned Rust toolchain. Supply EXACT3_PIN for a tree without Git
metadata. The offline Cargo cache must contain the locked dependencies.
The Wasm probes use Node, clang and wasm-ld. Keep process/policy.lsrk
beside this group and use base snapshot 007.

* `bash check.sh` builds native and Wasm with Lean, runs the three test
  arms, verifies the mutation record, regenerates and compares the Rust
  vectors, runs the generated comparisons and checks both original test
  suites and bypasses. See [evidence.json](evidence.json).
* `bash check.sh replay` runs the K builds, replays and two named faults.
  `bash check.sh fault` runs one Wasm probe for kmutate. Changed source,
  vectors, harness or compiler invalidate the sweep. To force a fresh
  sweep, remove oracle/mutations.json and oracle/boundaries.json from a
  disposable copy before running the full command.
* `bash check.sh bench` times failed-log excerpts. `bash check.sh walk-bench`
  times the original pruning fixture. Both use /usr/bin/time for peak RSS.

## Size

The ten implementation files contain 881 K lines. Scaffolding comprises
176 Rust lines for vector collection, 123 Rust lines for generated checks
and measurement, 806 Rust adapter lines and 21 Rust contract lines.
The drivers add 583 Python lines, 245 K test lines before generation,
7 JavaScript lines and 17 shell lines. Counts exclude generated bindings,
vectors and the unchanged base modules.
