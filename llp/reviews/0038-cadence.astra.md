# LLP 0038, Scheduling the itemizer — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed scheduling repair, sources, tests and first paired run. The research records the follow-up.
**Input:** Laser-Schedule.WYPzFc/panel/cadence.txt, SHA-256 cdd5fdd9a7ef28fa184763718b4717c1706c01d19f1a572c57e0ccaeb6e565d9

**Keep the experiment. Revise the LLP before adoption.** The repair eliminates 20,404 mistimed requests across 49,632 calls, with matching observed polls, balances and faults. That justifies continuing experimental ports. Keep shipping Rust.

**Ergonomics and correctness.** Numeric cursors, bounded scratch and native loans ending before suspension are sound design choices. The main maintenance risk is the protocol spread across K and Rust. `charge` means either an unpaid amount or an amount whose first step Rust already paid. Document that invariant per transition. Prefer named event payloads over positional `a, b, c` and centralize packed-field definitions. The repeated arithmetic guards suggest opportunities for better range inference, although this experiment alone does not justify a language change.

**Scheduling and ownership.** Matching logical checkpoints is convincing evidence for the tested inputs. Speculative packing still moves computation across service boundaries. The checker’s 913/913 result cannot establish fault ordering, host input stability or cancellation safety. Measure maximum work and tail latency per poll, including dense boundaries and coincident edges.

**Performance.** Seven integrated jobs decisively beat shipping Rust, but label loses 8–10%. Short public loses 65–68% against shipping, 22–24% against inline and 7–12% against prior. Brackets also regresses against shipping. Every integrated comparison against inline remains open. The scheduled future costs 1,440 bytes versus 1,288 inline and 1,240 shipping.

Strengthen inline with the same monotonic edge cursor, uniform-style specialization and reusable font state. Its binary searches and fresh jobs currently confound attribution. Profile a synchronous K specialization that eliminates scheduling bookkeeping, a small-input path that avoids full-window initialization, and compiler-proven removal of redundant checks. Preserve validation and ownership guarantees.

**Decisive missing tests.** Differential-test the complete real callback path across all 256 starting balances, including malformed later replies, descriptor exhaustion, oversized graphemes and cancellation at every suspension. Compare fault identity, observable callback sequence, release accounting and final credit. Record code size, stack use and paired integrated timings against the strengthened Rust control. Require measured parity on every primary workload before adoption.
