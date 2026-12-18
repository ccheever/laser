# LLP 0049.013.000, Widening pairs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/widecode132.txt, SHA-256 20a53b542e5fdf406b852fd93e0edcfce4f064b98574312c745a92f7f5eff046

No correctness errors found in the AArch64 encodings, Lean decoder/proofs, scalar C/Pilot masking, or vector-state tracking (`Vector::{Single, Double}`). Prioritized actionable findings:

1. **Un-gated arm64 native test breaks non-aarch64 builds** (`crates/laser-cli/tests/outcomes/selected_imports.rs:1117`, `crates/laser-cli/tests/outcomes/widen.rs:7-60`).
   `mod widen;` is compiled unconditionally—unlike `linked_fold` immediately above it—yet `ordered_bins_agree_with_scalar_oracle` compiles `unsafe asm arm64`, links `hot/lib.a` with `clang`, and executes `./test`. Gate `widen` (or its native-execution test) with `#[cfg(all(target_os = "macos", target_arch = "aarch64"))]` or `#[cfg(target_arch = "aarch64")]`.

2. **Measurement confound: `matched.rs` does not match the chosen `early` schedule** (`examples/crossing/bitmap/wide/matched.rs:1-47`, `wide/tile.lsrk:8`, `wide/results.py:39`).
   `matched.rs` claims the same dependency chains as `wide/tile`, but issues two dependent `vpadalq_u8`s per accumulator per 64-byte step—matching `wide.lsrk.in` (`wide`), not `wide/tile.lsrk` (`early`, which adds byte counts before one `uadalp`). Consequently, `wide/matched` (1.006–1.059) is apples-to-apples, whereas `early/matched` (0.643–0.819 at 4–256 KB) compares different dependency chains and overstates K's speedup over matched Rust. Add a Rust control using `vpadalq_u8(acc, vaddq_u8(c0, c1))` (or update the comment and pair `matched` only against `wide`), and note the 256 KB `first`/`last` order swing on `early` (4635 vs 4884 ns, ~5.4%) where `repeat` currently tracks `wide`, not `early`.

3. **Test-suite coverage gaps for new instructions and scalar-kill paths** (`examples/crossing/bitmap/wide/samples.lsrk`, `crates/laser-cli/tests/outcomes/widen.rs:62-120`).
   `cargo test` never exercises passing `uaddlv sN, vM.8h` + `umov wD, vN.s[0]` (or `u16x4_sum` in an asm block) or `add vD.8h, vN.8h, vM.8h`; those only appear in the exploratory `wide/tile.lsrk` benchmark. Negative tests also omit `umov w, v.s[0]` on `Bytes`/`Half`/`Double` states and `umov w, v.h[0]` / `v.b[i]` after `Single`/`Double` writes. Add positive and refusal cases to `samples.lsrk`/`widen.rs`.

4. **Incomplete `WIDENING_PROOF` lemma trigger** (`crates/laser-emit-c/src/machine/proof.rs:30-48`).
   `packed_proof` checks `code` only for `ADD .2D` (`0x4ee08400`) and otherwise relies on top-level `BuiltinCall` tags. A valid block using `uaddlp`/`uadalp`/`uaddlv .8h`/`.4s`/`add .8h`/`.4s` whose portable body uses only `u8x8_*` or scalar arithmetic will omit `Widening lemmas` and fail to prove. Check `code` for any widening/16b+ opcode (not just `ADD .2D`).
