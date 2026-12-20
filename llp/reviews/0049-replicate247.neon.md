# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/replicate247.txt, SHA-256 93c602487d4fd934276ce2dae430fd237f2950d95bde007510dc4caaae0c22d9

**Code/model gaps:** None blocking landing. Reusing existing logical word slots (`slot a+j`) for `.broadcast` and cursor-group `keep` lane sources avoids new trusted assertions, preserves slot ordering, and is well-tested across reverse joins, split components, aliasing wraparound, and negative backedges.

**Final trial & control limits:** The 16-arm, 480-round design cleanly isolates the primary `k` vs `bridge` contrast at dense 4096. Two interpretation limits remain: no shipping Flowline exists (only frozen/revised Rust controls), and `matched` still delegates instruction selection/load pairing to LLVM, while `comparisons()` only pairs against `matched` if calibration selects it as `best`.

**Beating Rust with equal guarantees:** Rust’s `matched` serializes the 8-wide carry chain; K’s `tree` control cuts loop-carried latency to one vector add per 16 words with explicit `ldp`/`stp` scheduling under identical safety/proof guarantees.

**Keep/revise criteria:** Keep the language change on generality and proof soundness alone. Decide schedules separately: require `k` to beat `bridge` at 4096 in both placements; otherwise revise toward `parallel`/`tree`.
