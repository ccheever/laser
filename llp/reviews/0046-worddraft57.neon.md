# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/worddraft57.txt, SHA-256 39a0585f2248a2888e072a97466c7b3da0f922f7a36337b7155d9e9c5a061b00

**Assessment (no ratification):** Both sub-RFCs add useful expressibility, but neither closes the measured speed gap. Tighten unit, decoder, and inline-asm invariants before implementation.

**0046.028 (Word slices) — Pitfalls:**
- **Unit/Guard:** `read_bytes` becomes ambiguous. Guarding `Slice[u64]` with `len < 32` over-guards 8×; guarding `Slice[u8]` with `len < 4` reads OOB. Thread element unit through IR site checks (`SliceGet` vs `SliceReadLe`), C guards/pointers (`const uint64_t *`), and Lean `Program`.
- **Proof/ABI:** Lean must separate byte offsets (step 8) from word indices (step 1) and reject mixed or substituted units. Because Lean excludes C guards and alignment, test unit-guard parity and enforce 8-byte alignment across FFI.

**0046.029 (`ldp`) — Pitfalls & X-Base:**
- **Grammar/Decoder:** Dispatch `ldp` (`0x6d400000` Q, `0xa9400000` X) in Lean `step` *before* `s.x n` (`base` lives in `s.base`). Enforce `Rt != Rt2` (ARM64 CONSTRAINED UNPREDICTABLE), non-negative `imm7` (bit 21 zero), even `imm7` (`0,2,4,6`) for X, and two-chunk reservation (`chunk <= 2`) for Q.
- **X-Base Destination vs Rejection:** Overwriting `base` on the final load saves one GPR, and `File.put` already clears `base`. However, clobbering an input-only `"r"(base)` in C inline asm risks silent miscompilation unless modeled with `"+r"` or earlyclobber constraints. **Reject base overlap initially**; revisit only if a real consumer hits register pressure.

**Rust Comparisons & How K Beats Rust:**
- The M5 Ultra study (0.9987–1.0002) refutes `ldp` as a fix for the 9–12% NEON gap; the real cost is K's three-induction-variable loop and redundant in-loop prefix guard (120B vs 84B).
- Batch `len` sums misrepresent shipping Ibex3 (`compute_liveness` does random-access `union`/`difference`; `emit.rs` checks single-set `is_empty`).
- **Beating Rust with equal guarantees:** Prove `i <= data.len - 4` implies `tail(i).len >= 4` to hoist the prefix guard, lower to one pointer/countdown induction variable, and unroll two sets per `uaddlv`.

**Actual Ibex Sets Without Layout Guesses:**
- Drop source-digest transmutation. Either mark `RegSet([u64; 4])` `#[repr(transparent)]` with a public `as_words(&[RegSet]) -> &[u64]` contract, or store Ibex3 liveness tables directly as flat `Vec<[u64; 4]>`/`Vec<u64>`.
