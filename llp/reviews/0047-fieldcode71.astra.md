# LLP 0047, Compiler alternatives — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fieldcode71.txt, SHA-256 e7e9f43577de1532772998a525f6710c322d4c739f58283dec37f641a6e9bb65

**1. High — The reachability witness admits impossible executions.**
`routeOK` checks graph edges, while `followRoute` supplies a separately constructed `Complete` trace. In swaps, change `0x34000243` to `0x35000243` (`cbnz w3, done`). Every nonempty input now exits before validation. The successor sets remain identical, and the existing Lean witness can still succeed. This is a false positive for executable reachability. The conditional `extentBound` remains valid. Require one witness whose branch outcomes, scan iterations and reload agree on the same input and register state. Add this polarity mutation as a negative test.

**2. Medium — `guard` overstates operand stability after `SUBS`.**
`State::meet` correctly unions overwritten registers. However, `guard` checks only the destination of every flag-setting subtraction, regardless of which flag is consumed. For `subs x11,x5,#1`, followed by a diamond that overwrites `x5` on one arm and rejoins at `b.hs`, the report still advertises unchanged guard operands. Result stability suffices for the zero test. The carry comparison concerns the original source. Make guard recovery condition-specific, require preserved source identity for carry-based source refinements, and test both diamond outcomes and back edges. The packet demonstrates misleading evidence here, without establishing an incorrect range inference.

**3. Medium — Loan attachment and replay lack an explicit coverage invariant.**
`ranges::analyze` assigns `site.loan` before the subsequent coverage calculation. `replay` checks the loan only inside the span-validation branch. `check_loan` also never compares the executing PC with `loan.access`. Attach loans after confirming coverage, reject any loan lacking a span during replay, and verify the consumer PC. Test transplanting the +52 swaps loan onto +60, which shares its lane and address calculation. The packet does not establish that ordinary discovery produces an uncovered loan.

**Rust comparison.** The 521 expectations establish no performance result. Moreover, `compare(...).is_ok()` accepts `Ok(false)`. Assert the returned Boolean. Compare both schedules against equivalently optimized and shipping Rust using paired timings, uncertainty, memory costs and separate verification overhead. K could gain by overlapping independent counter arithmetic with comparison latency and software-pipelining immutable paired reloads, preserving rejection-before-write, ownership, alignment and every existing guard. Measure both isolated and integrated costs.

Inspection only. No execution or ratification.
