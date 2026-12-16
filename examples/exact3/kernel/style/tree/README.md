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
[file](coverage.csv) is partial.

| Rust surface | Implementation and limits |
|---|---|
| StyleOp including CreateView, SetProp, SetStyle, SetChildren and AttachRoot | KsStyleOp and ks_tree_apply. Typed property and patch arguments stay with the caller until K identifies the payload slot. |
| StyleTree, new, Default, Clone, Debug | ks_tree_settings supplies the root font and display scale. Zero head plus four empty buffers. Rust creates the typed carriers and derives Clone and Debug. Debug shows the changed private layout. |
| apply | ks_tree_apply, ks_tree_node, ks_tree_error, ks_tree_relative and ks_tree_font_basis. Rust dispatches payload requests, finishes successful batches and resolves typed units. |
| set_root_font_size, set_display_scale, set_segments | ks_tree_configure, ks_tree_setting, ks_tree_error and ks_tree_segments. Rust publishes the setting and invalidates typed caches. |
| env, env_with_root_insets, set_env | Rust clones and installs Env and supplies input arrays to ks_tree_insets. The relative pass uses K traversal and ordering. |
| preorder_nodes, roots | ks_tree_next and the active roots prefix published by ks_tree_apply. Rust collects results. |
| node, node_by_key, StyleNodeRef and its id, node_type, parent, is_root, props and style fields | ks_tree_view returns KsStyleNodeRef. ks_tree_node projects KsStyleNode. Rust maps payload slots to borrows and wraps the result. |
| find_by_id, find_by_test_id, find_first_by_test_id | ks_tree_next, ks_tree_matches and ks_tree_match_step. Rust lends strings and collects the requested hits. |
| select_choices, select_chosen | ks_tree_range, ks_tree_view, ks_tree_option, ks_tree_matches and ks_tree_selected. Rust builds Choice values from control and label queries. |
| children, child_nodes | ks_tree_range and ks_tree_view. ks_tree_child advances a double-ended cursor. Rust forwards the iterator and panics with ks_tree_error on a missing child. |
| source_of, starts, says, computed, computed_row | ks_tree_cascade chooses the source. ks_tree_start, ks_tree_scan and ks_tree_first_start select platform starts. ks_tree_named and ks_tree_font_slot select named text and its cache. ks_tree_initial publishes the initial rows. Rust materializes typed starts, reads the value or invokes the caller's closure. |
| computed_style | ks_tree_copy and ks_tree_cascade choose inherited rows and sources. ks_tree_transfer checks the source and constructs the exact copy mask. Rust transfers the typed payload. |
| color_scheme_dark, text_color, is_inline_run | ks_tree_scheme returns a presence and darkness code. Rust projects the typed color after source selection. ks_tree_inline checks both node kinds. |

The adapter uses 98 lines in graph.inc, 137 in tree.inc, 63 in
cascade.inc, 156 in starts.inc, 74 in initial.inc, 36 in queries.inc, 75 in document.inc and a 47-line overlay script including inline replacements.
The comparison uses 1,033 lines of Rust examples, 33 shared input lines,
148 generated-comparison driver lines, 14 Python generator lines,
550 K replay lines and a 44-line replay builder. These counts exclude
vectors, generated bindings and shared parent harnesses. None of this
scaffolding earns coverage.
