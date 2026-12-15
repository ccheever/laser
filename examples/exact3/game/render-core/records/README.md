# Retained records and cuts

rc_record_encode borrows 20 bytes in shader order. Counts never enter
the GPU bytes. rc_seam_member changes a counted list with a caller
supplied logical length and preserves order when it removes a row.
rc_count_index builds the vendored game-data AVL on a six-word loan
per input position. rc_count_next reports the candidate below the
exclusive end and returns the updated comparison counter. The sync
helper rc_break_search is included here for the counted membership
fixture. The renderer/sync.rs coverage claim belongs only to sync.

The first free clip slot is allocated from a 385-word table. Slot
zero reports invalid input, 65 reports exhaustion. An update checks
both owners and the generation. Neither a referenced clip nor one
at the last generation can be freed. Scissors are computed in
binary32 with ties away from zero, clamped to the pass viewport.

Run ./check.sh for integration or RC_JOIN_CHECK=1 ./check.sh for
isolated replay. ./check.sh bench compares counted batch indexing.
The Rust oracle takes 162 lines and the bench takes 63. There are
182 K replay lines, 184 Rust adapter lines and 112 Python lines for
oracle and overlay preparation, excluding the shared drivers.
