# LLP 0035 interleaved chunk heads — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the replay and proposed prefix trial before comparative timing. Dispositions are in LLP 0035.
**Input:** Laser-Heads.IHbXdn/panel/heads.txt, SHA-256 2b3dbc6341332e1b3d6ecdc3af1f3265a111073f2929cca11efa04cd8274ed87

**Verdict:** don't build width four yet. The evidence points at the design's cost, not the call count.

**1. The experiment targets the wrong cost**
- [observed] The Rust port of this design lost to original Rust by 80% isolated, and K took 2×. The 23% shortcut became 1.65% in full layouts, with an interval spanning zero. That benchmark was an ordered drain, a pattern seen in 60 of 6,837 steps.
- [inferred] The call boundary is worth roughly the 1.8×–2.0× gap. Batching keeps per-pair lookups, snapshots and write-backs, then adds disjointness checks and wasted gathers on refusal. Parity needs over 50%.

**2. K validates state it does not own**
- [observed] Counts live in host pages and K trusts snapshots. Chunk payloads match the K queue by position only. The grouping counts ignore spill.
- [inferred] Tickets compensate for that split; original Rust gets the same safety from ownership. The batch adds a three-way commit (ring, pages, payload rotation). Rotating into a spilled deque can allocate, so require spill-empty.

**3. The comparison isolates neither language nor guarantees**
- [observed] The Rust port inherits K's ABI shape (u32 triples, status codes), and the original has no tickets. `enqueue`, `trim` and `consume` cannot return false as written, so the `return 5` branches after them are dead. `drain` holds the transfer across `items.step()`.
- [inferred] A callback panic now poisons the store, which the original likely did not. A fourth positional protocol worsens K ergonomics.

**Direction**
- Profile where the port's 80% goes first.
- Define guarantees as observable properties (order, budget accounting, no early retirement, stale rejection, poison), not as tickets.
- Then test K owning counts and chunk cursors. [inferred] Chunk elements look like scalar IDs, since only `.fragment` is read, so tag 10 would need no Rust payload. K would run interleaved steps to budget against live counts and return through the existing `Completed` path. The host would enter only for retirement and tag 6. That removes snapshots, disjointness and the width cap, and K's 8-byte cells should beat moving an enum.
