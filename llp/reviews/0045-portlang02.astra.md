# LLP 0045, Ibex3 in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portlang02.txt, SHA-256 3812d2b59bf8223f1a0fd3fa9a38295a430cd26e64582a5d3f0f9dc41f7ff74c

**Remaining blockers**

- **Research LLP** — Lexical frequency overstates eligible uses. Count actual conversions under the revised restrictions, including added bindings, and measure proof-site changes separately from source savings.
- **Membership** — Expansion must precede every `has_reads` call, since `in (` resembles a call. Test same-connective flattening under an outer `or` at and beyond the guard budget. Specify whether distinct literal spellings of the same value count as duplicates.
- **Intervals** — `guarded_terms` strips grouping and flattens conjunctions. Require identical guard consumption and fallback behavior to the handwritten form, including a subsequent indexed read. Check reversed comparisons with mixed-width literals and NaN.
- **Windows** — Confirm permitted names resolve to stable scalar values and preserve receiver evaluation and both failure locations. Run the isolated readability trial with swapped arguments. Withdraw unless the shorter spelling convincingly preserves count clarity.
- **Table rows** — Reconcile comment-only lines with the revised one-chunk requirement. Preserve physical rows through `SourceMap::new` and test mapped, ordinary and joined lowering against identical decoded bytes and ROM size.

**Rust challenge**

Matched reuse puts K roughly 46% behind on both workloads. Conversion-heavy Rust exaggerates K’s advantage. Add optimized safe Rust decoding directly into the typed consumer, plus matched archive boundaries and checked arithmetic. Retain shipping Rust as the integrated baseline. Report paired uncertainty, stack and scratch costs.

To beat Rust, prove descriptor bounds from byte width and table length, reuse verified range facts, and fuse decoding with consumption to eliminate intermediate rows. Give Rust equivalent optimizations. Keep shipping Rust pending demonstrated parity on every primary workload.
