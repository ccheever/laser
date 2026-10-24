# laser prove: the scratch directory name is predictable and created non-atomically in a shared directory

**Status:** Closed
**Resolution:** Scratch roots use 128 random bits and atomic DirBuilder.create with Unix mode 0700, refusing collisions; regression checks distinct private directories.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the final blind review of stage 1a (`laser prove`, lane-prove round 3) on 2026-10-24. The kernel replay in semantics/InspectProof.lean was confirmed to hold, so this is an erosion of an outer defense or a labeling defect, not a demonstrated forge. The review is summarized in LLP 0008's Build 5a record. Queued for the next stage 1a slice.
