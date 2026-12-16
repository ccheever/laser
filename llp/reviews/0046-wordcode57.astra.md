# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wordcode57.txt, SHA-256 500f38d8b53d2cfc870e8accbdea9e5af5553654d5ae697ac92bd57979317bbe

## Findings

1. **High — Integrated parity fails the stated criterion.** Every integrated K comparison has an upper interval above 1. Reverse-order dashboard versus same-flags Rust is 1.0072 [1.0034, 1.0259], evidence of a regression in that configuration. Identical emitted C and matching observed allocations establish useful correctness and cost controls. Keep shipping Rust. The initial run also predates the additional query assertions, so their execution remains unconfirmed.

2. **High — The overwritten-base constraint lacks its decisive regression test.** In `register_block`, `written || results.contains(&i)` selects `+&r`. Both `joined` and `ends` return the overwritten base. Removing `written` would therefore survive the new constraint assertion. Add blocks overwriting the base in either destination, returning another register exclusively. Assert the tie, exact clobbers, linked words and runtime result. Reject subsequent loads independently in both validators.

3. **Medium — The eight-word runtime oracle misses displacement errors.** `selected_words.rs` initializes an arithmetic progression. Every adjacent subtraction produces the same result, so loading an earlier adjacent pair could satisfy `w[7]-w[6]`. Use nonlinear, distinct high-bit patterns and independently perturb each word. Assert the precise proof failure for swapped destinations instead of accepting any diagnostic containing `Lean` or `proof`.

4. **Medium — Certificate inspection needs stronger negative controls.** The deliberately incorrect reduction only demonstrates query acceptance. Submit that identical source to checked selection and require an equivalence failure with no published library. Assert specific diagnostics for sibling collisions and unsupported certificates. Exercise mixed supported and unsupported requests. Record query latency and retained bytes separately.

5. **Medium — Benchmark coverage and placement remain incomplete.** Reversing K archives leaves Rust crate ordering unchanged. Record actual linked addresses and loop alignment across orders, and verify the shipping Cargo profile against the fat-LTO harness. Add timed portable K population, byte-versus-word traversal on identical storage, and conversion-inclusive emptiness. The supplied dense-control timings are missing.

## Performance hypotheses

K beats the ordinary Rust population traversal but loses to explicit NEON by 3.4–4.0%, and conversion costs roughly 28% over the engine method. Portable K emptiness also beats fixed K substantially.

Try a proved pointer/countdown traversal over `len & ~3`, preserving remainder semantics and deriving each access from the invariant. Test multiple independent widening accumulators with explicit overflow bounds. For integrated emptiness, benchmark passing four accessor-produced scalar words directly through a checked block to eliminate temporary slice materialization. Compare each change against equally optimized Rust and inspect linked callers before attributing gains.
