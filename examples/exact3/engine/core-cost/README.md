# Incremental engine costs

Thirteen source, build and example files have K implementations throughout.
Five source files still share work with Rust. No package at the pin depends on this crate, so the required
dependent run for rung 3 is unavailable. See [coverage.csv](coverage.csv)
for each file's highest verified rung, [evidence.json](evidence.json)
for both builds and [repro](repro/) for the remaining limits.

See [the audit response](AUDIT-RESPONSE.md) for the reported differences,
mutation checks and exact limits of this rerun.

The float generator compares NaNs by class and every other result by bits,
including signed zeros, subnormal inputs and both infinities.
The record import is checked at the consuming end in oracle/graph.sh.
The ABI build joins the same files in module order.

The prefix is cc_. A scalar tag follows Rust declaration order
unless the wire format says otherwise. Indices are u32, charges and byte
totals u64. A writer returns the published byte count or UINT32_MAX.
Discard scratch on refusal. Retry with more space only for capacity failures. A trap discards
the entire unpublished operation and its exact charge is unknown.

| Rust surface | K counterpart | State and publication |
|---|---|---|
| build.rs main | cc_build, cc_product | Build driver lends source and stores compiled plan and links per request |
| sources scroll, list, parent, keyed, repeated, signed_nan (also exported as *_source), press | cc_source, cc_source_part | K checks anchors and writes the replacement into caller storage |
| decode, missing, notes_plan, hello_plan, core | cc_compile, cc_missing, cc_product, cc_session | K requests compile and encode and selects the session. Rust compiles, decodes, admits, constructs and retains plans and engines |
| Font, viewport, VIEWPORT | ec_metrics, cc_viewport | K metric helper available. Rust supplies Font and public const. K selects the host viewport fields |
| product::{hello,press,rows,scroll,parent,list,window,notes}::{BYTES,LINKS,Core,core,core_with_layout} | cc_product, cc_session | K selects assets and session. Host retains static types, construction and layout factory |
| counts, delta | cc_counter, cc_counts, cc_delta, cc_deltas_mode | K writes CCCount rows and qualified names and computes changed pairs with profile-specific overflow handling |
| classes::Class, coordinate, classes/grid::coordinate | cc_grid | Value 0 equal, 1 unit, 2 differs |
| classes::Identities, Frames, Frames::compare, classify | cc_capacity, cc_walk, cc_preorder, cc_renumber, cc_compare, cc_origins, cc_structure, cc_side, cc_probes, cc_first_hit | One persistent ordinal table per subject, fresh pair for classify. Scene owns snapshots and hit tests |
| drive::phase, instructions, find, Options (layout, frames, blocked), APPLICATION, BLOCKED | cc_meter, cc_present | K selects metering and presentation. Rust owns find, constants, Options and closure invocation |
| drive::present, changed | cc_advance, cc_present, cc_publish_mode, cc_changed | One publication at a time until empty take. Apply then optionally probe blocked take before ack and frame |
| drive::Op, name, matrix, body, rows_fixture | cc_name, cc_row, cc_row_name, cc_target, cc_body | Indexed op and target. K writes reply JSON. Rust compiles the fixture |
| rows_op, rows_op_with, window_exchange_op, scrolled | cc_plan, cc_route, cc_drive, cc_scroll, cc_position | K writes CCRequest rows, argument spans and labels for setup, observation, measured event, drain and capture. K selects the last positioned scroll from host-projected causes |
| repeat, type_repeatedly, notes_phases, NotesStep, notes_turn, notes_reply | cc_drive, cc_repeat, cc_drain | Host supplies elapsed time, observers and opaque replies |
| agree, cheapest, total, by_kind | cc_frame, cc_compare, cc_minimum, cc_reading, cc_kinds, cc_kind_field | K groups charges, writes JSON and compares geometry. Host constructs the Rust Value from typed fields |
| Consecutive, name, consecutive, NotesTurn, ALL, name, notes_consecutive | cc_turn, cc_subject_name, cc_drive, cc_cycle | K chooses engine reuse, alternating inputs, names and shown reads. Host stores handles and binds K names at staging |
| judge::DECODE, NOTES_DECODE, FLAT, SIZES, Law, NOTES, Subject | cc_size, cc_row, cc_turn, cc_growth | Immutable matrix and bounds |
| Attempt, Reading, Reading::of | cc_phase, cc_reading_of, cc_attempts | K bills phases in order and pairs each attempt with its changed count |
| growths, judge, brackets | cc_growth, cc_judge, cc_verdict | Four borrowed readings, ordered failures of whole, input, acknowledgement, shape and attempts |
| rows_laws, rows_name, rows_whole, judge_rows, judge_notes | cc_group, cc_subject_name, cc_row, cc_name, cc_whole, cc_judge | K selects callback arguments and checks readings |
| calibrate::start_layout_capture, stop_layout_capture, capture_layout, rows_layout, notes_layout | cc_capture_event, cc_root, cc_capture_mode, cc_dirty_mode, cc_instrument | K edits CCCapture per thread and CCRoot per driver. Rust holds the layout handle |
| judge_calibrated, judge_layout_only, calibrate_list_decoder | cc_calibrate, cc_calibration_value, cc_layout, cc_decoder_sample | K selects samples and thresholds. Host polls futures and reads process counters |
| notes::Run (lines, frames), Driver (e, run), new, open, press, type_into, back, reply, finish, Answer | cc_settle, cc_notes, cc_event, cc_enqueue, cc_oldest, cc_release, cc_note | K formats log lines and maintains packed labels and slot indices in CCHeld. Host stores engine, snapshot, log and capabilities and performs events |
| list, SCHEDULES, schedule, compare | ec_bodies, cc_list_part, cc_schedule, cc_action, cc_difference, cc_frame, cc_compare | K chooses actions and compares lines, URLs and coordinates. Host assembles typed log entries and scene diagnostics |
| examples hello_core main and open, hello_core_all, hello_core_flex, hello_core_flex_buttons, hello_core_inline, notes_core, rows_core main | cc_recipe, cc_binding, cc_complete, cc_example, cc_metric, cc_screen, cc_row_count, cc_digits | K selects layouts, parses the Notes option and drives one engine per run. Host owns layout factories and retained handles |
| examples launch_core main and launch::report::launch | cc_launch_core, cc_launch_request, cc_launch, cc_report | K selects the Hello entry and advances the report. Host measures to first ack and retains engine until exit |

