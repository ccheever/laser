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

## Loan formats

Use only data from the same admitted snapshot. Byte arguments are UTF-8,
indexes and lengths are u32. The sibling types file remains unchanged.

* web_projection_page accepts preorder rows of 13 words. First come
  the exclusive subtree end, plan site and flags. Then five start/count
  pairs select the tag, attribute bytes, CSS attribute, body, and literal
  press script in a single store. A set bit from low to high means head,
  inactive keyed visit, virtual cold mount without pitch, form, pressable,
  admitted submit writer, select has chosen value, raw symbol or canvas,
  raw markup, and split pane. Tags, raw markup and attribute spans must
  come from trusted projection producers. Ordinary body text is escaped.
  The page writer calls the nodes owner for void elements.
* web_projection_document concatenates seven start/count pairs for page
  HTML, cold doors, shapes, tooltips, haptics, shortcuts and activation.
  The slider script goes after shapes. Embedded pages suppress haptics.
* web_projection_activate takes the nodes group's runtime flags, helper
  bytes and current activation. The optional view and all edit ranges
  are half-open start/end pairs. Runtime detail is the helper prefix on
  success or the nodes diagnostic on a rejected patch. Invalid ranges
  reject before updating the view or any edit.
* web_projection_enclosing_arm and web_projection_enclosing_region_arm
  read the facts group's layout. A missing index is 4294967295. Result
  -1 means no owner and -3 rejects malformed paths. The route walk
  consumes decoded opcode and argument pairs. Each subject row has an
  Each bit, instruction count, load opcode and argument, read opcode
  and argument and final opcode.
* web_projection_control returns a bit mask for unread, choice, select,
  checked, calendar, range, mounted text reader, enabled text reader,
  press, control press, mounted and discrete. Retain every unread site.
* web_projection_viewport_inputs borrows slot and resource seen arrays
  from a private page attempt. Each (kind, id) input refers to a slot
  initializer or a resource gate span. The return count commits a whole
  wave. Failure restores both seen arrays. Keep the same arrays until the
  active walk has no new expressions.

The isolated checks do not run a browser or the complete static builder.
The seven assigned Rust test files remain at rung zero. See NOTES.md
for outstanding data dependencies.
