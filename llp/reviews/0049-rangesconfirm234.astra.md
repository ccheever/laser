# LLP 0049.017.012.002, Consecutive ranges in one entry — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangesconfirm234.txt, SHA-256 a371f4e68e894317ff190b14197a1697b8a1b95fbbf16429dd0996f5cbc6c398

No blockers for experimental retention. `return row` and separate `--time` commands resolve the reproducibility objection. Both image sets now include fused and fused4 results. Cascade loses mixed batches to both, wins at 257, and remains inconclusive against fused4 at 4096 on initial link 7. Fusion changes event order. Separately compiled Rust retains status checks and still beats tuned Calibrate throughout. Shared seeds and fixed Rust placement limit inference across rotations. Even 21 paired rounds cannot isolate vector store effects. No shipping equivalent exists. Test length-specialized K paths with proven event order against equally specialized Rust. Runtime binding remains unverified. These results do not establish parity.
