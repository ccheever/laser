# laser prove: the sidecar validator parses with different imports than the compile, so macros present only at compile time escape the allowlist

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final blind review of stage 1a (`laser prove`, lane-prove round 3) on 2026-10-24. The kernel replay in semantics/InspectProof.lean was confirmed to hold, so this is an erosion of an outer defense or a labeling defect, not a demonstrated forge. The review is summarized in LLP 0008's Build 5a record. Queued for the next stage 1a slice.
