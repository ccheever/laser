# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkproof60.txt, SHA-256 0af0cf3aced0953908b737837a85637a62be16ed1fd959d1c47bc06e3ef9c1f1

**Findings**

- **High — Graph fallback remains untested.** `walk_checks.rs` tests `words` overflow independently, while `walk.rs` unwraps graph preparation for every application. Nothing exercises the integrated `prepare → None → original_liveness` path. Introduce a test-only representability ceiling, force both row and edge overflow, and compare both result columns and the PC map against shipping Rust.
- **Medium — Proof regression coverage is missing.** The supplied `walk.py` never invokes `Walk.lean` or checks its axioms. Add kernel checking to the experiment’s required checks. The abstract argument itself appears sound. Coverage makes equal counts imply equality despite duplicate visits, and the bound includes the final unchanged sweep. The theorem uses one fixed repeated schedule.
- **Medium — Layout controls are insufficient.** `inspect` requires only that the aggregate K address list differs across links. Individual candidates can retain identical placement, and Rust placement is unconstrained. Record and verify displacement for each primary comparison.

**Performance challenge**

The strongest missing Rust control combines compact offsets, trusted construction, carried fallthrough, and first-use accumulation during preparation. `prepared` omits carry, while `tuned` uses wider native indices. Benchmark that combination alongside unchanged shipping Rust through emission.

K’s exact solver still has 94 conditional branches versus checked flat Rust’s 42. Prioritize compiler-proved four-word row bounds, carrying incoming vectors through fallthrough runs, and traversing handler pairs once per row. Preserve pre-mutation validation, exclusive borrowing, portable equivalence, and arbitrary-word XOR semantics.

The supplied measurements establish memory savings on selected comparisons. Timing parity remains unestablished.
