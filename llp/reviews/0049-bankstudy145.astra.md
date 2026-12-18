# LLP 0049.016.006, Upper vector registers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bankstudy145.txt, SHA-256 3ccabceb782e1f30f1064299c8303d038292c558887debb17f5cb3b2f60cad0f

**Assessment.** The evidence establishes a real expressiveness limit and a small-call benefit. It does not establish register pressure as the remaining bottleneck. The assembly also changes traversal, instruction interleaving and cleanup. Its first store precedes the last arithmetic instruction, which the current suffix-only store proof forbids.

**Design.** Expose V0–7 and V16–31 uniformly through existing fixed blocks and `bind`. Decode operand classes before checking register legality. Preserve integer limits, whole-register clobbers, lane initialization and independent instruction verification. Keep physical placement local to each binding so reusable arithmetic remains portable.

For traversal, first try ordinary K over checked, advancing slice windows. If insufficient, allow fixed blocks to consume bounded read and edit windows with explicit offsets. Verify each access against its window and each store against the symbolic register state *at that instruction*. Preserve ownership, exact coverage and nonaliasing. Avoid prescribing widths or schedules.

**Discriminating trial.** Hold arithmetic, cleanup and ABI constant. Compare four low destinations, four high destinations and eight independent destinations. Cross these with indexed versus advancing traversal and grouped versus interleaved stores. Inspect final words, spills, address instructions and branches. Test another transform, partial reductions, malformed proofs and composed callers. Measure paired timings, text, stack and cache-resident versus streaming workloads.

Give optimized Rust equivalent traversal, scheduling and staged tails, including a naturally inlined client. Retain idiomatic Rust and assembly controls. K could win through proved disjointness, hoisted checks, direct pointer advancement and scheduling independent arithmetic across loads.

**Stop conditions.** Reject unsound mappings or ownership regressions. Stop extending syntax when ordinary composition achieves the requested code. Record unresolved parity, memory costs and placement sensitivity, then continue experimentation. Keep Rust until integrated primary workloads demonstrate parity.
