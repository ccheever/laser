# Tree handoff

The interface follows the [core index](../README.md). Live entity words
use the low half for the index and the high half for the generation.
All ones represents absence on live links. On load keep presence and
the dead-link mask until validation, even for an all-ones forged handle.
No tree operation retains an address.

## For the lead

No changes to types.lsrk. The local affine provider has been removed.
Tree uses the landed GcPoseFrame and GcPoseAffine and the operations in
pose/join. Tree now also consumes GDReader, gd_reader and gd_read in
delivery/join. Please include that codec and reader in base when moving
them, as suggested in LEAD-NOTES.md. The group check uses the delivery
files directly until the base declares gd_reader. No duplicate codec is
listed in tree/join. The combined manifest resolved all 92 sources.

Tree currently provides the GDTree declaration and index operations.
Include them once if a second group needs the same game/data routines.

The current World specialization has only generation, live, Transform
and pending break storage. World callers provide 5 relation words and
24 derived words per slot. They must clear these companion rows on reuse.
Call gc_tree_retire for subtree release. With a general component store,
pass the actual live, page and revision observations to the decision
functions and apply the ordered effects to that store. The runtime
oracle uses those calls. It still uses Rust to drive the page, ancestor
and traversal loops and apply the typed store and presentation effects.
