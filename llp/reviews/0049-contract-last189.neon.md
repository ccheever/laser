# LLP 0049.010.000, Check a guarantee through a K call — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/last189.txt, SHA-256 668994424decc49fdb5768e2035876c2d9a4d4066e7fd42ea613c8681786877d

**Recommend keep.** All five remaining findings are resolved, with no concrete correctness blockers left:

- **Height accounting:** `intern` caches per-root subgraph heights (`peak - depth`), checks `depth + height <= MAX_DEPTH` on diamond reuse, and clears `heights` per root; both caller orders are tested.
- **Private linkage:** `emit_fn_sig` unconditionally emits `static` for `closed_calls` contract copies (`__kContract`, reserved by the K lexer), removing reliance on `static_internal`.
- **Absent diagnostics:** `interfaces()` accepts missing source maps with empty `KReplay.lines` while requiring an error-free native K graph.
- **Deterministic error order:** `run_jobs` collects worker outputs into input-ordered slots.
- **Rollback:** New test verifies partial-closure rollback and baseline site-ID preservation.

Rust comparison remains contextual only; keep production Rust.
