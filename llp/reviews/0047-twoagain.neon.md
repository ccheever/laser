# LLP 0047.010.003, Two live values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/twoagain.txt, SHA-256 e7b745ac62eba682cef06aa0168ca37481148e0b9b9da0bcf69f72f42081c672

**Blocker classification:** None. No concrete blocker to landing this narrow fix for inspection/replay.

**Re-review:** Replacing the `ins.expanded.is_some() && Op::Add` heuristic with an explicit `row_bases` bitmask populated only during `rowaddr` expansion directly resolves the false rejection of `place`-expanded `add` instructions. `root` is a validated `X` register, so `1u64 << root` cannot overflow, and `flow::effects(ins.op, 0).1` covers GPR, `W`-alias, and post-index writeback clobbers across the full region. Explicit `add` on pointers still undergoes `flow::inspect` loan-origin tracking and replay bounds checking, and `op` helpers remain vector-only. Residual risk is adequately bounded for inspection/replay only (no ratification; no portability or shipping claim).

**Challenging Rust comparisons:** Comparing an inspection/replay-only `machine` leaf against shipping, optimized Rust is not yet apples-to-apples. On `braid`, safe Rust (`for x in rest`) already lets LLVM eliminate inner-loop bounds checks, schedule freely, and avoid fixed-register call-boundary spills/moves that rigid `place` assignments (`x9`/`x12`) can force once integrated into real callers. Hand-written 1x scalar loops do not inherently beat LLVM unless they eliminate a concrete register-allocation, scheduling, or aliasing failure.

**How K could beat Rust with the same guarantees:** Don't compete by hand-writing scalar loops; compete by propagating K's checked structural invariants (`validated` predicates, `rows`/column stride premises, `no_gc`/`no_alloc` facets, and `edit` exclusivity) into native selection. Safe Rust must either pay runtime checks or cross into unchecked `unsafe` to express grouped-index or data-dependent bounds. If K lowers checked placement and vector kernels using those proven entry premises—with ABI-aware register residency rather than isolated leaves—it can eliminate bounds checks and LLVM heuristic cliffs while preserving memory safety without Rust's `unsafe` trust gap.
