# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode315.txt, SHA-256 d6ea72d5ad7a2f9d75a57621362b10c6d4fa63398e3ee67b9dc7b621833158fd

**No concrete regressions found in the changed code supplied.** Counted reports enforce exact function identity and order, detached unsized application retains ID-based matching, and both cage operations reject approvals before committing changes. The packet truncates the `BuiltinCall` branch, so I cannot independently confirm that case.

**Performance findings**

- The `false/named` case is 8.5% slower than duplicated K at the paired median, with all three quartiles above parity. Investigate generated code for missed specialization or inlining across forwarding calls.
- K beats the supplied equivalent Rust baseline at every paired median, but Kpack remains 1.71–4.80× slower than Rust sort. The equivalent comparison alone cannot establish adoption parity.
- Prioritize eliminating redundant traversal and intermediate materialization in Kpack. Preserve ownership, evaluation order, and trap behavior, then measure against optimized Rust with equivalent output and allocation requirements.

The packet supplies quartiles but no confidence intervals or memory measurements. It does not establish statistical parity or isolate a performance regression attributable to this revision.

No ratification.
