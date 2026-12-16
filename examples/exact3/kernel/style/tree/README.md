# Style tree

Run `./tree/check.sh` in the style directory with the parent
[check environment](../README.md). This runs the joined library with
the tree group's focused mutations. Run `./check.sh` to include the
other mutation lists. See [NOTES](NOTES.md) for the graph protocol
and [research](research.md) for the generator and failure probes.

One graph owns the node slots, ID table, child links and roots.
The caller supplies empty buffers, extends them on request, retains
the published buffers together and releases them together. A snapshot
has its own copy of every buffer. Traversals own their stacks.
A node view borrows its graph. The Rust boundary keeps the public
types, physical allocations, property lists and style payloads. The
[file](coverage.csv) is partial at rung 3. See the [joined results](evidence.json)
and the [remaining limits](research.md#joined-check-on-3214567e).

| Rust surface | Implementation and limits |
|---|---|
| StyleOp including CreateView, SetProp, SetStyle, SetChildren and AttachRoot | KsStyleOp and ks_tree_apply. Typed property and patch arguments stay with the caller until K identifies the payload slot. |
| StyleTree, new, Default, Clone, Debug | ks_tree_settings supplies the root font and display scale. Zero head plus four empty buffers. ks_tree_snapshot rebuilds the index and copies active prefixes. Rust clones typed carriers and derives Debug. Debug shows the changed private layout. |
| apply | ks_tree_apply, ks_tree_node, ks_tree_error, ks_tree_relative and ks_tree_font_basis. The [relative provider](../EXPORTS.md#relative-rows-and-stylepropsset_resolved) requests resolved transfers. Rust dispatches payload requests and invokes the typed unit provider. |
| set_root_font_size, set_display_scale, set_segments | ks_tree_configure, ks_tree_setting, ks_tree_error and ks_tree_grid. Rust publishes the setting and invalidates typed caches. |
| env, env_with_root_insets, set_env | ks_tree_environment installs KsEnv fields and the optional handles. ks_tree_grid updates the segment store and ks_tree_insets computes the local insets. Rust transports the typed payloads. The relative pass uses K traversal and ordering. |
| preorder_nodes, roots | ks_tree_next and the active roots prefix published by ks_tree_apply. Rust collects results. |
| node, node_by_key, StyleNodeRef and its id, node_type, parent, is_root, props and style fields | ks_tree_view returns KsStyleNodeRef. ks_tree_node projects KsStyleNode. Rust maps payload slots to borrows and wraps the result. |
| find_by_id, find_by_test_id, find_first_by_test_id | ks_tree_next, ks_tree_matches and ks_tree_match_step. Rust lends strings and collects the requested hits. |
| select_choices, select_chosen | ks_tree_range, ks_tree_view, ks_tree_option, ks_tree_matches and ks_tree_selected. Rust builds Choice values from control and label queries. |
| children, child_nodes | ks_tree_range and ks_tree_view. ks_tree_child advances a double-ended cursor. Rust forwards the iterator and panics with ks_tree_error on a missing child. |
| source_of, starts, says, computed, computed_row | ks_tree_cascade chooses the source. ks_tree_start, ks_tree_scan, ks_tree_first_start and ks_tree_start_row select platform starts. ks_tree_named, ks_tree_font_slot and ks_tree_cache select named text, table, capacity and load inputs. ks_tree_initial publishes the initial rows. Rust materializes typed starts, reads the value or invokes the caller's closure. |
| computed_style | ks_tree_copy and ks_tree_cascade choose inherited rows and sources. ks_tree_transfer checks the source and constructs the exact copy mask. Rust transfers the typed payload. |
| color_scheme_dark, text_color, is_inline_run | ks_tree_scheme returns a presence and darkness code. Rust projects the typed color after source selection. ks_tree_inline checks both node kinds. |

The adapter uses 129 lines in graph.inc, 123 in tree.inc, 59 in
cascade.inc, 152 in starts.inc, 70 in initial.inc, 36 in queries.inc,
74 in document.inc, 109 in page.inc and a 51-line overlay script including inline
replacements. The comparison uses 1,122 lines of Rust examples,
33 shared input lines, 148 generated-comparison driver lines,
14 Python generator lines, 714 K replay lines and a 44-line replay
builder. The session comparison adds 174 Rust and 30 Python lines.
These counts exclude vectors, generated bindings and shared parent
harnesses. None of this scaffolding earns coverage.

The public session comparison runs in the rung 3 check. Seed
`e711b8405136f3b9` covers 4,352 trees, six columns and every style
ID. It compares all bytes emitted by both Rust clients and checks
the count and final random state. The output includes authored and
computed masks, inherited source, computed values, node choices,
the cloned font and the result of a capturing row reader.

## Interface for the retained cascade

| Rust item | K state and call |
|---|---|
| StyleNode and StyleTree::apply | ks_tree_project records the two masks, named font, platform candidates and child predicates at the graph slot after each committed payload change. The tree owns this projection through replacement or drop. |
| inherited_source, computed_source, says, StyleNodeRef::starts | ks_tree_resolve walks the retained rows and links, selects the first supplying slot or initial row, and handles the second bare text pass. The caller only converts the result to a typed borrow. |
| StyleNodeRef::text_color | ks_tree_ink reads the selected packed color, including platform roles. The borrowed carriers retain all referenced registry entries. |

The tree benchmark builds a chain, resolves inherited rows, clones the
graph and drops both copies. Compare the same outputs on stock and
integrated release builds before timing. Report the paired median over
nine alternating rounds with a stock control and peak process RSS.

## Computed snapshot interface

For StyleNodeRef::computed_style, ks_tree_compose owns the inherited
source plan in a KsPropertySnapshot. ks_tree_plan_next enumerates the
committed transfers in StyleId order. Source carriers stay live through
the final typed copy.
