# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode386.txt, SHA-256 32f52a7cad8d93bf7370eba498926d798849f154dbd4f572466d0437940be53c

**Correctness.** Coverage intersection, exhaustion precedence, batch invalidation and continuation look consistent. One remaining weakness is Pilot’s untyped answer normalization. `Bool(false)` can pass an integer test, and `Int(1)` can pass a Boolean test if evaluation returns the wrong variant. Validate against the declared representation before normalization. Unexpected evaluator outcomes also become semantic failures through `other`, potentially misclassifying interpreter errors as detected edits. Explicitly classify supported traps and invalidate unexpected outcomes. Add regression tests for both cases.

**Performance.** Instrumentation supports isolation. The survivor-inclusive CPU ratio of 0.5091 [0.5018, 0.5168] supports this fixture mix. Peak memory remains unchanged. The early-stop estimate saves little additional CPU. Grid measurements omit survivor replay.

**Rust comparison.** Independent minimum answers establish limited correctness evidence. No equivalent optimized Rust timings, integrated costs or ownership comparisons appear here. Measure matched workloads with identical inputs, observable outputs and paired uncertainty.

**Safe optimization.** Share immutable verified IR and precomputed dispatch tables across Pilot cases while resetting mutable state and fuel independently. Profile allocation and lookup costs first.
