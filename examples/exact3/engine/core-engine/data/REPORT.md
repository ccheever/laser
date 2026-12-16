# Engine data group

All nine assigned files have highest evidence at rung 2, covering 3,547
Rust lines. Rungs 0, 1, 3 and 4 have zero rows. The subscription and
Ibex carrier files are complete (145 lines). Six test paths are replayed
(1,907 lines). The remaining data.rs row is partial (1,495 lines).
No row was promoted in this pass.

## Audit changes

The four clock operations follow target min and max ties. K verifies
live replay times before geometry sync and checks the raw session head.
The two call counters wrap or panic at the same store as Rust. K owns
the conditional map, journal suffix, dispatch and host update requests.
The captured callback still executes on the host.

The subscription table now lends sparse pages. The audit's 11-entry
workload at index 3,000,000 used 48,000,016 bytes of dense storage.
The new table used 1,536 bytes of live page data. The scan is linear.
Rust forwards Ibex open to external JS. K owns the fenced drive.
See AUDIT-RESPONSE.md for findings F1 through F7.

## Verification

A clean local checkout used compiler 3214567e on Linux x86-64.
The K tests passed 92 cases each on optimized native, ASan/UBSan,
Pilot and Wasm32. Both Lean builds reported 300 approved and 198
residual sites. Imported shared modules passed seven tests and
the header batch passed three. Both production builds also passed
without a Rust source tree. The repository check passed all 22
budget cases, issue formatting and reference validation.

The generated comparisons ran a million inputs each on headers,
messages, the conditional map, haptic names and key equality.
They covered 71,424 invalid UTF-8 messages, 64,000 turn records,
8,192 host updates, 308 sparse proposals, 812 clock batches and
1,000 clock input triples. Both zero policies passed K tests. A
separate ordered-tie model matched all 1,000 triples. Direct arm64
execution was unavailable. The 72 counter inputs matched in both
overflow configurations, including 32 checked panics.

The 15 directed mutations failed their tests. Sweeps refused 579 of
586 edits. The seven equivalents are explained in mutation-survivors.tsv.
The five refreshed ledgers use 3214567e. The ten unchanged modules
retain their original compiler pins.

The adapter passed 97 selected engine tests, 178 additional integration
tests and 12 oracle cases, for 287 passes. Two tests were ignored. The
worker passed 41. The worker thread reached 34 distinct K functions.
All 15 default-result substitutions caused an original Rust case to
fail. Separate controls caught all 72 binding bypasses returning the
expected value. The 19 assigned cases matched on both builds and replayed all 261
recorded decisions, with a separate pre-open host callback test.

The median time for 100,000 ordered subscription commits was 1.452 ms in
Rust and 3.883 ms in K. The benchmark lent eight triples (192 bytes).
The Rust tree used 24 bytes inline and requested 280 heap bytes.
See research.md for limits.

## Remaining work

The complete engine graph at 03cc742837 has a name collision between
the CeProjection record in types.lsrk and the owner in snapshot/mount.lsrk.
The data runner passed both the dependency and full graph checks with
zero diagnostics. The full graph used a scratch-only rename of the
private snapshot owner and eliminated 5,736 of 15,761 checks. The
lead still needs to disambiguate these names for the unmodified root assembler.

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
