# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exactcode74.txt, SHA-256 64c215640349d0151127b69a0409e45fbda55fc566b78817606e962082d42234

**Hold landing for one decoder defect.**

1. **High — Lean undercounts 64-bit register pairs.** In `transfer`, `0xa8000000` selects an X-register pair, but bit 30 is zero, so `bytes` becomes 4. For `ldp x2,x3,[x0],#16`, Lean models an eight-byte access and eight-byte advance. Both should be sixteen. Rust’s correct proposal should fail replay, but an understated witness can pass the independent checker. Decode pair widths explicitly by opcode family. Add positive and deliberately understated witnesses for W, X and Q pairs, covering offset, pre-index, post-index and negative displacements.

2. **Medium — Entry checks remain trusted Rust output.** Lean verifies the proposed budgets and exit tests, while `propose` independently emits their executable C expressions. Replay cannot detect an omitted budget, incorrect divisor or extra early exemption in that rendering. Make this trust boundary explicit. Generate both representations from one immutable certificate and add differential tests against an independent evaluator, including maximum counts, zero lengths and one-byte-short views.

3. **Decoder scope —** `freeReg` permits scalar load destinations outside x0–x15. The trusted parser may exclude these, but `admitted` alone consequently does not establish preservation of the private bridge registers. Restrict scalar load destinations explicitly if that guarantee is intended to be independent.

I found no further concrete defect in counter retirement, flag-consumer entry restrictions, invalid-exit prefixes, release closure or the generated 128-bit arithmetic. Add rejection tests for resurrection, skipped normalization, stale flags and release followed by reuse. Verify failed replay prevents exact execution and default CLI behavior remains unchanged.

**Rust comparison.** The five passing schedules establish sample agreement only. A promising K experiment is independent vector OR accumulators with periodic dirty checks, retaining verified group and tail bounds. Compare against equivalently scheduled optimized Rust and shipping Rust across clean, early-dirty, late-dirty and short inputs. Measure kernel execution separately from compilation, proof replay and fixture processing. Current exact-trial timing includes trace consumption and full comparison, so it cannot establish parity.
