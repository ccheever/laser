## For the lead

### src/lines/prepare.rs

TePrepareIndex now holds real flow slots, levels, run ranges,
cluster keys, safety words, atomic projections, break rows, ordered
hyphens and a pending shape ticket through all three isolated await
sites. The new owner dies with the unpublished future or at return.
For publication, provide one session mapping TeCoreLease.core to the
actual Rc, TeShapeWait.reply to the shaped run or failure, and both
TeBreakEntry state IDs to the saved state pair. The current state
IDs index one pair per break. The layout caller must map the same
ticket to its pinned shaper and release or transfer its payload once.
TeAtomicCell.vertical_align is an ID into the caller's typed alignment
payloads. Box creation and nesting belong to the itemization producer.
TeSchedule and TeReleasePage cannot themselves drop the captured
collector. Its Items::drop sends Parts<Item> to the layout arena.
Selection still needs te_settings_admit.

The K session now additionally consumes shared/breaks.lsrk and
shared/checkpoints.lsrk. It uses the core ID in the lease row as a
table index. TePrepared.core is the corresponding lease slot. One
session must keep that mapping stable until the final child release.
The itemize group now publishes te_itemize_steps and te_isolated_steps.
The bidi and CSS entries are available. The table fixture consumes
completed TeBreakEntry rows in a standalone session.

TePrepareScan, TePrepareMeasure and TePrepareOutput are local to
widths.lsrk. The adapter passes at most 32 initialized rows at once.
The loan ends on return. An outer job can keep the scan by value.
The K reverse pass consumes the leading flags in contiguous suffixes.
No new shared declarations are needed for that scan.

The native readers use TeBreakPoint rows from shared.lsrk. The
TePrepareBound cursor requests one sorted end key at a time while
the glyph payloads remain in Rust. The replay cross-checks the same
hyphens with te_hyphen_add and te_hyphen_find in shared/discretionary.
The final joined caller can lend those arenas directly once all
consumers share the paragraph session.

### Shared join

groups.inventory now accepts the physical line counts. At bc4cb65111
groups.joined stops with the following diagnostic.

    ValueError: production sources missing from joined program: ['itemize/buffer.lsrk']

Please add buffer.lsrk to itemize/native.txt. Including that existing
file in the scratch join produced both native64 and wasm32. The separate
owner builds and the prepare group checks use the unmodified manifests.
