# LLP 0038, Single-line whitespace — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-SingleLine.M8btD9/panel/singleline.txt, SHA-256 1d77de32eff248230e74986684d4863cee95042de66ed5b429f8048c0f82ad56

## Recommendation — Revise

Keep the general K port experimental, defer the handwritten specialization, and retain shipping Rust. The correctness evidence supports continued experimentation. Performance remains unresolved, with substantial regressions on important workloads.

### Correctness and verification

I found no semantic mismatch on valid Rust `str` inputs. Skipping continuation bytes during classification is sound under that precondition. The writer correctly preserves every byte of intervening bidi controls.

The exported `Slice[u8]` interface nevertheless loses the UTF-8 invariant. For example, `[0x80]` passes `normal_clean` despite being malformed. Document the precondition at the exported boundary. Lean’s safety-site coverage establishes neither normalization equivalence nor output validity.

The exhaustive scalar test has a blind spot. Its clean scan exits at the first tab, leaving almost every scalar untested in that decision.

Add independent expected-output tests covering:

- `a \u{2065} b` remains borrowed, while `a \u{2066} b` becomes `a \u{2066}b`.
- `a \u{2066}\r\n\u{200b}b` becomes `a\u{2066}\u{200b}b`.
- Every scalar individually between spaces, including neighbors of every specialized range.
- Idempotence, borrowed identity after normalization, and randomized long runs.

### Ownership and fallback

Rust retains ownership cleanly. However, inject native errors, excessive counts, invalid UTF-8 and partial writes through the public wrapper. A successful, in-range but incorrectly shortened result can silently pass validation. Explicitly distinguish detected failures from semantic corruption.

Equal requested allocation peaks conceal zero initialization, validation, repeated scanning and memory traffic. Navigation additionally copies borrowed descendants before joining. Measure those costs and linked code size.

### Performance and specialization

Ordinary K’s pilot navigation regressions against shipping Rust reach 23% on controls, 22% on zero and 37% on runs. The long-title improvement is compelling enough to investigate. The specialization removes decoder calls and reduces stack frames, but simultaneously changes ASCII branching. Separate those effects experimentally.

Add Rust with identical byte classification and ASCII branching. Existing aligned Rust still performs scalar lookup. The supplied analysis also computes ratios exclusively from ordinary K, leaving direct tuned-versus-Rust comparisons outstanding. Apply the planned uncertainty criteria independently to each primary workload.

### Language and optimization

A narrow sub-RFC for record-field postconditions and provable loop invariants is warranted. Express `result.count <= text.len` and establish `n <= i` before each iteration. Prefer a certified UTF-8 cursor library over new iteration syntax.

To beat Rust, investigate verified blockwise ASCII scanning, bulk copying unchanged spans, and compiler specialization of the shared classifier. Preserve checked boundaries and Rust validation. Benchmark equivalent Rust implementations alongside each improvement. The handwritten Unicode duplication has yet to earn its maintenance cost.
