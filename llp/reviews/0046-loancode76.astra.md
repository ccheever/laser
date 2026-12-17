# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/loancode76.txt, SHA-256 073c91be6e9d8ab3bf7dbd75218e1301cd7d6650e1668f611280f8d7f0f583bf

**Verdict — conditional approval for the experiment.** I found no direct forged-fact bypass under the stated premises. Two trust boundaries deserve explicit treatment.

- **Immutability must hold across aliases.** `loanOK` checks two read-only register entries. It does not exclude a third writable register denoting the same allocation. A store through that alias after validation would leave `.complete` intact and justify a stale bound. Separate argument allocations alone do not exclude this case. Ensure the trusted binding checker enforces allocation-wide immutability independently of the proposer.
- **Bind numeric proposals to the adapter.** Lean permits loan strides from 4 through 128 independently of clock stride. This is sound given exact extent equality, but `propose` emits `c{clock}*{stride}` without explicit widening. Verify the counter’s C type and widen before multiplication. The guard must correspond to the exact accepted loan and table descriptors, including alignment bits.

**Control and bounds.** The unsigned lower-edge polarity, EQ/NE exhaustion, opposite-edge zero grant and rejection of coincident successors look correct. Pending evidence dies on either relevant write or debit. `.tested` requires immediate consumption, so intervening flag changes cannot supply completion. Signed pair displacement and second-lane adjustment look correct. `blockFits` handles the final complete group exactly, including equality at the exclusive endpoint. Its smaller-scale allowance proves spatial containment only. A shift of two instead of three could select the wrong handler row while satisfying the certificate.

`group_bits` is a linear heuristic across control flow. It can impose unnecessary divisibility guards or miss a required group. Lean should reject insufficient evidence, but unnecessary guards can distort workload acceptance.

**Faster K route.** Benchmark fused per-edge validation and accumulation into private SIMD temporaries, committing only on success. Preserve the original return values on failure and the no-clear behavior for selectors above 255. Compare against equally fused safe Rust using fixed four-word rows and the same failure semantics. Also measure reusable validated views separately, charging construction and representation conversion. The existing timings establish neither authored-word performance nor integrated parity.
