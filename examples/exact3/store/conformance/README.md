# Store conformance

The two production files generate operations and coordinate a generic store
against a reference directory. The table describes the implemented split.
See coverage.csv for what actually runs. The exported test helpers live
in Rust test files and stay with the tests.

| Rust interface | K counterpart | State and release |
|---|---|---|
| generate::Generator, new, pick, key_index, value, next | sc_init, sc_pick, sc_index, sc_value, sc_next | K advances SplitMix64 and owns the key pool and step layout in exclusive byte loans. The caller drops the loans after the last step. |
| Step::Commit, Get, Many, Range, Space, Maintain, Takeover | sc_next tags 1 through 7 | K publishes one step at a time. Borrowed keys expire before the next step. |
| drive, private drive_with_batch | sc_drive, sc_request, sc_loan, sc_batch_entry, sc_handover, sc_finish, sc_invalid, sc_target, sc_probe | K owns schedule progress, the reference registry, handovers, maintenance, invalid inputs, reopen and destroy. Rust holds opaque caller handles. |
| drive_interleaved_many | sc_request, sc_interleave, sc_snapshot, sc_reply | K orders the calls, supplies keys and values and checks both snapshots. The host moves the writer into the supplied callback once. |
| Difference { seed, step, operation, detail }, Display, Debug | sc_drive, sc_finish, sc_reply, sc_refusal, sc_unsatisfied, sc_preview, sc_difference, sc_display | K selects failure and formats UTF-8. Rust maps request tags to static operation labels, supplies typed Debug bytes and returns the Rust struct. |
| private rows, range_read, Check | sc_remember, sc_collect, sc_decode, sc_end_visit, sc_visitor, sc_stale_row, sc_view, sc_space, sc_maintenance | K stores spans and row data in growable loans and selects error precedence. Each visitor releases the row before the next request. |
| named_answers, same_epoch_answers | Rust tests/named/mod.rs | test owns handles and assertions |
| next::next_starts_at_one, next_fences_lower_open, next_is_exclusive, next_follows_ordinary_open, next_refuses_max | Rust tests/next/checks.rs | test owns lease probes and snapshots |
| next::write_row, read_row, two_call_next, split_creates_at_zero, files | Rust tests/next/checks.rs | test owns fixtures, callback and filesystem images |

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
Run `./check.sh build` for Lean-checked native and wasm32 builds with
no Rust tree. For `./check.sh` and `./check.sh bench`, also set RUST_TREE
to the pinned Exact3 workspace. Export K_PIN and EXACT3_PIN for the run. Use absolute environment values. Cargo
builds the reference and integrated copies offline and locked under
CARGO_TARGET_DIR. Node runs the Wasm tests with a 2 MiB stack to fit
the schedule replay. The benchmark checks identical generated schedules
before writing nine optimized pairs to `$CARGO_TARGET_DIR/store-conformance/baseline.csv`.

## Ownership and limits

Only pass the pool from sc_init to sc_next. The 4,096-byte pool, one
state word and 112,000-byte output loan are private to the generator.
The first seven output bytes encode the tag, durability, two bound
kinds, limit, direction and visitor limit. A zero visitor limit means
unbounded. Keys and values use little-endian u32 lengths. An all-ones
value length means delete. A zero returned offset refuses a bad loan
before publication. Discard all work after an ABI trap.

The reference registry is local to one drive. Its two lease slots
support the current and successor handles. The host grows each byte
loan on request. sc_loan caps the old size plus packet length at
4,294,967,295. An overwrite or delete may still fit when that sum is
larger. The packed reference directory, including metadata, must fit
in a single u32 byte slice. The private model can return Full for a
larger merged registry where a Rust map can grow. No multi-GiB run
was made. The drive has at most 277 initial keys and two additional
keys from its first takeover. Values are at most 99,987 bytes. The offset array
is sized from the live byte count and requested range limit. Allocation
failure or an unrepresentable byte count returns Full. K validates
reference operations before calling the external builder, sorts
the submitted entries, stages the merge and publishes on success.
ScRequest carries a task tag and command bounds. sc_request selects
the next external action. The script state holds step, enumeration index
and lookup position. A visitor uses offsets into key and row loans so
no borrowed slice survives a callback. K checks capacity before publishing
each span. An outer range failure wins over the first nested failure.

The range callback counts visits in u64. Each key loan holds 256 pairs
of offsets and at least 4,096 bytes. A short loan leaves the K cursor
unchanged and the host offers a fresh page for that key. The row stream
also uses pages, breaking between rows at 65,536 bytes. A larger row
gets its own buffer. One encoded row, including its 12-byte header and
nested reply, must still fit a u32 slice. No total byte limit is imposed
by those page offsets. Intermediate allocation is subject to host memory.

The adapters replace both production files in the integrated workspace.
Rust invokes caller-supplied StoreDirectory, Store, batch builder and
FnOnce implementations. It converts typed replies to length-prefixed
bytes, preserving order, missing values and refusal fields. K compares
the complete packets. Only failed comparisons need Rust Debug input.
The host owns backing allocations, Rust result values, static request
names and callback lifetimes. The separate memory fixture uses explicit
close and supports only the named and next-writer tests.

The Rust oracle and benchmark total 678 lines. Rust adapters total
1,396 lines including 107 for the additional memory fixture. Generated
bindings, orchestration, the Wasm runner and unchanged vendor files are
excluded from the translated source count.

The file-host tests are split across packages. For all rows run this
check and `../sqlite/check.sh`. The latter runs the SQLite-backed
creation cuts, driver, exclusive schedules and inter-kind race. Each
crate's evidence.json records its own commands. A replayed row means
the production inputs of the Rust tests ran through the adapted path.
Test helpers, the other backends and control runs remain Rust.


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
`$CARGO_TARGET_DIR/store-conformance/`. The checked-in files capture one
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
