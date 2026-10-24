# cargo test --workspace fails the laser prove tests on a fresh checkout unless semantics/ has been built with lake build first

**Status:** Closed
**Resolution:** All direct Lean proof, witness, sidecar and comparison tests build the shared prelude once per process; cargo build/test --workspace passed after lake clean (724 passed, 1 existing ignored).
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final adversarial review of stage 1a slice 2 (`lane-prove-3`) on 2026-10-24, which could not produce a contradicted promotion but found these gaps; programs are preserved in the session scratch (prove-break3/) and summarized in LLP 0008's Build 5c record. Queued for the follow-up semantics lane.
