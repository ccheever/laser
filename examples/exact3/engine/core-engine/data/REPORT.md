# Engine data group

All nine assigned files have highest evidence at rung 2, covering 3,547
Rust lines. Rungs 0, 1, 3 and 4 have zero rows. The subscription and
Ibex carrier files are complete (145 lines). Six test paths are replayed
(1,907 lines). The remaining data.rs row is partial (1,495 lines).
No row was promoted in this pass.

## Ownership changes

K now runs the bounded clock visitor, including deferred mutations, live
firings, restoration, rescheduling and batch flags. The window lends two
buffers for K to manage message bytes, field ends, compaction and FIFO
transfer. K builds CeSpan rows and folds HTTP header pairs in batches
of eight. The adapter projects the resulting offsets into Rust strings.
The clock differential found a signed-zero error. K now returns the same
bits as the Rust reference on the generated inputs.

## Verification

The full check ran before and after the changes on compiler 335a4d45.
The expanded suite passed 74 tests per arm on optimized native, ASan/UBSan,
Pilot and Wasm32. Each main Lean build reported 220 approved and 153
residual sites. A separate three-module header client passed. The joined
engine at 549c1a092f checked with zero diagnostics. The repository check
passed, including all 22 budget tests.

A seeded native comparison ran 1,000,000 header lists, 1,000,000 message
submissions, 812 clock batches and 1,000 clock input triples. It checked
71,424 UTF-8 refusals. The 19 assigned cases passed in both builds. The
261 recorded decisions replayed. All twelve directed mutations failed
their tests. The sweeps caught 472 of 476 edits. The four equivalent
survivors are explained in mutation-survivors.tsv. Seven unchanged
modules retained their original ledgers with their pin.

The adapter passed 97 selected engine tests, 178 additional integration
tests and 12 oracle cases, for 287 passes. Two tests were ignored. The
worker passed 41. The worker thread reached 27 distinct K functions.
All nine intentional bypasses caused an original Rust case to fail.

The median time for 100,000 ordered subscription commits was 1.344 ms in
Rust and 1.588 ms in K. K used a 128-byte loan. The Rust tree used 24
bytes inline and requested 280 heap bytes. See research.md for limits.

## Remaining work

The 27-line update_host_facts method accepts a caller-supplied FnOnce.
The minimal export in repro/host_update.lsrk produces LSR0105. The
current compiler only specializes private functions with named targets.
Finishing data.rs also needs the core-plan session provider for typed
settlement, image operations and journal values. Rust retains the typed
transaction, codec and journal projections. The packed loans cannot
represent an aggregate byte length above u32::MAX. See BLOCKERS.md.
No shared type change is requested.

Both the stock and adapted contract targets fail to compile because a
Links fixture lacks clipboard. Three oracle cases panic in the scene
mirror on both builds. A separate native development run passed 100
tests and failed both clipboard cases during setup in each build.
Both portable clipboard cases passed on stock and K, with both adapter
traces reaching ce_take_clipboard_writes. Configurations overlap. Rung 3
requires resolving the stock failures and completing the session work.
