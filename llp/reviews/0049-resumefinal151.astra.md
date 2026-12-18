# LLP 0049.017.008, Resuming an edit — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resumefinal151.txt, SHA-256 9c7000f80664e0f2cca806b332c5b764ce8f94a2986ef9e70becfa64e9d304aa

**One proof-coverage gap, no material compiler defect found.**

**Medium — `Clients.lean`, `splitApply`.** The public `split` theorem requires `Fits s d` and `k ≤ s.len`. Consequently, it proves neither rejection branch of `split`. The outer `last` theorem handles both conditions before invoking `split`, so it cannot establish that standalone `split` returns zero and preserves the heap on those inputs.

This distinction matters even with the supplied replay coverage. An invalid-cut branch returning `(cut-src.len)-1` would produce the expected zero for every invalid cut enumerated by `oracle.rs`, yet return one for `cut = src.len+2`. The existing theorem excludes that case. Add an unconditional `split` application theorem over admissible views and word-sized cuts, with explicit unchanged-heap rejection cases.

**The main connected proof holds up.** `connected` establishes dispatch, worker admissibility, quoted K execution and decoded-image execution against the same complete answer. `provides` discharges the hook assumption. `Fits.head` and `Fits.tail` establish the dynamic call premises, and `append` threads the first result’s heap into the second traversal. `enter_apply` and `resume` preserve the caller frame while installing the completed child’s result and heap. `application` therefore reaches the actual generated observer, including its post-edit read.

The store decoder checks the exact post-index encoding, register restrictions, destination permission and bounds. The shared parameter validation and nested result checks address the earlier type concerns.

I found no demonstrated unsafe acceptance, silently lost write, or regression for an existing well-typed case within the stated trusted base. This assessment is source-only.
