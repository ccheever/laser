# LLP 0049.017.014, Machine control across Laser languages — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchange249.txt, SHA-256 87c0d2c3a67a78336813a13b4481389be92a8cee5191f0c1c27c4edf1539d5ec

**Publication blocker — incorrect register semantics.** `Return.step` propagates provenance into register 31 on `MOV XZR, X0`. `reads` subsequently accepts a demand consuming XZR, which always reads zero. Add a negative fixture with `[0xaa0003ff, 0x12007bf5]` after a register return. Discard writes to XZR and distinguish SP from XZR by instruction class. Replay all 24 sites. This defect does not establish that any recorded positive is wrong.

**Evidence correction.** `cases.json` lists five providers, excluding delegate. State that denominator explicitly. The packet supplies insufficient evidence to independently verify the claimed K wins against expert and tuned Rust on array16 and repeated escapes.

**Cost and progress.** The positive ticket establishes termination for deterministic supplied transitions. The prefix bound is meaningful for `issue`. However, a provider could compute the entire answer, declare zero reads and exit immediately. The generic contract would accept it. Derive charges from independently interpreted events, prove address permissions and connect consumed bytes to the logical cursor. Test underreported reads, repeated suffixes, zero-rate output and retries that change bookkeeping without advancing input.

**Allocation.** Retain 60/25/15 provisionally. Make the next milestone an independently authored packet provider and returning caller shared with O through ordinary library proofs. Require both continuations, frame preservation, actual operand meanings and observable effects. Test a correct comparison followed by an inverted branch and a failure path consuming stale output. Defer common IR pending successful transfer.

**Rust controls.** Scalar K loses decisively to shipping on plain4096. Matched scalar intervals establish neither parity nor superiority. Try bounded vector loads with fused delimiter and high-byte masks, strict-prefix reduction and scalar tails. Give optimized Rust identical scheduling, grants, ABI and inlining opportunities. Retain shipping separately. Measure fallback, stack and allocation costs.

Publish corrected fixtures as development evidence. Keep independent qualification separate. No production selection.
