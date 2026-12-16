# Apple images in Laser K

Experimental interface for exact-apple-images. The [coverage table](coverage.csv)
distinguishes implemented paths from targets. Keep shipping Rust in place.
The port environment supplies LASER, LASER_LEAN_CHECK, RUSTUP_TOOLCHAIN,
K_PIN, EXACT3_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR. For the full
run, set RUST_TREE to a local copy of the pinned Exact3 workspace with
the offline Cargo dependencies available. Use the same Rust toolchain
for both the standalone harness and the Cargo build. Run from here.

```sh
env -u RUST_TREE ./check.sh k
./check.sh
./check.sh controls
./check.sh bench
./check.sh scale
./check.sh audit
```

The K command builds the portable library and the native owner, checks
the vendored inputs, exercises the generated owner binding, runs Lean
and replays the committed vectors on all three arms and Wasm. It needs
rustc for the binding test and no Exact3 tree. The full check also
rebuilds the Rust answers, reruns seeded faults and compares the
integrated suites. It checks the recorded upstream failures separately.
Generated reports and vector captures go to
`$CARGO_TARGET_DIR/aim/results`. The checked-in [evidence](evidence.json)
is a copy of the successful run. No mode rewrites the source checkout.

The bench command prints raw paired samples. The scale command adds
descending map inserts and export generation at the audit sizes.
The normal check validates every archived edit against its source line
and verifies the [per-file key](oracle/mutation-pins.tsv) over the
source, compiler pin, report, replay scripts, fixtures, vectors and
every vendor file. It rejects a foreign compiler even if that compiler
produced an otherwise consistent key. The [input manifest](oracle/mutation-inputs.json)
contains the exact inputs required by this checkout.

The audit mode checks the [mutation plan](oracle/mutation-plan.tsv)
with the same keys. It reuses valid reports. To update invalidated
reports, run `./oracle/mutate.sh`, inspect the TSVs under
`$CARGO_TARGET_DIR/aim/mutations`, then run
`python3 oracle/mutation_inputs.py publish` and `./check.sh audit`.
Only the explicit publish command writes reports into the source tree.
Each invalidated file gets at most 40 faults and two workers. The first
stage replays focused K fixtures in Wasm. Survivors run the complete
fixed replay or the native owner and constrained arena checks. The
ordinary full comparison still runs the targeted faults and bypasses.

The driver uses Python 3, Node, rustc, Cargo and the pinned Laser tools.
The native library and Wasm inputs are identical on both host platforms.

[Completed calls](oracle/calls.tsv) lists each original test that ran.
A dash means no completed binding call in that test thread. Checks on
the generated bindings record a method after its status succeeds. The
trace excludes K-to-K calls. For example, aim_ack runs within
aim_finish_entry. The build executable calls aim_build_step before
the image library is compiled. The separate [entry probes](oracle/entries.txt)
compare fresh stock and mixed builds. They are additional cases outside
the stock test counts. The integration driver also changes replies after
successful calls and checks the resulting observable differences. See
[the audit response](AUDIT-RESPONSE.md) for the limits of those controls.

This is a mixed experimental port. K owns build scheduling, export rewriting and
entry decisions. The Rust entry host implements the requested effects.
Session ownership and scene conversion are still mixed.
The native configuration without reports cannot compile at the pin.

## Public interface and ownership

Names below omit the K prefix `aim_`. The entry family uses the Rust names
within `entries::selected` and the link prefix `exact_images_clock_shown_`.
Rows with several suffixes identify every member of that family.

