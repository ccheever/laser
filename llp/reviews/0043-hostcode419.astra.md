# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostcode419.txt, SHA-256 c50e46f96d8a30c8e3ae3fe6ae27b28a1b0e210533c770f9d319332cf13117fd

**Blockers**

- **.000 — Formatter compatibility.** `compact::format` now compares `(line, HostOperation)` pairs. Formatting that moves an extern across blank lines can fail semantic equivalence despite unchanged declarations. Compare ordered signatures alone. Add a formatting regression that changes declaration line numbers.
- **.001 — Diagnostics.** `read_source` rejects forbidden declarations without the offending provider line. `resolve` also discards available operation lines for invalid signatures and duplicate or reserved names. Map the first offending item’s span and retain operation locations. Assert exact provider locations in negative tests.
- **.002 — ABI test gives false confidence.** Changing `run(x: u32)` to `run(x: Leaf)` also makes `Leaf(tag: x, …)` ill-typed. The test can pass even if record ABI admission regresses. Use a well-typed body accessing `x.tag` and assert the specific ABI rejection on both targets.

**Correctness and remaining gates**

Root-only operation injection, graph-wide width propagation and shared reverse-call effect checking look sound. Ordinary dispatch remains unchanged. Add owner artifact and proof-count comparisons, the 512-helper regression, directory relocation, and explicit import/export comparisons. The supplied prototype results cover only part of those gates.

**Rust comparison**

Matching generated instructions between two K forms establishes relocation equivalence only. Benchmark equivalent optimized and shipping Rust with identical callback, error and allocation semantics. Record paired timings and memory costs. Explore scalar replacement of nested records and inlining local wrappers while preserving callback order, ownership checks and trapping behavior.
