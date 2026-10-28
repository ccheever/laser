# Tile decode layer end-to-end bound is ~1.0 against ~3e-6 observed error

**Status:** Open
**Systems:** Tile compiler
**Author:** Claude (orchestrating the tile-compiler build for Charlie Cheever)
**Date:** 2026-10-28

[observed] `compare_layer` (`crates/laser-tile/src/layer_envelope.rs`,
`layer_bound*.rs`) now checks the decode layer's final output against
`B_final`, which is propagated from inputs and reference values only. On the
seed `0xcafef00d` fixture, `max(B_final)` is about 1.003, against a reference
output peak of 1.206. The observed device error is about 3e-6. The refusal
threshold is `max(2^-10, peak |R|)`, so the fixture passes. End to end, though,
the bound certifies little: the per-stage local checks are what reject real
kernel faults. Reproduce with
`cargo test -p laser-tile input_bound_seed -- --nocapture`.

[inferred] The loosest link is probably the attention envelope, which is
2.85e-4 absolute on values near 1e-3 in Grok's review scenario. Its propagation
through O and the FFN dominates. Tightening it (relative terms, per-head
magnitude, or a tighter online-softmax argument), and then the norm
conditioning term, should bring `B_final` down by orders of magnitude. After
that, the threshold can be lowered from peak scale to a fixed relative
accuracy. The prefill layer reports per-stage guarantees only and has no
end-to-end bound yet.

Related: two-family review P1 on the decode layer (Sol and Grok, 2026-10-28);
`groks_attention_within_envelope_amplified_through_o_is_not_accepted`,
`sols_cancellation_and_ill_conditioned_norm_are_refused`.
