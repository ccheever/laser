# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/highcode93.txt, SHA-256 a865ec6656fad75b05861cd4ef1bd95c00de9fc6187201fd83bf50ae5e794467

**High — silent unit conversion.** `positions.lsrk`’s `row` accepts `Word(offset:1)` and returns `Row(ordinal:0)`. With `values=[42]`, `fetch` succeeds despite misalignment. The forged-record test exercises only out-of-bounds payloads. Add this in-range counterexample and require alignment, sentinel and domain validation at the conversion boundary. The current public wrappers validate correctly, but the helper itself offers no such guarantee.

**High — oracle blind spot.** Every explicit valid graph has `b==NONE`. Deleting the second gather from both K implementations could pass all fixed cases. Add `[NONE,0,0,0]` with `[7]`, two distinct live targets, repeated targets, and malformed second targets. A valid all-ones digest also cannot distinguish erroneous sentinel returns through the existing ABI. Exercise the internal computation independently.

**Medium — forward-loop regression escapes testing.** For `blocks(10,4)`, both `[0,4]` and `[4]` produce `total=4`. The forward continue case uses `6`, which is never visited. Accumulate `total=total*10+i+1`, assert `15`, and continue at zero. Include width one, maximum width, early break and fuel equivalence against handwritten while loops.

**Medium — invalid warning advice.** Removing the repeated alternative from `x in (66,0x42)` produces an illegal singleton. Recommend equality when only one distinct alternative remains. Preserve negation and grouping.

**Medium — corpus corruption.** The Rust transcript reader silently removes empty fields through `filter`, potentially shifting graph lanes. Reject missing words and parse the complete bracketed column, including whitespace.

**Performance.** The Rust oracle fuses validation and gathering. K traverses twice. Benchmark optimized Rust with both traversal strategies and actual shipping Rust separately. K could exploit verified link-domain and length facts to eliminate redundant gather checks, inline record conversions, and retain independent XOR accumulators feeding a final reduction. Require identical observable failures, ownership guarantees and paired integrated timings. Check counts alone establish no speed advantage.
