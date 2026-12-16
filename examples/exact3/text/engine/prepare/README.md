# Paragraph preparation

Run `./check.sh` from this directory with the compiler, Lean checker,
pins, cache, target directory and RUST_TREE from the port environment.
The lead's section runner stages copies of exact-text and exact-text-balance.
It appends probes to the recording copy only. The integration copy keeps
the stock tests. Use `./check.sh bench` for paired release measurements.

## Interface and ownership plan

The frozen descriptors live in ../shared.lsrk. IDs are relative to one
paragraph session. This table gives the target interface. See coverage.csv
for the smaller set of operations already substituted in the Rust tests.

| Rust surface | K counterpart | State and lifetime |
|---|---|---|
| BreakPoint { byte, kind }, new, byte() | TeBreakPoint, te_prepare_byte, byte field | Value, checked narrowing at construction |
| BreakFilter, default, Layout, MaxContent, MinContent | TeBreakFilter tags 0 (default), 1, 2, te_filter_break | View selects breaks without editing the core |
| LineOffer { width, indent, filter }, width(), default() | TeLineOffer, te_prepare_offer | Value in raw layout units |
| EditState { checkpoints, break_states, cluster_starts } | TeEditState with spans in the corresponding tables | Detached when editable, owned by the core |
| PreparedCore { flow, styles, bidi, breaks, itemization, runs, shape_failure } | Same fields of TePreparedCore | Core holds published producers and final failure |
| default_base, direction, joining, shaper_caps, all_breaks_prefix_exact, tab_size, edit | TePreparedCore fields, tab_size_bits, edit_state | Immutable after publication |
| PreparedCore::estimated_bytes, word_segmentations | te_retained, TePreparedCore.estimated_heap_bytes, rare segmentation span | Core owns estimate and optional tables |
| Prepared { core, settings, filter }, from_core, Deref | TePrepared, te_core_acquire, borrowed TePreparedCore | Each owning view takes one hold. PreparedRef borrows it |
| Prepared::resolve_settings | selection's te_settings_admit | Caller owns admitted settings |
| Prepared::offer, set_filter, switch_to_min_intrinsic_step | te_prepare_offer, te_prepare_width with filter 2 for minimum | Update view only, leave budget and cursors alone |
| Preparation::collect_items | flow item builder with release handle | Builder transfers to job |
| Preparation::new, step | TePreparation, te_preparation_step | Job owns inputs and unpublished results until ready, refused or cancelled |
| Prepared::prepare, prepare_editable, prepare_steps | Same work with synchronous or scheduled polling, te_part_end, te_measure_cell, te_trim_first, te_trim_last | One charge before a scheduled poll. The final owner releases child tables |

Rust currently retains the typed job, style validation, shared Rc and table
storage. K scalar arguments and borrowed rows expire on return. Publication
requires a successful return. A trap discards unpublished results.
