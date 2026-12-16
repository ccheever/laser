# Product links, regions and carried columns

This group ports three modules and replays both column tests. The [audit response](AUDIT-RESPONSE.md) covers the current and earlier findings. All four
rows in [coverage.csv](coverage.csv) are at rung 2. The table maps the
Rust API to K, including the remaining Rust boundaries. Cp records come from
the lead's types.lsrk. An absent optional dispatch index is 0xffffffff.
The group lends immutable descriptors to the session. Plan, execution
scope, core turn, rows, styles and diagnostics stay with their respective
owners. No loan escapes the call.

| Rust surface | K counterpart and owner |
|---|---|
| PlanRef, IntoPlan::into_plan for owned and borrowed Plan, PlanRef and Rc | cp_links_into_plan chooses the transfer. CpLinksPlans imports cp_plan_take, retain, release, payload and edit operations for the adapted PlanRef. Direct public Arc/Rc holders still need to participate. |
| SourceLinks, READS, CALL_SENDS, HTTP_SENDS, SOURCES, SCHEDULED_HTTP_SENDS | CpSourceLinks, cp_links_sources applies ordered modifiers. cp_links_source_table builds every descriptor and successor. lower indexes data dispatch. |
| with_viewport, with_terminal_surface, with_host_facts, with_page, with_accounts, with_members, with_pages | cp_links_source_with returns a new descriptor for each request. |
| reads_page, has_schedule | CpSourceLinks.page and schedule |
| Product, Repeated | cp_links_product validates CpProduct. cp_links_edge uses cp_edge_missing for bound_edges. cp_links_repeated uses cp_repeated_step to order calls into the borrowed providers. |
| ThemeLink, THEME | CpThemeLink, cp_links_theme and cp_links_presets index the theme operations |
| needs_layout | cp_links_needs_layout on two plan table lengths |
| RouteLinks, LaunchRoute, RouterCheck, ROUTES, LAUNCH_ROOTED, admits | CpRouteLinks, cp_links_routes, cp_links_route, cp_links_admits request router then optional location. Eval owns launch and route data. |
| ClipUnit, CLIPS, bound_clips | CpClipUnit, cp_links_clips selects sites dispatch |
| BodyLink, RunLink, RegionShape, RegionTemplate, RegionRender | Dispatch indices for eval, shape, template and forest operations. The caller owns the prepared program. |
| KeptLinks, RegionOccurrences, RegionOccurrence, forest, held | CpKeptLinks, cp_links_kept, cp_links_target through cp_kept_target and cp_links_forest, cp_links_compare and cp_links_held. The rows group owns occurrence data. Rust presents the Any type check and borrowed values. K chooses absence or a malformed trap per operation. |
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
These calls use transient storage. The core turn owns
commit and rollback of typed writes. Admission owns both count maps.

The Rust adapter lends typed values and applies the requested turn,
map and template operations. The K comparison requests children by
index and keeps its stack in a growable caller buffer. The stack uses
u64 words for collection lengths and child indices. The depth is checked
against the available frames before conversion to a slice offset. K emits field
tags and payloads, including border ordinals and the written bit.
catalogue.lsrk holds the pinned portable names and kinds.

The dispatcher imports the lead's CpProduct, CpKeptLinks and
region_dispatch operations. For the four kept operations, Rust
converts a borrowed Any to a possible Forest and binds provider
zero. The K answer contains both the provider index and the status.
Inspection lends up to 128 edge ids at a time. K checks selection,
link presence, border kind and membership. Reply 3 requests the
next chunk. Repeated publications report field kind, provider
availability and the preceding result. K orders description mounts,
declaration reads, paint with the supplied value or explicit None
and ordinary publication. Rust invokes the typed operations and
returns the original fault when K requests propagation.

The disposable build redirects the two consuming sites in field.rs
and inspection.rs. The test harness compares the original Rust
expressions and the actual adapter functions with recording providers,
including injected failures. It also independently skips each of the
three ABI calls and replaces each result in a separate test executable.
See oracle/dispatch.py. The K-only replay includes the committed
callback histories, chunk boundaries and invalid loans.

The separate CpLinksPlans owner stores the lead's CpPlanAllocation
records and a free list of payload ids across calls. Its native std
adapter serializes access with one Mutex and pins typed exact_plan
objects in boxes. A live strong reference protects a shared borrow.
K grants exclusive access only after retaining one strong holder and
excluding weak upgrades on that allocation. The lock spans the edit
request and answer. The returned mutable borrow prevents cloning its
holder. The last release or a refused provider loan returns the box.
The independent cp_links_lease protocol handles exclusive indexed
leases. It does not count shared holders.

See [research.md](research.md) and [NOTES.md](NOTES.md).

Rust needs compile-time callbacks. The harness asks K for both column
constants, both region edits and all 640 source descriptors. K fills
eleven fields and seven successor indices per row. Rust emits the
constant and binds callback types. The differential runs every original
source chain in reverse modifier order and applies all seven follow-up
operations. It compares all 4,480 resulting descriptors to K. The
scratch SourceLinks has a private u16 selector. This tests source
compatibility only. The adapter guards dynamic entry points by checking
for every required K call on return. Each binding has its own guard.
The checker also restores the original Rust binding in a disposable
copy while retaining K's component call and requires the guard to fire.
A separate std client tests all six IntoPlan entries, copy-on-write
with strong and weak holders, an external drop on another thread and
a wrong program passed to kept rows. A fifth test compares 16,384
generated operations against std Arc. Skipping the K count call and
replacing its result must fail for distinct reasons. The stock client
uses the original Arc alias. The adapted client names the K-backed
wrapper for these operations. Public direct Arc and no_std Rc users
remain an integration gap.

