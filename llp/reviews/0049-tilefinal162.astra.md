# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tilefinal162.txt, SHA-256 dc923fbc304b77c653f0bf2fdeff8dfebcb03c16a27574c5d5dcaba48b12a17f

**Verdict — sound within the stated model. Continue the frozen-compiler trial. Keep adoption open.** Static review only.

- `Nested.lean`’s `Scope.inside?` preserves captured stops and enclosing suffixes. `Scope.arm?` retains branch fallthrough. `ClearSource.lean`’s `start`, `enter`, `finish` and `portable` establish actual reachability. The naming API alone cannot certify which arm executed when continuations coincide.
- `ArmEdit.lean`’s `Runs.store`, `replay_append`, `Slot` and `finalMemory` correctly separate ordered edits, subsequent reads and ABI writeback. `ClearMachine.lean`’s `Placed` and `advance` permit wrapping only after the final dereference. Four-byte data alignment assumes ordinary memory supporting unaligned SIMD accesses. Writable ownership remains external.
- Rejected lengths permit output aliasing history because `Placed.storage` is conditional. Document that rejection guarantees zero history instructions, or require disjointness for rejected live slices too.
- `Checks.lean` covers boundary addresses, register high halves and store forwarding. Verify `overwrite_and_break_match_pilot` has `#[test]` in the actual file. Reject unexpected axioms explicitly instead of checking only the diagnostic heading. Update the stale 20-word observation to 19.

**Performance.** `clear.lsrm` correctly reuses mask zero and falls through on success. `rust/local.rs::local_clear` essentially ties it. Both `history.rs` controls reach `bzero`, winning by 38–44% at maximum capacity. Benchmark larger proven unrolls, offset buffers and cold histories. `compare.c::measure` retains Willow push/peek throughout. Add whole-Rust integration, independent runs, confidence intervals and memory costs before adoption.
