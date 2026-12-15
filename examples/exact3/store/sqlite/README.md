# Native SQLite store

The Rust crate rejects wasm32. These are native interfaces. The table
defines the planned split. See coverage.csv for implemented paths.

| Rust interface | K counterpart | State and release |
|---|---|---|
| lib.rs reexports SqliteDirectory, Sqlite, native target guard | native build only | host module and ABI |
| SqliteDirectory, StoreDirectory::Handle = Sqlite | sq_open, handle state | host owns Connection, directory path and lease descriptor, K selects policy |
| SqliteDirectory::open_exclusive, open_shared, StoreDirectory::open | sq_open reserved, shared, exclusive | host obtains the lease before opening, releases it after database close |
| open_next_reserved_when, StoreDirectory::open_next, open_next_when | sq_epoch, sq_advance | K checks advancement and overflow. Host invokes admission under lease. |
| StoreDirectory::close, destroy | sq_kind, sq_format, sq_staged | host closes, unlocks, unlinks and syncs |
| Sqlite, Store::opened_durable | sa_opened_durable | default false |
| Store::get, get_many, range, SqliteRead::read, read_many, visit | sa_validate_key, sa_has_entries, sq_limit | K validates inputs. Host owns SQL cursors, snapshots, nested visitor and result loans. |
| Store::commit | sq_admit, sq_cell, sq_write_epoch | K checks WAL credit, chooses cell transitions and stamps strict writes. Host owns transaction, failure text and rollback. |
| Store::maintain, space | sq_checkpoint, sq_space | K selects checkpoint and counts bytes. Host supplies metadata and executes PRAGMA. |
| native::kind::before_sqlite (private) | sq_kind | K directs ordered directory probes and validates bytes. Host supplies filesystem completions and drops descriptors. |

Run ./check.sh in the lane. Use ./check.sh bench for paired release samples
of record placement on the same key and value lengths. Compare output before timing.
