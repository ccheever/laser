# LLP 0049.019.001, Public machine procedures — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/entryrev153.txt, SHA-256 21fb33cd7ce57f13b5d115e44287d0cf2417ec716adf1d673763478a8a26c2aa

**Verdict:** the scope is adequate for an experimental opt-in; the evidence is not yet.

**Blocking, execution claim:** the only retained report has `"linked":null` and `runtime_binding_verified` hardcoded `false`. The packet has no linked comparison, no in-process byte check, no execution results, no mutation rejections, and no reports for the second `deposit` entry or `mix`. Every Stop criterion is asserted, none shown.

**Proof boundary (fix the wording, not blocking):**
- `equivalent`'s "every input" conjunct is `rfl` once `actual = spec`.
- `projection` is never used.
- `machine` is a trusted symbolic executor with no concrete 64-bit step semantics behind it, so the claim should read "trace-identical under a trusted executor".
- The gate checks `target_os` only, and `clang` gets no `-target`, while the report always says arm64.

**Next step:** run the two-pass build with `--require-linked-entries` for all three entries and retain the reports, client execution on guard and non-guard cases, and the rejection logs.

**Rust baseline:** matched-ABI Rust should compile to nearly the same instructions, so a tie there proves nothing; check it by disassembly. Add idiomatic inlinable `fn(&mut [u32], u32) -> u32` under LTO, which I expect to win.

**Faster, same guarantees:** with all sites approved, status is provably zero. Returning the value in `w0` drops the result store, caller reload and status test under the same trace equality.
