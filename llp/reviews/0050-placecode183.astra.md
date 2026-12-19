# LLP 0050.001.008, One contract through linking — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/placecode183.txt, SHA-256 919b6f9d0e862ae928a0610a0fd0b93eb70a1951e410f0af23124b8d10f9cd9c

**P1 — The supplied harness and ABI gate disagree.** `placements.py::images` removes `@export_abi` before writing every specification, while `flow::State::initial` requires `f.export_abi`. Unless another stage restores that attribute, inspection fails before placement validation. Run the exact generated specification through the production CLI and assert the elaborated ABI flag. Preserve the annotation for inspection and strip it only for quotation if necessary.

**P1 — Historical word equality is untested.** `fields.py::prove` compares installed words against freshly generated words. `wrong_stride` compares current variants against each other. A common instruction change across all layouts can pass both checks. Freeze the previous dense and tagged word arrays independently for all four bodies. Mutate one common instruction and require rejection before execution. Until then, zero additional instructions from constant resolution remains unsupported.

**P2 — Rust field assertions allow coercion.** `placements.py::assertions` checks `|row| &row.field` against a reference return type. A transparent newtype implementing `Deref<Target=u32>` can satisfy this check while preserving size and offset. Require an exact by-value scalar assignment and test a Rust-only transparent wrapper. This matters particularly for protected fields.

**P2 — The public parser accepts unchecked IR.** `Plan::parse_in` and `Placement::bind` never reject `m.has_errors()`. Pointer identity in `obligations` establishes module identity only. Test an elaborated record with contradictory layout assertions and retained diagnostics. Reject erroneous modules before binding.

**Evidence and performance.** The displayed dense branch reaches `0x100040820`, the tagged body, consistent with the deliberate bypass fixture. Keep its evidence separate from positive replay results.

The inlined two-record Rust arm is important. Also benchmark a Rust implementation using the same precomputed `min(cap,len)` loop bound. For K, try replacing `cmp/ccmp` validation with unsigned `width-1 < remaining`, preserving the original width and rejecting zero before stores. Replay the proof and measure both link arrangements, consumption, process-level uncertainty and memory. Five processes per image provide preliminary evidence. Keep Rust pending demonstrated parity.
