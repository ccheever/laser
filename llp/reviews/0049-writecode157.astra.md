# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writecode157.txt, SHA-256 a7496330c324379a6c514eda9739035c6f25815a137418c7454f0fdcc5046f9e

**Revise before approval.** Static review only. I found no demonstrated bypass of the public instruction whitelist.

- **High — malformed expansion.** `prepare` passes a dedented `else:` to `Builder::emit`, which accepts it as an ordinary label. Its body then executes unconditionally. Reject orphaned `else:` at every nesting level and test a misindented second arm.
- **Medium — incorrect expression parsing.** `expr::resolve` searches for `-(` before `+(`. Consequently `adr x0,L+(8-(2))` selects the inner subtraction and rejects a valid displacement. Parse the sign immediately following the destination label. Test both signs with nested arithmetic.
- **Medium — incomplete shadowing checks.** `labels.contains_key(var)` misses indexed families declared elsewhere. A loop variable named `step` can coexist with `step[0]`. Reserve family names independently of concrete labels.
- **Medium — expansion budget.** The 256 KiB charge precedes expression resolution. Decimal substitution can increase output substantially. Charge final rows as well.

Physical alias matching correctly collapses W/X and SIMD views. Add Q/V/S/D overlap tests and a verified-build refusal using otherwise admissible clobbers, so an earlier clobber error cannot mask unsupported expanded instructions.

**Performance.** Cache sorted family PCs and validated strides after layout. Identical linked words establish reproduction only. Benchmark against equally fused, inlined optimized Rust and shipping Rust with identical representation preconditions, paired timings, uncertainty and memory costs. Retain Rust pending parity evidence.
