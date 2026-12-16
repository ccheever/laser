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
| native::kind::before_sqlite (private) | sq_kind, sq_path | K directs ordered directory probes and validates bytes. Host supplies filesystem completions and drops descriptors. |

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

sq_path supplies the live database, lock, stage, removal and marker
names, including the fallback order for unreadable directories. sq_notice supplies stage
messages, fixed errors and publication diagnostics. sq_sql writes the
28 statement texts into transient buffers. Only rusqlite caches prepared
statements. The host retains the Connection, Transaction, statements,
OS paths and locks, VFS, error payloads and visitor loans. SQLite owns
the query engine and persistent storage. These foreign objects keep
native.rs partial.

The integration replaces both production modules and keeps the original
in-file test tail and test tree. The Rust oracle and benchmark total 835
lines. Rust adapters total 1,633 lines, including 104 for the scanner
and 32 for the extra SQLite file-host schedules. Generated bindings,
orchestration and vendor files are excluded. Other backends and the raw
SQL controls of the schema suite remain Rust.


## Independent mutation check

Run `./check.sh mutate` with the build environment to compare the
joined K against the committed vectors. This uses a Lean-checked native
ABI, compiles the test entry points and checks every returned status
and boolean. An unchanged copy must pass first. Pass a file as a second argument to select just the cases
which call its functions, including through other K functions.

The normal check verifies `oracle/kmutate-pins.tsv` before using the
cached results. It checks the actual compiler commit against K_PIN and
compares SHA-256 digests of the source file, vectors, scripts, tests,
all joined implementations and vendored K, and the result table. Group
hashes cover a sorted list of digest, two spaces, relative path and
newline per file. See `oracle/pins.py` for the file sets. The mutation
mode deliberately exercises edited copies without consulting the ledger.

To reproduce the sample on the recorded pin, export the build variables,
set OUT to an empty absolute directory outside the crate and run here.
Check the baseline, timeout and survivor lines in each log before
recording. Each survivor needs an explanation in mutation-survivors.tsv.

```sh
for file in *.lsrk
do
    name=${file%.lsrk}
    seed=$(awk -v file="$file" '$1 == file { print $3 }' oracle/kmutate-pins.tsv)
    echo "$seed" > "$OUT/$name.seed"
    kmutate "$file" --root . --seed "$seed" --max 40 --jobs 2 \
        --fast "./check.sh mutate $file" --run './check.sh mutate' \
        --out "$OUT/$name.tsv" > "$OUT/$name.log" || test -s "$OUT/$name.tsv" || exit 1
done
python3 oracle/pins.py record "$OUT"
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
the coverage of these probes. The current samples are in `oracle/kmutate-8.tsv`.
Earlier samples are historical. See `oracle/kmutate-history.tsv` for
their seeds and compiler pins.
