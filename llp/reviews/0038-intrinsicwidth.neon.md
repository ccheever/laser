# LLP 0038, Intrinsic run widths — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial adapter, primary timings and smaller helper experiment. See LLP 0038 for changes and retests.
**Input:** Laser-TextWidths.xu1jwy/panel/intrinsicwidth.txt, SHA-256 3a2a69c46e6d5c6ad1a4864e3287d6070b1888220d90f6211c94f5fde5e71cf4

**Recommendation: Keep experimentally, do not promote; revise to the lower form after full tests.**
Parity fails on every primary workload: primary K is 8.9–50.1% slower than shipping Rust on all six segment suites and 7.2–31.9% slower on five of six width suites (full passes are masked by paint/shaping). Against matched Rust, K still loses 13.7–34.6% on five segment suites—not merely an algorithmic gap.

**Critique**
- *Ergonomics & syntax*: `intrinsic_run` leaks `TextCell` bit-layout (`ch_and_tag>>24`, `SCR_SCALAR`, `0.015625`), coupled only via Rust `const assert!` guards. Manual casts, explicit loop invariants, and duplicated `#[cold]` Rust fallback code add maintenance drag.
- *Ownership & correctness*: Simultaneous immutable borrowing of `rows` and `cells` is clean and allocation-free. Correctness is empirically strong (37,969 shadow calls, 16,384 fuzz cases, bitwise f64 match), though `u32` ABI truncation relies on silent fallback.
- *Verification scope*: Narrow. `Assembly_verified` is false; Tier 1 checks cover K IR only. `Intrinsic.lean` proves abstract cursor/fold order on `Nat` without extraction, `f64` rounding, `cache_glyphs` search, or bit-unpacking.
- *Performance*: `matched` vs `ship` shows the unified two-cursor loop and paired search already cost ~10–16% in Rust; K adds ~14–35% from ABI call overhead, unhoisted `rtl`/`spaced` branches, per-iteration guards in `cache_glyphs`, and a 112-byte spill frame. Checked vs ordinary K is flat, confirming structural rather than check overhead.

**Which form to keep**
Adopt the **lower** form experimentally once full tests pass. For +40B text, it drops the `cache_plan` call, cuts the frame from 112B to 16B, skips empty-cell searches, and trends 1–3.8% faster on segments (beating initial K on `rtl`/`mixed`).

**How K can outrun Rust without losing guarantees**
1. Hoist/specialize `rtl` and `spaced` outside the inner loop.
2. Replace paired search with `partition_point` or a short-run scan, and hoist `fuel`/bounds checks.
3. Inline `cache_glyphs` and move the outer run loop into K (or enable cross-language LTO) to amortize ABI overhead.

**Language change?**
**No.** The gap is algorithmic and compiler-backend (inlining, LICM, register allocation), not a core language deficiency; typed ABI views for bitfields/units would address the ergonomics later.
