# LLP 0049.017.010.003, Operand order in public entries — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/commfinal222.txt, SHA-256 f0b5a737ddb02e70cb3b5224e4d21277a9252b82a95657d05dffccb1a113587e

**Verification blocker — rejection tests can pass for the wrong reason.** `replay` wraps every `bounded_replay` failure in `machine entry rejected`. The malformed controls accept that entire category, including resource exhaustion. This matters especially at 1,024 steps. Require a failed equality decision and distinguish timeout, memory exhaustion and elaboration failures.

**Coverage gap.** The positive mixed-width tests use unchecked string replacements. A fixture change could silently remove an intended swap. Assert each replacement occurred. The linked mismatch control is stronger because it requires the specific word-zero diagnostic.

**Static verification.** No semantic regression identified in the supplied proof. The whitelist excludes subtraction, comparator-independent induction preserves evaluation, and normalization retains branch arms, read order, sample indices and write destinations. Both traces independently retain guards and bounds. Full-register zero status survives.

- Hoist branch displacements are +7 and +8 words.
- Forward displacements are +9, +6 and +2.
- Both ADD encodings at word 5 are correct.
- The branching fixture totals 1,024 expanded instruction visits. Its longest execution path is 15 instructions.

**Rust comparison.** Both linked Rust optimization choices are checked against their corresponding authored words under both link orders. The standalone raw ABI comparison is appropriately scoped. There is no shipping Rust comparison. The supplied timings cannot establish revised proof-cost stability or runtime advantage.

To pursue a K win, test scheduling the guarded destination load before XOR to overlap load latency while retaining source-first reads, both guards and identical writes. Measure against both Rust variants with paired uncertainty and placement controls.

The revised rerun remains outstanding. No ratification.
