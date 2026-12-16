# LLP 0038, Checkpoint selection during classification — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Restarts.95kna1/panel/restarts.txt, SHA-256 2277d8b2f8771bbdde99cf33289e856a0a89d63dbb8514f55f64d5843b4fcf08

**Recommendation: Revise.** Retain the experiment in LLP 0038, continue experimental work, and keep shipping Rust. The fusion is promising, but the current representation makes overflow and speculative work unnecessarily expensive.

### Correctness and scheduling

I found no reachable checkpoint-content discrepancy in the supplied input-stage implementation.

- Canonical bracket keys, reverse matching, truncation through intervening openers and permanent suppression at depth 64 agree with shipping. Sentinel 65 is unreachable through valid adapter calls.
- The UTF-8 decoder rejects overlong encodings, surrogates and out-of-range scalars. Four bytes per budgeted scalar suffice even when the window ends inside a subsequent character. Packing preserves scalar identity, and expansion reconstructs full-width byte offsets.
- Mixed windows strip exclusion flags correctly. Earlier masks become irrelevant, and subsequent classification preserves both fallback columns. Compact NSM acceptance matches shipping.
- ASCII precharging and Unicode prepaid scalar accounting appear equivalent at suspension boundaries. Native loans end before suspension. The reported cancellation results provide substantial supporting evidence.

There is a reachable **work difference**. After 63 opening parentheses, a window of 256 unmatched square closers can perform 16,128 stack comparisons during classification. A later mixed character makes that work entirely speculative. Shipping avoids this bracket scan on mixed input. Matching charge traces cannot establish equivalent cancellation latency. Measure maximum comparisons and elapsed time per poll on this adversarial case.

Separately, `pipeline.rs` changes the visual-order sentinel from 126 to 127. The highest-even-level digit test exposes a legitimate shipping difference. Record it separately from checkpoint equivalence.

### Storage and performance

The sparse log reserves dense capacity. The wide late-failure trial adds **65,536 requested bytes**, beyond the 16,400-byte cases discussed in the research section. The scheduled future remains 952 bytes larger than shipping. Also, `read` retains an abandoned plan throughout ASCII fallback reconstruction. Drop it immediately upon permanent rejection and test cancellation during that reconstruction.

Public prose improves 33.2% over prior K but remains 22.5% slower than shipping. Public overflow regresses 11.2% against prior K and 73.7% against shipping. The five-pair survey remains exploratory.

Matched Rust validates each non-ASCII scalar separately despite the resolver receiving `&str`. Add an optimized Rust comparator using `char_indices()`, the same generated table, exclusion strategy and scheduling. Integrated mixed and layout gains also include other pipeline changes. Preserve the proposed two-link-order comparison and duplicate controls.

### Next experiment

Store the first mask inline, represent permanent overflow with a scalar cutoff, and bypass subsequent bracket processing while retaining classification and exact accounting. Specialize expansion for mask-free ASCII runs. Benchmark these changes independently, including adversarial mixed inputs.

Separate `edit` markers make writable ownership explicit. The duplicated classifiers and cross-language numeric tags deserve shared constants and invariant documentation. No language change is justified. Require demonstrated parity on every primary workload before adoption.
