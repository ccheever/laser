# Canvas drawing group

This is the interface inventory for the drawing group in [PLAN](../PLAN.md).
Names designate the intended interface. [Coverage](coverage.csv) records
the implemented subset. Only drawing owns the registry, session-local draw
sequence, waiting keys, resource edges and tickets, outer revisions,
pending scene acknowledgement, reset and retirement order. The core retains
the committed reader, posted queue, inner revision, lifecycle and turn log.
The API lends one construction identity and takes ownership of requests,
retirements and publications on transfer. Caller loans expire on return.

| Rust type | K descriptor | State owner |
| --- | --- | --- |
| DrawingCapability, Door | CeDrawingCapability | Drawing checks the tag and identity on delivery |
| CoreDrawing | CeCoreDrawing | Drawing retains the engine loan and three private table handles |
| CanvasKey, SurfaceInputs, DrawRecords, Record | CeDrawRegistry, CeDrawPayload, CeSurfaceInputs | Drawing registry keyed by node and generation |
| Resources, Resource | CeDrawLedger.issue, settle, inspect | Resource owner tracks intersected names, stamps, pending counts and wakeups |
| SceneHead, PublicationStamp, Flight | CeDrawingHead, CeSceneHead, ce_drawing_publish_clock | Drawing stores the last header and roots, shown pair and flight |

| Rust scope | Rust member | K interface | Owner and source |
| --- | --- | --- | --- |
| `crate` | `requires_draws` | `ce_requires_draws` | drawing · `drawing.rs` |
| `CoreDrawing as Deref` | `Target`, `deref` | `CE_CORE_DRAWING_TARGET`, `ce_core_drawing_deref` | drawing · `drawing.rs` |
| `CoreDrawing as DerefMut` | `deref_mut` | `ce_core_drawing_deref_mut` | drawing · `drawing.rs` |
| `CoreDrawing` | `calling`, `new`, `set_platform_dark`, `draw_surface` | `ce_core_drawing_calling`, `ce_core_drawing_new`, `ce_core_drawing_set_platform_dark`, `ce_core_drawing_draw_surface` | drawing · `drawing.rs` |
| `CoreDrawing` | `draw_queue_room`, `waiting_on_canvas_mount`, `drawing_only`, `image_sizes` | `ce_core_drawing_draw_queue_room`, `ce_core_drawing_waiting_on_canvas_mount`, `ce_core_drawing_drawing_only`, `ce_core_drawing_image_sizes` | drawing · `drawing.rs` |
| `CoreDrawing` | `acknowledge_canvas_dialogs`, `finish_journal_replay`, `draw_counts`, `draw_visits` | `ce_core_drawing_acknowledge_canvas_dialogs`, `ce_core_drawing_finish_journal_replay`, `ce_core_drawing_draw_counts`, `ce_core_drawing_draw_visits` | drawing · `drawing.rs` |
| `CoreDrawing` | `seed_retained_draw_scan`, `resize_placed`, `keyboard_settled` | `ce_core_drawing_seed_retained_draw_scan`, `ce_core_drawing_resize_placed`, `ce_core_drawing_keyboard_settled` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `Capability`, `info`, `post`, `post_worker` | `CE_CORE_DRAWING_CAPABILITY`, `ce_core_drawing_info`, `ce_core_drawing_post`, `ce_core_drawing_post_worker` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `run`, `sync`, `deliver`, `take_work` | `ce_core_drawing_run`, `ce_core_drawing_sync`, `ce_core_drawing_deliver`, `ce_core_drawing_take_work` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `take_cancelled`, `resize`, `acknowledge`, `refuse` | `ce_core_drawing_take_cancelled`, `ce_core_drawing_resize`, `ce_core_drawing_acknowledge`, `ce_core_drawing_refuse` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `take_revision`, `open`, `url`, `turns` | `ce_core_drawing_take_revision`, `ce_core_drawing_open`, `ce_core_drawing_url`, `ce_core_drawing_turns` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `next_turn_index`, `forget_turns` | `ce_core_drawing_next_turn_index`, `ce_core_drawing_forget_turns` | drawing · `drawing.rs` |
| `CoreDrawing as InsetViewport` | `resize_with_insets` | `ce_core_drawing_resize_with_insets` | drawing · `drawing.rs` |
| `CoreDrawing as EnvViewport` | `resize_with_sample` | `ce_core_drawing_resize_with_sample` | drawing · `drawing.rs` |
| `CoreDrawing as Draws` | `take_draws`, `take_draw_retirements`, `draw_failure`, `acknowledge_canvas` | `ce_core_drawing_take_draws`, `ce_core_drawing_take_draw_retirements`, `ce_core_drawing_draw_failure`, `ce_core_drawing_acknowledge_canvas` | drawing · `drawing.rs` |
| `CoreDrawing as Draws` | `refuse_canvas`, `take_canvas_revision` | `ce_core_drawing_refuse_canvas`, `ce_core_drawing_take_canvas_revision` | drawing · `drawing.rs` |
| `CoreDrawing as Calls` | `take_calls` | `ce_core_drawing_take_calls` | drawing · `drawing.rs` |
| `CoreDrawing as Deadlines` | `live_clock`, `deadline`, `armed_deadline`, `post_deadline` | `ce_core_drawing_live_clock`, `ce_core_drawing_deadline`, `ce_core_drawing_armed_deadline`, `ce_core_drawing_post_deadline` | drawing · `drawing.rs` |
| `CoreDrawing as ShownInputs` | `shown_identity`, `post_shown` | `ce_core_drawing_shown_identity`, `ce_core_drawing_post_shown` | drawing · `drawing.rs` |
| `CoreDrawing as CoreLifecycle` | `lifecycle_session`, `lifecycle_posted_len`, `lifecycle_clock_selected`, `lifecycle_queued_wake_owner` | `ce_core_drawing_lifecycle_session`, `ce_core_drawing_lifecycle_posted_len`, `ce_core_drawing_lifecycle_clock_selected`, `ce_core_drawing_lifecycle_queued_wake_owner` | drawing · `drawing.rs` |
| `CoreDrawing as CoreLifecycle` | `lifecycle_turns_from_mut`, `apply_posted_viewport` | `ce_core_drawing_lifecycle_turns_from_mut`, `ce_core_drawing_apply_posted_viewport` | drawing · `drawing.rs` |
| `Lifecycle as Draws` | `take_draws`, `take_draw_retirements`, `draw_failure`, `take_canvas_revision` | `ce_lifecycle_take_draws`, `ce_lifecycle_take_draw_retirements`, `ce_lifecycle_draw_failure`, `ce_lifecycle_take_canvas_revision` | drawing · `drawing.rs` |
| `Lifecycle as Draws` | `acknowledge_canvas`, `refuse_canvas` | `ce_lifecycle_acknowledge_canvas`, `ce_lifecycle_refuse_canvas` | drawing · `drawing.rs` |
| `Lifecycle` | `acknowledge_canvas_dialogs` | `ce_lifecycle_acknowledge_canvas_dialogs` | drawing · `drawing.rs` |

