# Apple snapshot audit response

The review of 31a620780c reported no wrong K answer. Both source files
remain partial. The test file is replayed. Each row claims rung 2.

## F-A — provider mismatch

I reproduced the provider assertion before changing the copy. I copied
scene/pixel_grid.lsrk verbatim, including scene_grid_search, scene_grid_sort
and scene_grid_compact. The assertion stays enabled. The check compares
the vendored scene files and six files from the newest base snapshot against
their providers before building. Both profiles record the provider hashes.
The K archive build needs no Exact3 source. The default gate compares
pixel answers with Rust and the K regression checks sparse IDs, zero,
the maximum key, absence and a live parent. I made no grid speed claim.

## F-B — undetected faults

The default gate runs the clean tests on native O3, ASan/UBSan, Pilot and
Wasm. It also builds 26 faulty versions of the relevant functions with
independent callers. All nine reviewer edits are among those 26. Each
must fail its own test with a complete test entry and no exhausted fuel.
The faults command runs this step without the Cargo comparison or ledger.

| Edit | Check |
|---|---|
| M1, M2 | offset_sticky checks the key and the exact document `{"1":[9223372586610590721,0]}` for 0x5f000001. Its neighbors below round to 0x5f000000. The million-input parser differential also runs 62,501 extra documents around large unsigned rounding boundaries. |
| M3, M9 | pixel_boundary checks the finite predecessor of the overflow edge and the quiet integer word produced at that edge. Rust floating comparisons classify NaNs and compare every other result by bits. |
| M4 | first_sibling makes the first physical slot a child that must outrank a sibling. A second pass ties the ranks and requires authored order. A negative rank also exercises signed i64 loans. |
| M5 | shot_213 distinguishes the scrolling flag from the adjacent flag. |
| M6, M8 | offset_key_limits checks short and exact destinations, canonical zero, a leading zero, maximum and out-of-range keys, and duplicate replacement. |
| M7 | base_boundary tests both sides of the wrapping increment plus modes 0 and 1. The Rust check also varies overflow checks and debug assertions independently. |

The additional seed-1 sweeps exercise only changed families. They use
a Wasm first stage, up to 40 faults and two jobs. The offsets fast test
bounds pull calls by one per input byte plus a terminal call. This catches
a mutant that ignores both EOF and error without relying on a timeout.
The forest tests cover short column groups, live zero as a root, absent
indices, hidden rows and a malformed cycle. Pixel tests distinguish a
missing parent from a present zero ID. The raw trials and each equivalent
edit are in oracle/mutations.tsv and mutation-survivors.tsv. The default
check verifies the ledger separately from the live behavioural tests.
Archived results retain their earlier input digests and compiler pin.

## F-C — disappearing adapter calls

oracle/bypass.py checks a fixed inventory before Cargo runs and checks
the installed code again. The negative preflight puts back Rust's parent
body and requires a missing apple_snapshot_parent error. I also removed
that call in a scratch overlay and observed the same failure from the
adapter command. Each controlled binding must run, affect the transcript
when skipped and affect it when its result is poisoned. Substituting stock
output after K runs must cancel that observed dependence.

## Scope and remaining risks

At review time Rust Visit and scene.row selected the side tables and K
only masked their IDs. The follow-up replaces selection with a K search
of every table's ordered raw keys. K now computes the UIKit tier from
kind, flags, table names and rows. The two additional calls have the
same inventory and runtime checks as the original 15 default calls.
The generated-table differential covers both profiles. Rust still
supplies scene.role, spells the tier ordinal and serializes Sides. Rust retains revision validation,
Producer, fixture decoding, foreign pointer lifetimes and callback
dispatch. The coverage notes identify these boundaries.

Column counts now use checked conversions. One ABI loan still cannot
exceed u32 length. Observation capacity is capped there. A Rust-accepted
revision that failed K staging would still reach an expect across the C
boundary. No such discrepancy was observed. The gate records rung 3 only
if the compared full suites actually pass. Matching Swift contract failures
remain visible and prevent that claim.

## Final check on compiler 3214567e

The clean clone built both archives with an absent Rust source path,
then passed check.sh all. The 285 clean cases passed on all four arms.
All 26 live negatives were refused. The 253 traces matched, as did all
1,062,501 parser outcomes and one million inputs each for extents, pixel
rectangles and observation frames. Restoring the stock parent function
in a separate copy also failed the final 17-entry default inventory.

The generated-table comparisons matched 126 membership queries and
5,796 tiers in the default profile, then 427 membership queries and
19,642 tiers in native. Both native builds passed all eight original
snapshot cases within eleven session cases plus one image ABI test.
The final five fresh mutation samples refused 195 of 200 faults. With
13 earlier samples the ledger contains 341 refusals and eight justified
equivalences in 349 trials. Both Cargo builds reported the same two
Swift contract failures. Rung 3 stays open.
