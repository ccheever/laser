# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkproof60.txt, SHA-256 0af0cf3aced0953908b737837a85637a62be16ed1fd959d1c47bc06e3ef9c1f1

**Substantive Defects**
- **Lean proof (`Walk.lean`)**: Proves convergence and leastness only when *all* bits stabilize (`iterate k = iterate (k+1)`). Every solver instead seeds pass 1 with `OR uses` and checks only `after` thereafter; that stopping-condition reduction is unproved.
- **Fallback & controls**: `compute_liveness`'s `prepare() == None` fallback to `original_liveness` is untested. `walk_tuned.rs` is never run against `walk_checks::cases()` (synthetic/random graphs). No timing data appears in this packet, so performance cannot be assessed.

**Challenging the Rust Comparisons**
- **Shipping Rust (`control`)** conflates Rust-side graph flattening (removing per-row `Vec`s) with K's solver; `flat` and `tuned` are the real baselines.
- **Optimized Rust (`walk_tuned.rs`)** underrepresents best-effort safe Rust: it stores `usize` rows/edges (32B/16B vs `walk_graph.rs`'s 16B/8B), inflating peak memory (107 KB vs 98 KB) and cache footprint, is excluded from `rows_*` solver-only comparisons, and uses scalar `0..4` loops rather than chunked slices. Conversely, `tuned` carries fallthroughs across branches/handlers, which K's `carry` and `exact` miss.

**How K Could Beat Rust With the Same Guarantees**
- Disassembly shows K's bottleneck: `_exact_solve` emits **94 conditional branches / 2096 B** vs `flow::solve`'s **42 / 1076 B**, from per-word `Slice[u64]` bounds checks, three `tail` plus three prefix checks per row, and scalar `uses` ORs.
- **Improvements**:
  1. **Row-level bounds**: Use 4-word row views or propagate `i + 4 <= n` from equal-length preconditions to collapse ~16 per-word checks into one per row.
  2. **Fuse carry + NEON**: 82% of transfers are single-successor fallthroughs. Keep `incoming` in `v0–v1`, compute `uses | after`, and accumulate `diff` in NEON across fallthrough runs—cutting reloads and scalar round-trips with identical bounds and validation guarantees.
