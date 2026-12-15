# LLP 0038, Walking cluster boundaries — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the K walk and CSS context, Rust comparison, experimental evidence and safety limits. LLP 0038 records the outcomes.
**Input:** Laser-Boundaries.Y5cYAt/panel/sweep.txt, SHA-256 862f25564076c8778f2c9210a580bcc3b70a7e0a5d4bcec9cea37fa803546f8a

**Verdict: Revise** the bounded traversal before advancing; do not withdraw it, and do not ship without per-workload parity.

### Prioritized Objections

1. **Performance & flawed Rust baselines (Critical):** K regresses against `prior` (14/17 `walk`, up to +30.8% `unbroken`, +29.4% `spaces`; 12/17 `lines`; +4.2%/+5.0% `job/sparse`) and `direct` (14/17 `walk`, +37.1% `spaces`; 13/17 `lines`), and loses 6/17 `walk` (+8.8% `marks`, +7.0% `spaces`) and 8/17 `lines` against `aligned` with zero wins. Challenging the Rust comparison: `aligned` is neither a fair codegen baseline (`walk-control.rs` calls `decide`/`tailor` in-process without `@export_abi` boundaries) nor an optimized ceiling (it duplicates `walk_batch`’s 660-byte staging and per-edge table lookups). Meanwhile, `direct` vs `aligned` (+27.8% vs +3.6% on `walk/latin`) proves ~24% of the gap is staging/per-edge design overhead, not K codegen.

2. **Avoidable K/adapter overhead (High):** K can run much faster without weakening `no_trap`/`no_alloc` guarantees:
   - *ASCII/policy fast path in `edge_kind`:* Unlike `prior`’s `ASCII_LINE_BREAK` and `TAILORED`/`!is_ascii()` guards, `edge_kind` unconditionally runs two 2-level lookups into the 49,920-byte `LINE_CLASSES` table per cluster, driving `spaces` (+32.9% vs `ship`) and `breakspaces` (+11.2%). Add an ASCII fast path and gate CJK/PO checks on `TAILORED`.
   - *Amortize ABI & staging:* `tailored_from` invokes `laser_line::edge_kind` per cluster (9 args + 49KB slice), and `walk_batch` zero-fills/copies `facts[35]`, `starts[33]`, `cuts[32]` every ≤32 steps. Reuse scratch buffers across batches and batch `edge_kind` queries.
   - *Guard dictionary probes:* `tailor.rs.in` runs `words.binary_search(&byte)` for any non-ASCII pair, dropping `prior`’s `a == SA && b == SA` and `NO_WRAP|ANYWHERE|BREAK_ALL` guards.

3. **Correctness & verification gaps (Medium):** Lean proves 117 safety sites (`no_trap`/`no_alloc`) but neither merge invariants nor `walk_clusters` postconditions, forcing eight runtime `assert!`s in `walk_batch` and leaving a dead `if i>WALK_LIMIT` guard in `walk_clusters`. Total stack cost (including 660B scratch) is unmeasured.

4. **Ergonomics, syntax & ownership (Low):** Ownership is sound—Rust retains vectors, callbacks, and async suspension; loans end before `visit`; `lines` future size drops to 1,456B (vs 1,536B `prior`, 1,528B `ship`) with zero net heap. K’s named arguments read well, but the ABI seam is brittle: manual bit-packing (`WALK_VALID`, `WALK_WAITING`, 64-bit `cuts[j]`) duplicates wire layout across three files.

### Blockers for the Next Section
- **Evidence:** Ablate staging, per-edge `edge_kind` ABI/table lookups, and unguarded `binary_search`; measure stack depth; benchmark on holdout traces against a non-staged Rust control until `walk`/`lines` recover `prior`/`direct` parity.
- **Language:** Add no new ownership primitives. Only pursue typed ABI structs and `walk_clusters` postconditions if profiling/verification confirms the need.
