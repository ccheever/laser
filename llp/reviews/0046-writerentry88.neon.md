# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writerentry88.txt, SHA-256 2e036f34b6ec215df8e8332b5e5dac3647de1d0a7ebff5e6e47e99d273b2460d

**Verdict: Do not ratify.** The proposal adds substantial compiler, C-shim, replay, and Lean complexity to eliminate a validation scan that is unlikely to close the 10.9–11.3% gap against specialized Rust.

### Prioritized Issues

1. **P1 — Unproven bottleneck (low ROI):** K is already 9.5–10.7% slower than matched Rust on *prepared rows* and 5.7–6.4% slower on 3-pass graphs. Eliminating `valid` cannot fix a deficit inside `quick`/`solve` (e.g., `affordable`, call/ABI overhead, or loop efficiency).
2. **P2 — Expanded TCB & soundness gap:** Moving validation from K into generated Rust (`CheckedWriter`) puts Rust codegen, borrow-checker invariants, and cross-column constraints (`edges` referencing fixed `graph` length, `end == edges.len` on `finish`) inside the TCB. Bypassing `valid` into `quick` also breaks `emit_field_caller`'s invariant that `outer` requires no unchecked preconditions.
3. **P3 — Premature verification/harness scope:** Adding a direct-register replay mode, multi-artifact binding, and a Lean prefix-growth proof is premature for a test-only link before an ablation proves the speedup matters.

### Challenging the Rust Comparisons

- **Shipping/rebuilt original Rust (K +22.5–23.0% faster)** is an unoptimized strawman; it conflates algorithmic/layout cleanup with K's safety model.
- **Specialized safe Rust (K 10.9–11.3% slower)** is not an apples-to-apples baseline: it exploits a private producer, likely different memory layout/worklist order, and LLVM cross-function inlining, whereas `write_graph` pays for `BTreeMap` lookups, per-edge `reserve_edges(1)`, and an FFI boundary.
- Integrated numbers mix producer noise with solver speed; prepared-row numbers still include `affordable` and wrapper overhead.

### How K Can Beat Safe Rust with the Same Guarantees

Safe Rust cannot elide data-dependent bounds checks on CFG indices (`graph[a]`, `defs[a]`, `incoming[a]`) without `unsafe`. K's verified invariants already beat matched Rust by 12.9–13.0% on 97-pass graphs by eliminating those checks safely. To win on typical low-pass graphs too:
- Replace the `affordable` pre-pass with an O(1) fuel bound from `n` and `edges.len`.
- Adopt specialized Rust's traversal order (e.g., RPO/worklist) and pack hot arrays (`graph`/`defs`/`uses`) to cut cache misses.
- Remove FFI/wrapper overhead via direct calls or LTO.

### Simpler Alternatives

1. **Ablate first:** Benchmark `quick` with `valid` skipped in a throwaway build to measure the exact ceiling before building writer-to-ASM plumbing.
2. **Opaque Rust token:** Let `CheckedView<'a>` expose `solve` directly to the Arm64 symbol—skipping the C `laser_outer` shim—and defer the Lean growth model until the speedup is confirmed.
