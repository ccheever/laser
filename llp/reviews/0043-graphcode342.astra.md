# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode342.txt, SHA-256 3c7080558a3a0d5f800c4b74b74d01439432101af8c164645d6a7be814de35a3

**Two regression gaps remain.**

- The repeated-visit loop splits its condition with `parts(cond, "and")` before `value()` sees it. It therefore bypasses the revised selector. Add a parenthesized conjunction that reaches `guarded_terms`, with a changing offset, `continue`, and a final skipped call. Check the exact visit count and exit position.
- At 33 guards, `verify` accepts any bounds failure. Assert the residual’s function, source site and kind. Repeat with a nonempty outer literal so a displaced proof cannot satisfy the test.

The selector preserves indexed-expression priority and restores the budget after value lowering. The resulting boolean exposes no additional body fact. Since selection precedes resolution, retain diagnostic tests for non-byte receivers and invalid operands, including skipped operands.

The Rust oracle distinguishes refusal, short-window failure and division effects correctly. Both versions passing 6,650 cases establishes no speed advantage. Compare optimized assembly and paired timings against equivalent Rust. K could fuse proven four-byte comparisons into one alignment-safe load while preserving short-circuit order and all unproved checks.
