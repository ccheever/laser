# Engine data group

All nine assigned files have highest evidence at rung 2, covering 3,547
Rust lines. Rungs 0, 1, 3 and 4 have zero rows. The subscription and
Ibex carrier files are complete (145 lines). Six test paths are replayed
(1,907 lines). The remaining data.rs row is partial (1,495 lines).
No row was promoted in this pass.

## Ownership changes in data.rs

The lead's four published interfaces are in use. K selects the action
for each DataPath operation, owns the sorted conditional map, binds
clock and replay turns to journal handles and controls single-use
host updates. The captured function still executes on the host. A
failed map grant withdraws the proposed validators before release.
The shared callback protocol removes the need to export a closure.

## Verification

The 3214567e run passed 80 tests per arm on optimized native, ASan/UBSan,
Pilot and Wasm32. Both Lean builds reported 275 approved and 201 residual
sites. The three separately imported modules passed seven tests, and
the imported header batch passed three. The lead assembly of data and
state checked with zero diagnostics. The repository check passed all
22 budget cases.

Generated comparisons included one million operations on each of the
conditional map, headers and message queue, plus 64,000 turn records,
8,192 host updates, 812 clock batches and 1,000 clock input triples.
The queue inputs included 71,424 UTF-8 refusals. The 15 directed
mutations were caught. Sweeps caught 578 of 586 edits. The eight
equivalent changes are explained in mutation-survivors.tsv. The eleven
unchanged modules retained their original ledgers and compiler pin.

The adapter passed 97 selected engine tests, 178 additional integration
tests and 12 oracle cases, for 287 passes. Two tests were ignored. The
worker passed 41. The worker thread reached 34 distinct K functions.
All 15 intentional bypasses caused an original Rust case to fail.
The 19 assigned cases matched on both builds and replayed all 261
recorded decisions, with a separate pre-open host callback test.

The median time for 100,000 ordered subscription commits was 2.390 ms in
Rust and 5.660 ms in K. K used a 128-byte loan. The Rust tree used 24
bytes inline and requested 280 heap bytes. See research.md for limits.

## Remaining work

The complete engine graph at 03cc742837 has a name collision between
the CeProjection record in types.lsrk and the owner in snapshot/mount.lsrk.
The mandatory full join fails after the independent results are saved.
The next step for the lead is to separate or rename the snapshot owner.

Finishing data.rs requires typed Session, HostFacts, plan value and
API Turn providers, including the contiguous turn log shared across
writers. Rust still executes settlement, key and image operations,
decoding and typed projection. Aggregate byte loans above u32::MAX
are unsupported. The exact requests are in NOTES.md.

Both the stock and adapted contract targets fail to compile because a
Links fixture lacks clipboard. Three oracle cases panic in the scene
mirror on both builds. A separate native development run passed 100
tests and failed both clipboard cases during setup in each build.
Both portable clipboard cases passed on stock and K, with both adapter
traces reaching ce_take_clipboard_writes. Configurations overlap. Rung 3
requires resolving the stock failures and completing the session work.
