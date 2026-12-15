## First differential

The pinned release Rust tests passed (85 cases, 10 ignored in the two
packages together). The first replay uses explicit u32 lengths, borrowed
bytes and fixed-width wrapping arithmetic. See evidence.json for counts.
No replacement timing claim follows from scalar tests. Shipping Rust stays.

## Generated operations

202 schedules of 400 steps include every seed in the reference test,
the maximum seed and a fixed additional seed. The unmodified generator is
included by path in the oracle. Six ordered prefix lengths and rolling
FNV-1a digests per seed cover all encoded bytes. A digest collision is
possible. The adapter replaces generate.rs in a scratch copy, including
the module used directly by the dependent. The Wasm replay explicitly
requests 8-byte takeover suffixes to match the native Rust oracle.
The production encoder allows both 4 and 8. The record import update
does not cover passing an edited ScStream to sc_pick.

The bench alternates nine 32-seed pairs after a warmup. Medians were
10.36 ms Rust and 10.05 ms K. Requested allocation totals were 10,754,811
and 3,715,072 bytes, including one output buffer per seed. The allocator
counts Rust heap requests, including the loans, with no tracking of stack,
peak RSS or allocator reuse. K uses no heap internally. Both hash the same
encoded bytes. The encoding cost and instrumentation favor no conclusion
about trait-level throughput. Raw samples are in oracle/baseline.csv.

## Driver and reference model

The driver uses the store/api and store/memory files copied unchanged
from the starting checkout. No changes were made to the original examples
or other lanes. The reference is a private single-directory registry.
The handle slots hold at most one current and one new writer. A step
submits up to 279 initial writes, including the duplicate single-byte
keys. Later writes cannot introduce more than two fresh keys, because
only the first takeover commits the successor batch. The fixed 280-row
index and 128 KiB per model loan cover those inputs. The adapter supplies
the backing loans, and K owns cursors, batch charging, last-write resolution,
merge staging, publication and lease state. A refusal discards the stage.
The first stale commit must fail before publication, and a second refusal
is checked on the actual handle.

The reference lookup borrows offsets until the next registry edit. It
runs on a private immutable reference view during nested reads. It cannot
replace an unrestricted Store with arbitrarily many keys. The driver
always drops the private registry at exit. Rust holds opaque caller
handles, performs generic calls, gathers nested results and uses Eq
and Debug. The release integration retains Rust code in lib.rs, including
the Check glue and the specific callback sequence inside a script phase.
For that reason lib.rs remains partial. The interleaved callback can move
the writer into another closure, an ownership path absent from K.

The private harness runs the defects in src/tests.rs and records the
seed, first failing step, operation and complete rendered detail. A
second harness runs those same inputs with the adapter. Laser replays
the formatting from the observed fields, plus the generator, a stale
commit and a successor commit. The three-arm tests alone do not exercise
the Rust closures. The real directory, races, snapshots and failure
propagation run at the integration boundary.

The extra memory test links the vendored registry for seven cases from
answers.rs and the interface-only unit test, using the original case
bodies. The fixtures use explicit close. The ordinary suite still runs
against the stock dependencies. The subsidiary SQLite check exercises
the same Rust test modules with the adapted native store, including the
five file-host schedules and crash cuts. The driver, file-host and
supplementary counts overlap. They are separate executions.
