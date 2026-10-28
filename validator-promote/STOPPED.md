# Route (b) layer 2 (promotion): stopped

**Status:** Resumed 2026-10-28 05:14 UTC (the stop below is history)
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-28 UTC

[observed] Lane sc-promote ran from 2026-10-28T02:12Z and was stopped by the
orchestrator at 05:12Z, between milestones, with no Lean process running. The
stop followed LLP 0010 §9, decision 4: stop route (b)'s lexer-only proof layers
(promotion, recipes, integration, and the proved layout layer). Their effort
goes to one bounded checker experiment after phase 0, once a second kernel of
a different shape is in the fragment
([LLP 0010 §7](../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#7-what-this-displaces)).
That decision reached this orchestrator from another Claude session, which
reported ccheever's instruction "go with the panel recs for decisiosn 1-5" on
2026-10-28. The orchestrator had not seen that instruction itself.

[observed] State at the stop (lane progress messages; not a headline):

- M0: the screen and [DESIGN.md](DESIGN.md). Promotion alone was 11–12%
  faster than the proved inline image, and 27% faster with forwarding and
  dead-code cleanup (unofficial Studio B).
- M1: the placement/copy checker core, spill laws, branch pruning, memory
  separation, and context-sensitive placement analysis (22 call contexts,
  8,607 positions, no conflicts).
- Static placement proved for the complete 9,063-word promotion-only artifact.
- **Open:** execution simulation and the headline
  `SPromote.lexer_promoted_refines`.

[inferred] The package was not rebuilt at the stop. Modules written after the
lane's last successful build may not compile. Layer 1
(`SInline.lexer_inline_recipe_refines`) is unaffected and stays proved.

[confirmed] ccheever, 2026-10-28, to the orchestrating session: "Don't stop
route b". The orchestrator resumed this lane from checkpoint 0b0e4ffd with
the original 12:15 UTC deadline.
