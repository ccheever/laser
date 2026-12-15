# LLP 0038, Width-only painting — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial integration experiment and timing results. The proposed change to the tuning guidance was summarized in the packet. See LLP 0038 for revisions and retests.
**Input:** Laser-WidthPaint.SOLp9f/panel/widthpaint.txt, SHA-256 e02f84c60624d609adce07c297c14da058fa8492024939881da078313aa638db

**Revise and retain LLP 0038 as a host experiment. Keep LLP 0034.013 experimental and shipping Rust in place.** The discarded work is real, and the measured savings justify pursuing it.

1. **The completion contract is too weak.** `width_only` lets `poll` report successful painting with an incomplete `Line`. Its current consumer is safe by inspection, but future changes to `minimum_line_width` could silently invalidate that assumption. Extract shared final geometry and return a private width result containing the byte range, typed width and unrounded contribution. Keep ordinary paint completion intact.

2. **The strongest correctness claim remains untested on captures.** Every recorded `placed_changed` count is zero. The negative-spacing test is valuable, but establish that it actually exercises an eligible miss and that placement changes the pre-placement width. Add differential cases for hanging spaces, discretionary hyphens, justification and rounding boundaries. Complete Core Text call-order comparisons. Lean’s safety results do not establish host equivalence.

3. **Ownership depends on an implicit lifecycle exception.** Early completion bypasses normal cleanup. The release-queue guard is sensible, but encode eligibility at synchronous construction and verify that scheduled and queued jobs cannot enter this mode. Compare destruction and retained buffers across success and shaping failure. Zero net Rust allocations cannot establish platform-resource equivalence.

4. **The Rust comparison rules out adoption.** Capture widths improve 12.5% over the prior overlay and 6.86% over shipping Rust, yet trail matched Rust by 8.85%. Replay trails matched Rust by 4.88%. Integrated parity remains unresolved. RTL and spaced widths also regress against shipping Rust despite zero misses. Isolate those costs separately.

5. **Target remaining work before compiler machinery.** Profile slot initialization, vertical alignment, visual setup and host/K crossings. Try compact advance storage and a shared placement helper that stops before emission-specific calculations. Benchmark equivalent Rust implementations, including build time and memory. Preserve ordered floating-point accumulation and checked boundaries.

**No general language change is justified.** Ordinary functions and explicit result types provide sufficient author control here. Reconsider syntax or specialization only if repeated examples demonstrate measurable costs that these techniques cannot remove.
