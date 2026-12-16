# LLP 0045, Ibex3 in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ibexdec01.txt, SHA-256 ef9e354f3b08e631b1147d90bb718e662c55bf7b7711ac6f57f86960324ea8fa

## Independent review — LLP 0045

**P0 — Establish correctness before benchmarking.** The handwritten `WIDTHS`, `CANON`, numeric ranges and operand exceptions encode overlapping ISA knowledge. A width change can invalidate an otherwise bounds-checked read. Generate descriptors from the pinned ISA specification and independently differential-test against shipping Rust. Cover all 256 wire bytes, every truncation boundary, signed extrema, wrapping targets, nonzero and oversized PCs, and randomized operands. Compare every typed field and error payload.

**P0 — Verify ownership and publication.** `count:0` does not undo scratch writes. Verify exclusive, nonoverlapping borrows across the ABI, layout and alignment, initialized storage, and adapter behavior after failure and reuse. Exercise zero-capacity, exact-capacity and short destinations, including malformed instructions at capacity. Prove positive progress and bounded fuel. Preserve the disassembler’s valid prefix on malformed input.

**P1 — Strengthen Rust comparisons.** Measure three implementations independently:

- Unmodified shipping Rust with its actual release configuration.
- Optimized Rust using equivalent descriptor dispatch, reusable storage, reservation and inlining opportunities.
- K including ABI crossings and typed reconstruction.

The disassembler rereads operands from the original bytes. Measure whether Rust eliminates unused decoded fields across inlining boundaries. Prevent dead-code elimination in typed walks. Record allocations, peak live bytes, scratch capacity and generated code size. Randomize paired blocks across independent processes and specify interval construction.

**P1 — Give K a credible performance path.** Fuse width, canonical opcode and operand layout into one indexed descriptor. Specialize common layouts, propagate the validated width into load bounds proofs, inline the batch decoder and investigate eliminating intermediate row copies. Offer equivalent optimizations to Rust. Profile before selecting transformations.

**P2 — Language ergonomics.** Anonymous operand slots and hexadecimal predicates obscure intent. First try generated named layouts and ordinary K helpers. A sub-RFC for checked, exhaustive wire-pattern matching becomes compelling if existing constructs cannot express these efficiently while preserving verification.

Keep Rust in production. The packet establishes neither equivalence nor performance parity.
