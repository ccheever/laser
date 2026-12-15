# Static web shapes

Experimental group under [PLAN](../PLAN.md). The table specifies the target
interface. [Coverage](coverage.csv) tracks the subset with evidence.
Run `./check.sh` with the port environment and RUST_TREE pointing at the
pinned workspace. `./check.sh replay` uses the committed vectors alone.
`./check.sh bench` compares a batch of view declarations.

| Rust item | K interface | Owner and transfer |
|---|---|---|
| shapes::Site, level, Shapes, select, site, selected | web_shapes_read, WebShapes | K checks columns and ordered sibling runs, builds group and lookup rows for the plan |
| Shapes::action, row, text | web_shapes_action, web_shapes_row, web_shapes_text | K interns body and action pairs, returns a reference expression |
| Shapes::data, runtime | web_shapes_data, web_shapes_runtime | K emits group data and functions from the selected rows |
| ViewFunctions, constant, declare, declare_named | WebViewFunctions, web_shapes_declare | K numbers and writes declarations, census commits bodies in call order and mirrors template constants |
| ViewFunctions::callback, compute, read, read_with | web_shapes_compute, web_shapes_reader | K lays out parameters and environment reads in declaration order |
| ViewFunctions::retained, take | web_shapes_retained, web_shapes_take | K selects a single token helper per batch and drains the batch |
| environment, inputs, capture | web_shapes_environment, web_shapes_inputs, web_shapes_capture | K orders lexical names and joins dependency lists |
| SCOPE, LEAF, HOST, kept, arguments | web_shapes_hooks | K owns hook selection, unique occurrence checks, failure order and substitutions |
| component_factories::dynamic_numeric_style | web_shapes_style | K checks printer and derive facts and emits CSS expressions |
| ensure_factory, emit_use_call | web_component_factories_emit | K chooses definition scope, body requests, captures, argument order, action currying and occurrence key. Census publishes definitions once |
| tests::collect_function_spans | Rust test helper | OXC checks generated JS and feeds chunk ratchets in tests only |
| view-arms::emit | web_shapes_arms | K creates conditional, option and keyed calls, declarations and selector or window deltas for census |
| markup::row module, Readers, inspect, deferred_refusal, check_baked, is_empty | WebRowPlan, web_markup_row | K classifies paths and authored rows and separates deferred, live and baked sites |
| Bake, prepare, deferred_refusal, content | web_shapes_bake | K indexes baked rows and subjects, transfers site content to projection |
| source_binding, children, subject, tables, finish | web_shapes_source_binding, web_shapes_children, web_shapes_subject, web_shapes_tables, web_shapes_finish | K selects, escapes and drains ordered tables, page owner commits activation offsets |
| markup::Content, content, settled_content | web_shapes_content | K resolves text and builds ordered nodes from Markdown pieces |
| Content::links_allowed, html, rows | web_shapes_links, web_shapes_html, web_shapes_descriptors | K visits links, numbers nodes and emits escaped HTML and descriptors |

The caller lends plan facts, scope, UTF-8 spans and exclusive scratch for
one call. Only a nonnegative writer count publishes that prefix. Discard
scratch and retry capacity refusal (-1) with fresh space. Invalid UTF-8
(-2) and malformed requests (-3) publish nothing. No borrow survives.
The stock crate and its tests stay unchanged in the reference tree.

At the first slice the Rust harness has 44 lines and the bridge has 22 lines.
Only the declaration writer has evidence. See research.md for the timing rule.
