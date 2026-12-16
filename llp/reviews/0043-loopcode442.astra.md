# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode442.txt, SHA-256 d3e7126efb273a3669ffd8129802a65dc5dc949f1b1b600e96b7d3d6c975358f

No concrete reporting regression found in the supplied diff.

- **90.** Raw rows survive unchanged. Nonzero status correctly means no returned value. V2 preserves successful returns even for wrong answers, and v3 exposes only the selected arm. Add a mixed-status fixture to catch swapped success flags, plus coverage for ambiguous status 99 and text diagnostics.
- **91.** The banner uses the artifact’s existing module hash. Its meaning depends on build stage, post-mask for Lean and pre-verification otherwise. The regression test covers only single-module Lean builds. Add ordinary native, inline-header and multi-module cache-hit cases, including a dependency-only body change.

**Rust comparison.** Neither fix establishes performance parity. Compare equivalent checked workloads and ownership costs against optimized and shipping Rust. K could amortize bounds proofs across a page visit while preserving checked sibling accumulation. Measure that separately from reporting overhead.

No ratification.
