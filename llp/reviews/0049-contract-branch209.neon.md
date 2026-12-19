# LLP 0049.017.011, transferring loop proofs, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions to the loop transfer and its controls.
**Input:** Laser-Ibex3.M7rKdG/panel/branch209.txt, SHA-256 b295da1b7d066918c8cc5eb00b862bef50521c7859408f2733f5192ba2f425fe

**Soundness**
The transfer mechanism is sound. `Fragment.mapSteps` validly lifts `Edit.Runs` across `endAt` because `publishPC` holds `.output64`, which satisfies `stopped` (neither `Path.change` nor `next` steps). `MoveCut.transfer` uses `Route.ret` and `onlyReturn` to force termination at `q`, and `redirect` separately demands `Exit.checked r [q] (.cut q)` and a flag-insensitive postcondition (`Route.Bank`), preventing premature-return smuggling (confirmed by `Branches.premature`). Widening `MatchOps.quiet` to a denylist is safe because `commute` is kernel-checked against every `Action`. All logged theorems use only standard axioms.

**Implementation & Author Obstacles**
- **Boundary restriction:** `transfer` requires `stopped k op`. This works for `.output64`, but a new author cutting at an ordinary stepping instruction cannot use it.
- **Fragile equivalence:** `Route.visit` handles pure control-flow reordering only; moving a single data op across branches (as in `batch`) or having any other `ret` in `r` (`uniqueReturn`) breaks transfer.
- **Hardcoded exit & budget:** `Redirect.lean` hardcodes `.output64 6 5 (.plus 0)` and needs `8M` heartbeats / `16384` recDepth for `decide +kernel`.
- **Minor:** `reordered.lsrm` in this packet still contains `align 32`, though the note states it was removed for the replay in progress.

**Scope**
Scope is accurate: no compiler change, no runtime selection, no unqualified performance claim, `batch` stays explicit, and `OtherLoop` remains a fixture. Validation and revised cold timings remain pending.

**Challenging Rust Comparisons & How K Could Beat Rust**
Trail has no shipping Rust, and prior Trail measurements still lose on short inputs and cancelling pairs; Ibex3's two-step Rust numbers do not apply here. Meanwhile, Rust's `libpaired.a` gets `-O3 -Clto=fat -Ctarget-cpu=native` inlining, whereas K pays for call-boundary marshaling and emits dead `str [x9],#0` stores on cancelling pairs solely to match the scalar edit log.

To beat Rust with the same guarantees:
1. **Elide cancelled writes:** prove final-memory/loan equivalence instead of exact trace equality, removing dead cancelling stores.
2. **Short-input fast path:** bypass 4-word window/reload setup when `limit < 4`.
3. **Cross-procedure fusion:** verify a fused `feed`+`fare` schedule to match LTO inlining.
