# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wordcode57.txt, SHA-256 500f38d8b53d2cfc870e8accbdea9e5af5553654d5ae697ac92bd57979317bbe

**Code & Proof Review**

The `Slice[u64]` view (`LLP 0046.028`), non-writeback `ldp` (`0046.029`), and certified-source inspection (`0046.030`) are coherently wired across syntax, IR validation, C emission (`_Static_assert` on pointee width, element-count guard), and Lean (`elementBytes`, 10-bit opcode check in `step`/`pairStep`, 24 negative opcode encodings in `proof_cases.py`).

**Gaps, Weak Controls & Regressions**
1. **Untested no-output base overwrite:** `0046.029` requires checking base-register reuse with no output in each validator. `register_block` handles it via `written` (`"+&r"`), but every test (`first`, `ends`, `read2`, `read6`, `joined`) places the overwritten base in `outputs`. Add a block test where `ldp` clobbers a non-output base, verifying both C constraints and linked execution.
2. **Untested combinations:** No test exercises `ldp` on `Slice[u8]` (including unaligned byte offsets) or verifies `Slice[u8]` and `Slice[u64]` over identical words with distinct registers in one module (`0046.028` Trial).
3. **Missing/stale evidence:** The benchmark run predates the added `query machine` assertions in `words.py`, leaving those checks unverified against the timed build. The log omits `prefixes` results and truncates `memory` output after `mini-react-runtime emit_k Rust`.
4. **Scalar `paired_empties` regression:** `plain` (`portable_empties` vs `paired_empties`) is `1.31–1.33`—hand-written scalar `ldp`+`orr` is ~32% *slower* than Clang-vectorized portable K (`260B` `ldp`/`zip`/`orr`/`cmeq`).
5. **Integrated gate failure:** `emit_cargo` and `emit_k` fail the adoption criterion (upper 95% CI ≤ 1.0 in every order); `sloppy-react-dashboard` reverse `emit_k` is `[1.0034, 1.0259]` (statistically slower).

**Challenging the Rust Comparisons**
- **Weak scalar baselines:** `rust_total` (`592B`, `udot`/`uaddlp` over dynamic `&[u64]`) and `rust_empties` (`296B`, strided `ld4`) reflect suboptimal LLVM auto-vectorization, not strong Rust baselines.
- **Under-optimized `neon_total`:** Although `neon_total` (`84B`) already beats `paired_total` (`88B`) by 3.4–4.0%, it still pays a cross-domain `uaddlv`+`fmov` every 32 bytes. [Speculation] Accumulating `vcntq_u8` in vector lanes across chunks before reducing would widen Rust's lead substantially.
- **Boundary & copy asymmetry:** `fill` (`1.28–1.29`) confirms copying `RegSet::words()` erases the `sets` win (`0.52–0.53`), while `native` omits a `fill` control for `empties`. In `emit_k`, ~2.6–2.9k non-inlined FFI calls with stack copies cannot beat inlined Rust `RegSet::is_empty()`.

**Actionable Repairs & How K Can Beat Rust (Same Guarantees)**
1. **Tighten loop lowering:** `paired_total` loses to `neon_total` from 2 extra loop instructions (`add`/`sub`/`cmp`/`b` vs `adds`/`b`). Lower proven `i <= data.len` strided loops to a precomputed trip count (`subs`+`b.ne`).
2. **Use 64-byte prefixes:** Process two sets per block (`ldp q` ×2) to halve `uaddlv`+`umov` reductions within the existing proven 64-byte model; use SIMD `ldp q`+`orr` for `empties` (or retain portable K).
3. **Move the boundary, not the leaf:** [Speculation] To beat shipping Rust in `ibex-aot`, K must own the word-array storage and enclosing liveness loop—or inline verified blocks via cross-language LTO—rather than wrapping single-set `is_empty()` calls.
