# LLP 0049.017.014, Machine control across Laser languages — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchange269.txt, SHA-256 a8486c9faca9c53238cad99dbeff7189f4f0ebc9020fc261ee4b7b8ecff76f90

**Potential blocker — clean replay.** `run.py` writes `Isa.lean` and immediately calls `compile_lean("Exchange")`. Lean imports require compiled dependencies. Unless that helper recursively builds the freshly extracted ISA, replay will fail or potentially resolve an existing `Isa.olean`. Explicitly compile the pinned source first and test with an empty build directory.

**Semantics and scope.** The restricted claim looks sound on inspection. Both interpreters establish the same projected register state and successor. The second block consumes the updated state, and Ultra starts with unset flags. Arbitrary heaps remain unchanged. K additionally preserves its vector bank and log.

Two qualifications matter.

- `Together` establishes bounded continuation equivalence and existential reachability. It does not establish exact instruction counts or a unique execution trace.
- `installed` and `revised` establish separate continuation facts against their respective images. They do not prove whole-image equivalence after subsequent reentry.

**Missing controls.** The stale-CMP mutation usefully catches shared interpreter agreement on an incorrect successor. Add an analogous second-cut mutation replacing HI with HS. With initial `(r12,r13) = (0,2)`, require `r2 = 255` to reach PC 2 and `256` to reach PC 80. These cases also distinguish stale counter reuse. Test 32-bit counter and shifted-key wraparound, nonzero upper halves, and 64-bit pointer underflow.

Generalize the swap proofs into an instruction commutation lemma with explicit register, flag, memory and control dependencies. Preserve the concrete linked-image checks.

**Rust comparison.** This packet supplies no performance evidence. Compare equivalent optimized Rust and shipping Rust separately, matching arithmetic, ownership, validation and observable effects. Measure paired section and integrated timings, uncertainty and memory costs. K could exploit proven independence to schedule pointer updates around the counter dependency or maintain an induction variable for the shifted key. Verify wraparound and live-out registers before benchmarking.

Read-only packet review. No execution or ratification.
