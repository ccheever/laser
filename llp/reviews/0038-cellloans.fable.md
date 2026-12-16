# LLP 0038, Borrowed script cells — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-CellLoans.rTuQET/panel/cellloans.txt, SHA-256 a833ac600cab4eb750a912a10253d9a02102621422dc72717d3074d74b8de5e9

**Recommendation: revise.** Keep the direct-output kernel as an experiment, withdraw the zerocopy derive, and defer the LLP 0038 `#borrowed-script-cells` text until a dependency-free loan is measured. Shipping Rust stays. This is from reading only; nothing was run.

**What holds**
- **Scalar and tag:** K's `(i<<3)|4` offset and `0x1fffff` mask match `CHAR_MASK`, the const asserts and the varied-tag, unaligned tests. `to_le` is a no-op on the only tested target, so the big-endian half is unexercised.
- **Prefix and inheritance:** I traced closures across GROW, PREVIOUS and HISTORY retries and found no defect. Rust fills the prefix before handling the event, so everything below `job.start` is final at each entry.
- **Cancellation:** `scan` has no await, so a drop never sees a half-applied prefix.
- **Failure:** `SCR_BAD` now leaves partial writes in real output. In `codes`, `out` is local and the host panics, so ownership enforces the discard; other callers of the safe `script_window` get no such guarantee.

**Concerns**
- The derive on `pub Cell` lets any crate call `as_bytes()`, so fields stay private but the representation does not.
- The derive expands to an `unsafe impl` inside the forbidding crate. As I understand it the lint passes, but soundness now rests on a pinned proc macro.
- Rust lost its per-run-end asserts, and Lean proves no content. The transition oracle prints its counts instead of asserting them.
- "Poll differences versus shipping remain" contradicts "preserve observable behavior". The LLP must say whether poll placement is observable.
- SCR_HISTORY is unreachable in production below 2³² cells, so that protocol is exercised only by tests.

**Borrow options**
1. **Preferred:** store cells as `Vec<[u32; 2]>` behind a private wrapper and lend `as_flattened()` as `Slice[u32]`, with K reading odd indices. This needs no dependency, unsafe, endian rule or layout promise. `flow.cells[i]` call sites change, and shipping Rust needs re-measuring.
2. **Split word column:** same properties, more churn.
3. **Generated record loans in the K binding:** a language feature, so defer.

Packed is not a fair bound on copying: it zeroes 1 KiB per scan and repacks on every retry.

**Measurement**
- **Noise:** duplicate K differs from itself with ranges excluding zero (marks section −11.3 [−21.7, −4.2]). Gains over prior (−6 to −29%) are consistent in sign but the same magnitude.
- **Sample length:** `survey.py` samples last about 0.75 ms. Lengthen them before adding pairs; three pairs per launch make the effective n six.
- **Tuned Rust:** Fused beats K by 17–43% on nine of twelve section rows. K's two wins are pure ASCII, where Fused lacks the batch probe and Aligned, which has it, beats K. Give Fused the probe.
- **End to end:** the selector is 1–4% of prepare (14% on marks), so a 20% selector gain falls below the 3% gate there.
- **Compile cost:** +4.5 s is package-isolated, dev-profile, n=4 and contaminated. It times neither the K compiler nor Lean, and the edit phase edits a Rust file, so "faster than Rust" is unmeasured.

**Language**
- **Authoring:** the evidence leans against faster authoring. The kernel, event protocol and about fifteen host asserts compare with roughly 80 lines of faster Fused.
- **Friction:** no subslices or `fill`, the offset and mask as repeated literals, guards re-checked for the prover (`id>=heads.len` twice), `as_u64(0)`, in-band sentinels, and proofs sensitive to function size.
- **Useful changes:** a checked `fill`, subslice loans and facts kept across loop iterations are worth more than record loans. With `fill`, K could take `out[start..end]` and own the prefix, deleting `prefix` and the Rust fill.
