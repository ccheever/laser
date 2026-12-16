# Store web B audit response

The independent review found three gaps. All three assigned Rust files
remain at rung 3. The implementation is complete and the two Rust test
files are replayed. The Rust log calls order once after gathering into a
new table. The two other call sequences in the review are now tested
as part of the private Rows interface.

## G1. Ordering an existing table lost data

The two new native regressions failed before the fix with
`0 passed; 2 failed`. Both Rust-generated K cases also returned false
in Wasm. Commit 806b3f5eea contains the failing cases.

| History | Observed before the fix | Rust expectation now checked |
|---|---|---|
| Apply m=1, gather a=2, order | Only a remained, 8 bytes, work [0,0,4,3,0] | Forward range m=1 then a=2, 16 bytes, work [0,0,6,3,0] after probing m and a |
| Gather b=1, gather deletion of a, order twice | Empty range, zero bytes and maximum key length zero | Deletion of a then b=1, get(b) returns Some(Some(1)), 8 bytes and maximum key length one |

Rust appends the new sorted batch after the existing padded pages. It
keeps the first page even when it has room. This explains the order m
then a in the first case. `sw_b_order` now writes the new directory
entries and handles at those offsets and adds to the prior put charge.
`sw_rows_histogram` retains existing counts when a batch is empty or
contains only shorter keys. The adapter lends the previous totals and
page count, grows the vectors by the additional page count and publishes
K's result. The public K signatures and shared declarations are unchanged.

`test_sw_existing_0` and `test_sw_existing_1` compare against regenerated
Rust values. `test_sw_b_append_limits` checks short loans, excessive
counts, retained handles, mixed lengths and a no-op batch. The native
`order_after_apply` and `order_twice` tests compare forward and reverse
ranges, work and buffer contents. `split_boundary` also appends 257
gathered keys after earlier splits, orders a tombstone and deletes
the puts to expose any stale histogram counts. The seeded
`varied_batches` test interleaves applies, gathers, lookups and empty
orders across 128 additional histories of twelve batches each.

## G2. Evidence referred to the old provider join

Before the fix I reproduced the change from `15a00529` to `27be0af0`
after merging the provider updates. Both targets then had 790 approved
sites and 541 residual checks. The order fix changes the join again.
The final [evidence](evidence.json) and [sweep report](oracle/sweep.json)
record the compiler and source identities. On compiler `3214567e`, both
targets now have 795 approved sites and 551 runtime checks. The join
hash is `30ecc8c0`. The check verifies the individual hashes for both
implementations, every provider, K fixtures, vectors and mutation
runners. The directed report also covers its fault list. Fresh outputs
go to `$CARGO_TARGET_DIR/rows-check`.

`check.sh` and the kmutate runner in `oracle/seeds.py` used to source
`$LANE_ROOT/lane-env.sh` when it was present. Both now take every tool
from the environment. `check.sh` stops early unless `LASER` and `K_PIN`
are set, and it reads the Rust tree from `RUST_TREE` or `EXACT3_BASE`.
The runner change alters the sweep identity, so both files were swept
again. The committed evidence comes from a git archive of `38886ce259`
run with fresh target and cache directories and with `LANE_ROOT`,
`LANE` and `EXACT3_BASE` unset. All 76,821 archived files were unchanged
afterwards.

## G3. The 255-handle boundary needed fast coverage

Rust now supplies two additional K cases inserting into a 255-handle
leaf. Their 256-handle counterparts exercise the full leaf. The vectors
check page counts and handle moves as well as range contents. In the
native differential, ascending and descending inserts check the table
from 255 through 513 edits. I ran M7 separately through both stages.
The Wasm replay failed at `test_sw_split_8`. Native `split_boundary`
failed on zero-based insert 255, with 385 moves against Rust's 256 and
2,316 comparisons against Rust's 2,315.

All twelve reviewer mutations are in [the directed cases](oracle/mutations.tsv).
Both implementations use the new common vectors. The sampled sweeps use
`kmutate --fast` with 40 faults and two jobs per file. The unchanged
development and release Wasm joins must both pass before any fault counts.
The final fast-stage sweep refused 37 of 40 rows faults and all 40 order faults.
The three survivors in rows.lsrk at lines 42, 81 and 256 are equivalent.
The [equivalence table](mutation-survivors.tsv) explains these and
retains the earlier reviewed order.lsrk line 48 equality for reference.
No fault timed out.

## Additional sweep findings

Two sampled changes at order.lsrk line 63 read the boundary after an
unpaired last run. Spare zeroes in the fixed-size K test array hid the
read. The common vector replay now lends exactly the requested directory
length on each call. Both changes failed independently with that loan.
The directed cases odd_run_forced and odd_run_boundary retain them.

## Other review checks

The adapter controls still test every export twice, with a default answer
and a matching transcript. The group has no base snapshot, parser,
floating-point code or serde derive. Host loans too wide for the ABI are
refused before conversion. The public key and batch caps exclude that
case. The tests compare the state left behind by a caught panic. The
clean checkout run used Linux x86-64. macOS arm64 remains untested.
