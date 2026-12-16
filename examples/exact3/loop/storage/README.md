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
| logs::Capture | step 4 range | A row retains an anonymous spool reference and either an extent or the first write error. |
| logs::start_capture | step 4 start | One anonymous file per batch, shared until its last row retires. |
| logs::Capture::save | step 4 append, window | K selects UTF-8 ranges and notice, then records the written extent under the spool lock. |
| logs::publish | step 5 | The publisher serializes record writers, persists named failure files and transfers log paths to commands before record publication. |
| logs::LOG_LIMIT | LOG_LIMIT | Immutable 8,000 scalar display budget |
| logs::failure_log | failure_log | The caller lends UTF-8. K finds the first diagnostic and writes an excerpt and tail. |
| logs::remove_logs (private) | step 6 | K checks ownership and keeps foreign files. Only an empty owned directory loses its marker. |

Rust supplies OS calls, the process capture service, the subset stem and
record serializer from other modules, and conversions to the original API.
The oracle and adapter are scaffolding. No dependent package is known at
the pin. A binary test alone cannot establish rung 3.

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, EXACT3_PIN,
CARGO_TARGET_DIR and LASER_CACHE_DIR set. The planned benchmark for
`bash check.sh bench` is a paired wall clock and peak RSS comparison
of optimized Rust and K on the same failed-log excerpt, checking output
bytes on every iteration and alternating order. No performance gate.

First slice scaffolding has 35 Rust oracle lines and 114 Python driver
lines. The adapter is separate from production K.
