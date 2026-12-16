# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode311.txt, SHA-256 6c6406ecf76c2e3897a193a7f009322454142932e01e05b5022a7825ac7423d0

**Finding — incomplete regression coverage.** The fix correctly transfers groups through the same permutation as calls. Taking the old map first handles cycles and sparse group ownership. `order_instances` sorts functions without rewriting IDs, so the subsequent remap covers that path too. The unchanged fast path preserves ordinary declaration order.

I found no demonstrated remaining misassignment for valid clients in the supplied code. Two gaps remain.

- The negative test accepts any `LSR1003` anywhere in the module. An unrelated ownership failure could conceal acceptance of the prohibited call. Assert the diagnostic’s source span and check that the donor independently succeeds.
- Neither fixture combines operation expansion with narrowing. That combination matters because instance and conversion IDs can be allocated between ordinary declarations. Test both widths with the template before and after its caller, a donor with matching local IDs, and the same-call conflict alongside its separated legal control. Include two instantiated bodies with different statement boundaries.

For defensive checking, assert that every group key resolves to an emitted function and that remapping never replaces an existing group. The packet does not establish those invariants for error recovery.

**Performance.** Identical K archives rule out attributing runtime differences to loan spelling. The Rust comparison includes staging and copying, and combined-process RSS cannot distinguish implementations. Benchmark shipping Rust separately. For K, try precomputing exact output length and writing directly after capacity validation, preserving untouched destinations on refusal.
