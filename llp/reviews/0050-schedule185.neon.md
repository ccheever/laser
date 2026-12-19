# LLP 0050.001.008, One contract through linking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedule185.txt, SHA-256 4ec3ff1bc98a7eaaeab898a35b961e6be78c8b7a7f59aaf27a8d0813438b7551

**Verdict:** No remaining blockers for a **private** research trial.

**Soundness & Verification:**
- **Edits vs. publication:** Resolved. `storeAt` requires `s.result = none` and `p ≠ e.output`, while `SlotFor 8` is now enforced on `Leaf.wide` and `Values.published`, excluding both lower and upper words of the 8-byte result slot across replays.
- **Proof reuse:** `Offsets.lean` cleanly transfers `WritesField` from the post-index loop to the offset schedule using modular affine cursor invariants, reusing the observer and placement proofs.
- **Linked witnesses:** `Returned` now chains `BeforeResult`, `output64`, and `ret` within one execution. `Direct` and `Called` share `deliver` and protect the call site, optional branch, and body.
- **Initializations & matched Rust:** `records.rs` restores buffers and poisons `out` per preflight arm; `fields.py` verifies `record_control.o` opcodes so Rust controls stay faithful.

**Comparison & Faster K:**
The `execute` switch with `black_box(i)` adds dispatch overhead across arms, and K still recomputes `sub remain, len, pc` every step. Faster K with unchanged guarantees could track `remain` directly (eliminating `sub`) or unroll 4× with one cursor advance.

**Next Priority:**
Yes—freeze both the compiler and proof library for a fresh author on a different algorithm to measure true transfer. Further decoder speedups are future work.
