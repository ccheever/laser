# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editfinal167.txt, SHA-256 68564fd4e1c9a469b935b16041cfbd05433f3e60d5a16bcbdbe54e4d6bbbbc34

**Verdict — no concrete correctness blocker remains in the supplied revisions.** Static review only. I did not run Lean or inspect generated binaries.

- `Wide.connect` now chains frame preservation across the edit, publication and return suffix. Both result halves survive, and `SlotFor 8` excludes overlapping writes, including unchanged values.
- `Matches` retains the ordered source and machine log, fuel stability and `Returns` against replayed memory.
- `Live.through` establishes monotonicity over actual modeled successors, including conditional edges and post-index writeback. Equal live endpoints justify preservation. Willow now derives vector retention independently of its iteration postcondition.
- `lowLane` correctly truncates to 32 bits. `WordChecks` distinguishes reordered loads despite identical final memory and exercises dirty upper halves, alignment, overlap and post-publication rejection.

**Proof limits.** Live preservation establishes neither dominance nor reachability. Four concrete fit cases leave arbitrary inputs unproved. The partial ISA model still requires independent validation against hardware, ABI assumptions and actual loan layouts. Selection remains unjustified.

**Performance challenge.** Compare against optimized Rust with equivalent NEON intrinsics, alias guarantees, overflow behavior and retry strategy, alongside shipping Rust. In K, schedule independent `TRN1` and `TBL` operations during horizontal reduction, delaying stores until validation. Benchmark the extra speculative work on rejection-heavy workloads and measure register pressure, integrated latency and memory costs before adoption.
