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
| painted_viewport_reads, viewport_inputs | web_projection_painted | K owns ordered roots, handler IDs and the slot and resource closure. The engine lends the instance paths. Rust computes Reads::of_codes. |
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

## Running the comparisons

The default command stages the production graph, checks the committed
vectors, builds with Lean on both targets, runs the native generator,
executes Wasm under Node, checks every K test on all three arms and
requires named failures from the seeded source changes. The final stock
phase builds exact-static-web offline with Cargo and links it into a
second driver for the public root-head fixture. The stock phase also links
exact-plan to compare the painted codes and handlers. Run checks serially for
one CARGO_TARGET_DIR. The following modes isolate individual stages.

* `./check.sh k` uses the committed vectors without any Rust source tree.
* `./check.sh bench` runs the nine alternating pairs in baseline.json.
* `./check.sh stock` repeats the stock builder and painted comparisons after a build.
* `./check.sh all` runs the default check and then the mixed tests
  serially. It collects both results in evidence.json. It exits nonzero
  on the pinned test failures described in research.md. The committed
  evidence combines separately run stages. A default check by itself
  omits the mixed suites.
* `./check.sh mixed` runs after the default build. It copies the Rust
  tree into scratch and replaces escape, record_region_link and the
  construction of both argument lists for Reads::of_codes. mixed.json
  records named tests reaching each K entry. The browser file selections avoid sockets and
  browser drivers. The rest of the builder remains Rust.
* `./oracle/mutate.sh bytes.lsrk 8` samples individual faults after a
  full check. The other sample sizes are 4 for routes and 2 each for
  controls, document and page. Use `./oracle/mutate_roots.sh 4` for
  roots.lsrk and its plan and active dependencies.

The oracle directory holds 490 lines of Rust drivers, 170 lines of Rust
adapter and tracing, 538 Python, 58 shell, 72 JavaScript and 382 K fixture
lines. The shared plan converter belongs to the lead. Fixtures, adapters
and unchanged dependencies receive no ported-line credit.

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

The linked fixture runs the original Rust publisher, then compares the
escaped titles of four pages with K. Only the mixed experiment replaces
Rust bodies in the publisher. Neither check provides a complete K
builder or runs a browser. The seven assigned Rust test files remain at
rung zero. See NOTES.md for outstanding data dependencies.

## Painted viewport inputs

The lead's shared/adapter/plan_view.rs converts one borrowed plan using
view and code. Pass its node, region, arm, binding, handler and action
tables in that order. Paths use triples of u64 for tag, region and arm
ordinal. Tags 0 through 3 mean row, explicit arm, absent arm and an active
region from the snapshot. A row takes the first arm. An ordinal outside
the region selects nothing, even when its low word is a valid index.

web_projection_painted owns the membership maps, ordered WebSpan and
handler arenas, resource expansion and successive visits. It calls the
active group's walk directly. K fills uninitialized workspace before
reading it. Supply an end per resource and four u64 work slices. Retry
-2 with larger work slices. -1 means allocation failure and -3 means
invalid rows or code. A nonnegative result is the required word count.
An undersized destination stays untouched. The two counts precede the
offset and length pairs and then the handler IDs. Only these output
words cross the boundary as a result. No workspace survives the call.

The Rust comparisons use exact_plan::PlanBuilder, the real bytecode
decoder and unchanged bodies from projection.rs and active.rs, with
generated instance paths. The 32 vectors in oracle/painted.jsonl contain
all borrowed rows followed by the checked output. The stock phase checks
their bytes again. The K replay and mutation checks can run without a
Rust tree. The generated cases do not stand in for engine settlement.
