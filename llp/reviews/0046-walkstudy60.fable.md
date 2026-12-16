# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkstudy60.txt, SHA-256 58510c97e899e046c849701a94479d9a3e48d9900c4a3f0fc8b29709a0a91eaa

**Don't extend named outputs or use half blocks: both tune the wrong boundary.** (Packet-only reasoning; nothing measured.)

**1. Wrong unit of control.** 8,574 of 9,559 transfers have one successor, presumably `i+1`. The hot dependency is live-in carried between iterations. Any per-transfer block (ten lanes, halves, stores) pushes it through memory or lane extraction, the cost that already lost.

*Remedy:* an ordinary K loop with four u64 locals carrying the previous live-in, a sticky scalar XOR/OR for change, and unconditional stores. Loading everything before storing makes self and duplicate edges alias-safe with no new pointer rule. At 256 bits scalar rivals NEON and skips the vector-to-flag transfer.

**2. Mis-scoped correctness claim.** Update order is an oracle; the guarantee is the least fixed point. Prove locally that one transfer is exact and monotone. Prove once, generically, that any order from empty reaches the same fixed point, with the final unchanged pass as certificate.

That licenses schedule changes, such as skipping the confirming pass when no edge targets an index `≤ i`. Keep order-preserving mode as the differential oracle. Pin `exc_reg > 255` (removes nothing) and self-loops, which neither application exercised.

**3. Evaluation cannot attribute a result.** About 65 transfers per pass means small functions, so the `BTreeMap`, six allocations and instruction×handler scan plausibly dominate the 6–8%.

*Remedy:* stage timers before any K work, a noise floor from the Rust self-pair, a kill threshold fixed in advance, and a synthetic corpus with large and malformed graphs. Give flat-data Rust every algorithmic change so K's residual margin is honest.

**Beating Rust with the same guarantees.** Safe Rust rechecks every data-dependent `live_in[s]`. K can validate all successor and handler indices once at entry, return the bounds status before any write, then run check-free. This is the one language change worth building: a validated-index slice type whose guard dominance is verified in generated C.

Representation: a sentinel index to a zero row replaces `Option`; handler edges become CSR with a precomputed word and mask.

**Favored path:** stage timing, then flat arrays with Rust on them, then ordinary K with entry validation and carried live-in. Stop unless the traversal's share justifies more. No new block form, proof-input version or calling convention, so build and disk costs stay near zero.
