# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/footprint257.txt, SHA-256 69a8f16f7323389e5be6617de4a462869c96a198fe44b8b08dd8ba85877fe288

**Blockers**
No soundness blocker in the Lean proofs under the stated assumptions (valid memory, ABI, single-threaded returning execution).

**Semantics & Modeling Gaps**
- **Two-channel memory (`ByteLeaf.policy`)**: `load8` reads an immutable `Bytes` view while `store` only appends to `Log`. Soundness relies entirely on `Grant.apart` (disjointness of input and `r 2`), never modeled as unified memory.
- **Null check (`Mount.Loan.nonnull`)**: Only excludes `r 26 + r i.cursor = 0`, allowing `r 26 = 0` when `r i.cursor > 0`.
- **32-bit `TST` (`Route.execute`)**: `.testMask` masks `s.r a` directly against `maskValue 32 w`; it works because the mask is 32-bit, but explicitly using `low (s.r a)` would make width-safety obvious.

**Missing Controls & Minimal High-Value Tests**
1. **Status-slot aliasing**: Add a negative `Mount.Loan` test where the input overlaps `saved i r` (`Loan.away.2`), not just `slot i r` (`Loan.away.1`).
2. **Callee-saved GPR/SP clobber**: `lostD8` tests `D8`, but no mutation test checks clobbering `SP` (`r 31`) or `x18`–`x29`.
3. **Dirty high bits on `TST`**: Add a `LeafChecks` test for `testMask` with nonzero upper 32 bits in `x11`.
4. **Max-length boundary**: Test `xs.length = 2^31 - 1` vs `2^31` in `Grant`/`Slice`.

**More General Solution**
`LoopBody.Shape` hardcodes two exact scalar loops (`.laser`, `.matched`) with fixed periods and registers. Generalize `RunScan` to refine `Prefix.contract` over arbitrary chunk widths (`Prefix.issue width`), decoupling loop proof obligations from scalar instruction layouts.

**Challenging Rust Comparisons & How K Could Beat Rust**
Comparing scalar K (3.83–3.93x) to matched scalar Rust (3.62–4.01x) only confirms both are byte-loop bound; shipping, Tuned Rust (0.94–0.96x), and Expert assembly (0.93–0.94x) win via 16-byte SIMD. To beat Rust with the same guarantees, K should:
1. Lower `Prefix.contract` (`width = 16`) to branchless 16-byte NEON loads and delimiter masks with `bounds_eliminated`.
2. Return packed `(count, ascii)` in `x0` rather than spilling through `out32` (`slot`/`saved`) stack slots.
3. Inline the certified kernel at both Ibex call sites to eliminate call/spill overhead.
