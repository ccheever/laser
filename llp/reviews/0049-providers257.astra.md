# LLP 0049.017.014, Machine control across Laser languages — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/providers257.txt, SHA-256 84768a9d1e13132acb9705ca6708c50f7c4aefd578931404eff0e33f65e49bb6

**Blocker — the ABI preservation claim is incomplete.** `Route` models D8–D15 as registers 40–47, yet `Saved` and `VMStamp.back` protect only x19–x29 and SP. AAPCS64 requires preservation of those vector registers’ low 64 bits.

Concrete counterexample: replace matched Rust’s `mov x8,x1` at leaf offset `0x40` with `movi v8.16b,#0` (`0x4f00e408`). On the full-length path, x8 already equals the length. The packed answer, reads, write, status and link remain correct while D8 is destroyed. The generated `Lap` equality catches this mutation, but the reusable `Verified` and `Through` contracts permit it. Strengthen both preservation definitions and prove a general register-write footprint covering platform-reserved x18 where applicable.

**Additional gaps**

- `Loan` permits a null pointer even for an empty slice. Rust’s `from_raw_parts` requires nonnull pointers. Distinguish projected grants from valid source-level calls.
- `condition` implements NE after TST, whereas `.ne` rejects it. Centralize condition evaluation and test equivalent branch/select sequences.
- Existing caller mutations exercise synthetic providers. Add actual `invoke` controls for a wrong RET register, duplicate load, read beyond the first delimiter, wrong output address and saved-register corruption. Require rejection even when the packed answer agrees. Test `[128,34,255]`, `[34,128]`, empty input and dirty upper length bits.

**Performance**

Matched Rust establishes an ABI-controlled scalar comparison. Neither paired interval establishes parity. Shipping Rust remains approximately 3.8–3.9× faster on plain4096. Establish its read footprint before claiming equivalent guarantees.

K could eliminate redundant masking after LDRB, accumulate high bits with OR, and derive ASCII once at exit. Benchmark conditional comparisons against branches. Wide delimiter masks require a separately proved read contract because speculative chunk loads violate exact first-stop reads. Give optimized Rust identical opportunities, then repeat paired leaf and integrated measurements across lengths, delimiter positions, layouts and memory costs.
