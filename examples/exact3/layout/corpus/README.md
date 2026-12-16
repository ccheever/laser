# Exact layout corpus in Laser K

This binary exposes commands and internal modules. The table includes public,
crate-visible and parent-visible declarations, including the generated quantity
and property interfaces. [PLAN.md](PLAN.md) assigns a single publisher and
release point to each group. The frozen exchange records are in [shared.lsrk](shared.lsrk).
[EXPORTS.md](EXPORTS.md) lists the shared operations and additional record layouts.
The names below are the interface design. Only [coverage.csv](coverage.csv) and
each group's own coverage table claim implementations. See [scope.tsv](scope.tsv)
for all 102 files, including those containing only private helpers and tests.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE,
CARGO_TARGET_DIR and LASER_CACHE_DIR set. Use `./check.sh bench` for the
optimized paired workload. The reference workspace stays untouched. The host
performs I/O, provides storage to the ABI and runs the tests. The corpus
binary has no Cargo reverse dependencies. The parity test crate includes
the page writer directly.

## How to check the lead groups

Run from this directory with the tool and workspace environment above.
Cargo uses the pin's toolchain with --offline --locked. The script places
native libraries, generated bindings, Wasm, temporary workspaces and logs
under CARGO_TARGET_DIR/layout-corpus. Node runs Wasm. A Darwin clang shim
selects the system linker for native tests.

* `./check.sh build` compiles the same portable source as the full check
  for native and wasm32 with Lean. It also builds the native measurements
  owner and the geometry and ranges imports. It runs no tests or Rust
  builds and needs no Rust checkout. Under the output directory,
  `libcorpus.a` and `corpus.wasm` contain the joined implementation.
  `build.json` records the ordered sources, source hash, compiler commands
  and Lean counts only after every build succeeds. An omitted portable
  file fails the build with the name of its source list and missing path.
  The full check links
  inline separately for its Rust adapter and builds the complete portable
  library under `combined/`.
* After a build, run
  `python3 -B oracle/verify_build.py "$CARGO_TARGET_DIR/layout-corpus"`
  from this directory. With LC_GATE_SLOT set, append `-slot-$LC_GATE_SLOT`
  to the directory name. This separate regression check reads existing
  artifacts. It compares each listed source with the current checkout,
  checks that each body appears once in join order, and verifies shared
  declarations, both library formats and the Lean build commands.
* `./check.sh replay` runs the committed inputs on optimized native,
  sanitizer and Pilot builds, the portable tests on Wasm, and an owner
  lifecycle test through generated Rust bindings.
* `./check.sh` also regenerates the answers, requires byte equality, runs
  the stock and K-backed suites, compares child-process traces, challenges
  individual behaviors and writes [evidence.json](evidence.json). The
  default compares counts, failing names, exit codes and diagnostics in
  each suite. It rejects any mismatch or failed group check. Use
  `./check.sh strict` to require green stock tests as well. Both modes
  preserve the underlying failures and the rung 3 verdict.
* `./check.sh bench` prints nine alternating optimized blocks for the
  64-box comparison, including adapter packing and a Rust repeat and writes [bench.json](bench.json).
* For a changed frame module, run e.g. `oracle/mutate.sh geometry`.
  The fast stage replays only that module's recorded inputs. The wider
  replay runs on survivors. Each kmutate pass uses seed 1186, one worker
  and at most 40 faults per file. Results go under
  CARGO_TARGET_DIR/layout-corpus/audit. See mutation-survivors.tsv for
  unchanged semantics. For other groups use `oracle/sample.sh GROUP STEM` with one changed
  module at a time. Inline and shared modules have their own launchers.
  The [seeded index](oracle/seeded.json) binds the original deterministic
  faults to the tested inputs, compiled source text, result digests,
  compiler binary and both pins. The check always runs the positive
  replays and live oracles. A cached refusal never replaces those checks.
  The [selector record](inline/oracle/selector.json) includes the fast
  command and fallback inputs. Earlier compiler samples are historical.
  [The source index](mutation-pins.tsv) reports one sample per file.
  A later ledger sweep replaces the earlier two-fault sample for that
  file. The aggregate verifies both tables' hashes and the indexed K
  sources. Each group verifies the rest of its inputs. An inventory
  entry alone gives no credit for a changed dependency or test.

* `./shared/check.sh` calls the [shared operations](EXPORTS.md) through
  sibling imports on three K arms and Wasm. `./shared/check.sh replay cases`
  runs the case module alone. For the seeded sample use
  `LC_SAMPLE=3 ./shared/mutate.sh cases` with the changed module name.
  The initial property sample used four changes. [The gate log](shared/gates.tsv)
  records every publication. See [SEAMS.tsv](SEAMS.tsv) for adoption,
  [LEAD-NOTES.md](LEAD-NOTES.md) for clients and [NEEDS.md](NEEDS.md) for
  requirements on other crates. After updating shared/catalog.tsv and
  SEAMS.tsv, run `python3 -B oracle/interfaces.py` to regenerate the handoff.
* `./check.sh providers` borrows the [layout API modules](vendor/layout/api/shared)
  with the corpus job controller. Both the full and joined commands include
  the two protocol tests. [The evidence](providers.json) records all source
  digests and the native and Wasm builds.
* `./check.sh joined` stages the sibling tests, probes the 28 frozen records and six shared operation records, then builds
  the portable library in manifest order. The [native owner
  probe](shared/owner-imports.json) also checks each of the seven
  publisher modules separately. The full command runs every
  landed group script and stores the aggregate in [combined.json](combined.json).
* [Inline](inline/README.md) has a separate [coverage table](inline/coverage.csv)
  and [evidence](inline/evidence.json). Run `inline/check.sh` to regenerate
  and replay its independent Rust recordings. Root `build` compiles
  frames within the integrated K library. Root `replay` exercises them.
* Run `styles/check.sh`, `generator/check.sh`, `engine/check.sh`,
  `captures/check.sh`, `computed/check.sh`, `ledger/check.sh`,
  `controls/check.sh`, `blocks/check.sh`, `columns/check.sh`, `grid/check.sh`,
  `flex/check.sh`, `position/check.sh`, `replaced/check.sh` or
  `equivalence/check.sh` for
  the standalone behavior, native differential, Wasm and mutation checks.
  Each group keeps its local coverage, evidence and research beside the
  launcher. Optional `replay` uses the committed inputs only.
