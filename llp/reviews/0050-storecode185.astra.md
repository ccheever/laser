# LLP 0050.001.008, One contract through linking — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/storecode185.txt, SHA-256 33dcd9a58e814f48e2dfeb389dc03d5eca10dc0a21bdb5ea6158003d87ed05f8

**Blockers for validation**

- `measure` runs the Rust oracle and every arm against the same mutable buffer. A missing store can inherit the correct value from its predecessor. The preflight compares only returned values. Reset each fixture independently and compare complete buffers before timing, including failure prefixes.
- `check` reuses `ret[1]` for the consumer invocation. Re-poison it so omitted publication cannot inherit the first result.
- `compare` reports intervals but implements no visible duplicate-control or 2% reporting decision. Five independent processes per link also limit bootstrap precision. Keep parity unresolved.

**Proof assessment**

The store split looks sound within the supplied model. `Away` alone permits the upper result word, but `SlotFor 8` excludes it at the relevant boundaries. `Returned` now connects publication and RET through an actual execution, with frame preservation establishing the original link. `schedules` discards the continuation word. Its protection is proved, but its identity and subsequent execution remain outside the demonstrated contract.

**Rust and performance**

Matching body alignment leaves dispatcher placement, loop alignment and branch history confounded. Report optimized equivalent Rust and shipping Rust separately, including integrated consumption and memory costs.

Try `subs left,left,#1; ccmp pc,len,#2,ne; b.lo more`, with completion versus exhaustion resolved on fallthrough. This removes a hot conditional branch while retaining validation and ordered stores.
