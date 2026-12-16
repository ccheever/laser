# Engine data group

All nine assigned files have highest evidence at rung 2, covering 3,547
Rust lines. Rungs 0, 1, 3 and 4 have zero rows. The subscription and
Ibex carrier files are complete (145 lines). Six test paths are replayed
(1,907 lines). The remaining data.rs row is partial (1,495 lines).
No row was promoted in this pass.

## Audit changes

K indexes ordered module samples by the 59 group bits above the
five-bit lease offset. A refused commit leaves the tree unchanged.
The 11-entry sparse workload uses 1,072 initialized bytes. The
16,000-resource workload took at most ten calls per proposal. First
publication across the set took 2.733 ms with K and 2.569 ms in Rust.
The adversarial workload exercised the 61-call bound including commit.
Rust forwards Ibex open to external JS. K owns the fenced drive.

K now separates optional clock deadlines from their values, so negative
synthetic times work with either zero-tie policy. The conditional map
edits the shared loan directly. K handles unchanged window samples and
selects session or plan checks. See AUDIT-RESPONSE.md for G1 through
G4, the three observations and the earlier review.

## Verification

A clean local checkout of 7e1a822e8f used compiler 3214567e on Linux
x86-64 with Rust 1.100.1. The K tests passed 94 cases each on optimized
native, ASan/UBSan, Pilot and Wasm32. Both Lean builds reported 315
approved and 224 residual sites. Three shared consumers passed eight
tests. The header batch passed three sibling tests including Wasm.
Both production builds also passed without a Rust source tree. The
repository check passed all 22 budget cases, issue formatting and
reference validation. The new implementation has no local arm64 run.

The generated comparisons ran a million inputs each on headers,
messages, the conditional map, haptic names, key equality and mixed
subscription proposals. They covered 71,424 invalid UTF-8 messages,
64,000 turn records, 8,192 host updates, 983,040 window updates, 308
sparse proposals, 812 clock batches and 5,832 clock triples. The 72
counter inputs matched in both overflow configurations, including 32
checked panics. The 79 sample and 19 carrier vectors matched Rust.

All 15 directed mutations failed their tests. Sweeps refused 545 of
550 edits. The five equivalents are explained in mutation-survivors.tsv.
All 15 pins name 3214567e. Ten sweeps were refreshed and five retained
their ledgers after byte comparisons of their programs and tests.

The adapter passed 97 selected engine tests, 178 additional integration
tests and 12 oracle cases, for 287 passes. Two tests were ignored. The
worker passed 41. The worker thread reached 34 distinct K functions.
All 15 default-result substitutions caused an original Rust case to
fail. Separate controls caught all 73 binding bypasses returning the
expected value. The 19 assigned cases matched on both builds and replayed all 261
recorded decisions, with a separate pre-open host callback test.

For 100,000 ordered subscription commits across eight resources the
median elapsed time was 1.350 ms in Rust and 2.779 ms in K. The
benchmark lent a 536-byte page and a separate scratch page. The Rust
tree used 24 bytes inline and requested 280 heap bytes. See research.md
for the differences between this benchmark and the growth comparison.

The unchanged lead assembler checked both the dependency graph and
the entire engine with zero diagnostics. The complete graph eliminated
6,201 of 16,897 checks. The integration branch was current at 31a620780c.

## Remaining work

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
