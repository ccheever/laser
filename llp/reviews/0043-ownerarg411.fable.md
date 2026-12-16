# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg411.txt, SHA-256 b8772b4f8f2b713b6ec3f26d46ebf47cb69dcb1af5c0c8270300be91ecec3832

**Second review, no ratification.** Withdrawal plus the diagnostic is the likely outcome, and the gates nearly predetermine it.

- **Stopping rule:** "Only helps Rust" already holds under scalar expansion, since Wasm hosts still pass integers. "Recurring net reduction" has no threshold, and the three constructor examples were written under the restriction, so they are not independent. Pre-register a count and use the diagnostic's firings on new ports as the instrument.
- **Experiment:** The prototype emits the split's scalar call, so adapter-versus-split timing can only tie. Use emitted-byte equality instead. The 5% Wasm gate then measures only the manifest.
- **Rust comparison:** Shipping `PagedColumn::get` is inlinable, returns a reference, keeps stable pages and has no session checks. K pays an opaque call, three checks and an out-pointer per row. Match refusable growth and state LTO. The 2,064-operation trace over 138 slots validates but cannot time.
- **Diagnostic:** Native `boundary` and Wasm `emit_call` reject separately. Hoist the check, then confirm all sixteen prefixes are unchanged.
- **Safe speedups:**
  - Return the checked index, since insert and remove look up twice.
  - Order `CoreColumnCell` value-first, likely 16 bytes instead of 24.
  - Reserve a page once instead of 64 checked pushes.
