# laser prove: sidecar evidence records the word goal instead of the elaborated proposition

**Status:** Closed
**Resolution:** InspectGoal records the elaborated goal definition value before proof search, and InspectProof independently records it after kernel replay; alias and open-sidecar controls retain the real proposition.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final blind review of stage 1a (`laser prove`, lane-prove round 3) on 2026-10-24. The kernel replay in semantics/InspectProof.lean was confirmed to hold, so this is an erosion of an outer defense or a labeling defect, not a demonstrated forge. The review is summarized in LLP 0008's Build 5a record. Queued for the next stage 1a slice.
