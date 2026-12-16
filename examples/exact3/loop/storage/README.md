# Hourly storage and logs

This group implements the storage interface in [PLAN](../PLAN.md). The table
gives the intended owners. See coverage.csv for what has landed. Every name
in the K column starts with `lo_storage_` except constants (`LO_STORAGE_`).

| Rust item | K counterpart | State and transfer |
|---|---|---|
| storage::MIN_FREE_BYTES | MIN_FREE_BYTES, minimum | Immutable 32 GiB floor |
| storage::lock | step 1, route | The job checks Git's two lines and controls lock retry. A successful lock transfers to the caller until run exit. |
| storage::open | step 2 open mode | The job descends from target, retaining only a same-volume hourly handle for its caller. |
| storage::prune_before_run | step 2 run mode | The run supplies live names, root, cache and configured directories. K decides when to skip and builds the protection list. |
| storage::prune | step 2 walk mode | The traversal consumes the hourly descriptor. K owns pending identities, the path walk, postorder deletion and boundary stops. |
| storage::Pruned, Pruned::partial | step 2, report, debug | K commits ordered left and partial paths, counts and work. Caller retains the report after cleanup. |
| storage::check_free_space | step 3, available | K selects the volume, saturates its byte count, releases descriptors and enforces the floor. |
| logs::Capture | capture_row, step 4 range | A row retains an anonymous spool reference and either an extent or the last save error. |
| logs::start_capture | step 4 start | One anonymous file per batch, shared until its last row retires. |
| logs::Capture::save | step 4 append, segments | K selects UTF-8 ranges and notice, then records the written extent under the spool lock. |
| logs::publish | step 5, log_name | The publisher serializes record writers, persists named failure files and transfers log paths to commands before record publication. |
| logs::LOG_LIMIT | LOG_LIMIT | Immutable 8,000 scalar display budget |
| logs::failure_log | failure_log | The caller lends UTF-8. K finds the first diagnostic and writes an excerpt and tail. |
| logs::remove_logs, prune (private) | step 6, time | K checks ownership and keeps foreign files. Only an empty owned directory loses its marker. |

## Boundaries

K controls the six jobs, allocates slots and descent frames in growable
loans, validates completions, and decides the order of effects and cleanup.
It constructs Git arguments and protected paths, formats raw path and
C string diagnostics, and writes ordered report bytes. The log jobs use
one directory entry at a time. K owns record ordering, time comparison,
UTF-8 cuts and notice formatting. See [NOTES.md](NOTES.md) for the ABI.

The Unix adapter converts inputs and reports, grows initialized loans,
executes OS requests and holds open files, the current directory iterator
and entry, shared spool references and error values. The command and
record owners still use Rust. Git capture, subset naming and record
serialization cross group boundaries. The adapter mirrors LOG_LIMIT
for hourly.rs. A capture write reads small windows at u64 offsets, even
for output longer than 4 GiB. A single excerpt input, record table or
aggregate walk listing still has to fit a u32 loan. Concurrent changes
during traversal can affect the directory snapshot.

The mixed test cases load table entries and unit names through the
published K loader. Dispatch still runs in Rust. A supplemental symlink
fixture exercises alias inputs on Linux. The original case remains
conditional on filesystem support for case-insensitive lookup.
The workspace has no dependent of exact-loop at this pin.

## Checks

Set LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR, LASER_CACHE_DIR
and the pinned Rust toolchain. Supply EXACT3_PIN for a tree without Git
metadata. The offline Cargo cache must contain the locked dependencies.
The Wasm probes use Node, clang and wasm-ld. Keep process/policy.lsrk
beside this group and use base snapshot 007. The check also reads the
lead's types.lsrk, shared/unit_load.lsrk, units/load.lsrk and the units
loader installer and adapter. The K build uses the committed escape
table. The check verifies its bytes against the pinned Rust renderer.

* `bash check.sh` builds native and Wasm with Lean, runs the three test
  arms, verifies the mutation record, regenerates and compares the Rust
  vectors, runs the generated comparisons and checks both original test
  suites and bypasses. See [evidence.json](evidence.json).
* `bash check.sh replay` runs the K builds, replays and two named faults.
  `bash check.sh fault` runs the original combined Wasm probe.
  The check verifies hashes for unchanged sweep inputs and keeps the
  original join order, retention fragment and probe under oracle/history.
  Changed fragments have individual kmutate records. The focused Wasm
  probe runs first with two jobs and up to 40 faults per changed file.
  The full K test of the fragment runs on survivors. Additional witnesses
  check each miss. See [research.md](research.md) for the limits.
* After the native archive has been built by the check,
  `bash oracle/discard.sh` runs the additional return-value controls.
  It uses a separate test executable and writes [discard.json](discard.json).
* `bash check.sh bench` times failed-log excerpts. `bash check.sh walk-bench`
  times the original pruning fixture. Both use /usr/bin/time for peak RSS.

## Size

The 13 handwritten K fragments contain 1,150 lines. The generated Unicode
table adds two lines. Scaffolding includes 176 Rust lines for harvesting,
242 for comparisons and measurement, 20 for the table generator, 889 for
the two adapters and 84 for test contracts. The drivers add 1,025 Python
lines, 479 K test lines before generation, 20 JavaScript lines, 17 shell
lines and a 49-line supplemental shell and Python probe. Counts exclude the frozen sweep inputs, generated bindings, vectors,
the lead's modules and the unchanged base snapshot.
