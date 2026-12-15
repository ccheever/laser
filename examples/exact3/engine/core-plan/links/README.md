# Product links, regions and carried columns

This group ports three modules and replays both column tests. All four
rows in [coverage.csv](coverage.csv) are at rung 2. The table maps the
Rust API to K, including the remaining Rust boundaries. Cp records come from
the lead's types.lsrk. An absent optional dispatch index is 0xffffffff.
The group lends immutable descriptors to the session. Plan, execution
scope, core turn, rows, styles and diagnostics stay with their respective
owners. No loan escapes the call.

| Rust surface | K counterpart and owner |
|---|---|
| PlanRef, IntoPlan::into_plan for owned and borrowed Plan, PlanRef and Rc | cp_links_into_plan chooses the transfer. cp_links_lease counts indexed holds and retires generations for an exclusive writer. Rust owns shared Arc/Rc lifetimes in the adapter. |
| SourceLinks, READS, CALL_SENDS, HTTP_SENDS, SOURCES, SCHEDULED_HTTP_SENDS | CpSourceLinks, cp_links_sources applies a preset and ordered modifiers, then publishes eleven words. lower indexes data dispatch. |
| with_viewport, with_terminal_surface, with_host_facts, with_page, with_accounts, with_members, with_pages | cp_links_source_with returns a new descriptor for each request. |
| reads_page, has_schedule | CpSourceLinks.page and schedule |
| Product, Repeated | cp_links_product validates CpProduct and its bound_edges index. Repeated remains a Rust callback into the core turn. |
| ThemeLink, THEME | CpThemeLink, cp_links_theme and cp_links_presets index the theme operations |
| needs_layout | cp_links_needs_layout on two plan table lengths |
| RouteLinks, LaunchRoute, RouterCheck, ROUTES, LAUNCH_ROOTED, admits | CpRouteLinks, cp_links_routes, cp_links_route, cp_links_admits request router then optional location. Eval owns launch and route data. |
| ClipUnit, CLIPS, bound_clips | CpClipUnit, cp_links_clips selects sites dispatch |
| BodyLink, RunLink, RegionShape, RegionTemplate, RegionRender | Dispatch indices for eval, shape, template and forest operations. The caller owns the prepared program. |
| KeptLinks, RegionOccurrences, RegionOccurrence, forest, held | CpKeptLinks, cp_links_kept, cp_links_forest, cp_links_compare and cp_links_held. The rows group owns occurrence data. Rust performs the Any downcast and encodes the borrowed values. |
| REGIONS, KEYED_REGIONS, regions_with, keyed_regions_with | cp_regions_with selects ordinary or keyed descriptors |
| DescriptionMargins, RegionTree, RegionLinks, with_descriptions, with_rows | CpDescriptionMargins, CpRegionTree, CpRegionLinks, cp_links_descriptions, cp_links_region_edit and cp_regions_with. Tags mounts margins, core reconciles rows. |
| in_forest, shape, check, lower | cp_links_in_forest and cp_links_forest_step, cp_links_images, cp_links_shape, cp_links_field and cp_links_lower. Template owns declared nodes and the resulting forest. |
| Links::selects_list_shape, selected_regions | cp_links_selects_list and cp_links_selected_regions select a shape while preserving the lowering |
| ColumnLink, Publish, COLUMNS, TAB_COLUMNS | CpColumnLink, cp_links_columns, cp_links_operand, cp_links_begin_write, cp_publish and cp_links_after_write. The turn applies requested column, view box, rows and span writes in order. |
| carried_kind, needs_columns, column, rule_of | cp_carried_kind, cp_links_scan, cp_links_needs_columns, cp_column, cp_links_column_result and cp_links_rule_of. Borrow catalogue, lists, sites and theme facts. |
| flags, state, admit, admit_tabbed, unset_line | cp_links_flags, cp_links_state, cp_links_admission, cp_links_remove, cp_links_admit and cp_links_unset_line. Admission applies changes to its own map. |

Each of these Rust masks maps to the same spelling prefixed by CP_LINKS_.
They are immutable values in K.

