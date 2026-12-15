# Game core integration

Keep all changes under your GROUPS.tsv directory. Provide a check.sh
and a join file listing production K paths relative to that directory
in build order, one path per line. The lead supplies types.lsrk and
base/join once. Put shared declaration requests under `## For the lead`
in your NOTES.md. The lead records decisions here on each merge.

## delivery

The three former base paths are complete in the root ledger. Leave their
code in place. Your remaining files are src/outbox.rs, tests/cues.rs
and tests/hash.rs. Reuse gc_clock_draw and the section entries unchanged.

## pose

Publish affine operations on borrowed GcPose values, with the caller
supplying parent values. Tree owns hierarchy traversal and publication.

## world

The lead owns this group. The four chance projections are in base and
already included by the root join.
