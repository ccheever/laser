# Resource projection

The table fixes the intended interface. See coverage.csv for implemented paths.
All identifiers below have the web_ prefix. Plan facts are borrowed from one
immutable generation. Writers take validated UTF-8 or validate it on entry.
Only a nonnegative length publishes bytes. The parent owns storage and drops
failed drafts. The census alone applies records and refusals.

| Rust in resource.rs | K | State and result owner |
|---|---|---|
| quote | resource_quote | Resources writes JSON escaped for an inline script |
| link_color, shadow_binding, has_live_style | resource_link_color, resource_shadow_binding, resource_has_live_style | Resources selects bindings from lowered facts |
| live, ordinary_live, transactional | resource_live, resource_ordinary_live, resource_transactional | Resources decides from active, style and request facts. Plan caches the turn decision |
| key_expr | resource_key_expr | Expressions supplies the lowered key. Resources writes the guard and signals finite use |
| children, view | resource_children, resource_view | Resources owns scope setup, child traversal and stable order. Census owns the view function table |
| repeat_keys_qualified | resource_repeat_keys_qualified | Resources decides key scope from instance, frame and delayed slot facts |
| slots | resource_slot_source, resource_walk, resource_changing | Plan retains reached slots. Cold region retains its own slots |
| RUNTIME, each_runtime | resource_runtime, resource_each_runtime | Resources owns the script constant and hook substitutions |
| script | resource_emit | Resources selects routing or mutation or builds a private activation. Page accepts it after census checks |
| expr, guarded | expr_print, guarded | Reexports owned by expressions and mutation |
| sources, decode, request_mount | sources_emit, sources_decode, sources_request_mount | Sources owns helpers, decode and mount |
| navigation_shell, outlet_key, pane_inputs | see below | Reexports of resource_heading |

| Rust in resource_heading.rs | K | State and result owner |
|---|---|---|
| heading_tag | resource_heading_next, resource_heading_step, resource_heading_emit | Resources folds bindings, checks finite roles and returns the first refusal or tag |
| navigation_shell | resource_navigation_shell | Resources walks selected baked arms and accumulates whether any visit exists |
| outlet_key | resource_outlet_key | Resources selects the first back node and first key. Plan caches even absence |
| pane_inputs | resource_pane_inputs | Resources selects the outlet for a split pane from shared active instructions |

The public names in tests/support/feed.rs are test fixtures. TEXTS, Step,
schedules, reply, reply_keys, trace, trace_keys, app, Scenario, product,
replace_once and source stay in the Rust oracle.

## Running the group

Use the environment in PORTING.md, including RUST_TREE at the pin.
Run from examples/exact3/web/resources. All builds go under CARGO_TARGET_DIR.
The Cargo commands use the locked graph offline. Node executes the Wasm
probes. The web tests also use Bun and the Rust wasm32 target.

* `./check.sh` refreshes evidence.json. It rebuilds the Rust expression
  harnesses, compares the committed vectors, verifies and builds both K
  targets, runs the Wasm probes, runs laser test and rejects seeded edits. It also compares generated
  streams with the pinned exact-plan decoder and requires the comparison
  to fail on skipped and replaced walk and pane answers.
* `./check.sh harvest` deliberately replaces the extracted fixture vectors.
  `./check.sh plans` records compiled-plan vectors from the original
  private modules with an extra Rust test beside them in scratch.
* `./check.sh integrate` checks compiled-plan vectors before the K replay,
  then installs the experimental adapter in that scratch copy and runs
  the resource seam comparison, library resource tests, four integration targets with ignored cases,
  the dependent and the full package. Inspect integration.json and the
  logs under web_resources. The last step preserves panic excerpts in
  oracle/failures.txt. When scheduling the same commands separately,
  use `./check.sh record` after all suites finish to collect the existing
  integration and audit receipts into evidence.json. The overlay is partial even on a green run.
* `./check.sh audit` runs kmutate serially, sampling one seed per source.
  Optional file arguments restrict it to named implementation files.
  Use `./check.sh audit closure.lsrk heading.lsrk` for the shared queries.
  These two runs isolate the changed module and its real providers.
  `./check.sh bench` measures the flat, scoped each hook on resource.js.

## Ownership today

K builds resource ranges from the shared code tables and uses the active
walker for instruction, write, reached-slot and region-read queries.
The navigation query uses shared plan rows to index selected branches
and inspect their child bindings. K selects heading requests in order,
controls the order of live and turn queries, checks lowered heading
metadata, traverses selected child ranges, and writes private output.
It uses stable ordering for style and child rows and a two-pass partition
for stepped range attributes. It selects and prints node fragments,
handlers, nonflat region calls, resource rows and activation bytes.
The isolated replay consumes the landed sibling declarations named
in NOTES.md. The shared join resolves them in their owning groups.

Rust still controls recursive traversal and calls into census, expression
lowering, routes, styles, bindings, sources, controls, component factories
and cold publication. It gathers the plan facts and performs bridge
conversion. The plan retains caches and borrowed arrays. No consumer
should treat these staged calls as a full page builder. See research.md
for evidence boundaries and coverage.csv for the two partial files.

Scaffolding currently comprises 1,051 lines of Rust, JS and Python oracle
and driver code, 1,023 adapter lines and 393 K test lines. This excludes
vectors, generated replay and bindings, the shell launcher and vendor
files. None of that code contributes coverage.