Core methods that only forward borrow the inner engine. The lifecycle
owner marks presentation on acceptance. The drawing owner checks the
incarnation, session, generation and revision before publishing a stamp,
preserves the flight on refusal by core, and orders redraw after rejection.

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md).
Use `./check.sh bench` for raw optimized paired samples on drawer selection
over a fixed plan roster. Compare identical inputs and alternating order.
Report process memory and make no shipping parity claim.

## Current implementation

The table above is the target API. The following entries are live in this
group. The remaining trait and forwarding names are proposed join points.
The Rust overlay retains the enclosing CoreEngine and its public methods.

| Source | K work exercised here | Remaining Rust work |
| --- | --- | --- |
| draw_resources.rs | CeDrawLedger owns UTF-8 bytes and shared sorted spans and resource rows, drawer intersections, a chained hash index for tickets, ticket replacement, issue stamps, settlement, the first pending name, ordered wakes and probe counts. ce_requires_draws selects the surface. The K core-plan reader resolves argument reads. | Lend Plan columns and convert handles, read test inputs and expose the observed read count. |
| draw_records.rs | The K registry grants slots and owns causes, layout, time, counters, retries, recorder IDs, version checks, retirement order and publication state. CeDrawPayload retains shared CeSurfaceInputs descriptors, names, argument columns, ordered list bytes, frame requests, gradient IDs, failure variants and messages. K compares and encodes Plan values, indexes Canvas lists and formats malformed-list errors. | Bind the layout callback and construct API results. Keep stable surface-name and failure references across the two borrowed lookups. |
| drawing.rs | K retains the selected drawer IDs, selects DataPath operations, admits constructors, tracks outer and inner revisions, keeps the last scene header and roots, reconstructs the inner acknowledgement, rewrites events and chooses posted viewport actions via the shared engine hooks. It checks authority, refusal, journal reset, image snapshots, draw tickets, coordinates, ink and literal Display P3. | Own the core, construction stamp and typed events. Evaluate surfaces, resolve slots, drive the underlying projection and publication calls, forward the remaining traits and manage the host session. |
| motion_press_keyframes.rs | The K core-link provider computes press and animation binding IDs and activity from each fixture. | The original tests drive the patched build. Rust still parses detailed declarations, projects scenes and checks all original assertions. |

