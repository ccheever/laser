# Product links, regions and carried columns

This is the links group of exact-core-plan. The table defines the target
interface. See coverage.csv for what currently runs. Cp records come from
the lead's types.lsrk. An absent optional dispatch index is 0xffffffff.
The group lends immutable descriptors to the session. Plan, execution
scope, core turn, rows, styles and diagnostics stay with their respective
owners. No loan escapes the call.

| Rust surface | K counterpart and owner |
|---|---|
| PlanRef, IntoPlan::into_plan for owned and borrowed Plan, PlanRef and Rc | cp_links_into_plan selects transfer, retain or copy. Session retains the plan through reader retirement. Rust owns Arc/Rc storage in the adapter. |
| SourceLinks, READS, CALL_SENDS, HTTP_SENDS, SOURCES, SCHEDULED_HTTP_SENDS | CpSourceLinks, cp_links_source constructs a value. lower indexes data dispatch. |
| with_viewport, with_terminal_surface, with_host_facts, with_page, with_accounts, with_members, with_pages | cp_links_source_with returns a new descriptor for each request. |
| reads_page, has_schedule | CpSourceLinks.page and schedule |
| Product, Repeated | CpProduct with borrowed bound_edges index, row publication dispatch into the core turn |
| ThemeLink, THEME | CpThemeLink, cp_links_theme indexes the theme operations |
| needs_layout | cp_links_needs_layout on two plan table lengths |
| RouteLinks, LaunchRoute, RouterCheck, ROUTES, LAUNCH_ROOTED, admits | CpRouteLinks, cp_links_routes, cp_links_admits request router then optional location. Eval owns launch and route data. |
| ClipUnit, CLIPS, bound_clips | CpClipUnit, cp_links_clips selects sites dispatch |
| BodyLink, RunLink, RegionShape, RegionTemplate, RegionRender | Dispatch indices for eval, shape, template and forest operations. The caller owns the prepared program. |
| KeptLinks, RegionOccurrences, RegionOccurrence, forest, held | CpKeptLinks, cp_links_kept, cp_links_forest and cp_links_held. Rows owns occurrence data. |
| REGIONS, KEYED_REGIONS, regions_with, keyed_regions_with | cp_regions_with selects ordinary or keyed descriptors |
| DescriptionMargins, RegionTree, RegionLinks, with_descriptions, with_rows | CpDescriptionMargins, CpRegionTree, CpRegionLinks, cp_links_descriptions, cp_regions_with. Tags mounts margins, core reconciles rows. |
| in_forest, shape, check, lower | cp_links_in_forest, cp_links_shape and cp_links_lower. Template owns declared nodes and the resulting forest. |
| Links::selects_list_shape, selected_regions | cp_links_selected_regions selects a shape while preserving the lowering |
| ColumnLink, Publish, COLUMNS, TAB_COLUMNS | CpColumnLink, cp_links_columns and cp_publish. The turn applies requested column, view box, rows and span writes in order. |
| carried_kind, needs_columns, column, rule_of | cp_carried_kind, cp_links_needs_columns, cp_column, cp_links_rule_of. Borrow catalogue, lists, sites and theme facts. |
| flags, state, admit, admit_tabbed, unset_line | cp_links_flags, cp_links_state, cp_links_admit and cp_links_unset_line. Admission applies changes to its own map. |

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

## Reproduction

Set RUST_TREE to the pinned Exact3 tree, and provide LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and the pinned Rust toolchain. Run
`./check.sh`. The timing workload for `./check.sh bench` will query property
ordinals in identical seeded order, comparing checksums, paired elapsed
nanoseconds and peak RSS. No replacement decision follows from a shared host.
