# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweeprev63.txt, SHA-256 5dc79f55da2cc82c8c3a816d6e59f7661de0caea6c205c18d5c39eac7db7afa3

**Fundamental concerns and unmet conditions**

- **Redundant work in `solve`**: Every pass re-scans `graph` to rediscover fallthrough runs, invokes `sweep` even for single-row runs (`hi-i==4`), and pays six redundant validation checks plus an 8-`u64` scalar-to-`v0–v3` bridge on each call.
- **Unmet checker and proof gates**: 0046.041 must require `--asm` selection to first compare one-step typed IR against an *independently decoded* symbolic step over a canonical counted loop shape, and forbid `--prove-asm` or source-proof success until independent Lean induction exists.
- **Soundness gaps**: `sweep` declares `fuel` that the asm ignores; selection must be disabled whenever fuel is observable. Eliminating fallback must still route invalid ranges to the early-return guard, not the leaf, and empty valid intervals must avoid C `NULL+0` pointer UB. The Clang 22.1.8 `q0–q3` HVA probe remains an unchecked ABI assumption until verified post-link.

**Challenging Rust and how K can beat it**

- **Challenge**: Shipping Rust loses mostly on layout; `walk_tuned`/`walk_compact` assume internally built graphs (skipping external validation), while safe Rust can already elide bounds via `chunks_exact(4)` or match the leaf using NEON intrinsics or `asm!`.
- **Beating Rust with equal guarantees**: Validate columns and partition runs *once* before the fixed-point loop, carrying checked bounds and exclusivity facts without `unsafe`; keep `v0–v3` live across joins and runs to eliminate the scalar bridge; and enforce verified whole-loop schedules post-link where LLVM optimization is fragile.
