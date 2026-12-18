# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tilefinal162.txt, SHA-256 dc923fbc304b77c653f0bf2fdeff8dfebcb03c16a27574c5d5dcaba48b12a17f

### Soundness & ABI
- **Continuations & store model**: Sound. `Nested.lean` (`Scope.inside?`, `Scope.arm?`) only proposes continuations; `Names.walk` and `transfer` enforce reachability from entry via `tick`. `ArmEdit.lean` (`Edit.Runs`, `Edit.connect`) cleanly isolates `pairStore` from read-only `ArmBlock.next`, replays ordered u32 writes into `Env.read`, and preserves `Frame.kept`.
- **19-word schedule & ABI**: Reusing `result=w3` (zero after `and`/`cbnz`) for `dup v0.4s,result` and falling through to `Ldone` removes the extra `mov` and jump cleanly. `Edit.Slot`, `Willow.Placed`, and `Willow.advance` properly handle 4-byte alignment, disjointness from code/slot, and final-iteration pointer wrap (`2^64-128` in `Checks.lean`).

### Tests, Assumptions & Gaps
- **Coverage**: `overwrite_and_break_match_pilot` exercises nested exits, mutated bounds, and traps; `paired_willow_clear_matches_nested_history_edits` verifies `Bridge` rejection and mutation sensitivity; `Checks.lean` validates `STP`→`LDUR` replay.
- **Gaps**:
  1. `ArmBlock.exec` (`.store`) omits alignment/bounds checks, relying externally on `Edit.Slot`.
  2. `compare.c` only benchmarks 64-byte-aligned `data`, though `Placed` admits 4-byte alignment.
  3. The sequential normal-memory u32 model excludes concurrency and hardware alignment faults.

### Rust Comparison & Speedup
- At `n=65536` (256 KiB), `natural_clear`/`tuned_clear` (lowering to Darwin `bzero`) beat `tile_clear` by ~38–44% because `bzero` avoids Read-For-Ownership via `dc zva`. `tile_clear` only wins at small `n` (`n=32`, -30%) by avoiding call overhead, and ties `local_clear`.
- **Faster with guarantees**: Model `stnp q0,q0` (non-temporal paired store) or a large-`n` `dc zva` path (with cache-line alignment preconditions) in `ArmBlock`/`ArmEdit` using the same `Edit.pair`/cell-trace proof structure.
