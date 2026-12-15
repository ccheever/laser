# Tree handoff

The interface follows the [core index](../README.md). Live entity words
use the low half for the index and the high half for the generation.
All ones represents absence on live links. On load keep presence and
the dead-link mask until validation, even for an all-ones forged handle.
No tree operation retains an address.

## For the lead

No changes to types.lsrk. The local affine provider has been removed.
Tree uses the landed GcPoseFrame and GcPoseAffine and the operations in
pose/join. After merging 57ddbe47c, Tree now
uses base/data.join for the reader, codec and shape definitions.
No duplicate codec is listed in tree/join. Both callers use the
GcPoseCount record. gc_tree_propagate_roots returns status 1 before
publishing a frame on overflow. The single-row charge starts at zero.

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

With the updated pose count, the 118-source combined build at 57ddbe47c
passed native64 and wasm32. Lean approved 4,301 of 8,015 sites on each.
The standalone Tree build approved 1,559 of 2,724 sites on each target.

## Update 3 handoff

The compiler is 2f0700f0. At 9a723f226 plus the Tree commits both the
140-source join and Tree built for both targets. The counts are
4,893/9,000 and 1,604/2,786 respectively. The Pose return type is
handled at both call sites.

The request drivers in hier.lsrk and copy.lsrk now select the marked
words, step and rebuild phases, frame chain, scratch growth, epoch
reports and change feeds. See the table in README.md for the division
of work. No shared types need changing. The sole maintained Tree ledger
is tree/coverage.csv. Please use its rows when refreshing the aggregate.
The snapshot in core/coverage.csv still describes the initial Tree slice.

## Clean archive audit

The Tree ledger now uses wc -l for all 15 files. It counts 4,870 lines
including 1,390 source lines. The assignment inventory adds one terminal
empty line per file. Keep using the Tree ledger when generating the
aggregate. Tree writes its fresh evidence.json inside the work directory
printed by check.sh. The committed receipt is a snapshot.

The combined 170-file build at aa1a78cb3 plus the Tree changes passed
on both targets with 5,947 of 10,813 sites approved. The standalone
Tree join passed with 1,613 of 2,806 approved. Validation now checks
the dead mask when inspecting a later neighbor and returns rule 7
if a saved owner is missing. Both changes use the existing row layout.
