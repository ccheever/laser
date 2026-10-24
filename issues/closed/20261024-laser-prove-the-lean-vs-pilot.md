# laser prove: the Lean-vs-Pilot agreement gate is package-wide; obligations whose code no test runs are promoted with the same scope note

**Status:** Closed
**Resolution:** Every obligation records dynamic Pilot site and source-callee coverage; uncovered obligations are unsupported and cannot promote.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final adversarial review of stage 1a slice 2 (`lane-prove-3`) on 2026-10-24, which could not produce a contradicted promotion but found these gaps; programs are preserved in the session scratch (prove-break3/) and summarized in LLP 0008's Build 5c record. Queued for the follow-up semantics lane.
