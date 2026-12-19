# LLP 0049.010.000, Check a guarantee through a K call — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/code189.txt, SHA-256 1ac7df7f265dad4010189c38cb6a123e50726e7a51ae640f69527dc09481c4a8

**Blockers**

- `resolve_contract_calls` shares one `Plan` across every function in a module. One caller can exhaust the 64-definition or 4096-node budget and prevent an unrelated caller from proving its bounds. Reordering functions can change build acceptance. Track admission budgets per caller while sharing successfully interned definitions. Test both declaration orders with two independently admissible closures.
- `intern` clones the entire function before charging its body and expressions against the budget. A huge rejected provider still incurs an unbounded copy, potentially repeatedly through distinct roots. Preflight eligibility and size on borrowed IR before cloning.
- `check_replay` returns failed-ensures errors directly, bypassing the diagnostic reporter. Neither original provider nor supplemental clone failures include source coordinates on that path. Resolve the clause span through the appropriate source map and assert coordinates in serial and grouped builds.

**Test gaps**

- The diamond’s right branch runs only for `i>1` against a two-element slice. Both sibling implementations return zero there, so accidentally binding right to left passes the host probe. Add a three-element slice with `i=2` and distinct values.
- The false-provider test also invalidates the clone. Add an unreferenced failing provider clause after a warm successful build to isolate original-provider replay. Exercise a failed closure after a successful one to verify rollback preserves existing copies and sites.

**Rust comparison**

The 0.90–0.93 elapsed-time ratio cannot establish this transformation’s contribution. Pair identical split K builds with resolution enabled and disabled, inspect emitted guards and objects, and report uncertainty, build cost, memory, and integrated throughput against matched and shipping Rust. Keep Rust in production pending parity evidence.
