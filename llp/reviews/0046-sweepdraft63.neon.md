# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweepdraft63.txt, SHA-256 931cd7f6483ec263dd3c0a0ad501c79e62c58c32d61a4e97592ebee2e1393cfc

**Foundational mistakes**
0046.041 hardcodes one kernel (four `u64` columns, 4-word rows, `x0–3`/`x4`, `v0–3` HFA, one back-edge) rather than a reusable control mechanism. It also breaks ABI alignment: `sweep` takes scalar `u64`s and returns an 8-word `State` (indirect `x8` under AAPCS64), not a `v0–3` HFA, forcing an unverified shim that repeats `.039`’s bridge tax. Silent portable fallback on guard failure hides broken contracts instead of failing with a witness.

**Where verification breaks**
1. *Aliasing:* `sweep` reads `defs[i+1]` after storing `incoming[i]` and writes `after[i]` before `incoming[i]`. `_reference_sweep` reorders both (`stp` to `incoming` before `after`). Aliasing across `@export_abi` slices silently diverges.
2. *Preconditions & fuel:* `sweep` traps on `(hi-lo)&3!=0` or `lo>hi` and declares `facets fuel`, which the asm omits.
3. *Bridge gap:* Proving the loop body leaves the `State`/slice-to-register thunk and post-link call identity unverified.

**Simpler shape preserving control**
Drop the 4-column pattern matcher. Express `sweep` as a whole-function native unit using standard AAPCS64 (or `.003` 128-bit vectors) with one entry/exit `state` load/store, checked by a small general CFG/footprint verifier and one Lean induction schema over `(state, cursors, count)`. Require explicit alias-disjointness preconditions at the ABI boundary.

**Real workload**
Calling `sweep` from `solve` requires finding contiguous fallthrough runs (`a==i+4 and b==NONE and start==end`). Short bytecode runs will drown in per-run validation, call setup, and state unpacking.

**Challenging and beating Rust**
Shipping Rust differs in layout/algorithm, while tuned/compact Rust skip external graph validation by trusting internally built graphs; match validation, layout, and `chunks_exact(4)` safe Rust first. K can beat safe Rust *with equal guarantees* where Rust stalls: validate `graph`/`edges` once into a borrowed proof token (`.002`) eliminating cross-array bounds checks (`incoming[a]`, `incoming[h]`) without `unsafe`, summarize runs once across passes, specialize pass 1 for zero `after`, and keep 256-bit state in `v0–3` across the whole pass.
