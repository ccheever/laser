# LLP 0049.019.007, Linked callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrycode173.txt, SHA-256 36e87befd92123e8f9194df5b197d3e40bf1085bb88d90c8e76b2081c192ee22

**Two proof and test gaps**

- `Mismatch.witnessed` extracts genuine executions of both leaves and passes the same producer return registers into `resume`. However, `badRank` independently supplies the expected post-fit memory. Prove that memory equals the actual replayed writes and publication, then construct a `Run` ending with rank 48 against specification 0. This would establish the complete linked counterexample, including data authority and stack separation.
- The error-path x17 mutation changes both the instruction and declared clobber set. Add a matching source/assembly mutation that leaves x17 undeclared and require static frame rejection. The existing test establishes refusal when preservation is withdrawn, but cannot independently catch a missed write in the inspector.

**Correctness**

The revised scalar schedule looks correct. The first prefix consumes x1 before reuse, x4 retains the exact second endpoint, and vector d16/d17 are distinct from GPR x16/x17. Both frames preserve 16-byte SP alignment. `wordX` supports arbitrary upper halves. `kept.bank_eq` reconnects the positive proof to the same execution witness, and `through` supplies the memory authority omitted intentionally from `Supplies`.

The probe provides a sound one-way refutation. An unsolved Lean goal alone establishes no failure.

**Measurement**

The paired harness uses equivalent inputs and consumes both outputs. Separate copies of the new producer still confound caller cost with code placement. Record linked addresses and inspect optimized Rust disassembly for actual inlining, particularly Gale. The fixed, repeatedly warmed corpus measures steady-state calls with `used = 0`. Report paired uncertainty and placement sensitivity separately.

Linked replay and timings remain unverified here. No production recommendation.
