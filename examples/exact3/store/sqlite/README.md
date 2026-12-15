# Native SQLite store

The Rust crate rejects wasm32. The K library targets native64. Coverage
distinguishes the complete marker scanner from the partial native module.

| Rust interface | K counterpart | State and release |
|---|---|---|
| lib.rs reexports SqliteDirectory, Sqlite, target guard | none | Rust module and build guard |
| SqliteDirectory, StoreDirectory::Handle = Sqlite | sq_open, sq_connect, sq_lease | K tracks mode, epoch and release obligations. Host holds Connection, directory path and lease descriptor. |
| SqliteDirectory::open_exclusive, open_shared, StoreDirectory::open | sq_open, sq_create, sq_header, sq_payload, sq_wal_limit | K chooses probes, fallback, staging, publication and sync. Host performs file and SQLite calls. |
| open_next_reserved_when, StoreDirectory::open_next, open_next_when | sq_open, sq_epoch, sq_advance, sq_transaction | K orders admission, checks the epoch fence and decides whether to advance. Rust invokes the supplied callback under lease. |
| StoreDirectory::close, destroy | sq_close, sq_destroy, sq_kind, sq_format, sq_staged | K orders close, unlock, sidecar removal and sync and selects errors. Host releases resources. |
| Sqlite, Store::opened_durable | sa_opened_durable | Rust trait default remains false |
| Store::get, get_many, range, SqliteRead::read, read_many, visit | sq_key, sq_range, sq_limit, sq_bounds, sq_gather, sq_visit, sq_sql | K validates, requests snapshots and chooses cursor actions. Host steps statements and lends transient rows to the caller. |
| Store::commit | sq_transaction, sq_credit, sq_budget, sq_write, sq_cell, sq_read_epoch, sq_write_epoch | K controls durability, credit, writes, sticky failure, rollback and commit. Host retains the transaction and error payload. |
| Store::maintain, space | sq_checkpoint, sq_space | K selects checkpoint and counts bytes. Host supplies metadata and executes PRAGMA. |
| native::kind::before_sqlite (private) | sq_kind | K directs ordered directory probes and validates bytes. Host supplies filesystem completions and drops descriptors. |

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
Run `./check.sh build` for the verified K library without Rust sources.
For `./check.sh` and `./check.sh bench`, also set RUST_TREE to the
pinned Exact3 workspace. Export K_PIN and EXACT3_PIN for the run. Use absolute environment values. The checks
build a reference workspace, a separate integrated workspace and the
generated bindings under CARGO_TARGET_DIR. Cargo runs offline and locked.

The full check runs debug and release suites, the ignored cases including
the serial schema matrix, the driver and file-host checks. Allow several
minutes for the matrix. The benchmark compares placement on the same
key and value lengths and writes nine raw pairs to oracle/baseline.csv.

## Ownership

Start sq_kind with six zero words. Each call consumes one completion.
A terminal decision releases both directory iterators and any open
file. Only Rust holds file descriptors and raw paths.

The 16 words passed to sq_open hold admission decisions and the pending
release across calls. sq_destroy uses indices into sidecar names. The
transaction driver asks for one effect at a time, including the rollback
path. sq_sql supplies 28 statement texts at runtime. The adapter caches
their bytes and owns the rusqlite bindings, cursor lifetimes, second step
of DELETE RETURNING, live column loans, VFS and platform calls. SQLite
owns the query engine and persistent storage. These foreign objects
remain substantial enough to keep native.rs partial.

The integration replaces both production modules and keeps the original
in-file test tail and test tree. The Rust oracle and benchmark total 412
lines. Rust adapters total 1,542 lines, including 104 for the scanner
and 32 for the extra SQLite file-host schedules. Generated bindings,
orchestration and vendor files are excluded. Other backends and the raw
SQL controls of the schema suite remain Rust.


## Independent mutation check

Run `./check.sh mutate` with the build environment to compare the
joined K against the committed vectors. This uses a Lean-checked native
ABI, compiles the test entry points and checks every returned status
and boolean. An unchanged copy must pass first. To repeat the seeded
sample from the crate directory, run

```sh
for file in *.lsrk
do
    kmutate "$file" --root . --max 12 --seed 1 --run './check.sh mutate'
done
```

The main `./check.sh` builds fresh Rust vectors, runs the three K test
arms, checks the explicit mutations and records the compiler pin and
Rust version in evidence.json.
