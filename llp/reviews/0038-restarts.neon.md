# LLP 0038, Checkpoint selection during classification — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Restarts.95kna1/panel/restarts.txt, SHA-256 2277d8b2f8771bbdde99cf33289e856a0a89d63dbb8514f55f64d5843b4fcf08

**Recommendation: Revise** (retain as an experiment only; do not adopt without parity and full two-link-order verification).

### Correctness & Reachable Differences
Functional parity with shipping holds across bracket suppression, UTF-8 decoding, mixed fallback, budgets, and cancellation. `bidi_table.rs` maps all 130 brackets to canonical pairs, `left_close` uses sentinel `65` to separate malformed stack bounds from depth-64 overflow, and `decode` rejects overlongs, surrogates, and truncated tails without reading past `budget` into mid-character window tails. `Window::reserve`/`accept` and `Restarts::expand` preserve shipping's exact `due`/`due_chunk` boundaries across 9,728 seeded jobs, and all K slice loans end before `.await`, ensuring cancellation safety across 64,006 partial drops.

However, three reachable storage differences exist:
1. **Over-reservation:** `Restarts::hide` reserves `text.len().div_ceil(64)` blocks on the first hidden `L`, adding 16,400 B on 65,537-byte `sparse`/`late` failures and 65,536 B (4× excess) on 4-byte UTF-8 (`wide`).
2. **Late drop on ASCII mixed fallback:** On `!pure`, `left::read` keeps `plan.hidden` alive while allocating `chars` for ASCII inputs.
3. **Future size:** The scheduled future is 2,008 B versus shipping's 1,056 B.

### Challenging the Rust Comparison & Performance
The exploratory survey (five pairs, one link order) shows wide duplicate-K control swings (up to `[-8.5, +43.0]%` on `accent section`), so marginal deltas are inconclusive. More importantly, `matched.rs` is a weak baseline: it inherits K's table/packing and validates UTF-8 one scalar at a time via `from_utf8`, inflating K's apparent Unicode gains. Meanwhile, K's `-3%` to `-12%` wins on `full` are confounded by unrelated `pipeline.rs` changes (`grouping`/`order`) absent from shipping.

Against shipping Rust, K cuts `prior` by ~25–34% on prose/brackets/editor/CJK and beats shipping by 73–81% on ASCII `compact` (via `u64` SWAR), but still trails shipping by +17–24% on prose/brackets/editor `public` and regresses +67–75% on `overflow`. After depth 64, `left_letters`/`left_points` tag every subsequent `L` with `LEFT_HIDDEN`, hammering `#[cold] hide()` and scanning dense all-ones masks in `expand`, whereas shipping short-circuits immediately.

### How to Beat Optimized Rust
Preserving all metering and safety guarantees:
- **Cap overflow:** Record `overflow_at` when `depth` hits 64, stop tagging/hiding, and short-circuit `expand` past `overflow_at` (retaining only charge accounting).
- **Fast-path empty masks:** Skip block/bitmask math in `expand` when `hidden.is_empty()` (ordinary prose).
- **Reduce FFI/adapter churn:** Return four `u64` exclusion masks per 256-scalar window from K instead of bit-7 tagging and branching per element in Rust; apply SWAR to ASCII `left_letters`/`left_bytes`.
- **Tighten storage:** Keep the first mask inline, drop `plan` immediately on `!pure`, and size `hidden` conservatively.

### Ergonomics, Syntax & Test Gaps
Requiring separate `edit` modifiers for two writable slices is minor friction; no syntax change is justified. Lean's 613 certified sites guarantee trap/allocation freedom, not functional or metering equivalence. Test gaps remain: `peak.sh` omits ASCII late-mixed inputs after brackets (missing `hidden`+`chars` overlap), no test guards future size or `wide` over-reservation, and disposition requires clean 18-pair runs in both link orders.
