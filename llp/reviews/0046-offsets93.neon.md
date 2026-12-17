# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/offsets93.txt, SHA-256 1ff0a6092b742864e7e8e5d95a1c2d73c36278fcd50bb02879a09a80fd6af795

**Material Problems (Second Design)**
1. **Arbitrary power-of-two limit**: Dropping shifts removes the reason to restrict widths to `2, 4, 8, 16`; `adjacent` already supports `2..=8`, so any small literal width now works cleanly.
2. **Prefix-skipping footgun**: `blocks_from_end(n, 4)` visits unaligned offsets (`6, 2` for `n=10`) and silently drops the prefix—matching Rust’s `rchunks_exact`, not `chunks_exact.rev()`. Callers indexing `i >> 2` without a `n % w == 0` guard will misalign silently.
3. **No user invariants and zero-only start**: Refusing loop clauses forces callers needing custom invariants back to manual `while`, and fixed zero-start misses inner loops like `solve`’s `end - k >= 2`.
4. **Stale implementation**: `block_header`/`offsets` still implement the withdrawn `reverse_blocks` shift desugaring, not the `while` lowering.

**Challenging Shipping Rust & How K Beats It**
Optimized safe Rust (`chunks_exact`/`rchunks_exact`) relies on fragile LLVM range analysis and cannot elide cross-slice bounds checks (`defs[i >> 2]`, `incoming[a >> 2]`, `edges[k..+2]`) without `unsafe`. K can beat shipping safe Rust—with equal safety—by pairing Lean-proved cross-slice preconditions (`validated`, `defs.len == n`) with `blocks`’s proof-friendly `while` lowering (restoring 95/48 check elisions) and extending `blocks` to `start..end` ranges, emitting unchecked loads where Rust must branch or use `unsafe`.
