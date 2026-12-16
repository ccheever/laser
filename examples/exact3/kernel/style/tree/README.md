# Style tree

Run `./tree/check.sh` from the style directory with the parent
[check environment](../README.md) and K_PIN. This checks the production
join, the tree replays and mutations, the integrated Rust suite and
exact-svg-file. The group uses the parent join and Cargo helpers directly.
See [NOTES](NOTES.md) for the temporary storage ledger supplied to
the group validator. The [group evidence](evidence.json) covers the tree row only.

Run `./tree/check.sh build` for the native and Wasm libraries without
Rust sources and `./tree/check.sh bench` for [paired samples](baseline.json).
The latter uses GNU or BSD time. The normal check verifies sampled sweep
records and reuses targeted results by input digest. For a fresh run of
all targeted changes together, the coordinator uses
`KS_JOINED_CHECK=1 ./tree/check.sh` in a disposable copy.

One graph owns the node slots, ID table, child links and roots.
The caller supplies empty buffers, extends them on request, retains
the published buffers together and releases them together. A snapshot
has its own copy of every buffer. Traversals own their stacks.
A node view borrows its graph. The Rust boundary keeps the public
types, physical allocations, public borrows, retained strings and composite style payloads. The
[file](coverage.csv) is partial at rung 3. See the [joined results](evidence.json)
and the [remaining limits](research.md#remaining-ownership).

| Rust surface | Implementation and limits |
|---|---|
| StyleOp including CreateView, SetProp, SetStyle, SetChildren and AttachRoot | KsStyleOp and ks_tree_apply. Typed property and patch arguments stay with the caller until K identifies the payload slot. |
| StyleTree, new, Default, Clone, Debug | ks_tree_settings supplies the root font and display scale. Zero head plus four empty buffers. ks_tree_snapshot rebuilds the index and copies active prefixes. Rust clones typed carriers and derives Debug. Debug shows the changed private layout. |
| apply | ks_tree_apply, ks_tree_node, ks_tree_error, ks_tree_relative and ks_tree_font_basis. The [relative provider](../EXPORTS.md#relative-rows-and-stylepropsset_resolved) requests resolved transfers. ks_tree_store commits each property and ks_tree_measure uses ks_relative_unit_px. Rust lends viewport and comparison samples. |
| set_root_font_size, set_display_scale, set_segments | ks_tree_configure, ks_tree_setting, ks_tree_error and ks_tree_grid. Rust publishes the setting and invalidates typed caches. |
| env, env_with_root_insets, set_env | ks_tree_environment installs KsEnv fields and the optional handles. ks_tree_grid updates the segment store and ks_tree_insets computes the local insets. Rust transports the typed payloads. The relative pass uses K traversal and ordering. |
| preorder_nodes, roots | ks_tree_next and the active roots prefix published by ks_tree_apply. Rust collects results. |
| node, node_by_key, StyleNodeRef and its id, node_type, parent, is_root, props and style fields | ks_tree_view returns KsStyleNodeRef. ks_tree_node projects KsStyleNode. Rust maps payload slots to borrows and wraps the result. |
| find_by_id, find_by_test_id, find_first_by_test_id | ks_tree_next, ks_tree_matches and ks_tree_match_step. Rust lends strings and collects the requested hits. |
| select_choices, select_chosen | ks_tree_range, ks_tree_view, ks_tree_option, ks_tree_choice, ks_tree_matches and ks_tree_selected. Rust builds Choice values from control and label queries. |
| children, child_nodes | ks_tree_range and ks_tree_view. ks_tree_child advances a double-ended cursor. Rust forwards the iterator and panics with ks_tree_error on a missing child. |
| source_of, starts, says, computed, computed_row | ks_tree_project retains per-node inputs. ks_tree_resolve walks the graph using ks_tree_cascade. ks_tree_start, ks_tree_scan, ks_tree_first_start and ks_tree_start_row select platform starts. ks_tree_named, ks_tree_font_slot and ks_tree_cache select named text, table, capacity and load inputs. ks_tree_font reads weight and leading. ks_tree_initial publishes the initial rows. Rust materializes typed starts, reads the value or invokes the caller's closure. |
| computed_style | ks_tree_compose uses ks_tree_copy and ks_tree_resolve to populate a snapshot. ks_tree_plan_next reads the transfers. ks_tree_transfer checks the source and constructs the exact copy mask. Rust transfers the typed payload. |
| color_scheme_dark, text_color, is_inline_run | ks_tree_scheme returns a presence and darkness code. ks_tree_ink reads the selected packed color. Rust rebuilds the public enum. ks_tree_inline checks both node kinds. |

The 16 production K files total 921 lines. These separate counts
exclude generated bindings, vectors, ledgers and shared parent harnesses.
The scaffolding earns no coverage.

| Scaffolding | Lines |
|---|---:|
| Rust adapter in nine .inc files | 840 |
| Overlay script | 42 |
| Rust examples, grammar, sessions, benchmark and shared reference | 1,685 |
| K replay including retained rows and composition | 1,180 |
| Other Python checks, harnesses and replay builder | 478 |
| Shell driver | 15 |

The public session comparison runs in the rung 3 check. Seed
`e711b8405136f3b9` covers 4,352 trees, six columns and every style
ID. It compares all bytes emitted by both Rust clients and checks
the count and final random state. The output includes authored and
computed masks, inherited source, individual and snapshot values, node choices,
the cloned font and the result of a capturing row reader.

## Interface for the retained cascade

| Rust item | K state and call |
|---|---|
| StyleNode and StyleTree::apply | ks_tree_project records the two masks, named font, platform candidates and child predicates at the graph slot after each committed payload change. The tree owns this projection through replacement or drop. |
| inherited_source, computed_source, says, StyleNodeRef::starts | ks_tree_resolve walks the retained rows and links, selects the first supplying slot or initial row, and handles the second bare text pass. The caller only converts the result to a typed borrow. |
| StyleNodeRef::text_color | ks_tree_ink reads the selected packed color, including platform roles. The borrowed carriers retain all referenced registry entries. |

The tree benchmark builds a chain, resolves inherited rows, clones the
graph, requests a computed style at each node and drops both copies. Compare the same outputs on stock and
integrated release builds before timing. Report the paired median over
nine alternating rounds with a stock control and peak process RSS.

## Computed snapshot interface

For StyleNodeRef::computed_style, ks_tree_compose owns the inherited
source plan in a KsPropertySnapshot. ks_tree_plan_next enumerates the
committed transfers in StyleId order. Source carriers stay live through
the final typed copy.

## Imports for the shared providers

| Tree operation | Published contract |
|---|---|
| SetProp, node.props, find and control reads | Each node holds a KsPropList over KsPropEntry and KsPropValue. K orders IDs, assigns stable value slots and replaces typed values. The public PropList borrow is a lazily materialized view. |
| select_choices | KsChoice holds a child ID and K-selected references to the normalized label and explicit or fallback value. |
| Relative units | Translate the declaration ordinals in KsRelativeEntry into the provider tags for ks_relative_unit_px. Retain the authored unit across ks_style_props_set_resolved. |
| Named styles | K reads weights and KsLineHeight from the schema at the column and root supplied by ks_tree_cache. |
| Computed transfers | The property snapshot lends KsRowValue via ks_style_props_row_projection. |
