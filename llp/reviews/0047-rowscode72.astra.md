# LLP 0047, Compiler alternatives — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscode72.txt, SHA-256 9e97222ac22357fb5a2de67c2c832a39b6b4aa9351697443ddd244438a3cc09f

1. **High — The memory frame may exclude real solver executions.** `Input.edits` supplies only `Updates q.target`, while `neutral` admits stores through every `p.edits` base. The solver writes both `incoming` and `after`. If `Updates` frames every other view, changing an `after` byte before a subsequent reload makes the premise unsatisfiable despite disjoint, correctly sized edits. Generalize the frame to the declared edit set or explicitly project unrelated storage out of memory. Test a two-row execution that changes both arrays before the second reload.

2. **High — Full coverage silently weakens during inference.** `propose` infers `full` solely from the comparison immediately following validation. Delete `cmp w7,w4; b.ne bad` from `buckets`. The resulting plan can select `full=false`, and replay accepts `[0,2]` with extent four. The projected bound remains valid, but the stronger partition requirement disappears without a diagnostic. Make coverage strength explicit in the CLI request and reject missing closure when full coverage is requested. Test deletion and insertion of a neutral instruction before the comparison separately.

3. **Medium — Replay requires registers the projection permits killing.** Insert `mov x8,#0` immediately before `add x7,x7,#2` in `buckets`. Lean permits this commit-phase write because only the row position remains live beyond the pins. `Visits::observe` rejects it for a nonempty interval because it still compares `first` against the completed cursor. Check completion using the recorded cursor and endpoint, or extend Lean’s commit liveness consistently. Add a differential test for both forward and reverse traversal.

**Performance challenge.** The reported Lean costs establish no executable advantage. Compare shipping Rust and equally specialized optimized Rust with identical validation, ownership and failure behavior. K could compete through register-resident endpoints, fused traversal and reduced intermediate memory traffic. Measure paired end-to-end timings, uncertainty and peak memory, including malformed inputs and public-entry costs. Keep proof elaboration outside ordinary builds.

Packet-only review. Mutants are proposed tests, not executed results.