Floating-point arithmetic results compare NaNs by class and all other
values bit for bit, including signed zeros. Held cache keys expose the
input bits themselves. The reference supplies both libm and platform
observations for trunc and round. The generated native comparisons use
the public Rust column callbacks and an unchanged copy of parse_view_box
from the reference. Malformed byte streams outside Rust's typed API
exercise K refusal and output preservation separately.

Production K has 992 lines excluding vendor files and shared declarations.
Scaffolding comprises 2,530 harness lines (1,283 Rust, 661 Python, 564 K
and 22 JavaScript), a 13-line shell entry point and 1,427 adapter lines
(995 Rust, 432 Python). Reproducers add 229 Rust and 6 K lines.
Generated bindings and scaffolding earn no credit.

## Reproduction

Run from this directory with the pinned tools on PATH. Supply LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and
K_PIN or LASER_PIN. Use RUSTUP_TOOLCHAIN=1.100.1 and point RUST_TREE
to the reference checkout for harvesting, integration and timing.
The check can also take the reference path from EXACT3_BASE and create
a temporary target and cache when these paths are unset. Cargo runs
offline and locked. Python 3 and Node run the harness. On
Darwin the native test uses the system linker for SDK compatibility.

Use compiler 3214567e or a compatible version with Laser test report
version 2. The runner checks the path, completion, exit status and
individual results. Timeouts and compilation failures cannot count as
rejected mutations in the permanent gate.

Every mode verifies all 16 files in vendor/base against the newest
published snapshot using base/refresh.py. The default location is the
Exact3 base directory beside engine. A copied group can set CP_TYPES
to its frozen types.lsrk and CP_BASE_DIR to the checkout's base directory.
The schema directory must include shared/region_dispatch.lsrk,
shared/plan_ref_types.lsrk and shared/plan_ref.lsrk. The standalone
dispatch build stages the unchanged dispatcher beside links.lsrk
and types.lsrk. The group join includes the same operations once.
The owner tests import the two shared plan modules as ordinary
sibling files staged in scratch. For the native owner build the harness
combines the unchanged shared operations and owner body, keeping one
record import. No K file is generated from Rust. The Rust oracle tests all 65,536
ordinals for both carried kind and the exact diagnostic bytes.

| Command | Checks |
|---|---|
| `./check.sh` | Build and verify, harvest and compare, replay, seed faults, run stock and adapted exact-core-plan and exact-core-cost. Writes evidence.json even on failure. |
| `./check.sh build` | Build liblinks.a and libplans.a with Lean from K, the schema and the shared plan and region files. |
| `./check.sh replay` | Replay the committed answers with laser test. An optional file stem limits the suite. |
| `./check.sh differential` | Repeat rungs 1 and 2 including the Wasm32 run. Replaces evidence.json with this subset. |
| `./check.sh bench` | Time carried_kind on identical seeded ordinals. Print nine alternating pairs and save checksums and peak RSS in baseline.json. |

The full check exits successfully when complete stock and adapted
suites have the same named outcomes and exit codes, the census files
match byte for byte, and all differential and fault controls pass.
A missing or incomplete suite, a compilation error and a missing
census all fail the check. Evidence records the comparison separately
from whether the packages passed. Both package runs still fail the
pinned census, so no rung 3 credit is claimed. Test counts are read
from the host. Four cost test files have macOS-only cases.

The string-length vectors include exact fits, truncations and both
sides of a u32 addition overflow. Rust constructs the single-entry
wire and compares the declared length with the remaining bytes.
Malformed input exercises the K ABI. Rust's typed Set cannot emit it.
The generated check also verifies unchanged output on refusal.

For the extra Rc comparison, copy repro/rc_owner.rs beside abi/ and
plans/ in a completed build directory and run
`rustc --edition=2024 rc_owner.rs -Lnative=abi -lstatic=links -lstatic=plans -o rc_owner && ./rc_owner`.
This standalone host experiment exercises source 1 and the K owner
directly. The production no_std bridge is still missing. The separate
repro/direct_arc.rs illustrates why a direct Arc caller needs adoption.
Use the same Cargo externs as the holder client and compile it as a
library with --emit=metadata.

The separate random mutation audit uses the parent's unchanged schema
because kmutate copies only the group into scratch.

```sh
export CP_TYPES="$PWD/../types.lsrk"
export CP_BASE_DIR="$PWD/../../../base"
for group in dispatch links
do
    kmutate "$group.lsrk" --root . --fast "./check.sh replay $group" \
        --run './check.sh replay' --max 40 --jobs 2 \
        --out "$CARGO_TARGET_DIR/$group-faults.tsv"
done
```

[oracle/kmutate.tsv](oracle/kmutate.tsv) retains each sample at
its own pin. The latest run sampled links and all 25 available
dispatch changes. Three changes to unrelated product flags survived
both stages. The edge check reads only the bound_edges index.
[oracle/sweeps.json](oracle/sweeps.json) records hashes for each
file, its joined source, effective tests and vectors, scripts, vendor
files and results alongside its compiler pin. The check verifies the
result hashes and reports any changed inputs in evidence.json. An
older sample with changed inputs is never counted as a new sweep.

| Files | Compiler | Refused | Timeouts |
|---|---|---:|---:|
| dispatch | 3214567e49a7c269f30b969994aa3e2fde1541a2 | 22/25 | 0 |
| links | 3214567e49a7c269f30b969994aa3e2fde1541a2 | 40/40 | 0 |
| columns, plan_store | 3214567e49a7c269f30b969994aa3e2fde1541a2 | 80/80 | 0 |
| catalogue, regions | 91ed8193ec878057442a32463ff2c33e4a7b57be | 79/80 | 0 |

[mutation-survivors.tsv](mutation-survivors.tsv) explains equivalences.
