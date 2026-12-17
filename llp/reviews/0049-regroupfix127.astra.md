# LLP 0049.012.006, Equivalent reductions — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/regroupfix127.txt, SHA-256 8c3c092d8fe5fa722f316030013636754bdda87dddece7d7b3d361ebae68ab45

**One remaining coverage issue.** `reductions.rs::identical` compares reachable helper sets, ignoring call sites. If both sides contain adjacent and crossed reductions but swap which helper each branch calls, the sets remain identical. No reduction theorem is emitted, potentially reproducing the original caller replay failure. Add a swapped-call-site regression and distinguish unchanged uses from unchanged inventories.

**Previous findings.** The retry parser now requires complete, ordered reports. Strengthening preserves standard simplifications, unchanged helper inventories avoid unnecessary proofs, and receipts expose operators and the proof cap. The supplied generator invariants resolve the unfolding and fuel concerns. Retry remains deliberately narrow. I see no remaining proof-soundness blocker in the packet.

**Rust comparison.** Passing probes establish proof feasibility, not performance parity. Benchmark both integrated scans against independently tuned SIMD Rust and shipping Rust, including short inputs, tails, paired uncertainty and memory costs. K could win through multiple independent vector accumulators, delayed horizontal reduction and proved bounds-check elimination, preserving ownership, observable exits and fuel.

Keep Rust in production. No ratification.
