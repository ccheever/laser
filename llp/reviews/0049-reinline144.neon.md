# LLP 0049.016.005, Inline edges — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/reinline144.txt, SHA-256 ee54a90db4066b408c48128bf071ad921b2123780cec8970b003b8f30db3bb92

**Root policies & hazards:**
Withdrawing automatic leaf demands is sound, but `Request::parse` cannot express the revised policy: `--require-loop-words` accepts only one caller (`Option<&LoopWords>`), while `--require-linked-call` rejects overlap (`!names.insert(f)`) and allows one import per function. Multi-root graphs or callers needing both loop-word checks and a retained call break. Clarify whether evidence is required per *root* or per *edge source*, and set a numeric DAG expansion cap—32 acyclic pairs can still multiply exponentially. Also, `[[clang::always_inline]]` is Clang-specific (non-ISO C11), and excluding `--value-calls` creates silent flag-interaction gaps.

**Acceptance criteria:**
"Integrated parity" and "bounded expansion" lack numeric gates (code-size ceiling, tail-latency bounds, and parity tolerance).

**Rust comparison:**
Comparing K’s `run`—reusing four pinned registers (`v0,v3,v4,v5`) twice with a single-pair tail—against an eight-vector Rust kernel with vector cleanup conflates boundary elimination with K’s register and tail limits. Use Rust as a performance ceiling, not an `--inline-edge` gate.

**Improving K without weakening guarantees:**
1. Support multiple `--require-loop-words` callers and composable `--require-linked-call` checks.
2. Bind eight distinct vector registers and add a vectorized 4/8-word cleanup tail in K’s proved asm blocks.
3. Cover `--value-calls` uniformly and enforce an explicit pre-compile expansion budget.
