# LLP 0036.002 private calls — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.002.
**Input:** Laser-Private.Zey2z5/panel/private.txt, SHA-256 fb40adccd760a747e434839374fb4dc33578dd2dafdbdfb3f115319b1b7518b8

**Verdict — Proceed with a controlled experiment. Defer committing to language syntax.** The measured gains justify testing selective inlining. They do not yet establish that programmers need an annotation.

### Strongest objections

- **Attribution.** The diagnostic forced every private helper inline. Measure neither, `decode` alone, `advance` alone and both. Inspect surviving calls, record materialization, spills, branches and eliminated checks. The gain may come primarily from scalar replacement or optimization across status returns.
- **Rust fairness.** Retain optimized `&str` Rust as the primary competitor. Validating Rust pays for a separate pass, so beating it cannot establish superior decoding. Add a matched single-pass validating Rust implementation. Give Rust equivalent optimization opportunities.
- **Boundary cost.** Measure the same Rust scan directly and through a separately compiled C ABI matching K’s slices, status and output convention. Include an opaque minimal-call diagnostic and a length sweep. Separate allocation, scalar counting, wrapper checks and materialization. One crossing per string can still matter substantially for labels. ABI-induced lost optimization also matters.
- **Evidence.** Hinted K remains 15–23% slower on general offsets against fused Rust. ASCII offsets remain roughly 95% slower than shipping. Repetitive inputs favor predictable branches and warm tables. Add varied corpora, cache-pressure runs and independent repetitions. Predeclare acceptable regression and size limits. Recalculate simultaneous interval ranks for the expanded comparison family.

### Language and correctness

`@inline` is readable and preferable to manually flattening `History`. However, `LASER_ALWAYS_INLINE` is stronger than the advertised request. Test recursion, backend refusal, cloned native references, separate drivers, incremental cache restoration and unchanged public hashes. Preserve failure propagation, exclusive output loans, certification and malformed-input behavior. Measure linked text, stack and instruction-cache effects across unrelated programs.

### Opportunities to beat Rust

Prioritize checked blockwise ASCII classification and contiguous range stores, compiler-proven bounds elimination, and scalar replacement of private record returns. Investigate carrying validated UTF-8 through a lifetime-bound borrowed view without exposing unchecked construction. Benchmark equivalent Rust improvements.

**No change remains credible.** If compiler-only specialization captures the gain, retain ordinary private functions and avoid permanent syntax and tuning obligations.
