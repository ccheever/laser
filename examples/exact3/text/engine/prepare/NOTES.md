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
collector. The scheduled path now transfers Parts<Item> as described below.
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

### src/lines/prepared.rs

TePrepareView uses shared cells, columns and levels for the hanging
space query. It holds the run and break while requesting logical keys
and stores ordered hyphens when several are present. The empty and
singleton cases use the existing portable cursor. The public core
can change via Rc::get_mut, including break, bidi and context arrays.
The lead needs to publish a common immutable snapshot or a revision
token that every mutator updates before a persistent index can be
shared across consumers. TeCoreLease itself carries no revision,
Rust strong count, glyph arrays, box contexts or typed slice loans.
PreparedRef is Copy and callers acquire it through struct literals
as well as Prepared::as_ref. A release hook on one route cannot see
all copies or determine their last use. Keep single-owner lease
publication and release in the session tests pending that migration.
SafeBits is queried by preparation. The prepared joining predicate
needs a cluster boundary, which can differ from a safe boundary.

### src/lines/scheduling_tests.rs

TePrepareSchedule charges the captured style loop and all local
prepare_steps charges. It retains pending work across checkpoint().await.
A fresh owner accompanies the real Parts<Item> iterator on cancellation
or completion. It authorizes one full page or final tail on demand.
Layout requesting the next page acknowledges the previous delivery.
The K owner checks both ID and length. The host preserves the exact
size hint for layout's eight-page threshold. It still calls the Rust
FragmentArena and drops the typed items. To remove this host, layout
needs to accept the queue handle, return a delivery acknowledgement
after disposing of each page and release pending typed pages on arena
destruction. Other producers must lend the same work count between
calls. Both scheduling cases remain replayed under the test-file rule.

### Shared join

groups.inventory now accepts the physical line counts. At 5f203eeda6
groups.joined stops with the following diagnostic.

    ValueError: production sources missing from joined program: ['itemize/buffer.lsrk']

Please add buffer.lsrk to itemize/native.txt. Including that existing
file in the scratch join produced both native64 and wasm32. The separate
owner builds and the prepare group checks use the unmodified manifests.
