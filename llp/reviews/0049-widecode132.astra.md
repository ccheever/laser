# LLP 0049.013.000, Widening pairs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/widecode132.txt, SHA-256 20a53b542e5fdf406b852fd93e0edcfce4f064b98574312c745a92f7f5eff046

**No correctness blocker found in the supplied material.** Three assurance and measurement issues remain.

1. **Medium — The proof shares pair selection and output packing with the specification.** `MachineResult.lean`, `Lanes.read` (`.pairs`, `.wide`), `pairSum`, and `fieldAdd`. Both sides use the same adjacent-pair index calculation and `partByte`. `pack_pairs` and `pack_wide` establish agreement on extraction, but a shared indexing or packing error can survive those proofs. `Bounds.lean:bins` independently addresses byte pairs, and `positions.c` provides useful empirical coverage. Add general per-field theorems for all supported widths that state the expected adjacent indices and modular result directly.

2. **Medium — The instruction mutation tests stop before the independent decoder.** `widen.rs:accumulation_needs_two_complete_vectors_and_correct_words`. The six bit flips assert the Rust word-pin diagnostic. They cannot detect an overly permissive Lean opcode mask. Likewise, the undefined-register tests exercise frontend rejection. Add direct `vectorStep` tests with initialized register files, checking rejection of unsupported encodings and distinct semantics for mutations that encode another legal instruction. Include scalar overwrite followed by stale upper-lane extraction.

3. **Medium — The paired comparisons do not isolate instruction scheduling from code placement.** `measure.py:measure`, `links.txt`, `results.py:ratio`. The relocation variants move competitors together while preserving different relative offsets. For example, `first0` places `wide` at `0x73c` and `early` at `0xc14`, giving different offsets modulo 64. Both advance by 36 bytes per link variant. Pairing controls process conditions but leaves implementation and placement associated. The reported comparisons remain useful as observations of these binaries. For stronger attribution, independently vary padding to balance hot-loop alignment across implementations and report ratios stratified by actual loop address.

**Low — Fragile negative proof check.** `prove.py:prove` accepts any non-timeout failure mentioning `Pixels.lean:24:` for `merge`. Require the intended failed arithmetic obligation explicitly. The executable counterexamples in `Wrong.lean` and `negative.c` remain valuable independent evidence.

I found no concrete error in the supplied lane masks, accumulator pre-state handling, widening reductions, or 2047-step bound. Rust remains the production implementation. This review makes no parity or ratification judgment.
