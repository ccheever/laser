# LLP 0038 and 0038.000, Exact3 line breaking — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Phases.2JR5EO/panel/window.txt, SHA-256 958b9eb292bc66ade12b07f4740b9d835c24b009f33998e518ad3d6c316f4015

**Verdict: revise both drafts; nothing here supports adoption or ratification.** I assessed the supplied text only and ran nothing.

1. **The summary overstates parity.**
   - Against `base`, the matched control with the same graphemes, the mixed job is +4.6% [0.9, 15.8]. "Every integrated interval included zero" holds only against `ship`.
   - Label CSS (+3%, both controls) and marks (+12–15% rules and CSS) also exclude zero and go unreported.
   - Job samples last 0.5–3 ms per process, so wide intervals show low power, not equivalence.
   - Revise the text, pre-declare an equivalence margin, and lengthen runs.
   - `force` ≈ 0 everywhere, so assert that the arm hashes differ.

2. **No K-versus-Rust claim is possible yet.**
   - The `packed` arm has no results.
   - The slowdown likely sits in `describe`, which eagerly performs width, Pi/Pf and unassigned-pictographic lookups that Rust reaches only on rare branches.
   - The `one` arm re-describes five tokens per call, so "batching saves 62%" measures the adapter, not call overhead.
   - Run packed Rust and lazy-property variants first.
   - Then try K speedups that keep the guarantees and the 64-token cap: `(1<<c)&SET` masks (classes fit below 64), a generated and exhaustively checked pair table, and packing once at tokenization.

3. **Checkpoint evidence is thin and the cache contract is unchecked.**
   - `at` ignores `state` after a refill and trusts `i >= start`. A violation gives a stale decision or a wrapped index.
   - Add a debug assertion that `state.summary` equals the chained word.
   - The resume test checks only `resumed[0]`. Compare whole tails, and resume from `after_lookahead` too.
   - Document that one unit poll now does up to 64 tokens of work.
   - State whether the buffer held in the future explains the +256 bytes; I think it does.

4. **Guarantees stop at `no_alloc` and 30 of 31 sites.**
   - The unproved site leaves the adapter's `.expect` justified by tests, not proof.
   - `ensures result<=words.len` is too weak, which forces the `assert_eq!`. Prove `result==words.len-2` with a loop invariant.
   - The kernel is a pure finite function. Enumerate class tuples × property bits exhaustively against the original Rust.
   - The sampled alphabet appears to lack AP, VF, B2, BB, CB, IN and CJ, so the strict toggle is inert.
   - Bit 10's double meaning comes from the in-place overlap. `ALLOW` is duplicated in the adapter and hardcoded as 1024 in the oracle.
   - Generate flags for both sides alongside the classes and move `ALLOW` off token bits.
   - Defer typed tokens and pattern syntax.

5. **0038.000 promises more than the diff delivers.**
   - The direction is right: policy reaches the trace key, the emitters and imported modules.
   - Missing are the zero-module failure and tests for malformed values and the WebAssembly path. Implement them or explicitly defer.
   - The older prefix path still honors the flag independently. Unify the two or test them for agreement.
   - Reconcile "8 checks" with "31 sites".
