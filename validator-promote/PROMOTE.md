# Private-home promotion: lane report

**Status:** Draft; supporting proofs only; requested unconditional headline open
**Author:** Codex, lane sc-promote
**Date:** 2026-10-28 UTC

[observed] The promotion-only image is fixed at **9,063 words**, SHA-256
`a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a`.
It retains the canonical pool (309 bytes plus three padding bytes), introduces
no identifier tables, and includes no forwarding, dead-code or layout pass.
Sources: [DESIGN.md](DESIGN.md), `raw/promote/promotion-only-image.json`,
`raw/promote/SHA256SUMS`.

[observed] M0 passed: promotion alone reduced unofficial Studio B medians by
**11.79% / 10.87%** against inline. Promotion plus forwarding/dead cleanup
reduced them by **26.76% / 27.19%**, satisfying the ten-percent go rule in both
reversed interleaved sessions. Layout was diagnostic only. All eight ordinary
and counter binaries passed 343 span comparisons and 32 expected goldens each;
72 timing rows agreed on bytes, tokens and refusals. Full measurements and
ablation costs are in DESIGN.md and `raw/promote/results.json`.

[observed] The requested theorem
`SPromote.lexer_promoted_refines : Refines lexerS3 promotedImage.toArtifact`
is **absent**. The composed supporting theorem is now
`SPromote.lexer_promoted_refines_of_frames`: it retains **FrameScope** as an
explicit argument. `FrameConditional.lean` closes its ordinary statement side;
`ScopedStatementRows.lean` and the scoped expression/data/control modules
supply every non-frame case. This is not M2/M3 or an unconditional refinement.

[observed] Closed supporting work includes the complete static image placement,
demand-sensitive actual execution simulation, call-matched placement and
borrowed-pointer checking, source fetch/location recovery, shifted entry and
canonical pool transport, source observation replay, target safety and ABI
composition, source ingress and terminal return, all expressions, assignments,
scalar loads/stores, erased/structural transitions, tests and loop exits.
Sources: the named modules imported by `SPromote/All.lean` and the build ledger
under `raw/promote/proof-logs/`. The final inventory and checks are recorded below.

[inferred] Stage 2b remains gated: the promotion-only headline is open, so no
forwarding/dead cleanup proof or changed executable was started. Existing
packages, frozen IR and existing headlines were not edited by this lane.
No commit or staging command was run by this lane; orchestration owns commits.

## Time and remaining work

[observed] Original start: **02:12:12 UTC**. M0 GO: **02:15:38**.
M1 core checkpoint: **03:05:56**. The orchestrator stopped the lane at 05:12;
required resumed build started **05:14:18** and initially failed because Audit
was missing. Mid-edit reserved binders, LR normalization and generic value
quantification were repaired inside this package. Subsequent checkpoints:
07:00:08 (M2 in progress), 07:21:46 (default build/audit), 08:00:27 (conditional
trace), 09:28:33 (public-scope conditional composition), 10:49:54 (all ordinary
statement scope, frame-conditional canonical refinement). No M2 or M3 completion
stamp is claimed. Source: `raw/promote/milestones.txt` and archived runner logs.

[inferred] Remaining promotion-only work is scoped frame transfer, principally
call setup/prologue, nested return preparation and caller resumption. All four
families must compose with actual finite source execution before FrameScope
can be discharged. No needed interface has been kernel-refuted. The original
10-hour box ends at **12:12:12 UTC**, before the absolute 12:15 deadline.

## Verification and inventory

[observed] Final verification, theorem counts, revised layer estimates and end
stamp will be filled from the final commands at the box boundary. Until then,
this is an in-progress report, not an M4 pass.
