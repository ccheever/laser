# Response to the tracks audit

The regression cases landed in 4bad382e2 before the K changes. On the
pinned source all eight original cases passed. On the old adapter the
six direct discrepancies and the public override failed. The high-word
case passed until the reviewer's guard deletion caused "Native(2)".
The follow-up explicit-count case also reproduced a narrowing panic
before the wider selector was installed.

## F1. Growth beyond 4,096 tracks

Placement supplies the active limit. The plan grows to the requested
length, including extensions after existing proposals. The owner uses
the width of the input span for allocation steps and gd_spread_step
uses the supplied track count. Each scan appends just the current row.
The existing allocation rollback and short-loan checks remain.

* [Private Rust vectors](oracle/edges.rs) check empty plans of 4,097
  and 32,767 cells, all 4,097 proposals totalling 40,970, and the single
  proposal of 100 at index 4,096. Each runs on both implementations.
* [The public grid test](oracle/e2e.rs) borrows the solver fixture and
  drives two children over 4,097 Auto rows with a limit of 5,000. Both
  runs finish at raw height 640. The extra case is removed before
  running the original suites.
* K replays the large scan, exact growth, rollback and the HTML-sized
  plan. The session checks the final visit, cancellation and slot reuse.
  A one-row span near the end of the u32 index space catches a mutated
  width addition that overflows even though subtraction fits.

## F2 and F3. Signed weights and sums crossing a limb

The comparison with one fraction uses the signed high limb first.
The adjusted weight uses both limbs for multiplication, addition and
subtraction. A distribution round needs a strictly positive total.
The direct and K replays cover weights −100 and 200, which produce
499 and 501, and two maximum factors of 1,048,576fr, which produce
500 each. The session and step replay share this K implementation.

With wide arithmetic, removing the high-word check can leave two
equal shares unchanged. The K test also inspects the intermediate
weight for a sum of 2^64. It checks a negative sum, equality at ONE_FR,
one below it, carry and the sign of the next round. The hand mutations
include the reviewer's guard deletion and loss of the negative branch.
The other independent survivor halves a power-of-two scale on both
sides of a product. Its equivalence is recorded in the mutation ledger.

## F4. Full native group and count

The first MinLimit application selects a full u64 group in K.
Reapplying a limit or updating the base preserves it. The native
adapter transports this value alongside the grid's frozen low word.
The span owner reads the full row group and compares all bits against
its own group. Tests distinguish group 2^32 from zero while holding
the low word fixed. Track selection also accepts a full explicit
count, even when the implicit pattern has only three entries.
Track indices and arena lengths follow the grid plan's u32 domain.

## F5. Coverage ownership

This group's [single row](coverage.csv) lists the assigned source and
all joined dependencies. The lane blocker record and [lead handoff](NOTES.md)
request removal of the lead's duplicate and validation of the union of
tables. The lead owns the parent table and inventory check. This lane
cannot edit either.

## F6. Verification and adapter surface

* The runner reads tools, pins, tree and output directories from the
  environment. The native build ran without RUST_TREE. The clean export
  contained only the group, shared grid records and the vendor snapshot.
* Host test counts come from the run. The stock harvest count must match
  the unmodified integrated grid suite. The ABI probe counts executed
  guards. Floating carries compare NaNs by class and other values by
  bits, with new Rust vectors for 0/0 and infinity times zero.
* Both insertion methods now forward to K. The same entry test runs
  on the reference and adapter. [The skip check](oracle/edges.py)
  makes each used generated binding return before its native call,
  one at a time. It also skips each insertion wrapper separately.
  A fault passes the gate only if that exact early return is observed
  and the test fails. Clean bindings are restored for integration.
* Direct freestanding Wasm still fails on LaserArena. The recorded
  Wasm replay substitutes fixed K storage for 4,097 rows. The native
  rollback and 32,767-cell plan cases stay separate. The native claim
  does not extend to a Wasm arena runtime.

Run `./check.sh` for [evidence](evidence.json), `./check.sh audit` for
the [eight-file sweep](oracle/kmutate.tsv) and
[its ledger](mutation-survivors.tsv), and `./check.sh bench` for
[paired samples](oracle/benchmark.json). The port contains no parser,
serde derives, Unicode tables or platform transcendental functions.
The [report](REPORT.md) separates ordinary test results from the
ignored upstream failure.

## Second audit — wide share carry

The release oracle now multiplies 3 by a weight with high limb
`0x5555555555555555` and low limb `0xffffffffffffffff`, then divides by 1.
The high product is exactly `u64::MAX`. Adding the low product's carry
of two must wrap. Rust and K both return −3. The previous 210 share
vectors accepted checked addition at math.lsrk line 124. This vector
rejects it. The mutation suite also checks the multiplication on that
line using the existing maximum-weight case. Production K is unchanged.
