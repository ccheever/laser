# Grid geometry audit response

The independent review of 49a000de2 confirmed both assigned Rust files
at rung 3. Rust and K agreed on the reviewer's examples. The changes
below extend the tests and evidence. The production K is unchanged.

## F1 · Failure after ratio transfer

[gd_ratio_block_inline_clamp](oracle/full/fixtures.rs) uses a grid with
definite 100px offers and a 100px by 50px item area. The child has a
2:1 ratio, zero margins and start alignment on the inline axis. Both
measurement flags are false. Stretching the block and transferring it
gives 100px before the inline clamp.

The original Rust constructor returns NanInput for a NaN minimum width.
Operation 25 now replays this failure, the 3px and f32::MAX controls,
bounds at 100px and 101px, and corresponding maximum-width cases.
For both NaN bounds a measurement succeeds because it skips that transfer.
The [full mutation suite](oracle/full/mutations.tsv) seeds M12 by
replacing the clamped-result check in item.lsrk with `if false`.
The harness requires a differing reply from a real vector.

## F2 · Wrapping and checked coordinate flips

[The optimized Rust harvest](oracle/harvest.rs) supplies the expected
point bits. Both reviewer examples use RTL with zero parent and child
block sizes. The values in this table are raw integer units.

| Writing mode | Parent inline | Child inline | Origin (inline, block) | Rust and K packed point |
|---|---:|---:|---|---:|
| HorizontalTb | i32::MAX | i32::MIN | (i64::MIN, 0) | 2147483648 |
| VerticalLr | i32::MIN | i32::MAX | (i64::MAX, i64::MIN) | 9223372034707292160 |

The release vectors also isolate each subtraction on both flipped axes.
For example, subtracting i64::MIN from −1 reaches i64::MAX. Subtracting
a child size of −1 then wraps. [Full replay](oracle/full/check.py) packs
the 32 optimized point results as operation 10 with the debug flag clear.
The checked Rust capture supplies operation 10 with the flag set.
[gd_checked_flips](oracle/full/fixtures.rs) exercises the same extreme
origins, adjacent successful inputs and the two separate overflow sites.
A checked overflow must return an empty reply and become a panic in
the adapter. A Laser error cannot pass as an empty reply.

The full suite seeds M3 on the first inline subtraction and checks the
other three wrapping subtractions independently. Two more mutations
disable the debug checks for RTL and VerticalRl separately. Each seed
must change an operation 10 result or its return code.

## F3 · Parent inventory

[The group manifest](coverage.csv) is authoritative for geometry.rs
(992 lines) and style.rs (100 lines). Both are complete at rung 3.
The live adapter borrows tree facts and layout API replies from Rust.
K makes the geometry and style decisions. Neither row claims a test
file. This group has no private copy of base and no STALE-BASE entry.

The audited parent had a duplicate style row and a stale rung 2
geometry row. The lead removed both in the integration branch.
After the merge of 0b618a2e6 the parent inventory checked all 22
unique Rust paths, their line counts and their implementation paths.
The group has no partial or untouched row. See
[For the lead](NOTES.md#for-the-lead) for the aggregate evidence refresh.

## Isolated reproduction

I compared the wire records with those at 49a000de2. Every original
record remains. I replayed just the 55 additions on release Wasm,
first on the unmodified join and then on each reviewer mutation.

| Build | Mismatches among 55 additions | Observed difference |
|---|---:|---|
| Unchanged K | 0 | All Rust replies matched |
| M12 | 2 | NaN minimum and maximum both returned success instead of diagnostic 1 |
| M3 | 2 | Both extreme RTL examples returned Laser error 2 instead of coordinates |

## Additional mutation evidence

The reviewer also classified M5 as equivalent. In limits.lsrk the final
clamp computes the larger of the lower limit and the capped width.
When the maximum is below the minimum, both candidate upper limits are
at or below the final lower limit, which includes the edges. They yield
the same lower limit. Otherwise the two caps already agree.

Run `./check.sh` for the targeted mutations and the Rust comparisons.
Run `bash oracle/full/sample.sh` for the separate 40 seeds per production
file. Each copy rebuilds the joined K and runs both committed corpora.
See [evidence.json](evidence.json), the [sample](oracle/full/kmutate.tsv)
and the [equivalence arguments](mutation-survivors.tsv).

## Verified run

A clean archive of ef9c98b41 passed `./check.sh build` with RUST_TREE
unset and `./check.sh` with K 9d7587d8 and Rust 1.100.1 on Linux x86-64.
The archive file hashes were unchanged. macOS was not run here.

* 10,384 helper comparisons and 46,454 full calls matched. The
  original 65 grid tests and 14 extra fixtures passed during capture.
* The native replacement passed 65 grid tests and 181 block tests.
  Four block tests were ignored. All 27 skipped-call controls failed
  with the expected missing operation.
* All 45 helper and 23 full mutation checks rejected the changed
  programs. The first M12 mismatch was at zero-based vector 38,889.
  M3 failed at 7,156. The other three substitutions failed at 7,159,
  7,168 and 7,174. The two debug-check deletions failed at 896 and 897.
* The independent kmutate run across the seven K sources rejected
  273 of 280 changes. Seven were equivalent and none timed out.

## Merge verification at 0b618a2e6

The merged group passed `./check.sh build` without RUST_TREE and
`./check.sh` with the pinned Rust tree on Linux. The only change
to this lane's evidence was the helper test count, now 23. The new
missing-root test preserved seven credits and caught a separate
deliberate change that returned zero. The two replay corpora,
68 targeted mutation refusals, 27 skipped-call refusals and native
grid and block results matched the archive run. The separate 280
mutation sample above comes from the earlier run.
