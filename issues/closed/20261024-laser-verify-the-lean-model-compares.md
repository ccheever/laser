# laser verify: the Lean model compares ranges as always equal (compareValue falls through to .eq), so verify can report equal when Pilot and Lean differ

**Status:** Closed
**Resolution:** Audited every Lean Value constructor; exact range and structural equality, invalid incomparable ordering, and range corpus regressions replace the equal fallback.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final adversarial review of stage 1a slice 2 (`lane-prove-3`) on 2026-10-24, which could not produce a contradicted promotion but found these gaps; programs are preserved in the session scratch (prove-break3/) and summarized in LLP 0008's Build 5c record. Queued for the follow-up semantics lane.
