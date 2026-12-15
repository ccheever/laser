# LLP 0038, Certifying every cut — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the second placement of the check, before moving the decision into construction. See LLP 0038 for the revisions and retest.
**Input:** Laser-CacheQueries.GuVRzq/panel/densecuts.txt, SHA-256 b8f411497a80203c50d12bb1a3d1a858415c03030a232c9740a357ca7a6a2fc0

**Verdict: Revise.**

**Correctness, Ownership & Assumptions:**
- The Lean density proof (`everyCut`) is sound, but ownership is enforced only by comment: `CachedRun`'s `pub` fields allow mutation before `covers_every_cut`. Compute and seal the certificate inside `CachedRun::build` instead.
- `prepared_queries` checks `shortcut && ENABLE` without calling `covers_every_cut`, contradicting the prose ("call occurs once per prepared group").
- `every_cut` implicitly assumes `flow.byte(te)` and `flow.byte(ts)` never exceed `flow.text.len()`.

**Rust Comparison & Benchmarks:**
- `k` vs `initial` is `open` on all 8 integrated jobs; high shared load (7–21% thresholds) masks even `ascii`'s 2,559→0 query drop.
- `k`'s `plain`/`wide` wins vs `ship` come from the prior cache overlay (note `ship`'s 2,350 vs 46 allocs on `wide`), not this shortcut.
- Against `matched` (Rust with the same shortcut), `k` only ties on `grant` (~44 ns) and is 62–167% slower on every `safe` and fallback microbenchmark due to per-query FFI overhead.

**Running Faster Without Losing Guarantees:**
- Drop the redundant `cache_dense_bounds` FFI call; `strict`/`cache_order` already reads the first and last glyphs.
- Generalize the certificate per-run (`first == run.bytes.start`, `last == run.bytes.end - 1`) to cut the 2,289 remaining multi-run queries.
- Batch fallback safety lookups across FFI to close the ~2× gap vs Rust.

**Ergonomics, Syntax & Language Change:**
- **No language change is justified.** Existing K syntax suffices; splitting `rows.len==0` from `as_u64(rows.len)!=bytes` so Lean discharges all 936 sites is a verifier-automation wart, not a language gap. In Rust, deduplicate the `inspect_cuts` logic across the `editable` loops.

**Actionable Checks:**
1. Reconcile `ENABLE` vs `covers_every_cut` in the microbench harness.
2. Re-run integrated benchmarks on a quiet host to resolve `k` vs `initial` and `matched`.
3. Emit a sealed/private certificate from `CachedRun::build` instead of relying on unmutated `pub` fields.
4. Assert or document the `flow.byte(te)`/`flow.byte(ts) <= flow.text.len()` invariant.
