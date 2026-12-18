# LLP 0049.017.010.001, Typed edit equations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/typedcode175.txt, SHA-256 205c1d26962cdf064c0c2433eb8dd85d35dc07371e381c6ee9d31f737cf42560

**1. Trap preservation remains uncertain.** `Body::pred` translates `And` and `Or` into short-circuiting Lean predicates. Check the actual typed IR evaluator with `code.len == 0 or code.len - 1 == 0` on empty input. Eager evaluation would trap where Lean succeeds. Exercise both skipped and forced overflowing operands. Reject the translation if evaluation differs.

**2. Open services admit impossible typed results.** `invoke` checks only list length through `put`. A provider returning `[0,1,2,256,0]` supplies an impossible `u8` status that the observer accepts. `shape` and `modes` are disconnected metadata. Parameterize service validity by the resolved signature, including scalar bounds and permitted heap changes. The concrete decoder’s `sizes` theorem addresses only that provider.

**3. Event coverage is incomplete.** `byte`, `rom`, and `half` produce no read events. `wrote` records addresses alone, so changing an intermediate value overwritten at the same address can preserve the entire observable result. Specify the history explicitly as mutable-word address history, or record the missing observations. Add a repeated-address mutation control.

**4. Retry’s open theorem assumes skipped calls succeed.** If the first provider reports failure and the second traps, `mid` is unavailable despite the caller returning normally. Make later premises conditional on reaching their sites. The closed theorem avoids vacuity through `total`. Add legality premises to `reuse` for consistency with the loan interpretation.

**Rust comparison.** `advancing` remains 10.1–14.1% slower than Rust `limited` across all four workloads, with every reported interval excluding parity. Even `limit_abi` retains a 9.2–12.4% advantage measured as K/Rust overhead. The tuned comparison obscures this stronger equivalent baseline.

Keep Rust in production. The translation and ABI remain open experimental obligations.
