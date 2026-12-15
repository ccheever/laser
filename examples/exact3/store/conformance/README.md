# Store conformance

The two production files generate operations and coordinate a generic store
against a reference directory. The table describes the implemented split.
See coverage.csv for what actually runs. The exported test helpers live
in Rust test files and stay with the tests.

| Rust interface | K counterpart | State and release |
|---|---|---|
| generate::Generator, new, pick, key_index, value, next | sc_init, sc_pick, sc_index, sc_value, sc_next | K advances SplitMix64 and owns the key pool and step layout in exclusive byte loans. The caller drops the loans after the last step. |
| Step::Commit, Get, Many, Range, Space, Maintain, Takeover | sc_next tags 1 through 7 | K publishes one step at a time. Borrowed keys expire before the next step. |
| drive, private drive_with_batch | sc_drive, sc_request, sc_batch_entry, sc_handover, sc_finish, sc_invalid, sc_target, sc_probe | K owns schedule progress, the reference registry, handovers, maintenance, invalid inputs, reopen and destroy. Rust holds opaque caller handles. |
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
loan for the current registry and incoming packet. The offset array
is sized from the live byte count and requested range limit. Allocation
failure or an unrepresentable byte count returns Full. K validates
reference operations before calling the external builder, sorts
the submitted entries, stages the merge and publishes on success.
ScRequest carries a task tag and command bounds. sc_request selects
the next external action. The script state holds step, enumeration index
and lookup position. A visitor uses offsets into key and row loans so
no borrowed slice survives a callback. K checks capacity before publishing
each span. An outer range failure wins over the first nested failure.

The adapters replace both production files in the integrated workspace.
Rust invokes caller-supplied StoreDirectory, Store, batch builder and
FnOnce implementations. It converts typed replies to length-prefixed
bytes, preserving order, missing values and refusal fields. K compares
the complete packets. Only failed comparisons need Rust Debug input.
The host owns backing allocations, Rust result values, static request
names and callback lifetimes. The separate memory fixture uses explicit
close and supports only the named and next-writer tests.

The Rust oracle and benchmark total 645 lines. Rust adapters total
1,366 lines including 107 for the additional memory fixture. Generated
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
and boolean. An unchanged copy must pass first. To repeat the seeded
sample from the crate directory, run

```sh
for file in *.lsrk
do
    kmutate "$file" --root . --max 40 --seed 5 --run './check.sh mutate'
done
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
the coverage of these probes. The seed 1 sample is retained in
`oracle/kmutate.tsv`. The expanded sample uses seed 5 and is recorded in
`oracle/kmutate-5.tsv`.