### Loans and retry

The shared engine join keeps the slice entry points in join.list. The
group builds the persistent owners separately. The registry uses the same
functions with the two retained buffers specialized to arenas in the
scratch join. Only the live key list and layout inputs remain borrowed.
A header of 16 words precedes 24 words per slot. The K owner grants a
new slot on demand and queues a pending retirement before the next
transition. Removal revokes the old key. The outer clock uses a separate
12-word loan for transitions. The head owner keeps the inner session, revision and
generation through settlement. Short destinations for roots or wakes
leave the owner state intact.

The adapter lends the UTF-8 pool to the ledger in bounded pages.
ce_drawer_add sorts and deduplicates spans within each page. K binary
searches the retained bytes and combines page ranks. Duplicate names on
different pages can leave unused ranks. The same bytes always resolve
to the same handle. The first ledger page owns the resource rows and
ticket index. Settlement recycles unlinked ticket rows. Replacing a
ticket preserves the previous target's pending count, as Rust does.
The adapter passes blocking handles to the registry and exposes the
read counter and bypass toggle to Rust tests.

### Floating-point comparison

A computed NaN is compared by class. Here the width and height
products feed only the draw decision. Tests compare that decision,
including both sides of the half-pixel threshold, and never inspect
a product's NaN payload. The coordinate conversion starts from a
signed 32-bit integer and cannot yield NaN. Request and publication
fields carry the original inputs. Their transport and Plan wire bytes
are checked bit for bit, including both signed zeros and any supplied
NaN payload.

### Reproducing the results

Use the pinned environment from the project, including RUSTUP_TOOLCHAIN,
EXACT3_PIN, K_PIN, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, RUST_TREE and
CARGO_TARGET_DIR. The compiler builds the production join from join.list.
The harness checks the newest base snapshot and builds the selected
vendor code separately to avoid collisions. Cargo runs offline and locked.
Only scratch copies receive source substitutions and per-package cfg flags.

* `./check.sh` harvests and compares the pin, runs the three K arms and
  the Wasm exports, seeds targeted faults, validates the saved mutation
  sweeps and runs the integrated suites. It writes [evidence](evidence.json)
  and compares failed test names, counts, diagnostics and compiler errors
  against stock. A new failure, missing call or undetected bypass fails
  the check. The separate rung 3 passed flag requires green suites.
* `./check.sh test` replays committed drawing vectors and private tests.
  `./check.sh owners` checks the native owner archives, three-arm drivers
  and portable Wasm cases. `./check.sh bridge` reuses those archives and
  the two joins for private traces and seeded Rust comparisons. The
  public driver exercises the engine over the scratch Cargo build.
  `./check.sh public-probe` repeats the 27 public bypass checks and
  refreshes that comparison in the integration report.
* `./check.sh reference-apple` repeats the Canvas cfg selection with
  the original Rust bodies in an independent scratch tree.
* `./oracle/mutate.sh draw_records drawing inputs oracle/adapter/values actions events retained/head retained/payload retained/ledger retained/registry retained/roster`
  regenerates all seed-1 samples in oracle/sweeps. For updates, pass
  only the files whose K sources, tests or vectors changed. See
  [survivors](mutation-survivors.tsv) for equivalence arguments.
* `./check.sh bench` prints seven timed pairs and combined process memory.
  The full check also writes growth.csv under the drawing scratch
  directory. [The samples](baseline.txt) include both measurements.

The production K sources here and in retained/ total 1,324 lines.
The adapter directory contains 1,324 lines including 19 lines of K
glue and scratch instrumentation. The other harness and test sources
including check.sh total 3,217 lines. The Plan value transport adds 86
vendored Rust lines. These counts exclude vectors, generated bindings
and vendored K. The old vendored tables.rs is unused.
