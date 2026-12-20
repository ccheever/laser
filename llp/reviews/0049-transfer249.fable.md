# LLP 0049.017.014, Machine control across Laser languages — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer249.txt, SHA-256 8fa9b438cae02839e71bee5cfeb2b96b658f7689b3d661c833efa372b956e883

**Not ratified.** This is a packet-only read. The whole-schedule primary result and the panel section are truncated, so I can't assess them.

**Blockers**
1. **Inclusion is safety-only.** `executions ⊆ permitted` holds vacuously for a trap, divergence or host kill (Ultra's broken pipe). Totality and progress are stated only in prose; make them obligations with a rank, or declare the host exit as an outcome.
2. **Cost is per-dimension.** O5's counterexample (five against a joint budget of four) defeats separate maxima, and K's relation lists "cost" without a joint potential. `N + mw` is void until `m` is bounded and zero-length returns are rejected.
3. **"No new trusted rule" is ungated.** Library proofs can carry axioms or a trusted bridge, as O5's does. Hash the trusted base, including the decoder and instruction semantics, and audit axioms.
4. **Computed targets and frame.** Computed targets need a proved finite set or a refusal. Frame `F` forbids writes but not reads.

**Rust**
- **No matched win shown.** Matched Rust costs about the same as K. The expert leads by 14% at 4,096 and 36% at a million, and K regressed 4.5% against prior on pages.
- **Shipping-Rust wins are baseline selection.** O4's one of 19 is unadjusted. Add a Rust-plus-verifier arm and a preregistered primary endpoint.
- **Where K could win.** Only where proof licenses what safe Rust cannot express: wide loads past the logical end within the permitted extent, overlapping tails, delayed stores under a frame, private register conventions, and deleted bounds and panic edges, chosen jointly.

**Allocation**
60/25/15 is inverted. Three frozen challenges, 200 edits per class and 21×2 pairs cannot fit in 15%. Same-author edits are not independent, so cluster by author. Gate the 60% behind the transfer test.

**Recommendation**
Supply a library first, adopt shared semantics only where the library forces it, and don't move now. The nonblind VM comparison is development evidence only.

**Decisive failure:** a fresh author's suspended-cursor scanner or third packet schedule needs a K compiler or checker edit.

**Reversal:**
- If O3-style libraries do the same with a frozen checker and bind final linked words, move K's decoder and obligations to O.
- If neither expresses joint cost without frontend internals, shared semantics is warranted.

**Tests:** each must be rejected or handled as a declared outcome.
- A `total` provider that never returns.
- A zero-length retry loop.
- A stale second call.
- A planted axiom.
- SIGPIPE mid-write.
- Swapped registers at a cut.
