# LLP 0049.017.010, Composing verified programs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacelast174.txt, SHA-256 7e0c2a0d9351c9d31c4bc21f5e0a2a7a78b36474e8cee47be01b7f354feec405

**Two remaining evidence gaps**

1. **001 — `retry.rs::cases`** checks `status`, `written` and `count` by running the Rust oracle after K returns. In the equal-bits case, skipping both retry writes would leave identical cells and pass. Add a direct `k::decode_pcs` comparison on independently poisoned storage for `[0x70,0,1,255]` at capacity two. Describe the combined retry as evidence of final contents and historical observation. Actual write history remains unverified.

2. **004 — `CarryControls.transfer`** pins the setup before the writer call. `movesAgree` checks instruction agreement, and `checked` establishes the resulting application behavior. Neither pins the exact post-return carry sequence. An equivalent reordering could satisfy the conjunction. Narrow the claim to exact incoming setup plus verified transport, or demand the outgoing sequence explicitly.

**Smaller corrections**

- `registers.rs` still shares a fixture across carry, spill and placement orders. Restrict the fresh-directory claim to `cascade.rs` or isolate those replays too.
- `Publish.republished` can drop `different`. Successful and failed statuses already contradict equality of returns, allowing retries at the same source site.

**Performance**

The separately compiled Rust control materially improves the comparison. K remains 12.1–14.6% slower by median against `limit_abi`, with every reported interval above parity. Rust uses `usize` for PC arithmetic. Add a u32 Rust control to isolate that difference while retaining optimized Rust as the adoption baseline.

Try a two-instruction fast loop guarded by at least 30 remaining bytes and two output slots. Preserve each zero-width rejection and ordered write, then use the existing scalar tail. Offer Rust the same optimization.

**Keep Rust in production.** No further blocking issue found in 000, 002, 003 or the narrowed 005 experiment.
