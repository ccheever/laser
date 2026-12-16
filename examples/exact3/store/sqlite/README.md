# Native SQLite store

The Rust crate rejects wasm32. The K library targets native64. Coverage
distinguishes the complete marker scanner from the partial native module.

| Rust interface | K counterpart | State and release |
|---|---|---|
| lib.rs reexports SqliteDirectory, Sqlite, target guard | none | Rust cfg rejects wasm32. Rust exports the two host types from mod native. |
| SqliteDirectory, StoreDirectory::Handle = Sqlite | sq_open, sq_connect, sq_lease, sq_attach, SqHandle | K tracks mode, epoch and release obligations. Host holds Connection, directory path and lease descriptor. |
| SqliteDirectory::open_exclusive, open_shared, StoreDirectory::open | sq_open, sq_create, sq_header, sq_payload, sq_wal_limit, sq_notice | K chooses probes, fallback, staging, publication and sync. Host performs file and SQLite calls. |
| open_next_reserved_when, StoreDirectory::open_next, open_next_when | sq_open, sq_epoch, sq_advance, sq_transaction | K orders admission, checks the epoch fence and decides whether to advance. Rust invokes the supplied callback under lease. |
| StoreDirectory::close, destroy | sq_close, sq_destroy, sq_kind, sq_format, sq_staged, sq_path | K orders close, unlock, sidecar removal and sync and selects errors. Host releases resources. |
| Sqlite, Store::opened_durable | sa_opened_durable | Rust trait default remains false |
| Store::get, get_many, range, SqliteRead::read, read_many, visit | sq_key, sq_range, sq_limit, sq_bounds, sq_gather, SqCursor, sq_visit, sq_scan_sql, sq_sql | K validates, requests snapshots and chooses cursor actions. Host steps statements and lends transient rows to the caller. |
| Store::commit | sq_transaction, SqCommit, sq_credit, SqEdit, sq_budget, sq_write, sq_delete, sq_cell, sq_read_epoch, sq_write_epoch | K controls durability, credit, writes, sticky failure, rollback and commit. Host retains the transaction and error payload. |
| Store::maintain, space | sq_checkpoint, sq_owed, sq_space | K selects checkpoint and counts bytes. Host supplies metadata and executes PRAGMA. |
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
key and value lengths and writes nine raw pairs to `$CARGO_TARGET_DIR/store-sqlite/baseline.csv`.

## Ownership

Start sq_kind with six zero words. Each call consumes one completion.
A terminal decision releases both directory iterators and any open
file. Only Rust holds file descriptors and raw paths.

The 16 words of sq_open carry admission decisions and pending releases.
sq_attach transfers the epoch, limits and payload size into SqHandle and
initializes durability and sticky failure. SqCommit carries the current
operation, PRAGMA, recorded epoch and stamp. SqCursor holds the lookup
index and snapshot state. K defines each record once in transactions.lsrk.
The adapter borrows generated types. The unchanged tests can write fields
through a test-only Deref and set the external Durability enum directly.

For a reserved write, K requests a loan of at most 33 SqEdit rows.
The adapter reads lengths from the validated Batch. K charges both
lengths, counts deletes, and rejects an excess entry or byte. No key
or value is copied into this loan. The caller retains the original
buffers for SQLite. K orders the second step of DELETE RETURNING
before permitting body retirement.

sq_path supplies the stage and removal names. sq_notice supplies stage
messages, fixed errors and publication diagnostics. sq_sql writes the
28 statement texts into transient buffers. Only rusqlite caches prepared
statements. The host retains the Connection, Transaction, statements,
OS paths and locks, VFS, error payloads and visitor loans. SQLite owns
the query engine and persistent storage. These foreign objects keep
native.rs partial.

The integration replaces both production modules and keeps the original
in-file test tail and test tree. The Rust oracle and benchmark total 783
lines. Rust adapters total 1,626 lines, including 104 for the scanner
and 32 for the extra SQLite file-host schedules. Generated bindings,
orchestration and vendor files are excluded. Other backends and the raw
SQL controls of the schema suite remain Rust.


## Independent mutation check

Run `./check.sh mutate` with the build environment to compare the
joined K against the committed vectors. This uses a Lean-checked native
ABI, compiles the test entry points and checks every returned status
and boolean. An unchanged copy must pass first. For the latest sample, use the compiler listed
in `oracle/kmutate-pins.tsv` and run from this directory

```sh
for file in labels.lsrk transactions.lsrk
do
    kmutate "$file" --root . --max 40 --seed 7 --run './check.sh mutate'
done
```

The main `./check.sh` compares freshly generated Rust vectors with
`oracle/vectors.txt`, runs the three K test arms and checks the explicit
mutations. It writes the vector copy and `evidence.json` under
`$CARGO_TARGET_DIR/store-sqlite/`. The checked-in files capture one
completed run. The scripts leave the checkout unchanged.

The release example generated by `oracle/generated.py` compares one
million seeded inputs per entry listed in the evidence. On a difference
it prints the seed, case and input. After the ordinary suites,
`oracle/skip.py` instruments a temporary copy of the Rust bindings.
Each direct adapter entry needs a caller in the actual tests or fixtures.
The runner bypasses one call at a time and requires its caller to fail
with the injected contract error. The original bindings are restored
after the probe.


A second runtime probe lets each call finish, then changes its successful
return. The check requires a failing caller or a mismatch with the Rust
transcript. See `AUDIT-RESPONSE.md` for the individual findings and
the coverage of these probes. The seed 1 sample is retained in
`oracle/kmutate.tsv`. The unchanged files retain the seed 5 results in
`oracle/kmutate-5.tsv`. The two new samples in `oracle/kmutate-7.tsv`
replace the old transaction sample and add the message and path tests.
