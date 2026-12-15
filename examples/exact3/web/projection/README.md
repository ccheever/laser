# Web projection

This group owns web/src/projection.rs. The table is the target interface.
Coverage records what has actually run. All items have crate visibility or
are private to the projection module. The test files remain Rust.

| Rust item | K counterpart | State owner |
|---|---|---|
| escape | web_projection_escape | K writes a UTF-8 prefix to a synchronous caller loan |
| Page | WebPage and private projection state | Projection holds the draft, including strings, ordered links, edit ranges, sites, flags and child handles until admission |
| Page::shift_activation_view | web_projection_shift_activation_view | Projection moves the view and region edit offsets together |
| record_region_link | web_projection_record_region_link | Projection selects a local href prefix and appends to its ordered link store |
| enclosing_arm | web_projection_enclosing_arm | Facts owns the immutable parent and arm indices |
| enclosing_region_arm | web_projection_enclosing_region_arm | Facts lends a region and its parent chain |
| project (test only), project_plan | web_projection_page, web_projection_document | Projection walks the settled tree and assembles the candidate. Census alone commits emitted facts and refusals |
| unsupported | web_projection_unsupported | Projection produces static diagnostic data for census |
| RESET | WEB_PROJECTION_RESET, web_projection_reset | Projection owns the immutable pressable reset bytes |
| boot | web_projection_boot | Core engine owns settlement. Projection attaches failure context |
| nodes, props, heading_tag | nodes group, web_nodes_emit and web_props_print | Nodes owns tag and property projection |
| styles module, styles, STYLES | styles group, web_styles_print and its table | Styles owns declaration printing |
| length_writer_tests, nodes_tests, styles_tests | Rust tests in sibling groups | Test harness |

The route transaction retains cached activation. Regions retains split drafts.
A failed writer returns a negative length and publishes no bytes. Discard
the loan contents on failure. Successful empty output has length zero.
Unexpected traps discard the whole unpublished draft. Publication owns
the accepted page and releases it after use.

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the pinned environment.
The named benchmark is HTML escaping of mixed title and attribute text.
Compare matched optimized calls on the same inputs, alternating order.
Keep raw timings and workspace sizes. No shipping decision follows.

Initial scaffolding has 47 lines of Rust oracle, 118 lines of Python
driver, five lines of K boundary tests and no adapter. The private
function differential is a subset of the crate.
