# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indrecheck78.txt, SHA-256 d84395bdc7ec8db1aaaa624b703895fea01b4dbba1ac077bed0f8be8bb91a53b

**No concrete blocking flaw found in the supplied revision.** Both first-round findings appear addressed.

- The widened conditional-branch mask covers all four admitted conditions, including `B.HS`. The edge restriction prevents alternate entry into the flag consumer.
- Both child forms exclude window parents. The remaining permitted nesting has a defined multiplication order, with the intermediate parent checked before the window product.
- The window grant correctly requires unsigned fallthrough against the immutable cap. Alignment and the W-loaded start support the stride argument.
- Checking measured guarded steps against demand before exact execution closes the reported cross-run consistency gap.

**One remaining proof obligation:** the parent check bounds each window product below \(2^{96}\), but that alone does not establish signed `__int128` safety for the weighted sum. Verify that the reconstructed coefficients and margins imply an aggregate below \(2^{127}\), including nonwindow child terms. The packet omits enough of budget reconstruction that I cannot independently establish this. I would record the coefficient bound explicitly.

The visit argument remains conditional on exact branch outcomes. Keep that qualification alongside the termination results.

**Rust comparison and faster K route**

449/521 at the default ceiling and 521/521 in termination-only mode measure acceptance coverage. Neither establishes execution parity. Compare equivalent Rust and shipping Rust separately, using identical inputs, admission semantics, ownership guarantees, and timed boundaries. Report guard construction, entry checks, body execution, integrated cost, and memory separately.

For K, specialize the time-demand calculation to checked arithmetic capped at `STATIC_LIMIT + 1`. With nonnegative coefficients, positive-rate terms can reject as soon as they exceed the remaining allowance. Preserve zero-rate and zero-factor semantics, the existing parent rejection, and independent full-precision spatial checks. This could remove expensive wide arithmetic from common entry paths while preserving the acceptance predicate. Differential-test boundary values against the current widened implementation before benchmarking.

**Disposition:** proceed with experimental comparison, retain Rust for adoption, and make the aggregate arithmetic invariant explicit.
