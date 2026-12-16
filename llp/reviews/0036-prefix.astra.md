# LLP 0036.003 initialized output — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.003.
**Input:** Laser-ASCII.WDtqRV/panel/prefix.txt, SHA-256 9712a20cbb6d3b6151bc8d37c742077038599525d30dab4d6a56266467665e6f

**Verdict: Approve a restricted experiment after resolving two blockers. Keep shipping Rust.**

### Implementation blockers

1. **The proposed checker rejects the motivating kernel.** `boundaries` forwards output to `ascii_offsets`, which writes at `n+j`, increments by eight and returns `n+1`. Both functions publish their terminal store without advancing the cursor. First rewrite the kernel into the accepted fragment, using one cursor, adjacent store/increment pairs and `return n`. Measure that rewrite independently. Defer interprocedural summaries and grouped stores until evidence warrants them.

2. **Specify the publication invariant precisely.** At every statement boundary outside an accepted pair, `[0,n)` must be initialized and `n ≤ limit`. Require cursor initialization to dominate every store and successful nonzero return. Reject alternate cursor definitions, including call destinations, loop induction variables and pattern bindings. Check the final IR consumed by emission. Require native lowering to perform full-width stores without reading spare elements.

### Ownership and ergonomics

Keep the compiler flag and existing syntax. Generate `Result<Option<usize>, LaserError>` with zero mapped to `None`. Document that refusal preserves vector length and previously initialized elements while permitting dirty spare storage.

Check `limit ≤ capacity − len`, ABI conversions and returned count before the single `set_len`. Bind the symbol identity to the checked IR, compiler contract version and relevant emission settings. Lean’s existing approvals do not establish prefix initialization.

Add adversarial tests for branch-local initialization, cursor shadowing, hidden destinations, failure between store and increment, nonempty vectors and stale archives. Use an uninitialized-memory detector where available. Dirty buffers alone cannot reveal accidental reads.

### Performance

The 1.38 µs diagnostic makes this worthwhile, but reserved storage still costs 3.18 µs on CRLF. Removing initialization alone looks insufficient to close the shipping gap.

Compare optimized Rust using `Vec<usize>` directly, `extend` over contiguous ranges, and equivalent spare-capacity publication. Charge both implementations for sizing, allocation, conversion and CSS consumption.

K’s strongest opportunity is combining ASCII classification and CRLF discovery with compiler-recognized contiguous fills whose destination bounds are proved once per run. Preserve checked scalar fallback and test late non-ASCII input. Measure whether the restricted cursor rewrite defeats vectorization before expanding the trusted checker.
