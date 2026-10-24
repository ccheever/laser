# laser prove: when the shallow translation is refused, prove reports a Lean-vs-Pilot divergence with no Pilot result instead of the refusal

**Status:** Closed
**Resolution:** Shallow refusals retain their original E_UNSUPPORTED reason and comparison status refused; no empty Pilot run is presented as divergence.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final adversarial review of stage 1a slice 2 (`lane-prove-3`) on 2026-10-24, which could not produce a contradicted promotion but found these gaps; programs are preserved in the session scratch (prove-break3/) and summarized in LLP 0008's Build 5c record. Queued for the follow-up semantics lane.
