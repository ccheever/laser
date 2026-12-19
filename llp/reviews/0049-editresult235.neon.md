# LLP 0049.017.012.002, Independent edits under a single loan — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editresult235.txt, SHA-256 5c2ff91b7cf6d606c1e6ec6b83cbc5e374c63fed3abeacfddc720455728bcb1d

**Assessment: Keep as opt-in research; withdraw performance claim; no ratification.**

**Direction & Proof:** Satisfactory. Dual opt-in (`commute VIEW range N` plus `--commute-edits`), range-scoped normalization, and explicit FFI/report contracts resolve the caller-guarantee objection. The Lean proof is sound: `Commute.Log` restricts exchanges to moving reads left over distinct-cell writes, preserving read/write/per-cell histories, bounds, and status; `markJumps`/`clear` closes the unconditional-jump gap; and `quad.lean` propagates `edit` authority through derived addresses into `str`/`stp`.

**Results & Rust Challenge:** Vector stores close the gap to `external3` (~1.00–1.04× at n≥257) and `neon8`/`neon16` (~0.99–1.03×), cutting K’s time vs `tuned` to ~0.53–0.64×. However, K still loses to `inline3` on short inputs (`n=0`: 1.28–1.29×; `quarter`: 1.16–1.19×) and decisively to `fused3` everywhere (1.18–1.46×; ~1.40× at 64 MiB). No shipping Rust baseline exists for this calibration.

**Blockers:**
1. Pass-by-pass commutation cannot eliminate the third memory pass that `fused3` avoids.
2. FFI call overhead dominates small `n`.
3. Authoring friction (helper-shape/token sensitivity, span-heuristic tuning).

**How K Could Beat Rust (Same Guarantees):**
1. **Verified pass fusion:** extend the exclusive-loan equivalence to fuse range 2’s store with range 3’s fold, matching `fused3`’s bandwidth savings while keeping K’s proof.
2. **Inlinable/direct-call entry ABI** to erase small-`n` overhead vs `inline3`.
3. **Target-pinned schedules** (e.g., `quarter`’s 4-tail) where LLVM heuristics regress.

**Advice:** Keep scoped `commute` as opt-in research and `quarter` as a schedule test; keep production Rust.
