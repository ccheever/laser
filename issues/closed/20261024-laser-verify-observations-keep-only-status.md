# laser verify: observations keep only status, trap code, failed-assertion operands and resources, dropping return values, trap sites and which assertion failed

**Status:** Closed
**Resolution:** Pilot and Lean compare typed final results, trap spans and assertion identities; missing, invalid or truncated evidence cannot count equal.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final adversarial review of stage 1a slice 2 (`lane-prove-3`) on 2026-10-24, which could not produce a contradicted promotion but found these gaps; programs are preserved in the session scratch (prove-break3/) and summarized in LLP 0008's Build 5c record. Queued for the follow-up semantics lane.
