# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer97.txt, SHA-256 a663991c85c056f70d528476878d3445774f35930b9917169310bc31742f88c7

**Revise and retain as a private experiment.** The unchanged filter and independently authored stereo kernel demonstrate meaningful transfer of author control. Passing both case suites supports the implementation. Universal arithmetic equivalence and host ABI correctness remain open.

**Performance.** At width 960, checked pairwise K beats libyuv by 25%, but its first-order upper bound of 1.0027 misses parity against optimized Rust. At 16 it takes twice libyuv’s time. Split takes roughly twice NEON’s time at 960. At 480 frames, stereo beats safe Rust by 25–28% but trails NEON by 12% and 25%. Bare-leaf results implicate instruction selection. Neither workload has a shipping application comparator. Hot buffers, excluded admission costs and incomplete reported widths limit conclusions about deployment.

**Next priority for author control.** Add typed signed halving add/subtract and within-frame lane reversal. For packed stereo, reverse adjacent halfwords, compute `h = SHADD(x, reversed)` or `SHSUB(x, reversed)`, then `SHADD(x, h)`. Nested flooring preserves the exact signed quarter result. This could eliminate widening, narrowing and structure transfers.

Prove the identity and intermediate ranges, retain existing effect and linked-word checks, and let an independent author schedule it. Give optimized Rust the identical algorithm. Repeat all widths and orders, including wrapper, admission and memory costs. Keep Rust in place.
