# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweepcode63.txt, SHA-256 8ec24ba0486e9b3a7f2d6655cb7777f7eed968462b458dffc79d6cc62d46e160

**P1 — `try_rows` writes state on failure.** With eight state words and an invalid interval, `sweep` returns the initial state, then the wrapper stores all eight words before returning zero. Equality tests conceal these writes. Move interval validation before the call and state stores. Add a write-sensitive failure-path test.

**P1 — The tests never execute the emitted ABI bridge.** `generate` checks C source substrings. The separate Clang probe establishes the four-vector convention for one declaration, leaving the generated symbol binding, smaller aggregates, argument placement and return consumption untested. Compile and link the actual generated C on Darwin Arm64. Exercise all four aggregate sizes with distinct lane values, an empty interval, word-aligned interior ranges and overlapping immutable inputs. Compare complete linked instruction sequences against independently assembled references at two placements. Instrument a separate build to establish leaf entry.

**P2 — The proposed performance comparison lacks a shipping Rust baseline.** Safe optimized Rust, compiler vectors and a native reference cannot establish the cost of replacing the shipping implementation. Measure shipping Rust separately, alongside equivalently optimized Rust with identical run boundaries, validation, state consumption and pass counts. Include paired whole-graph timings, uncertainty and memory costs.

To challenge optimized Rust, try loading the old `after` pair into independent scratch registers before the carry-dependent logic, moving the decrement earlier, and comparing pre-indexed against separate cursor updates. Preserve the existing symbolic comparison and exact write coverage for every schedule. Measure whether reduced dependency latency outweighs extra register pressure and bridge overhead across actual run lengths.
