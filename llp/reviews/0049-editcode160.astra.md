# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editcode160.txt, SHA-256 b56cb13aa81d653460b269bc0915d62720ebeb073c8f57d351debb25eaed8e1a

**1. High — Missing code/data separation.** `Input` and `Batch` permit `i.base = i.env.origin`. An initially empty line can therefore overwrite the first search instruction. `compose` still succeeds because instruction fetch uses immutable `words`. Require executable-image separation before claiming physical sequential execution. The current theorem remains valid for its abstract memory model.

**2. High — Exporter fidelity remains trusted.** The proof establishes termination and exact writes for generated Lean data. It does not establish semantic equivalence between checked K and that data. Add differential tests for oversized shifts, narrowing, checked overflow, invariant failures, and nested exits. Explicitly document the trusted translation boundary.

**3. Medium — Regression compares different initial memories.** `overwrite_and_break_match_pilot` reuses `args` after the successful run changes the first cell from 7 to 10. The failing Lean case starts at 7. Reset Pilot arguments and compare failure-state memory where observable. Pilot’s final bytes alone cannot validate the intermediate write trace.

**4. Medium — Proof acceptance.** Checking for “depends on axioms” does not exclude `sorryAx` or unexpected assumptions. Enforce an explicit axiom allowlist unless the compilation helper already does so.

**Rust comparison.** No performance conclusion is supported. Benchmark equivalent optimized and shipping Rust with paired workloads and memory measurements. Experiment with hoisting `min(adv.len, cap-used)` after validation to eliminate the per-iteration capacity branch. Preserve checked arithmetic, exact writes, and early rejection.

Static review only. Producer machine verification and adoption remain open.