| Rust | K target and owner |
|---|---|
| build.rs main, export::exports | build_step requests watch, read and write. exports and the wide normalize, scan, candidate and finish_export calls own normalization, duplicate detection, diagnostics and output. Cargo owns paths and files. |
| captured, inputs (entries), transport | apple/inputs reexports. Input owner lends the captured engine, callbacks and host records. |
| Target | scene target revision, node and generation borrowed for a call |
| resident_image_session | create chooses failure handling. Rust keeps turns on success. Resident owns the session until free. |
| ImageScene (CoreImageScene), producer, ImageProducer::new and snapshot, CoreImageScene::new | scene initializes K flight and generation state. The Rust producer owns snapshots. |
| take, take_with_access, take_paired_with_access, project_live | take_step, projection, images, map, accessible, tint and scene_for_image. scene_collect_pairs handles paired rows. Producer publishes at most one outstanding revision. Caller releases the returned revision. |
| acknowledge, acknowledge_dialogs, set_presented_dialogs, refuse | flight_step checks session, revision and generation before committing. Engine owns dialog commands until transfer. |
| sizes, applied_size | batch, apply_sizes and size_map. Scene owns accepted dimensions by node. |
| dispatch_shown, scroll_target | dispatch, shown_input, inner, scroll_target, visible, scroll_cursor and scroll_row resolve inner revision, current target and subtree before engine delivery. |
| LifecyclePublisher::Publication, SCOPED_INPUT, run, take, acknowledge, refuse | borrowed engine, scene revision, unscoped input, same take and flight operations |
| exact_images_create, exact_images_create_inputs, exact_images_create_styled, exact_images_create_styled_inputs | constructor, open and create choose measurement, opening and error handling. The selected Rust factory consumes the registry once. |
| create_dialogs, create_inputs_dialogs, create_styled_dialogs, create_styled_inputs_dialogs | constructor requests the dialog carrier after successful creation |
| back_guards::{create, create_inputs, create_styled, create_styled_inputs} | constructor requests the guard carrier after successful creation |
| exact_images_take, exact_images_take_accessible, exact_images_take_paired, exact_images_take_accessible_paired | publication, take_step and finish_take select the mode and transfer or record failure |
| exact_images_free, exact_images_acknowledge, exact_images_refuse, acknowledge_dialogs, set_presented_dialogs | release, flight_step, finish_entry, dialog_list and presented. Host casts pointers and invokes validated callbacks. |
| exact_images_sizes, exact_images_snapshot_source | size_start, size_range, size_source, size_result and source_slot validate and dispatch sizes. Rust lends the source row until apply. |
| exact_images_run, run_shown, drain_input, exact_images_wake, deliver_alert | run_step, query_posted, ignore and flush order front, parked and later work. Drain before wake or live alert. |
| scroll (scrolled) | scroll_step validates before draining, preserves dropped observations |
| exact_images_shown_identity, exact_images_press, exact_images_text, exact_images_native | input_step, capture, identity, live, read, post, reserve and transfer. Rust converts typed effects and holds the private credential stamp. |
| exact_images_clock_shown_submit, exact_images_clock_shown_text_with_capture, exact_images_clock_shown_field_edit_queued | field_step, submit, secure, field_search and edit_queued preserve receiver checks, privacy and node generation |
| snapshot::{Held, ExactPixelRect}, revision, observation | shared Apple consumer instantiated by exports. Snapshot owns applied scene, revision owns borrowed arrays. |

Generated consumer functions have prefix `exact_` in Rust. The build step
selects `exact_images_` at link time for these unsafe exports. The safe
`exact_snapshot_admits_canvas` keeps its original declaration.

| Consumer items by suffix | Operation owner |
|---|---|
| snapshot_create, snapshot_free, snapshot_apply, snapshot_apply_measured, snapshot_seed_base, snapshot_whole, snapshot_error | Rust snapshot lifetime and status |
| snapshot_grid_update, snapshot_pixel_rect, snapshot_header, snapshot_node, snapshot_parent, snapshot_font, snapshot_text, snapshot_name, snapshot_role, snapshot_inert, snapshot_accepts_target | Rust snapshot grid, rows and target |
| snapshot_order, snapshot_has_modal, snapshot_scroll_extent, snapshot_entries, snapshot_all, snapshot_place, snapshot_children, snapshot_row, snapshot_node_table_mask, snapshot_side_text, snapshot_visit_reorders, snapshot_title | Rust snapshot traversal and row views. K reorder selects reorder geometry. |
| snapshot_observe | Rust observation validation |
| revision_wrong_base, revision_fixture, revision_header, revision_rows, revision_release | Rust supplies fixtures and lends the typed catalogue. apple_revision_header, apple_revision_rows and apple_revision_loan select reads. apple_revision_release checks release. |

