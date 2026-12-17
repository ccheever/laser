# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/highreview93.txt, SHA-256 ed81417f3016122ef721a20d09d8033b5f68ea0ef038f9388ef63c8c59125412

**No ratification.** All four RFCs have proof, compatibility, or evaluation gaps.

**1. LLP 0046.047.000 (Adjacent bindings) — Revise before trial**
- **Must-fix:** Specify index typing and trap order (`graph[i]` OOB vs `i+1` `u32` overflow). Clarify `..+` lexing vs `..`/`..<` and `statements.rs` LHS parsing. Banning `var` excludes `handlers` (`var e0=exc[0]`).
- **Hazards:** Sequential emission preserves trap order, but proofs using `end - i >= 2` must still discharge `i+1` without introducing `i+2` overflow.
- **Tests:** `i=u32::MAX` trap order; `len=i+1` partial read; shadowing base/offset; non-canonical count (`02`); `var [a,b]` rejected; Beam diff vs hand-expanded `solve`/`transfer`.

**2. LLP 0046.047.001 (Block offsets) — Hold / redesign**
- **Must-fix:** Rejecting `invariant` makes this unusable in verified Ibex3 loops (`solve`, `links`, `gather`, `handlers`). Require a type error (no truncation) for non-`u32` counts; disambiguate `for i in blocks(n,4)..<m:` in `statements.rs`.
- **Hazards:** Lowering `while i>=4` to `((count-1)-ord)<<shift` alters induction structure and risks breaking validator proofs.
- **Tests:** `n=u32::MAX` (no overflow); `n=0..3` (no `count-1` underflow); mutating `n` in body; `u64` count rejected; `invariant` rejected cleanly; proof equivalence on `gather`/`solve`.

**3. LLP 0046.047.002 (Membership values) — Trial after audit**
- **Must-fix:** Reuse the canonical integer parser instead of duplicating parsing in `predicates.rs`. Never truncate oversized literals or mask malformed-token errors. Audit existing code for source-breaking `0`/`0x0` duplicates.
- **Tests:** `x in (66, 0x42, 0b1000010, 0_66)` rejected citing both spellings; `>u128::MAX` and `0xZZ` emit parse errors, not false duplicates; `x in (a,a)` allowed; zero Beam diff on decoder/color.

**4. LLP 0046.047.003 (Nominal positions) — Experiment only**
- **Must-fix:** Without private fields or unit-indexed slices, wrappers don’t stop raw construction or mis-indexing. Fix `digest`/`gather` returning `0xffffffffffffffff` on error, which collides with a valid all-ones digest.
- **Tests:** `Word`/`Row` swap fails typing; valid all-ones digest survives distinct from error; Beam/ASM cost vs flat K and Rust.

**Research corrections & Rust fairness**
- **Corrections:** `gather`/`digest` still conflate error with `ALL`; `transfer` pairs `unsafe asm` with `certify no_alloc`; `statements.rs` skips `while` guard-splitting when `contracted` is true.
- **Rust fairness & beating Rust safely:** Compare against shipping `-C opt-level=3 -C target-cpu=native` safe Rust using `chunks_exact` and hoisted `assert!`s (no unsafe harness skew). K can beat safe Rust with *identical* guarantees by lowering `validated` content invariants (`links`/`valid`) into `certify bounds_eliminated` for *data-dependent indirect gathers* (`incoming[a>>2]`, `values[link>>1]`), where LLVM cannot safely drop checks without `unsafe`.
