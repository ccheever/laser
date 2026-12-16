# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/revision229.txt, SHA-256 48b29369ab11a3f74b9c4a5752839bec76d6a1253b38e9ed96eb281c5aa2d2df

**Priorities (No Ratification)**
Separate **compiler repairs** (behavior-preserving, no syntax cost) from **language design**:
- **Keep first (repairs):** Coordinator replay, Clang 22.1.8 wrapping-limb fix, and the literal-loop proof-mask bug (split from #3).
- **Reorder & split:** Move #3's verifier proofs (widening, constant modulo) ahead of #2. Split #4: fix native owner `Slice[i64]` now (compiler gap); defer `Arena[i64]` loans pending a second independent consumer.
- **Keep bounded:** #1 (0043.014) helps ergonomics, not yet speed—owner trials matched split on Wasm (−0.1% to −1.1%) and native (+8.4% vs +8.5% append).
- **Defer:** #2 (module composition) risks ABI/rebuild churn; #5 (reordered field labels) is pure sugar with tricky evaluation-order rules when sorting already works.

**Cheapest Credible Falsifiers**
- **#1 (0043.014):** Benchmark two-array grid transition vs split locals; falsified if aggregate copies or stack traffic regress native speed or retained checks.
- **#2 (Modules):** Trial one nested numeric record across two files; falsified if incremental rebuilds or call costs regress versus source joins.
- **#3 (Proofs):** Measure Lean latency and check drops on `add`, `read`, and grid's 446 native checks; falsified if Lean slows without cutting guards.

**Challenging Rust Comparisons & Faster Safe K**
Rust (1.100.1 + ThinLTO) is an uneven control: runs shared hardware with builds, joined gaps (28.9%–33.7%) mix other sections, and K retains 446/1671 native checks.
To gain speed while preserving guarantees:
1. Discharge those 446 guards via #3's interval proofs.
2. Emit C `restrict` annotations *soundly* from K's proven-exclusive `edit` loans.
3. Match ThinLTO/inlining in the C backend and pass immutable records by pointer internally to elide copies.
