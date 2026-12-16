# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode391.txt, SHA-256 b0d511e5af47cf3d3e89880a9f17954fad605c13a6d94a03646d233614f7a8a7

**Correctness gap.** The regression’s zero tables are correct, but shifting away every magnitude bit lets any same-sign nonzero result pass. Compare complete integer representations against `want << shift`. Constant arguments also permit folding. Add runtime inputs through exported wrappers at both widths.

**Evidence gap.** The geometry generator alternates special and random values deterministically. Eight draws per rectangle permanently assign special values to the same four coordinates. Reverse the phase and randomize coordinate assignment. The timed ordinary geometry inputs also lack explicit differential checks.

**Performance.** Rust parity remains unestablished. Ordered geometry’s zero-heavy advantage is under 1% by paired median on one loaded process. Projection remains significantly slower than shipping Rust, lacks an equivalent wire-layout Rust baseline, and provides no per-reader memory measurements. Correlated workload and reader rotations further weaken attribution.

**Next experiment.** Reuse validated wire buffers and output storage, specialize once at reader entry, and benchmark equivalent Rust with identical allocation lifetimes. Preserve operand order, NaN handling, bounds checks and ownership proofs.
