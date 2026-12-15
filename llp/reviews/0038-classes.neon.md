# LLP 0038, Classifying the input — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the class scanner, checked and iterator Rust controls, Lean boundary, tests and measurements. LLP 0038 records the outcomes.
**Input:** Laser-Classes.uiZgey/panel/classes.txt, SHA-256 d14648b2e772d7df11d09323c78a132abadaa8362181600b189690f7206088e1

**Recommendation: Keep the experiment, revise the scanner and benchmarks, and defer adoption and new language features.**
The extension satisfies experimental-port gates (correctness, unchanged heap/future memory, strong gains over shipping Rust and prior K on mixed text), but misses adoption parity against optimized Rust on `tokens` and regresses `sparse public`.

1. **The optimized Rust baselines are asymmetric, obscuring where K loses.**
   `free` beats K by 54–71% on non-ASCII `tokens` because it trusts `&str` UTF-8 validity and skips `[u64; 64]` staging plus `char::from_u32` round-trips, yet loses to K by 39–46% on ASCII (`sparse`/`spaces`) only because `free` drops `scan_window`'s batched ASCII loop. `aligned` is fairer but still runs native `rustc` (LLVM 23) with no FFI, whereas K emits C via Clang 22.1.8. Enabling bitcode LTO (`thinnew` vs `lnew`) narrows K's `lines` delta to -3.3%..+4.3%, showing FFI and toolchain mismatch explain much of the non-staging gap.

2. **K can run faster without weakening safety checks.**
   First, uncap the synchronous ASCII fast-path in `scan_window`: capping `direct` at `INPUTS = 64` (unlike prior K's `continue` without incrementing `n`) causes the +13–16% `sparse public` regression. Second, hoist `data.len < 4352` out of `class_entry` into `scan_classes` once per call, and remove redundant per-scalar guards (`size > 4`, `size > text.len - i`, `block >= 4352`, `slot >= 65536`) by proving them from `decode`'s postconditions and `u8` page indices. Third, pack scalar byte length (2 bits) into `rows` to eliminate `ch.len_utf8()` in Rust, and align K's LLVM backend with Rust's for LTO.

3. **Verification proves safety, not functional equivalence.**
   89/89 Lean sites, 11 postconditions, and exhaustive 1,112,064-scalar tests are solid, yet two buggy K builds (dropped CJ strict bit and SA flag) still passed verification. `TokenCheck.lean` proves only `token_action` on two constants, leaving `decode`, table lookup, and bit-packing unproved.

4. **Ownership and scheduling are sound, with one boundary friction.**
   Keeping the 512-byte `rows` buffer stack-local preserves future sizes (`1168`/`1536` bytes) and prevents loans across `.await`. Callback charge settlement and unwind accounting match `original_tokens`. Only the 64-byte ASCII window cap unnecessarily penalizes synchronous callers without a suspension budget.

5. **Ergonomics point to verifier and stdlib work, not new syntax.**
   Copy-pasting strict UTF-8 `decode` from grapheme work, manual `u64` bit-packing, and redundant bounds guards to satisfy the prover are the main maintainability costs. Defer new language features; prioritize (a) interprocedural range/postcondition propagation in the verifier, (b) a shared verified UTF-8/table module, and (c) unified LLVM/LTO codegen.