* After the full run, `python3 -B oracle/results.py` reconciles coverage,
  compiler pins, hashes, per-group test counts and [mutation samples](mutation-pins.tsv). It
  checks the recorded results, including a matched failure. Read the
  root exit code and `rung3` for the integration verdict.

The generator families document each call site in their own domain tables.
See [blocks](blocks/oracle/domains.py), [columns](columns/oracle/domains.py),
[grid](grid/oracle/domains.py), [flex](flex/oracle/domains.py),
[position](position/oracle/domains.py), [replaced](replaced/oracle/domains.py)
and [equivalence](equivalence/oracle/domains.py).
The table names each K function after its lc_GROUP_ prefix. The tree
dispatch tags are in the group overlay and research notes.
The standalone differential also runs with each generated sweep skipped
in turn. The declared whole-family interfaces below remain design targets
where Rust still builds the typed template.

## Implemented boundaries

The frames group owns frame construction, validation, ordered comparisons,
counts and display, seed selection and naming, authoring of the browser
page, the child operation state machine, signed JSON rows, overflow
projection, bar activation, and gutter placement. Only K advances a cursor
or publishes a length. The frame tape and bounded output conventions are
in PLAN.md. The declared constants BOTH and CORPORA are represented by
exclusive bounds on zero-based ordinals. The adapter preserves the Rust
types and static constants callers borrow.

A fresh LcMeasurements owner holds a dense table of ten-word readings
plus presence flags. Each layout round releases its own owner. K checks
the step, parent, shell index and optional measurement before posting.
An invalid extent or failed reservation publishes nothing. ABI session
handles, solver steps, process handles and I/O stay with the host. The
adapter marshals geometry and exposes recorded comparison work to the
Rust callback. It lends child descriptors in breadth-first order, with
the three overflow declarations taken from the kind-sorted property row.
K computes the values and publishes them in preorder.

The host performs spawn, write/close, and wait/read. K returns the next
operation, including a reap request after a failed write. The adapter
translates refusal to a Rust panic at the original boundary. The scripted
child runs only in the extra process test. It cannot certify Chrome.
The original suites run with their own ignored tests intact.

The inline group builds complete trees for 15 traversals and publishes
the shared columns. It owns page and font digests, name and digest
validation, row selection and sorted diagnostic excerpts. K schedules
job stepping and shaping delivery, filters already missing boxes and
writes block-rule witness rows. The adapter keeps the external engines,
document HTML, frame parser and browser I/O. The parent check runs both
the unchanged release suites and all 13 inline modules in debug mode.
See the [inline research](inline/research.md) for the boundaries.

K renders declaration values, simplifies properties and produces HTML.
Its generator constructs the ordered tree of each seed. The live style
writer still uses Rust. K builds and counts the three sets of keys for each population.
The engine bridge sends raw fragment, job and line events to K, which
selects continuation, reconstructs legacy ranges, rounds font and scroll
measurements, validates piece indices and publishes frames. Rust retains
the live solver, tree traversal, shaping and line attribution.

The [capture bridge](captures/research.md) passes request bytes, frame
fields, JSON and paired files to K. K schedules requests and batches,
decodes ordered frames and checks digest keys. A held-out span contains
32 hexadecimal bytes. K checks the span length in lc_capture_put and
the digits in lc_captures_is_digest. Rust executes the child and file
operations and still converts some JSON values.

