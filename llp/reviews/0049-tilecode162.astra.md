# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tilecode162.txt, SHA-256 a5e5423eddb1638a6e9df369831ba3b408f65d114af01862190c32e7f17f820d

**Verdict: sound within the stated sequential model.** No blocking defect found by inspection. I did not execute the proofs or tests.

- `Nested.lean` — `Scope.inside?` preserves the captured stop and enclosing suffix. `Scope.arm?` preserves branch successors. Both construct candidates only. `ClearSource.lean`’s `start`, `enter`, `oneTile` and `portable` establish actual reachability through `walk` and `transfer`.
- `ArmEdit.lean` — `Runs.store` correctly replays ordered writes before subsequent loads. `ArmBlock.lean`’s `next` rejects paired stores in read-only execution. `Agrees` separates the ABI result from edit memory. Consumers need an explicit final-memory theorem incorporating the result-slot write.
- `ClearMachine.lean` — `Placed` establishes alignment, disjointness and non-wrapping accessed extents. `advance` safely permits wrap only after the final tile. `State.low` handles arbitrary scalar high halves. Writable mappings, exclusive ownership and hardware support for four-byte-aligned vector stores remain caller assumptions.

**Test gaps.** Add named-continuation cases for zero iterations, natural exhaustion, nested return and incorrect captured stops. `Checks.lean` should reject overlapping layouts and overflowing extents. In `paired_willow_clear_matches_nested_history_edits`, enforce an axiom allowlist and make skipped setup visible.

**Performance.** `clear.lsrm` redundantly zeros `w3` after the loop. Remove that instruction and move rejection after `ret` to eliminate the successful-path jump. Benchmark against `local.rs::local_clear`, optimized `natural_clear` and `tuned_clear`, including integrated Willow, varied alignment, paired uncertainty and memory costs. Matching store schedules establish no parity.
