# LLP 0038, Mixed paragraph output — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ParagraphOutput.j9RjSz/panel/publish.txt, SHA-256 98753c37d1fd566e9b44b9a12eb883f1491b83cad1b39438f648ec195104535d

**Recommendation: Revise LLP 0038 and retain the experimental port. Defer adoption.** The representation is promising, and I found no output discrepancy for valid producer inputs. Optimized Rust parity remains unestablished.

### Correctness and suspension

The packed representation is coherent. Widths encode one through four UTF-8 bytes, including removed controls. A 256-scalar window spans at most 1,024 bytes, comfortably inside the row’s offset field. The checked absolute end and bounded relative offsets justify checkpoint addition even at `usize::MAX`. The wide fallback reconstructs byte ends from characters while retaining full-width scalar indices.

X9 correctly uses original classes for all six removed kinds, preserving isolates and PDI. Checkpoints distinguish original strong identity from resolved identity, including AL becoming R. Add an explicit invariant that every `CLASSES` index matches its Rust discriminant and K constant. The exhaustive class test currently exercises unmarked rows, leaving checkpoint decoding less thoroughly covered.

The charging argument holds. Ordinary windows reserve enough credit for two charges per scalar while checkpoints remain. Boundary cases prepay exactly the applicable charges before borrowing native buffers. Consequently, interleaving preserves cumulative charges, polls and residual credit while changing private progress. The independent cancellation diagnostic is particularly valuable. Extend it to wide plans and sparse transitions around the final checkpoint.

### Release failures and ergonomics

Release assertions reject native failure sentinels and inconsistent aggregate counts. They do not establish row semantics. In particular, an understated plan count can silently suppress later markers when processing switches to `levels_only`. This is an internal producer invariant worth documenting and testing. Inject malformed plans, invalid marked classes, late native failures and absolute overflow. Verify that partially written buffers remain private through failure and cancellation.

The named width temporary is a reasonable proof aid. No syntax change is warranted. Generate shared field masks, shifts and class mappings from one definition to reduce encoding drift.

### Performance and adoption

The preliminary survey understates the aligned Rust challenge. K loses **11 of 12 mixed-section medians and all 12 levels medians** against aligned Rust. Prose mixed costs 23.5% more, and RTL levels cost 34.1% more. Short output also regresses against shipping. Compilation overlap and duplicate variability preclude adoption conclusions.

The 15-byte saving per scalar is credible against prior packed K on these inputs. Aligned Rust obtains identical heap results. The scheduled future remains 936 bytes larger than shipping, and section replay excludes plan construction and destruction. The stress case named `wide` exercises four-byte characters, not the full-width fallback.

Profile native-call overhead, scratch initialization, class copying and row unpacking. Try retaining byte-coded classes upstream, specializing sparse checkpoint windows and letting Rust retrieve checkpoint classes directly from typed arrays. Benchmark equivalent optimized Rust variants with identical guarantees.

Proceed to the next experiment while recording these gaps. Require the planned paired comparisons in both link orders, including integrated costs, with affirmative parity evidence on every primary workload before adoption.
