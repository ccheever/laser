# LLP 0049.017.010.003, Moving machine control flow — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/movebind178.txt, SHA-256 cfa498a4c84af58f24e5f665599e3daa4bf216ef29001e50c4d0328f69aa90b2

No material residual issues found.

- **Shared binding:** Both the Lean test (`paired_willow_route_preserves_clear_and_rejects_inclusive_limit`) and the Python runner (`checked_inputs`) match `tile`/`base` and `route`/`moved` against the same `route/inputs.txt` (both `def words` lists, `primary`/`params`/`program`, and frame `gpr`/`simd`/`nzcv`).
- **Linked verification:** `exercise()` re-queries the linked `measure` binary with `--require-linked-entries` and asserts exact equality with the checked `--proof-input --with-source` outputs for both symbols.
- **Proof & test hygiene:** `alternative()` enforces identical non-word/non-label fields, `rescheduled` uses only standard axioms, `LASER_LEAN_CHECK` prevents silent skips, the execution marker is present, and `wrong` is never executed.
