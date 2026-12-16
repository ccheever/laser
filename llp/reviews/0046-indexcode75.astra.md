# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indexcode75.txt, SHA-256 fd1783675a479028490f47b2f4e4a65bb3415073ecf8801182ae9e358f14e8fa

**Verdict — no demonstrated indexed-access blocker in the supplied schedules.** I would resolve one verification gap before treating the entry certificate as independent of the proposal.

**High priority — early-exit predicate agreement.** `checkExit` accepts either `b.ne` or `b.hs` for the same `ExitTest ⟨pc,a,b⟩`. Generated C chooses `!=` versus `>=` from the typed operation. Lean never checks that choice against the word. A proposed inequality exit paired with an encoded unsigned-higher-or-same branch can skip every entry check when `a < b` although execution continues. This requires disagreement between representations and does not demonstrate a failing supplied replay. Encode the predicate in `ExitTest`, check its exact opcode and render C from that predicate. Mutate only the branch condition to test rejection.

**Medium priority — unnecessary loss of bounds.** `Inputs::through` deletes every `Below` on a lower edge. Lean `support` likewise requires a fresh comparison there. Two consecutive successful checks of independent indexes consequently lose the first bound. Permit either preservation or fresh derivation, retaining operand-write invalidation. This enables more scheduling freedom.

The full-X budget arithmetic, immutable table checks, predecessor intersections, pair destination invalidation and block edit checks look consistent. `Checked` establishes derivations. Same-view/divisor pairing still depends on Rust and the trusted adapter. `blockFits` is separate from `Checked`.

**Discriminating tests**

- Exercise limits `2³²`, `2³²+1`, `2⁶⁴−2` and the sentinel, with equality on the final allowed round.
- Introduce an unchecked loop predecessor, overwrite the index through the second `ldp` destination, and overwrite a derived address before reuse.
- Swap equal-length views, attempt a read-only indexed store, and test the last complete block plus one byte beyond it.

**Faster K route.** Schedule the first fast-pointer load ahead of independent slow-pointer work to hide dependent-load latency. Preserve malformed-hop behavior and both stopping conditions. Compare against optimized Rust using the same ordering and equivalent stopping bound, plus shipping Rust. Measure paired kernel and integrated timings, uncertainty and memory costs separately from compilation, proof replay and fixture I/O. The reported case counts establish no performance advantage.
