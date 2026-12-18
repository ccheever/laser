# LLP 0049.016, Value calls and inner loops — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/edgecode146.txt, SHA-256 c5bb11c541468a2acc5ffe2ccc7fc3dd31c0c3243161eed8ce3a4f889015d188

**Findings, in priority order**

1. **The inline trial has no retained-text enforcement in this diff.** The 256-assignment expansion bound cannot establish the promised one-worker-copy limit per client. A twice-inlined worker could pass every shown check while exceeding it. Measure incremental linked text against an otherwise identical undirected build, retaining the public worker in both.

2. **The private-hop refusal lacks a decisive negative control.** The successful object inspections establish that Clang eliminated calls in these builds. Force a private helper out of line, independently at each hop, and require rejection of the corresponding public export. Include a private-worker case and an unrelated surviving tail transfer. The current missing-edge test fails before native inspection.

3. **The list contract is inconsistent.** The revision excludes lists, while `Plan::parse`, CLI help and the positive integration test accept homogeneous value-edge lists. Clarify whether only mixed lists are excluded.

4. **The loop tests leave two useful gaps.** Add a successful single-packet `@inner` case and a bypass that reaches `RET` while the selected component has no return path. The latter distinguishes `flow`’s global return check from `cycle`’s component-specific check. Assert the real Dual’s enclosing count of 63 explicitly. Its `@56` rejection exercises straight-line shape before budget enforcement.

I found no evident interval-selection soundness defect. The first-candidate rule, whole-symbol packet counting and separate component accounting match the revision. The impossible `CBNZ XZR` example correctly demonstrates the structural limitation.

**Performance remains unresolved.** Separate-translation-unit Rust handicaps cross-boundary optimization relative to grouped K. Include optimized Rust with equivalent visibility alongside shipping Rust and assembly with identical validation, tails, ABI and result normalization. Compare paired timings and retained text.

**Safe speed experiment:** Give the two `pair` operations independent accumulator banks, widen before combining, and retain the existing flush bound. Check register spills and benchmark before adoption.