- REGION_ROWS
- CARRIED
- SCHEDULED
- STATEFUL
- STYLED
- BOUND_STYLE
- MOUNTED_STYLE
- BORDERS
- PROPERTY_WORDS
- LISTS
- WINDOWS
- IMAGES
- TIMERS
- PAGINATED
- DECODE_COMPONENTS
- CLIPBOARD_WRITER
- COMPONENTS
- CONTROLS
- HOST_COMMANDS
- ROOT_FONT
- SCROLL_ACTIONS
- LITERAL_COLOURS
- CENTERED_CAPTION
- HIDDEN_TEXT
- UNREAD_ROWS
- GUARD_CALLS
- DISPLAY_TOGGLE
- OPTIONAL_DISPLAY
- NATIVE_BAR
- TABS
- PAINT_ORDER
- VIEWPORT_MINIMA
- PROPERTY_SELECTION

## Boundaries

K computes the descriptor values, lowering and refusal decisions, lazy
scan order, admission requests, numeric conversions and state bits.
The caller owns the result buffers. The scan cursor is two u32 words.
The region driver passes completed requests and answers as two masks.
The K functions allocate no persistent storage. The core turn owns
commit and rollback of typed writes. Admission owns both count maps.

The Rust adapter lends typed values and applies the requested turn,
map and template operations. The K comparison requests children by
index and keeps its stack in a growable caller buffer. K emits field
tags and payloads, including border ordinals and the written bit.
catalogue.lsrk holds the pinned portable names and kinds. The public
PlanRef alias and independent clones of it remain outside that protocol.
See [research.md](research.md) and [NOTES.md](NOTES.md).

Rust needs compile-time callbacks. The harness asks the K library for
the two column constants, both region edits and the source table. The
scratch SourceLinks has a private u16 selector. This tests source
compatibility only. The adapter guards dynamic entry points by checking
for their required K symbol on return. It tries a bypass on first use
and records the entries actually exercised in the Rust test processes.
The trace uses std. The no_std ABI has no integrated test here.

Floating-point arithmetic results compare NaNs by class and all other
values bit for bit, including signed zeros. Held cache keys expose the
input bits themselves. The reference supplies both libm and platform
observations for trunc and round. The generated native comparisons use
the public Rust column callbacks and an unchanged copy of parse_view_box
from the reference. Malformed byte streams outside Rust's typed API
exercise K refusal and output preservation separately.

Production K has 879 lines excluding vendor files and shared declarations.
Scaffolding comprises 1,940 harness lines (1,050 Rust, 458 Python, 411 K
and 21 JavaScript), a 13-line shell entry point and 924 adapter lines
(724 Rust, 200 Python). Generated bindings and scaffolding earn no credit.

## Reproduction

Run from this directory with the pinned tools on PATH. Supply LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and
K_PIN or LASER_PIN. Use RUSTUP_TOOLCHAIN=1.100.1 and point RUST_TREE
to the reference checkout for harvesting, integration and timing.
The check can also take the reference path from EXACT3_BASE and create
a temporary target and cache when these paths are unset. Cargo runs
offline and locked. Python 3 and Node run the harness. On
Darwin the native test uses the system linker for SDK compatibility.

| Command | Checks |
|---|---|
| `./check.sh` | Build and verify, harvest and compare, replay, seed faults, run stock and adapted exact-core-plan and exact-core-cost. Writes evidence.json even on failure. |
| `./check.sh build` | Build a native static library with Lean using only K and the frozen schema. |
| `./check.sh replay` | Replay the committed answers with laser test. An optional file stem limits the suite. |
| `./check.sh differential` | Repeat rungs 1 and 2 including the Wasm32 run. Replaces evidence.json with this subset. |
| `./check.sh bench` | Time carried_kind on identical seeded ordinals. Print nine alternating pairs and save checksums and peak RSS in baseline.json. |

The integration gate remains red on the pinned census. Preserve both
outputs for comparison. No fixture or test is rewritten to accept it.

The separate random mutation audit uses the parent's unchanged schema
because kmutate copies only the group into scratch.

```sh
export CP_TYPES="$PWD/../types.lsrk"
for group in catalogue columns links regions
do
    kmutate "$group.lsrk" --root . --run "./check.sh replay $group" --out "$CARGO_TARGET_DIR/$group-faults.tsv"
done
```

[oracle/kmutate.tsv](oracle/kmutate.tsv) contains the sampled faults.
[mutation-survivors.tsv](mutation-survivors.tsv) explains equivalences.
