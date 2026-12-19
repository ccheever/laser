# LLP 0049.017.011, transferring loop proofs, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after revisions to the loop transfer and its controls. Cold measurements pending.
**Input:** Laser-Ibex3.M7rKdG/panel/recheck210.txt, SHA-256 5fe266c0ba6e8e1d2ac5abdd3f92a6feae2f5a5a406b88d7b58ccabbcd8f167e

**Grade: Strong revision (Pass for narrow proof-reuse scope; cold timing pending).**

**Soundness**
The revised transfer mechanism is sound within the supplied model. `Fragment.mapSteps` and `MoveCut.transfer` validly lift `Edit.Runs` across `endAt` because `.output64` satisfies `stopped`. `uniqueReturn` and `onlyReturn` force termination at `q`, while `redirect` enforces `Exit.checked` and flag-insensitive postconditions (`Route.Bank`). Widening `MatchOps.quiet` remains kernel-verified via `commute`. The new controls close prior gaps: `Branches.noPublish` proves a masked NOP passes `route` and `Exit.checked` yet fails `fits` and `Wide.End`; `OtherLoop.refusals` catches reversed `cbnz`, omitted edits, and stale flags after `add`; `RouteTests` covers `sub` flag-carrying. All audited theorems use only standard axioms.

**Implementation, Scope & Author Obstacles**
Replacing the full `process` export with `incoming` and `completed` cleans up the interface. Scope is accurate: no compiler changes, no runtime selection, `batch` stays explicit, and `OtherLoop` remains a fixture. The proposed disposition is sound.
- **Blocker:** The cold cost comparison is still pending, so build-time savings from proof transfer remain unquantified.
- **Author obstacles:** Cuts must satisfy `stopped` (excluding ordinary stepping instructions); `Redirect.lean` hardcodes `.output64 6 5 (.plus 0)` and requires `8M–12M` heartbeats / `16384` recDepth; `Route.visit` rejects data-op motion across branches with opaque `false` results and no mismatch diagnostics.

**Challenging Rust Comparisons & How K Could Beat Rust**
Trail has no shipping Rust baseline. The optimized Rust (`tuned_settle` / `gale.rs`) compiles with `-O3 -Clto=fat -Ctarget-cpu=native`, inlines `feed`+`fare`, uses NEON loads/stores, and promises final cells only—avoiding K's dead `str [x9],#0` stores on cancelling pairs. Consequently, K loses on short paired inputs (`17`, ~1.04–1.10×) and `4096 mixed` (~1.06×).

To beat Rust with equivalent safety/loan guarantees:
1. **Final-memory equivalence:** Prove loan-confined final-memory equality instead of exact trace equality to elide dead cancelling stores.
2. **Short-input fast path:** Branch directly to scalar when `limit < 4`, skipping window/cache setup.
3. **Verified fusion:** Prove a fused `feed`+`fare` schedule to eliminate call-boundary marshaling and match Rust LTO.

*Draft review only. No ratification.*
