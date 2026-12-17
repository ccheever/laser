# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/compfinal94.txt, SHA-256 64175778857701d0d1bdbda86372bb8734b70b3ec8bc5f4ebbdac130d176f4c5

**Two remaining blockers**

1. `laser-verify/src/record_args.rs::pack_record_results` and `witness_ctrl.rs::result_hint` accept any nonempty set of proved postconditions. Delete only `ensures result.ordinal==i` and return `Row(ordinal:0)`. The bound remains provable from `i<n`, allowing the downstream load despite selecting the wrong row. This violates the trial’s missing-clause requirement. Test each clause’s removal independently and require both guarantees for this experiment.

2. `laser-verify/src/witness_ctrl.rs::result_hint` omits projected record parameters from `params`. Consequently, `call_facts` returns `None` when a postcondition references an input field, discarding even independently proved bounds. Test a constructor taking `p:Row` with `requires p.ordinal<n`, returning `Row(ordinal:p.ordinal)` and ensuring equality plus the bound. Map projected variables to their source argument and field index, preserving exact substitution and invalidation.

**Rust comparison**

`composition.lsrk::returned` uses XOR while `visit` uses an order-sensitive digest. Compare identical consumers against optimized inline and non-inlined safe Rust, and measure shipping Rust separately. K could eliminate redundant cross-helper bounds checks while retaining alignment, sentinel and failure behavior. No comparative timings are supplied.
