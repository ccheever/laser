# Flex items

Run `./check.sh` here for the item group, `./check.sh mutate` for the
40-fault sample per file and `./check.sh bench` for paired release
measurements. Run the parent check for the crate link and core evidence.

| Rust in src/item.rs | K implementation |
|---|---|
| Item::new | fx_item_new, fx_item_initial_base and fx_item_outset |
| supply_content, target, margin_sum, stretched and cross_offer | fx_supply_content, fx_item_value, fx_item_margin, fx_item_stretch and fx_item_offer |
| baseline_at_end and cross_baseline | fx_item_value and fx_cross_baseline using API baseline selection |
| keyword_size, fitted_inline and resolve_inline_keywords | fx_keyword_size, fx_item_value and fx_resolve_keywords |
| child_answer, read_content, transfers_flexed_height and uses_ratio_content_floor | fx_child_answer, fx_read_content, fx_transfers_height and fx_ratio_floor |
| intrinsic_input, base_space and both fit_inline_question paths | fx_as_intrinsic, fx_base_space and fx_item_question |
| content_question, layout_question and wrapped_cross_fit | fx_content_question, fx_layout_question and fx_wrapped_cross |
| min_h_unbounded, non_scrolling_overflow and both natural fragment matches | fx_min_h, fx_non_scrolling and fx_fragment_matches |
| natural_height_item, natural_row, natural_grid and row_track_independent | fx_natural_step, fx_height_node and fx_grid_tracks |
| natural_width_item, compute_natural_width_item and natural_width_flex | fx_natural_step, fx_width_node and fx_width_leaf |

The item is a 55-word packed projection of the frozen FxItem and its
inline metric and margin storage. The node and optional final fragment
are opaque caller identities. Construction writes an unpublished draft.
Only a zero diagnostic commits it. All edits and option masks come from K.
The question output borrows the environment, writing mode, epoch and node
from the caller. K chooses the question kind, solver, offer, fixed sizes,
percentage filters and ignore flags. The adapter repacks these as Rust
values. It never runs a solver.

The traversal has one owner, one 70-word stack and a borrowed table of at
most 65 identities. K charges a whole child list before visiting it, selects
the next parent and ordinal and emits the cache writes in order. The API
owns generation-qualified reads and writes. The adapter projects the tree,
including the measured leaf contract, calc terms and the leaves of each
track pair. K tests every track for independence. The root width slot and
the descendants-only width slot stay distinct. Discard the stack on return.
The projection can read more immutable fields than Rust's short circuits.
A tree with side effects on those reads would need a narrower view.

The observer instruments a disposable copy of the Rust bodies and adds
boundary cases. Original tests and comparison bodies stay intact. The
traces cover all distinct observed calls, node visits and publications.
The width regression in item_tests.rs also runs unchanged through the
linked K library. The K replay reads full rows on Wasm and equivalent
deltas in native test literals. Each test starts with a zeroed dictionary.
NaN arithmetic results compare by class. All other words, including signed
zeros and authored float payloads, compare exactly. These rows contain
integer results or unchanged factor payloads.

The five adapter fragments contain 406 Rust lines. Observer and timing
code add 637 Rust lines. Assembly, transformation and replay add 310 Python and K lines. None counts as ported source.