Expected refusals return status and progress. A trap discards unpublished
work with charge unknown. The host must supply live exclusive handles,
disjoint writable outputs and readable ranges. Individual loans use u32
indices. The text and export drivers advance by K-selected amounts over
64-bit host spans. A text window with an unfinished scalar restarts at
that scalar. Size records use a u64 end check before lending each source.
The host withholds dialog callbacks and engine size submission until
every window has passed validation.

## Boundary and evidence

The native AimStore owns queue slots and an open-addressed index of dimensions.
The same owner retains the flight state across calls and supplies the
inner acknowledgement and engine operation. It indexes authored roles
and selects the node keys for the shared K pair collector.
The queue retains the engine's EaEvent records in a K arena. The native
build imports [AimEnvelope](native/packet.lsrk) and AppleTarget from the
Apple lead's frozen types. K keeps the outer credential fields, targets,
text, observed bytes and recursively shown input layers. A failed enqueue
rolls back both payload arenas. Each arena compacts once at least half
its used length has retired. If either native borrow exceeds i32::MAX
elements or either arena lacks u32 address space, K selects successive
parts held in additional K owners. Rust retains their opaque handles,
the unexported ReplyStamp values,
the captured session and its loader. A second K queue holds engine
events during a captured callback. The host consumes the engine input
vector before dispatch and creates the return vector after it. K keeps
the earlier payloads ahead of new arrivals. The Rust producer accepts typed
tables and creates revisions. Rust still constructs the side tables,
calls the registry, invokes callbacks and maps raw pointers into borrows.
The adapter assembles the mixed implementation in temporary storage.
The [order file](order) lists the portable inputs. The separate native
owner reuses the portable transition functions privately with the engine
types, verdict constants, storage helpers and native owner methods. See [research](research.md) for
configuration limits and tests that fail at the pin.

The K constructor tags encode each of the twelve signatures. The selected
factory and optional carrier run once. The host maps ABI payloads to typed
operations and reports the result to K. Dialog delivery validates the entire
sequence before calling out. Entry code owns no session across calls.
The generated shared Apple consumer still uses Rust bodies for most
operations. The two Rust source files covering that ownership and
projection remain partial.

The harness and adapter under oracle/ are excluded from coverage. The
float check compares each projected node against stock Rust, including
all four field bit patterns or the complete rejection text. Nonfinite
coordinates including all NaN classes are refused by the stock projection.
The checks compare that refusal. No computed NaN is returned. Opaque
event bytes are compared exactly. It also
tests numerical equality and finiteness on all the scroll parameters.
Use `./check.sh floats` for a reduced projection run, `./check.sh owner`
for the native methods and `./check.sh paired` for the reports fixture.


The queue check compares private entries against the unmodified Rust
VecDeque. It includes all native event kinds, nested inputs, observed
bytes and clock and scroll boundaries. The native owner test checks
growth, compaction, slot reuse and stale reads. A second owner build
limits each payload arena to 4,096 bytes to test allocation failures.
Two original fault fixtures use test-only mutable queue access. A third
test interface exposes the displayed identity read from K to unchanged
scroll fixtures. Production keeps no Rust copy of the queued events.


## Checking each entry

`./check.sh controls` builds disposable stock and adapter copies. It
checks each [listed entry](oracle/entry-controls.tsv) in its own process.
Each copy runs the same fixture. The stock control discards a successful
call and executes the original body. The mixed copy uses its actual calls.
Changing a completed binding reply within the selected entry must leave
the stock answer intact and change the mixed observation or cause the
mixed caller to reject the reply. A panic hook records invalid replies
before an extern C abort. No ordinary answer may panic. The normal full
run performs these checks before tracing the unchanged test suites.

`./check.sh entry` compares the same 125 observations again with a
three-element limit on each native queue transfer. This exercises splits
inside text and nested layers without a multi-gigabyte fixture.