## Running the experiment

Run `./check.sh` here. Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, K_PIN, EXACT3_PIN and the pinned Rust toolchain. Put kmutate,
clang, ar, Python 3 and Node on PATH. The modules file fixes the join
order. The native and wasm32 library builds read only the listed K files.
The oracle needs the pinned Rust tree and its cached Cargo dependencies.
All Cargo invocations use offline, locked builds. The release probes
disable LTO for portable linking. RUST_TREE defaults to
EXACT3_BASE when provided by the environment. For a detached copy set
BASE_SNAPSHOTS to the checkout's examples/exact3/base/snapshot directory
and ENGINE_ROOT to examples/exact3/engine. Each base, cost and API
module is compared byte for byte with the upstream content.
A Darwin-only wrapper delegates native linking to the system linker.

The check stages two small workspaces under CARGO_TARGET_DIR. It compares
all original test files byte for byte with the pin before building. Rust
and the K adapter are distinct Cargo units. The supplemental Linux tests
and observation examples are separate files. The check writes evidence
including the two known failing opt-in table cases. It compares test
names, counts, diagnostics and exit codes. A new failure, different
failure set or unexplained exit fails the check. The two stock failures
remain visible in the summary and evidence.
The errors, missing host measurements and gaps are in [research.md](research.md).
No workspace manifest depends on exact-core-cost.

Run `./check.sh bench` for ten alternating pairs of optimized grid runs,
including fractional, signed-zero and nonfinite coordinates. Compare
elapsed nanoseconds and process high water marks in [baseline.txt](baseline.txt).
This is a baseline without a speed gate.

## Ownership and scope

K owns the mutation of caller-lent slices. Counts and lengths delimit
what may be published. Status values with other encodings are documented
in the relevant modules. The caller allocates and frees the backing
arrays. No K reference escapes the call. A frame's ordinal history lasts
for its subject's comparison run. The adapter holds raw ids and reserves
storage for indexed lookup and preorder. The K table grows geometrically.
The same table maps each scene key and hit until the run ends. The caller releases the storage
when the pair of subjects is dropped. A host failure during a measured
engine action can have effects the K driver cannot roll back.

The ABI exposes fixed-width data and byte requests. It cannot express a
borrowed Rust layout future or an engine's associated capability type.
Rust owns their lifetime, the process and thread measurements, the
revision objects, typed samples, scene and event diagnostics and the generic
product factories. Retained Rust bodies are explicit gaps. Generated
bindings and source from pinned dependencies are excluded from port
counts.
The mutation inventory in evidence.json stores the compiler pin and SHA-256
of each implementation and its focused replay. The hash includes
the active compiler pin, laser and kmutate binaries, mutation scripts,
module inventory, vendor files, extracted tests, generated vectors and
transitive callees. The fast command tries the first vector reaching
each function. Only survivors need the remaining focused tests.
A changed input invalidates the affected sweeps.
All non-mutation checks run on the active compiler.

## Records across the boundary

The nine public records live in requests.lsrk. K lends numeric rows,
and the host imports the compiler's generated types. The caller supplies
capacity and keeps opaque engine values alive. The combined import check
uses the real helper and caller across two K modules.

| Record | Lifetime and invariant |
|---|---|
| CCRequest | One plan of up to 64 effects. Adjacent ranges in one byte buffer contain label, method, path and payload, in that order. Distances apply to scroll and offset checks. |
| CCSettlement | One Notes turn. K counts revision requests through the sixty-fourth and controls work collection after a failed take or apply. |
| CCPresentation | One presentation loop. After a take, the next advance records the count and updates existing charges before requesting apply. |
| CCHeld | One outstanding request. The row carries a packed label range and an index into the dense handle buffer. The rows remain in release order after removal. |
| CCCapture | One thread. Start resets the charge. Stop preserves the last reading. |
| CCRoot | One wrapped driver. The saved constraint and widened width are distinct, including on repeated flushes. |
| CCProbe | One point in the 7 by 7 grid. The two Snapshot calls supply the selected ordinals. |
| CCCount | One parsed work field. A name range and u64 value are published only after the field is complete. |
| CCLaunch | One invocation of main. K selects the Hello entry, writes the report and requests retention. |

The command numbers in cc_effect and the argument writers are ASCII.
cc_drive lists the original command sequences. cc_route maps method
requests to g, find requests to r and observations to O. The original
code still selects the argument bytes. The executor uses J for a
drain without measurement, V for boot with a charged body, Y for a
refresh with the original title and Z for discarding a setup sample.

## Line counts

The 20 implementation files contain 1,949 lines of K. The
adapter has 1,762 lines under oracle/adapter. The remaining oracle
scripts, helpers and test code have 3,971 lines and check.sh has
72 lines. These are physical lines. The counts omit generated
bindings, data, manifests, Cargo.lock, vendor files and reproducers.
