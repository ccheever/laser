# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/binddraft64.txt, SHA-256 7adf3b6cb89f6162170895dea8c0bb111eab0a2400d332961f192dbc976ba754

### Required Changes Before Implementation

1. **Close the aliasing/exclusivity gap:** Unlike pure fixed leaves, `sweep` mutates `edit` slices while reordering loads and stores (`stp` to `incoming` before `after`). Overlapping slices at `@export_abi` `try_rows` break K/asm equivalence. Check disjointness in the emitted wrapper (like the retained range guard) or prove non-overlap at every call site—do not leave exclusivity as an unchecked assumption.
2. **Prove frame and guard parity:** Safely retaining caller elisions requires Lean to prove the frame condition (indices outside `[lo, hi)`, read-only slices, and all slice lengths unchanged) plus exact guard/fallback parity (including `u32` extents and zero-trip), not merely the row transfer.
3. **Bind emitted words and ABI invariants:** Feed the exact word array emitted to C into one atomic Lean check alongside `ir_hash` and the portable mask. Explicitly verify callee-saved registers (`v8..v15`), NZCV stability between `subs` and `b.ne`, and reject fuel-instrumented builds (since `sweep` declares `facets fuel`).

### Challenging Rust & How K Can Beat It

The Rust comparison is skewed: `try_rows` already validates all bounds, yet K re-checks them inside `sweep` and pays for a non-inlined ABI boundary plus 8-word `State` marshaling (`state[0..7]` ↔ `v0..v3`). Shipping Rust inlines, drops duplicate checks, and relies on unverified LLVM `noalias` and auto-vectorization.

To beat Rust with identical guarantees:
- **Elide duplicate inner guards** using the caller’s already-proven Lean mask.
- **Inline the proved stub** (post-verification) or pass `State` directly in `v0..v3`, removing scalar marshaling.
- **2x-unroll / software-pipeline** NEON loads to hide `ldp` latency, letting Lean certify schedules LLVM misses.

### Minimal Decisive Falsifiers

1. **Alias divergence:** Pass overlapping `incoming`/`after` (or `defs`) to `try_rows`; demand wrapper rejection or exact K parity.
2. **Word/ABI mutation:** Flip one `cbz`/`b.ne` offset bit, change `subs`→`sub`, or clobber `v8`; demand hard Lean rejection (no portable fallback).
3. **Frame violation:** Mutate asm to write `after[hi]` or corrupt a lane; demand rejection before caller mask reuse.
4. **Edge extents:** Link-test `lo==hi`, `lo>hi`, `hi>len`, and misaligned `hi-lo` against portable K.
5. **Overhead isolation:** Re-benchmark with inner-guard elision and `v0..v3` state passing against checked and shipping Rust under 0046.040.009.