The [computed-value bridge](computed/research.md) passes unmodified
browser values and engine text to K. K keeps repeated property names
in row order, expands repetitions and compares numbers and units before
formatting a disagreement. Rust still reads the engine fields. The
recorder uses a local response fixture for the disagreement loop.
The full adapter links every canonical module from shared/ once and uses
the captures Browser. Computed exercises its instrumented transport in
its own check. For documents too large for one arena see the paging
contract in [PLAN.md](PLAN.md#paged-document-rows).

The [ledger adapter](ledger/research.md) uses `lc_shape_key` for both
ledger shape modes and full cluster keys. It dispatches CLI requests with
`lc_main_run`, replays both floor grammars and materializes the edit
instructions from `lc_reduce_edits`. The original cluster provenance is
checked using the pinned source files. K also owns the outcome counters,
candidate order, representative HTML events and command status. The host
performs live I/O and invokes the external solver.

The [controls writer](controls/research.md) walks mixed text, span and
measured box events. The host serializes the individual JSON frame values
read by K. Axis extents share the engine implementation. See the local
coverage table for the templates and engine paths still in Rust.

The [flex draw adapter](flex/research.md) uses `lc_flex_draw` for the
standard and edge formats and `lc_flex_paragraph` for the paragraph
grammar. Run `./flex/check.sh removals` to invoke both ignored integration
targets. This command also records a current list of stale solver-removal
patterns and returns failure when either target fails. Run
`./flex/check.sh named` to test each remaining rule after an earlier
failure. It invokes the original seed runner on successive suffixes,
writes `flex/named.json` and preserves every failed rule.

The [position controls](position/research.md) use `lc_position_tree`
for complete templates, `lc_position_pattern` for expansion and
`lc_position_draw` for parsing. The string and node buffers belong to
the caller. A short destination yields an error and publishes no tree.

The [replaced-element constructors](replaced/research.md) return trees for
all ten families through the existing Node and Control transfer formats.
The [equivalence planner](equivalence/research.md) produces a preorder
map, span owners, block membership and a list of physical property edits.
The host applies the edits, calls the solver and formats diagnostic text.
K compares packed frames and reports the first differing box and field.

## Scaffolding

Physical lines under each oracle directory and its launcher follow. The
frames scripts include the root driver. The shared row counts sibling
tests and both shared launchers. Rust packing code is counted once with
the bridge. Scripts include inline Rust probe strings. Generated
bindings and vector data are excluded. No harness lines earn port credit.
Run `python3 -B oracle/counts.py` from this directory to refresh both tables.

| Group | Rust bridge | Rust oracle | K replay | Scripts |
|---|---:|---:|---:|---:|
| frames | 579 | 752 | 443 | 2,478 |
| styles | 312 | 182 | 62 | 68 |
| generator | 632 | 269 | 117 | 142 |
| engine | 261 | 332 | 143 | 187 |
| captures | 930 | 1,589 | 683 | 860 |
| computed | 260 | 1,829 | 461 | 728 |
| ledger | 241 | 2,640 | 973 | 979 |
| controls | 178 | 330 | 71 | 189 |
| inline | 648 | 286 | 263 | 753 |
| blocks | 38 | 40 | 69 | 249 |
| columns | 0 | 1 | 0 | 150 |
| grid | 0 | 1 | 22 | 146 |
| flex | 62 | 124 | 67 | 372 |
| position | 12 | 29 | 29 | 156 |
| replaced | 20 | 22 | 0 | 128 |
| equivalence | 59 | 233 | 80 | 157 |
| shared | 0 | 0 | 873 | 26 |

The full command also runs the debug-only
`scrollbar_measurement_observes_each_scroller_once_per_round` test after
the release suites. This uses the original block, grid and flex fixtures,
including their repeated-round negative controls.

## Interface by owner

A field list in parentheses maps in declaration order to the record, adjacent
storage spans or presence flags specified in the plan. Scalar and compound
CSS payloads use LcValue rows, with the property kind identifying the type.
For each Property variant the matching Kind has the same ordinal. One
CSS dispatcher handles the trait implementations. Control case builders
return ordered names and roots. Constants with data are immutable K tables.

| Rust module and item | K counterpart | State owner |
|---|---|---|
| `geometry::Frame (rect, scroll, port, text, pieces, fragments)` | `LcFrame` | frames |
| `geometry::Frame::new` | `lc_geometry_new` | frames |
| `geometry::Frame::inline` | `lc_geometry_inline` | frames |
| `geometry::Frames` | `LcFrame tape` | frames |
| `geometry::Difference (node, edge, expected, actual)` | `LcDifference` | frames |
| `geometry::Comparison (difference, unpublished)` | `LcComparison` | frames |
| `geometry::compare` | `lc_geometry_compare` | frames |
| `geometry::compare_all` | `lc_geometry_compare_all` | frames |
| `geometry::unpublished_in` | `lc_geometry_unpublished_in` | frames |
| `geometry::Difference::fmt` | `lc_geometry_format` | frames |
| `ranges::Set` | `u32 (0, 1)` | frames |
| `ranges::Set::BOTH` | `LC_RANGES_BOTH` | frames |
| `ranges::Set::name` | `lc_ranges_set_name` | frames |
| `ranges::Corpus (family)` | `LcCorpus` | frames |
| `ranges::PER_FAMILY` | `LC_RANGES_PER_FAMILY` | frames |
| `ranges::LEGACY` | `LC_RANGES_LEGACY` | frames |
| `ranges::CORPORA` | `LC_RANGES_CORPORA` | frames |
| `ranges::Corpus::current` | `lc_ranges_current` | frames |
| `ranges::Corpus::captures_column_fragments` | `lc_ranges_captures_column_fragments` | frames |
| `ranges::Corpus::len` | `lc_ranges_len` | frames |
| `ranges::Corpus::seeds` | `lc_ranges_seeds` | frames |
| `ranges::Corpus::families` | `lc_ranges_families` | frames |
| `ranges::Corpus::containing` | `lc_ranges_containing` | frames |
| `ranges::Corpus::for_seed` | `lc_ranges_for_seed` | frames |
| `ranges::Corpus::file` | `lc_ranges_file` | frames |
| `ranges::seeds` | `lc_ranges_seed_at` | frames |
| `ranges::selected` | `lc_ranges_selected` | frames |
| `ranges::Corpus::fmt` | `lc_ranges_name` | frames |
| `scroll_hosts::Measurements` | `LcMeasurements` | frames |
| `scroll_hosts::Measurements::observe` | `LcMeasurements.observe` | frames |
| `scroll_hosts::Measurements::agrees` | `LcMeasurements.agrees` | frames |
| `scroll_hosts::Measurements::work` | `LcMeasurements.work` | frames |
| `scroll_hosts::policies` | `lc_scroll_hosts_policies` | frames |
| `scroll_hosts::initial` | `lc_scroll_hosts_initial` | frames |
| `scroll_hosts::overflows` | `lc_scroll_hosts_overflows` | frames |
| `scroll_hosts::activate` | `lc_scroll_hosts_activate` | frames |
| `scroll_hosts::gutters` | `lc_scroll_hosts_gutters` | frames |
| `scroll_hosts::OBSERVATION` | `LC_SCROLL_HOSTS_OBSERVATION` | frames |
| `scroll_hosts::measured_gutters` | `lc_scroll_hosts_measured_gutters` | frames |
| `box_page::page` | `lc_box_page_page` | frames |
| `box_page::read` | `lc_box_page_next`, `lc_box_page_read` | frames |
| `property::Css` | `lc_property_css` | styles |
| `property::ColumnCount` | `LcValue (ColumnCount)` | styles |
| `property::Columns` | `LcValue (Columns)` | styles |
| `property::ColumnFill` | `LcValue (ColumnFill)` | styles |
| `property::BreakBetween` | `LcValue (BreakBetween)` | styles |
| `property::BreakInside` | `LcValue (BreakInside)` | styles |
| `property::DecorationBreak` | `LcValue (DecorationBreak)` | styles |
| `property::ColumnSpan` | `LcValue (ColumnSpan)` | styles |
| `property::ColumnRule` | `LcValue (ColumnRule)` | styles |
| `property::Vertical` | `LcValue (Vertical)` | styles |
| `property::Length::engine` | `lc_property_length_engine` | styles |
| `property::Size::engine` | `lc_property_size_engine` | styles |
| `property::Extent::engine` | `lc_property_extent_engine` | styles |
| `property::Length::inexact_percent` | `lc_property_length_inexact_percent` | styles |
| `property::Size::inexact_percent` | `lc_property_size_inexact_percent` | styles |
| `property::Extent::inexact_percent` | `lc_property_extent_inexact_percent` | styles |
| `property::Length::is_zero` | `lc_property_length_is_zero` | styles |
| `property::Size::is_zero` | `lc_property_size_is_zero` | styles |
| `property::Extent::is_zero` | `lc_property_extent_is_zero` | styles |
| `property::Maximum` | `LcValue (Maximum)` | styles |
| `property::Factor` | `LcValue (Factor)` | styles |
| `property::Ratio` | `LcValue (Ratio)` | styles |
| `property::Ratio::new` | `lc_property_ratio_new` | styles |
| `property::authored` | `lc_property_authored` | styles |
| `property::Floor` | `LcValue (Floor)` | styles |
| `property::Breadth` | `LcValue (Breadth)` | styles |
| `property::Breadth::AUTO` | `lc_property_breadth_auto` | styles |
| `property::Breadth::MIN_CONTENT` | `lc_property_breadth_min_content` | styles |
| `property::Breadth::MAX_CONTENT` | `lc_property_breadth_max_content` | styles |
| `property::Breadth::fr` | `lc_property_breadth_fr` | styles |
| `property::Breadth::length` | `lc_property_breadth_length` | styles |
| `property::Track` | `LcValue (Track)` | styles |
| `property::Track::fixed` | `lc_property_track_fixed` | styles |
| `property::NonEmpty` | `LcValue (NonEmpty)` | styles |
| `property::NonEmpty::one` | `lc_property_one` | styles |
| `property::NonEmpty::items` | `lc_property_items` | styles |
| `property::Template` | `LcValue (Template)` | styles |
| `property::Template::tracks` | `lc_property_template_tracks` | styles |
| `property::Template::lengths` | `lc_property_template_lengths` | styles |
| `property::Line` | `LcValue (Line)` | styles |
| `property::Line::line` | `lc_property_line_line` | styles |
| `property::Line::span` | `lc_property_line_span` | styles |
| `property::Place` | `LcValue (Place)` | styles |
| `property::Justify` | `LcValue (Justify)` | styles |
| `property::JustifySelf` | `LcValue (JustifySelf)` | styles |
| `property::LengthMath` | `LcValue (LengthMath)` | styles |
| `property::Property` | `LcProperty` | styles |
| `property::Kind` | `LcProperty.kind` | styles |
| `property::Property::kind` | `lc_property_kind` | styles |
| `property::Property::declaration` | `lc_property_declaration` | styles |
| `property::Property::accepted_by_pinned_browser` | `lc_property_accepted_by_pinned_browser` | styles |
| `property::Property::requires_layout_context` | `lc_property_requires_layout_context` | styles |
| `property::Property::has_engine_projection` | `lc_property_has_engine_projection` | styles |
| `property::Property::apply` | `lc_property_apply` | styles |
| `property::Property::samples` | `lc_property_samples` | styles |
| `property::Border` | `LcValue (Border)` | styles |
| `property::Property::percentage` | `lc_property_percentage` | styles |
| `property::Property::simpler` | `lc_property_simpler` | styles |
| `property::Property::inexact_percent` | `lc_property_inexact_percent` | styles |
| `property::Css::css` | `lc_property_css` | styles |
| `property::Length` | `LcValue (Length)` | styles |
| `property::Size` | `LcValue (Size)` | styles |
| `property::Extent` | `LcValue (Extent)` | styles |
| `property::Property::Display / Kind::Display` | `LcProperty.kind = 0` | styles |
| `property::Property::Position / Kind::Position` | `LcProperty.kind = 1` | styles |
| `property::Property::WritingMode / Kind::WritingMode` | `LcProperty.kind = 2` | styles |
| `property::Property::Direction / Kind::Direction` | `LcProperty.kind = 3` | styles |
| `property::Property::BoxSizing / Kind::BoxSizing` | `LcProperty.kind = 4` | styles |
| `property::Property::Width / Kind::Width` | `LcProperty.kind = 5` | styles |
| `property::Property::Height / Kind::Height` | `LcProperty.kind = 6` | styles |
| `property::Property::MinWidth / Kind::MinWidth` | `LcProperty.kind = 7` | styles |
| `property::Property::MinHeight / Kind::MinHeight` | `LcProperty.kind = 8` | styles |
| `property::Property::MaxWidth / Kind::MaxWidth` | `LcProperty.kind = 9` | styles |
| `property::Property::MaxHeight / Kind::MaxHeight` | `LcProperty.kind = 10` | styles |
| `property::Property::MarginTop / Kind::MarginTop` | `LcProperty.kind = 11` | styles |
| `property::Property::MarginRight / Kind::MarginRight` | `LcProperty.kind = 12` | styles |
| `property::Property::MarginBottom / Kind::MarginBottom` | `LcProperty.kind = 13` | styles |
| `property::Property::MarginLeft / Kind::MarginLeft` | `LcProperty.kind = 14` | styles |
| `property::Property::PaddingTop / Kind::PaddingTop` | `LcProperty.kind = 15` | styles |
| `property::Property::PaddingRight / Kind::PaddingRight` | `LcProperty.kind = 16` | styles |
| `property::Property::PaddingBottom / Kind::PaddingBottom` | `LcProperty.kind = 17` | styles |
| `property::Property::PaddingLeft / Kind::PaddingLeft` | `LcProperty.kind = 18` | styles |
| `property::Property::BorderTop / Kind::BorderTop` | `LcProperty.kind = 19` | styles |
| `property::Property::BorderRight / Kind::BorderRight` | `LcProperty.kind = 20` | styles |
| `property::Property::BorderBottom / Kind::BorderBottom` | `LcProperty.kind = 21` | styles |
| `property::Property::BorderLeft / Kind::BorderLeft` | `LcProperty.kind = 22` | styles |
| `property::Property::Top / Kind::Top` | `LcProperty.kind = 23` | styles |
| `property::Property::Right / Kind::Right` | `LcProperty.kind = 24` | styles |
| `property::Property::Bottom / Kind::Bottom` | `LcProperty.kind = 25` | styles |
| `property::Property::Left / Kind::Left` | `LcProperty.kind = 26` | styles |
| `property::Property::Overflow / Kind::Overflow` | `LcProperty.kind = 27` | styles |
| `property::Property::OverflowX / Kind::OverflowX` | `LcProperty.kind = 28` | styles |
| `property::Property::OverflowY / Kind::OverflowY` | `LcProperty.kind = 29` | styles |
| `property::Property::Float / Kind::Float` | `LcProperty.kind = 30` | styles |
| `property::Property::Clear / Kind::Clear` | `LcProperty.kind = 31` | styles |
| `property::Property::FlexDirection / Kind::FlexDirection` | `LcProperty.kind = 32` | styles |
| `property::Property::FlexWrap / Kind::FlexWrap` | `LcProperty.kind = 33` | styles |
| `property::Property::FlexGrow / Kind::FlexGrow` | `LcProperty.kind = 34` | styles |
| `property::Property::FlexShrink / Kind::FlexShrink` | `LcProperty.kind = 35` | styles |
| `property::Property::FlexBasis / Kind::FlexBasis` | `LcProperty.kind = 36` | styles |
| `property::Property::Order / Kind::Order` | `LcProperty.kind = 37` | styles |
| `property::Property::JustifyContent / Kind::JustifyContent` | `LcProperty.kind = 38` | styles |
| `property::Property::AlignItems / Kind::AlignItems` | `LcProperty.kind = 39` | styles |
| `property::Property::AlignSelf / Kind::AlignSelf` | `LcProperty.kind = 40` | styles |
| `property::Property::AlignContent / Kind::AlignContent` | `LcProperty.kind = 41` | styles |
| `property::Property::JustifyItems / Kind::JustifyItems` | `LcProperty.kind = 42` | styles |
| `property::Property::JustifySelf / Kind::JustifySelf` | `LcProperty.kind = 43` | styles |
| `property::Property::ColumnGap / Kind::ColumnGap` | `LcProperty.kind = 44` | styles |
| `property::Property::ColumnCount / Kind::ColumnCount` | `LcProperty.kind = 45` | styles |
| `property::Property::ColumnWidth / Kind::ColumnWidth` | `LcProperty.kind = 46` | styles |
| `property::Property::Columns / Kind::Columns` | `LcProperty.kind = 47` | styles |
| `property::Property::ColumnFill / Kind::ColumnFill` | `LcProperty.kind = 48` | styles |
| `property::Property::ColumnSpan / Kind::ColumnSpan` | `LcProperty.kind = 49` | styles |
| `property::Property::ColumnRule / Kind::ColumnRule` | `LcProperty.kind = 50` | styles |
| `property::Property::BreakBefore / Kind::BreakBefore` | `LcProperty.kind = 51` | styles |
| `property::Property::BreakAfter / Kind::BreakAfter` | `LcProperty.kind = 52` | styles |
| `property::Property::BreakInside / Kind::BreakInside` | `LcProperty.kind = 53` | styles |
| `property::Property::Orphans / Kind::Orphans` | `LcProperty.kind = 54` | styles |
| `property::Property::Widows / Kind::Widows` | `LcProperty.kind = 55` | styles |
| `property::Property::DecorationBreak / Kind::DecorationBreak` | `LcProperty.kind = 56` | styles |
| `property::Property::RowGap / Kind::RowGap` | `LcProperty.kind = 57` | styles |
| `property::Property::AspectRatio / Kind::AspectRatio` | `LcProperty.kind = 58` | styles |
| `property::Property::GridColumns / Kind::GridColumns` | `LcProperty.kind = 59` | styles |
| `property::Property::GridRows / Kind::GridRows` | `LcProperty.kind = 60` | styles |
| `property::Property::GridAutoColumns / Kind::GridAutoColumns` | `LcProperty.kind = 61` | styles |
| `property::Property::GridAutoRows / Kind::GridAutoRows` | `LcProperty.kind = 62` | styles |
| `property::Property::GridAutoFlow / Kind::GridAutoFlow` | `LcProperty.kind = 63` | styles |
| `property::Property::GridColumnStart / Kind::GridColumnStart` | `LcProperty.kind = 64` | styles |
| `property::Property::GridColumnEnd / Kind::GridColumnEnd` | `LcProperty.kind = 65` | styles |
| `property::Property::GridRowStart / Kind::GridRowStart` | `LcProperty.kind = 66` | styles |
| `property::Property::GridRowEnd / Kind::GridRowEnd` | `LcProperty.kind = 67` | styles |
| `property::Property::Clamp / Kind::Clamp` | `LcProperty.kind = 68` | styles |
| `property::Property::LegacyClamp / Kind::LegacyClamp` | `LcProperty.kind = 69` | styles |
| `property::Property::LegacyVertical / Kind::LegacyVertical` | `LcProperty.kind = 70` | styles |
| `property::Property::LegacyBox / Kind::LegacyBox` | `LcProperty.kind = 71` | styles |
| `property::Property::NamedColumns / Kind::NamedColumns` | `LcProperty.kind = 72` | styles |
| `property::Property::NamedColumn / Kind::NamedColumn` | `LcProperty.kind = 73` | styles |
| `property::Property::NamedColumnEnd / Kind::NamedColumnEnd` | `LcProperty.kind = 74` | styles |
| `property::Property::NamedAreas / Kind::NamedAreas` | `LcProperty.kind = 75` | styles |
| `property::Property::NamedArea / Kind::NamedArea` | `LcProperty.kind = 76` | styles |
| `property::Property::MathWidth / Kind::MathWidth` | `LcProperty.kind = 77` | styles |
| `property::Property::FontSize / Kind::FontSize` | `LcProperty.kind = 78` | styles |
| `property::Property::LineHeight / Kind::LineHeight` | `LcProperty.kind = 79` | styles |
| `property::Property::WhiteSpace / Kind::WhiteSpace` | `LcProperty.kind = 80` | styles |
| `property::Property::TextAlign / Kind::TextAlign` | `LcProperty.kind = 81` | styles |
| `property::Property::OverflowWrap / Kind::OverflowWrap` | `LcProperty.kind = 82` | styles |
| `property::Property::WordBreak / Kind::WordBreak` | `LcProperty.kind = 83` | styles |
| `property::Property::VerticalAlign / Kind::VerticalAlign` | `LcProperty.kind = 84` | styles |
| `property::Property::TextWrap / Kind::TextWrap` | `LcProperty.kind = 85` | styles |
| `document::VIEWPORT` | `LC_DOCUMENT_VIEWPORT` | styles |
| `document::Element` | `LcNode.element` | styles |
| `document::Element::image` | `lc_document_image` | styles |
| `document::Element::pixels` | `lc_document_pixels` | styles |
| `document::Element::tag` | `lc_document_tag` | styles |
| `document::Element::is_replaced` | `lc_document_is_replaced` | styles |
| `document::Element::leaf_metrics` | `lc_document_leaf_metrics` | styles |
| `document::Node (reduction_id, element, properties, text, children)` | `LcNode` | styles |
| `document::Node::with` | `lc_document_with` | styles |
| `document::Node::set` | `lc_document_set` | styles |
| `document::Node::get` | `lc_document_get` | styles |
| `document::Node::computed` | `lc_document_computed` | styles |
| `document::Node::display` | `lc_document_display` | styles |
| `document::Node::count` | `lc_document_count` | styles |
| `document::Node::html` | `lc_document_html` | styles |
| `document::Node::browser_html` | `lc_document_browser_html` | styles |
| `document::Node::browser_html_as` | `lc_document_browser_html_as` | styles |
| `document::viewport` | `lc_document_viewport` | styles |
| `document::control_document` | `lc_document_control_document` | styles |
| `generate::Family` | `u32 (0..18)` | generator |
| `generate::Family::LEGACY` | `lc_ranges_families` | generator |
| `generate::Family::minimum_admitted` | `lc_generate_minimum` | generator |
| `generate::Family::refusal` | `lc_generate_refusal` | generator |
| `generate::Family::for_seed` | `lc_generate_family` | generator |
| `generate::generate` | `lc_generate_generate` | generator |
| `generate::style_families::probe_refusal` | `lc_generate_probe_refusal` | generator |
| `generate::Family::strata` | `lc_generate_strata` | generator |
| `generate::stratum` | `lc_generate_stratum` | generator |
| `generate::variety` | `lc_generate_population` | generator |
| `generate::Family::fmt` | `lc_generate_family_name` | generator |
| `scenarios::WRAPPING` | `LC_SCENARIOS_WRAPPING` | generator |
| `scenarios::wrapping` | `lc_scenarios_wrapping` | generator |
| `scenarios::INLINE` | `LC_SCENARIOS_INLINE` | generator |
| `scenarios::inline` | `lc_scenarios_inline` | generator |
| `scenarios::FLOATS` | `LC_SCENARIOS_FLOATS` | generator |
| `scenarios::floats` | `lc_scenarios_floats` | generator |
| `scenarios::SCROLL` | `LC_SCENARIOS_SCROLL` | generator |
| `scenarios::THRESHOLDS` | `LC_SCENARIOS_THRESHOLDS` | generator |
| `scenarios::scroll` | `lc_scenarios_scroll` | generator |
| `scenarios::MARGINS` | `LC_SCENARIOS_MARGINS` | generator |
| `scenarios::margins` | `lc_scenarios_margins` | generator |
| `scenarios::SIZING` | `LC_SCENARIOS_SIZING` | generator |
| `scenarios::sizing` | `lc_scenarios_sizing` | generator |
| `scenarios::REPLACED` | `LC_SCENARIOS_REPLACED` | generator |
| `scenarios::replaced` | `lc_scenarios_replaced` | generator |
| `scenarios::DEEP` | `LC_SCENARIOS_DEEP` | generator |
| `scenarios::deep` | `lc_scenarios_deep` | generator |
| `style_families::CLAMP` | `LC_STYLE_FAMILIES_CLAMP` | generator |
| `style_families::BUTTON` | `LC_STYLE_FAMILIES_BUTTON` | generator |
| `style_families::GRID` | `LC_STYLE_FAMILIES_GRID` | generator |
| `style_families::MATH` | `LC_STYLE_FAMILIES_MATH` | generator |
| `style_families::probe_refusal` | `lc_generate_probe_refusal` | generator |
| `style_families::document` | `lc_style_families_document` | generator |
| `columns::STRATA` | `LC_COLUMNS_STRATA` | generator |
| `columns::document` | `lc_columns_document` | generator |
| `lines::Paragraph` | `LcParagraph` | engine |
| `lines::paragraphs` | `lc_lines_paragraphs` | engine |
| `lines::owners` | `lc_lines_owners` | engine |
| `lines::attribute` | `lc_lines_attribute` | engine |
| `lines_legacy::candidates` | `lc_lines_legacy_candidates` | engine |
| `lines_legacy::Paragraph::candidates` | `lc_lines_legacy_window` | engine |
| `lines_legacy::Paragraph::legacy_ranges` | `lc_lines_legacy_ranges` | engine |
| `engine::Reading` | `LcReading` | engine |
| `engine::Seeds (current, glyphs, source_lines, metrics, panicking_solver, slices, shift, extra_fragment, line_shift, never_activates, overflow_bias, swap_piece_indices, math_argument, no_clamp, no_fit, no_alignment, percent_calc, host_work, repeat_round, omitted)` | `LcSeeds` | engine |
| `engine::read` | `lc_engine_read` | engine |
| `engine::read_for` | `lc_engine_read_for` | engine |
| `engine::read_seeded_for` | `lc_engine_read_seeded_for` | engine |
| `engine::read_with_gutters` | `lc_engine_read_with_gutters` | engine |
| `engine::read_seeded` | `lc_engine_read_seeded` | engine |
| `engine::overflow_directions` | `lc_engine_overflow_directions` | engine |
| `engine::browser_pixels` | `lc_engine_browser_pixels` | engine |
| `engine::line_extent` | `lc_engine_line_extent` | engine |
| `engine::face_metrics` | `lc_engine_face_metrics` | engine |
| `browser::Browser` | `LcRequest + LcCompletion` | captures |
| `browser::Browser::start` | `lc_browser_start` | captures |
| `browser::Browser::start_for` | `lc_browser_start_for` | captures |
| `browser::Browser::computed` | `lc_browser_computed` | captures |
| `browser::Browser::capture` | `lc_browser_capture` | captures |
| `browser::Browser::capture_percent_calc` | `lc_browser_capture_percent_calc` | captures |
| `browser::Browser::capture_candidates` | `lc_browser_capture_candidates` | captures |
| `browser::frame` | `lc_browser_frame` | captures |
| `captures::BATCH` | `LC_CAPTURES_BATCH` | captures |
| `captures::Expected` | `LcCapture.expected` | captures |
| `captures::Capture` | `LcCapture` | captures |
| `captures::data_path` | `lc_captures_data_path` | captures |
| `captures::path` | `lc_captures_path` | captures |
| `captures::hex` | `lc_captures_hex` | captures |
| `captures::document_digest` | `lc_captures_digest` | captures |
| `captures::frames_digest` | `lc_captures_digest or lc_captures_hex` | captures |
| `captures::is_digest` | `lc_captures_is_digest` | captures |
| `captures::load_both` | `lc_captures_load_both` | captures |
| `captures::load` | `lc_captures_load` | captures |
| `captures::parse_both` | `lc_captures_pair plus Rust row loop` | captures |
| `captures::parse_frames` | `lc_captures_parse_frames` | captures |
| `captures::render_frames` | `lc_captures_render_frames` | captures |
| `captures::compared` | `lc_captures_render_frames (compared)` | captures |
| `captures::atomic_write` | `lc_captures_atomic_write` | captures |
| `captures::record` | `lc_captures_record` | captures |
| `captures::SAMPLE_PER_FAMILY` | `LC_CAPTURES_SAMPLE_PER_FAMILY` | captures |
| `captures::ROTATIONS` | `LC_CAPTURES_ROTATIONS` | captures |
| `captures::sample` | `lc_captures_sample` | captures |
| `captures::validate_sample` | `lc_captures_validate_sample` | captures |
| `captures::rotation` | `lc_captures_rotation` | captures |
| `computed::ROWS` | `LC_COMPUTED_ROWS` | computed |
| `computed::names` | `lc_computed_names` | computed |
| `computed::engine` | `lc_computed_engine` | computed |
| `computed::browser` | `lc_computed_browser` | computed |
| `computed::agree` | `lc_computed_agree` | computed |
| `computed::percentage_failures` | `lc_computed_percentage_failures` | computed |
| `computed::written_percentage` | `lc_computed_written_percentage` | computed |
| `computed::binary_fraction_percentage` | `lc_computed_binary_fraction_percentage` | computed |
| `ledger::Outcome` | `LcOutcome` | ledger |
| `ledger::Outcome::from_reading` | `lc_ledger_from_reading` | ledger |
| `ledger::STRATA` | `LC_LEDGER_STRATA` | ledger |
| `ledger::strata` | `lc_ledger_strata` | ledger |
| `ledger::shape` | `lc_shape_key` | ledger |
| `ledger::recoverable` | `lc_ledger_recoverable` | ledger |
| `ledger::scored` | `lc_ledger_scored` | ledger |
| `ledger::verify` | `lc_ledger_verify` | ledger |
| `ledger::refresh` | `lc_ledger_refresh` | ledger |
| `representatives::verify` | `lc_representatives_verify` | ledger |
| `reduce::Reduced` | `LcReduced` | ledger |
| `reduce::inspect` | `lc_reduce_inspect` | ledger |
| `reduce::one` | `lc_reduce_one` | ledger |
| `reduce::all` | `lc_reduce_all` | ledger |
| `reduce::verify_clusters` | `lc_reduce_verify_clusters` | ledger |
| `shape::key` | `lc_shape_key` | ledger |
| `main::run / main` | `lc_run / host exit` | ledger |
| `controls::mod::Extra` | `LcExtra` | controls |
| `controls::mod::Part` | `LcPart` | controls |
| `controls::mod::C (span, properties, extra, parts)` | `LcBox` | controls |
| `controls::mod::C::div` | `lc_controls_mod_div` | controls |
| `controls::mod::C::span` | `lc_controls_mod_span` | controls |
| `controls::mod::C::p` | `lc_controls_mod_p` | controls |
| `controls::mod::C::x` | `lc_controls_mod_x` | controls |
| `controls::mod::C::text` | `lc_controls_mod_text` | controls |
| `controls::mod::C::child` | `lc_controls_mod_child` | controls |
| `controls::mod::C::children` | `lc_controls_mod_children` | controls |
| `controls::mod::C::count` | `lc_controls_mod_count` | controls |
| `controls::mod::C::browser_html` | `lc_controls_mod_browser_html` | controls |
| `controls::mod::Control (family, name, root, job_root)` | `LcControl` | controls |
| `controls::mod::families::all` | `lc_controls_families_all` | controls |
| `controls::client::Client` | `LcRequest + LcCompletion` | controls |
| `controls::client::Client::start` | `lc_controls_client_start` | controls |
| `controls::client::Client::start_with` | `lc_controls_client_start_with` | controls |
| `controls::client::Client::intervals` | `lc_controls_client_intervals` | controls |
| `controls::client::Client::capture` | `lc_controls_client_capture` | controls |
| `controls::client::frame` | `lc_controls_client_frame` | controls |
| `controls::read::read` | `lc_controls_read_read` | controls |
| `controls::read::read_with` | `lc_controls_read_read_with` | controls |
| `controls::read::read_paths` | `lc_controls_read_read_paths` | controls |
| `controls::read::layout` | `lc_controls_read_layout` | controls |
| `controls::families::all` | `lc_controls_families_all` | controls |
| `controls::tests::captures_for` | `lc_controls_tests_captures_for` | controls |
| `controls::tests::browser_captures` | `lc_controls_tests_browser_captures` | controls |
| `controls::tests::ledger_for` | `lc_controls_tests_ledger_for` | controls |
| `controls::flex_keywords::Dimension` | `LcExtra.a` | controls |
| `controls::flex_keywords::Dimension::css` | `lc_controls_flex_keywords_css` | controls |
| `controls::flex_keywords::Dimension::apply` | `lc_controls_flex_keywords_apply` | controls |
| `controls::inline::harness` | `lc_controls_inline_harness` | inline |
| `controls::inline::span` | `lc_controls_inline_span` | inline |
| `controls::inline::pieces` | `lc_controls_inline_pieces` | inline |
| `controls::inline::browser_matches_capture` | `lc_controls_inline_browser_matches_capture` | inline |
| `controls::inline::browser_matches_capture_for` | `lc_controls_inline_browser_matches_capture_for` | inline |
| `controls::inline::compare` | `lc_controls_inline_compare` | inline |
| `controls::inline::control_digest` | `lc_inline_digest_inputs`, `lc_control_digest_kind` | inline |
| `controls::inline::compare_with_digest` | `lc_controls_inline_compare_with_digest` | inline |
| `controls::inline::matches_kept` | `lc_controls_inline_matches_kept` | inline |
| `controls::inline::matches_browser` | `lc_controls_inline_matches_browser` | inline |
| `controls::paragraph_edges::FAMILY` | `LC_CONTROLS_PARAGRAPH_EDGES_FAMILY` | inline |
| `controls::paragraph_edges::PLACES` | `LC_CONTROLS_PARAGRAPH_EDGES_PLACES` | inline |
| `controls::paragraph_edges::digest` | `lc_controls_paragraph_edges_digest` | inline |
| `controls::seeds::frames` | `lc_controls_seeds_frames` | inline |
| `controls::seeds::frames_omitting` | `lc_controls_seeds_frames_omitting` | inline |
| `controls::seeds::omitting` | `lc_controls_seeds_omitting` | inline |
| `controls::seeds::turns` | `lc_controls_seeds_turns` | inline |
| `controls::seeds::turns_exactly` | `lc_controls_seeds_turns_exactly` | inline |
| `controls::seeds::turned_rows` | `lc_controls_seeds_turned_rows` | inline |
| `controls::repairs::FAMILY` | `LC_CONTROLS_REPAIRS_FAMILY` | inline |
| `controls::repairs::controls` | `lc_controls_repairs_controls` | inline |
| `controls::bidi_pieces::controls` | `lc_controls_bidi_pieces_controls` | inline |
| `controls::bidi_wrap::controls` | `lc_controls_bidi_wrap_controls` | inline |
| `controls::justify_spaces::controls` | `lc_controls_justify_spaces_controls` | inline |
| `controls::leading::controls` | `lc_controls_leading_controls` | inline |
| `controls::leading::mixed` | `lc_controls_leading_mixed` | inline |
| `controls::trailing_space::controls` | `lc_controls_trailing_space_controls` | inline |
| `controls::vertical_align::controls` | `lc_controls_vertical_align_controls` | inline |
| `controls::wrapping::pre_wrap` | `lc_controls_wrapping_pre_wrap` | inline |
| `controls::wrapping::justify` | `lc_controls_wrapping_justify` | inline |
| `controls::wrapping::long_words` | `lc_controls_wrapping_long_words` | inline |
| `controls::wrapping::last_space` | `lc_controls_wrapping_last_space` | inline |
| `controls::aligned_collapse::FAMILY` | `LC_CONTROLS_ALIGNED_COLLAPSE_FAMILY` | blocks |
| `controls::aligned_collapse::controls` | `lc_controls_aligned_collapse_controls` | blocks |
| `controls::block_justify::block_justify` | `lc_controls_block_justify_block_justify` | blocks |
| `controls::button_box::buttons` | `lc_controls_button_box_buttons` | blocks |
| `controls::clamp::clamps` | `lc_controls_clamp_clamps` | blocks |
| `controls::clearance_nested::controls` | `lc_controls_clearance_nested_controls` | blocks |
| `controls::floats::block_bands` | `lc_controls_floats_block_bands` | blocks |
| `controls::floats::empty_offers` | `lc_controls_floats_empty_offers` | blocks |
| `controls::floats::cleared_empty` | `lc_controls_floats_cleared_empty` | blocks |
| `controls::floats::cleared_parent_with_negative_child` | `lc_controls_floats_cleared_parent_with_negative_child` | blocks |
| `controls::margins::controls` | `lc_blocks_margin_case(false, index, dst)` | blocks |
| `controls::margins::scroll_controls` | `lc_blocks_margin_case(true, index, dst)` | blocks |
| `controls::rtl_overflow::OVERFLOWING` | `LC_CONTROLS_RTL_OVERFLOW_OVERFLOWING` | blocks |
| `controls::rtl_overflow::overflowing` | `lc_controls_rtl_overflow_overflowing` | blocks |
| `controls::rtl_placement::PLACEMENT` | `LC_CONTROLS_RTL_PLACEMENT_PLACEMENT` | blocks |
| `controls::rtl_placement::placement` | `lc_controls_rtl_placement_placement` | blocks |
| `controls::style_support::buttons` | `lc_controls_style_support_buttons` | blocks |
| `controls::style_support::named_grid_lines` | `lc_controls_style_support_named_grid_lines` | blocks |
| `controls::style_support::length_math` | `lc_controls_style_support_length_math` | blocks |
| `controls::column_nested::nested` | `lc_controls_column_nested_nested` | columns |
| `controls::column_nested::lines` | `lc_controls_column_nested_lines` | columns |
| `controls::column_nested::placed` | `lc_controls_column_nested_placed` | columns |
| `controls::column_nested::spanners` | `lc_controls_column_nested_spanners` | columns |
| `controls::column_nested::balanced` | `lc_controls_column_nested_balanced` | columns |
| `controls::column_nested::composed` | `lc_controls_column_nested_composed` | columns |
| `controls::column_nested::rows_side_by_side` | `lc_controls_column_nested_rows_side_by_side` | columns |
| `controls::column_short::differing` | `lc_controls_column_short_differing` | columns |
| `controls::column_short::compare_as` | `lc_controls_column_short_compare_as` | columns |
| `controls::columns::sizing` | `lc_controls_columns_sizing` | columns |
| `controls::columns::balancing` | `lc_controls_columns_balancing` | columns |
| `controls::columns::boundaries` | `lc_controls_columns_boundaries` | columns |
| `controls::grid_positioned_padded::controls` | `lc_controls_grid_positioned_padded_controls` | grid |
| `controls::grid_ratio_heights::controls` | `lc_controls_grid_ratio_heights_controls` | grid |
| `controls::grid_static_rtl::controls` | `lc_controls_grid_static_rtl_controls` | grid |
| `controls::grid_stretch::controls` | `lc_controls_grid_stretch_controls` | grid |
| `controls::grid_track_minimum::controls` | `lc_controls_grid_track_minimum_controls` | grid |
| `controls::flex_column_ratio::controls` | `lc_controls_flex_column_ratio_controls` | flex |
| `controls::scroll_flex::controls` | `lc_controls_scroll_flex_controls` | flex |
| `controls::scroll_measure::controls` | `lc_controls_scroll_measure_controls` | flex |
| `controls::overflow_projection::cases` | `lc_controls_overflow_projection_cases` | flex |
| `controls::static_alignment::alignments` | `lc_controls_static_alignment_alignments` | position |
| `controls::static_alignment::positioned_wrappers` | `lc_controls_static_alignment_positioned_wrappers` | position |
| `controls::static_alignment::ends` | `lc_controls_static_alignment_ends` | position |
| `controls::static_position::STATIC` | `LC_CONTROLS_STATIC_POSITION_STATIC` | position |
| `controls::static_position::static_positions` | `lc_controls_static_position_static_positions` | position |
| `controls::cyclic_leaf::controls` | `lc_controls_cyclic_leaf_controls` | replaced |
| `controls::cyclic_minimum::controls` | `lc_controls_cyclic_minimum_controls` | replaced |
| `controls::cyclic_preferred::controls` | `lc_controls_cyclic_preferred_controls` | replaced |
| `controls::positioned_ratio::controls` | `lc_controls_positioned_ratio_controls` | replaced |
| `controls::svg_default::controls` | `lc_controls_svg_default_controls` | replaced |
| `controls::equivalent::Rule` | `LcTurn.rule` | equivalence |
| `controls::equivalent::RULES` | `LC_CONTROLS_EQUIVALENT_RULES` | equivalence |
| `controls::equivalent::check` | `lc_controls_equivalent_check` | equivalence |
| `controls::equivalent::mirror` | `lc_controls_equivalent_mirror` | equivalence |
| `controls::every_solver::positioned` | `lc_controls_every_solver_positioned` | equivalence |
| `controls::every_solver::justified` | `lc_controls_every_solver_justified` | equivalence |
| `controls::every_solver::fit` | `lc_controls_every_solver_fit` | equivalence |
| `controls::every_solver::mirrored` | `lc_controls_every_solver_mirrored` | equivalence |
| `controls::every_solver::offer_change` | `lc_controls_every_solver_offer_change` | equivalence |
| `controls::every_solver::line_end_in_border` | `lc_controls_every_solver_line_end_in_border` | equivalence |
| `controls::every_solver::cyclic` | `lc_controls_every_solver_cyclic` | equivalence |
