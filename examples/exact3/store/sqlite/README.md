# Native SQLite store

The Rust crate rejects wasm32. These are native interfaces. The table
describes the implemented split. See coverage.csv for implemented paths.

| Rust interface | K counterpart | State and release |
|---|---|---|
| lib.rs reexports SqliteDirectory, Sqlite, native target guard | native build only | host module and ABI |
| SqliteDirectory, StoreDirectory::Handle = Sqlite | host handle plus sq_kind and sq_header | host owns Connection, directory path and lease descriptor, K selects policy |
| SqliteDirectory::open_exclusive, open_shared, StoreDirectory::open | host open plus sq_wal_limit and sq_payload | host obtains the lease before opening, releases it after database close |
| open_next_reserved_when, StoreDirectory::open_next, open_next_when | sq_epoch, sq_advance | K checks advancement and overflow. Host invokes admission under lease. |
| StoreDirectory::close, destroy | sq_kind, sq_format, sq_staged | host closes, unlocks, unlinks and syncs |
| Sqlite, Store::opened_durable | sa_opened_durable | Rust trait default remains false |
| Store::get, get_many, range, SqliteRead::read, read_many, visit | sq_key, sq_range, sq_limit | K validates inputs. Host owns SQL cursors, snapshots, nested visitor and result loans. |
| Store::commit | sq_admit, sq_write, sq_cell, sq_read_epoch, sq_write_epoch | K checks WAL credit, chooses cell transitions and stamps strict writes. Host owns transaction, failure text and rollback. |
| Store::maintain, space | sq_checkpoint, sq_space | K selects checkpoint and counts bytes. Host supplies metadata and executes PRAGMA. |
| native::kind::before_sqlite (private) | sq_kind | K directs ordered directory probes and validates bytes. Host supplies filesystem completions and drops descriptors. |

Run ./check.sh in the lane. Use ./check.sh bench for paired release samples
of record placement on the same key and value lengths. Compare output before timing.

## Reproduction and limits

Source the lane environment and run `./check.sh` here. Scratch holds
two copies of the reference. The first builds the vectors against the
unchanged crate. The second replaces kind.rs and the production
paths listed in oracle/adapter/native.py. Generated bindings are a
scratch Cargo package. The check runs the native test suites in debug
and release, the ignored cases including the serial schema matrix,
the driver and file-host checks. Allow several minutes for the matrix.
`./check.sh bench` prints and saves nine raw pairs.

K owns the marker search, including which paths to examine, when to
read a later slot and whether to accept the first evidence. Start
sq_kind with six zero words. Each call consumes one completion.
A terminal decision releases both directory iterators and any open
file. Only Rust holds file descriptors and raw paths.

K also owns header and journal recognition, page payload limits, SQL
error classification, strict stamp encoding, WAL thresholds, range
eligibility, space arithmetic and per-entry write transitions. The
adapter executes one database operation for each write request. SQLite
owns row storage, transaction durability and cursor snapshots. Rust
still opens and closes connections, orders admission and publication,
holds locks, owns the statement cache, invokes callbacks, retains
failure text, rolls back transactions and releases handles. The native
module is partial. No WebAssembly database build is possible at this pin.

Oracle and benchmark Rust total 405 lines. The filesystem adapter is
104 lines of Rust. The 138-line Python overlay includes the SQL adapter
fragments. Generated bindings, test orchestration and vendor files
are excluded from the implementation counts.

Another 32 lines in oracle/adapter/schedules.rs expose the SQLite
backend to the unchanged shared file-host schedule as an additional
replay. Test inputs that also involve native or numbered files retain
those Rust controls. The schema tests run the adapted production store
and preserve their original independent raw-SQL controls.
