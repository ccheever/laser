# LLP 0049.017.012.000, Independently checked labels — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockrev233.txt, SHA-256 5964cbee36f790aa1cc2733e7a6b30cdde8637b0c31f8c36368d3249fa8de3fb

**Verdict — Continue bounded research with two fixes. No ratification.** Static review of the supplied packet only.

**Must-fix diagnostics.** `Diagnose.detail` now returns errors directly, but `passes` accepts an entire failed transfer when its *first* failure matches the selected class. It does not preserve the other obligations.

Reproduce with an eventless source incrementing a carry once per iteration. Guard a two-step machine loop with `remaining ≥ 2`, advance the index by two, decrement remaining by two, but increment the carry only once. After one speculative source step, the index mismatches. After two, only the carry mismatches. The diagnostic can report `index` because that relaxation is tried first. Relax each predicate independently while retaining every other check. Add this regression.

**Must-fix measurement validation.** `run` checks only the aggregate sum of both results. Swapping writer and reader results passes unchanged. Validate each chunk’s ordered result pair outside timing, alongside edited cells.

**Verifier.** I found no demonstrated soundness regression. The decreasing rank, destination-sensitive joins, fresh header environments and incoming fact checks look consistent. New tests address singleton intervals, disconnected cycles, flags, stores and global budgets. Add both legacy replay modes, linked-word substitutions and actual caller restoration tests. `composed` remains conditional on abstract wiring.

**Performance.** Match CPU features, aliasing guarantees and optimization settings. Report paired uncertainty, memory and proof costs. No shipping analogue exists here. Keep fusion separate because it changes events. Try a guarded two-iteration writer and a decrement-and-branch scalar tail while preserving ordered accesses. Keep production Rust.
