# Incremental engine costs

This experimental port is blocked below rung 3. The coordinate rule and
source rewrites have K implementations throughout. Other rows share work
with Rust. See [coverage.csv](coverage.csv) for file status and
[evidence.json](evidence.json) for the observed results. The prefix is cc_. A scalar tag follows Rust declaration order
unless the wire format says otherwise. Indices are u32, charges and byte
totals u64. A writer returns the published byte count or UINT32_MAX.
Discard scratch on refusal. Retry with more space only for capacity failures. A trap discards
the entire unpublished operation and its exact charge is unknown.

| Rust surface | K counterpart | State and publication |
|---|---|---|
| build.rs main | cc_product | Build driver lends source and stores compiled plan and links per request |
| sources scroll, list, parent, keyed, repeated, signed_nan (also exported as *_source), press | cc_source | K checks anchors and writes the replacement into caller storage |
| decode, missing, notes_plan, hello_plan, core | cc_product, cc_session | Only product selection and session are in K. Rust compiles, decodes, admits, constructs and retains plans and engines |
| Font, viewport, VIEWPORT | ec_font, cc_viewport | K metric helper available. Rust supplies Font and public const. K selects the host viewport fields |
| product::{hello,press,rows,scroll,parent,list,window,notes}::{BYTES,LINKS,Core,core,core_with_layout} | cc_product, cc_session | K selects assets and session. Host retains static types, construction and layout factory |
| counts, delta | cc_counter, cc_delta | K parses named readings and computes differences. Rust drops zeros |
| classes::Class, coordinate, classes/grid::coordinate | cc_grid | Value 0 equal, 1 unit, 2 differs |
| classes::Identities, Frames, Frames::compare, classify | cc_preorder, cc_renumber, cc_compare, cc_point | One persistent ordinal table per subject, fresh pair for classify. Scene owns snapshots and hit tests |
| drive::phase, instructions, find, Options (layout, frames, blocked), APPLICATION, BLOCKED | cc_meter, cc_present | K selects metering and presentation. Rust owns find, constants, Options and closure invocation |
| drive::present, changed | cc_present, cc_changed | One publication at a time until empty take. Apply then optionally probe blocked take before ack and frame |
| drive::Op, name, matrix, body, rows_fixture | cc_name, cc_row, cc_body | Indexed op and target. K writes reply JSON. Rust compiles the fixture |
| rows_op, rows_op_with, window_exchange_op, scrolled | cc_drive, cc_scroll | K requests setup, observation, measured event, drain and capture. Rust extracts scroll from the journal |
| repeat, type_repeatedly, notes_phases, NotesStep, notes_turn, notes_reply | cc_drive, cc_repeat, cc_drain | Host supplies elapsed time, observers and opaque replies |
| agree, cheapest, total, by_kind | cc_compare, cc_minimum, cc_reading, cc_kinds | K groups charges, writes JSON and compares geometry. Host compares URLs and owns the Rust Value |
| Consecutive, name, consecutive, NotesTurn, ALL, name, notes_consecutive | cc_turn, cc_drive | K chooses alternating inputs and shown reads. Host owns turn names, sequence loop and engine reuse |
| judge::DECODE, NOTES_DECODE, FLAT, SIZES, Law, NOTES, Subject | cc_size, cc_row, cc_turn, cc_growth | Immutable matrix and bounds |
| Attempt, Reading, Reading::of | cc_phase, cc_reading | K bills phases in order and pairs each attempt with its changed count |
| growths, judge, brackets | cc_growth, cc_judge | Four borrowed readings, ordered failures of whole, input, acknowledgement, shape and attempts |
| rows_laws, rows_name, rows_whole, judge_rows, judge_notes | cc_row, cc_name, cc_whole, cc_judge | K selects callback arguments and checks readings |
| calibrate::start_layout_capture, stop_layout_capture, capture_layout, rows_layout, notes_layout | cc_capture, cc_dirty | One capture per thread. Driver retains layout handle and root space until retirement |
| judge_calibrated, judge_layout_only, calibrate_list_decoder | cc_calibrate, cc_calibration_value, cc_layout, cc_decoder_sample | K selects samples and thresholds. Host polls futures and reads process counters |
| notes::Run (lines, frames), Driver (e, run), new, open, press, type_into, back, reply, finish, Answer | cc_notes, cc_held | K selects take through cancellation and oldest matching request. Host stores engine, snapshot, log and capabilities and performs events |
| list, SCHEDULES, schedule, compare | ec_bodies, cc_schedule, cc_difference, cc_compare | K chooses actions and compares lines and coordinates. Host formats and checks frame URLs |
| examples hello_core main and open, hello_core_all, hello_core_flex, hello_core_flex_buttons, hello_core_inline, notes_core, rows_core main | cc_example, cc_metric | One engine per run. Host owns layout factories and retained handles |
| examples launch_core main and launch::report::launch | cc_launch, cc_report | Rust main passes open. Host measures to first ack and retains engine until exit |

## Running the experiment

Source the lane environment and run `./check.sh` here. In another checkout
provide LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, K_PIN, EXACT3_PIN and the pinned Rust toolchain. Put kmutate,
clang, ar, Python 3 and Node on PATH. The modules file fixes the join
order. The native and wasm32 library builds read only the listed K files.
The oracle needs the pinned Rust tree and its cached Cargo dependencies.
All Cargo invocations use offline, locked builds.

The check stages two small workspaces under CARGO_TARGET_DIR. It compares
all original test files byte for byte with the pin before building. Rust
and the K adapter are distinct Cargo units. The supplementary Linux tests
and observation examples are separate files. The check writes evidence
even for the two known failing opt-in table cases and then exits nonzero.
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
storage for indexed lookup and preorder. The caller releases the storage
when the pair of subjects is dropped. A host failure during a measured
engine action can have effects the K driver cannot roll back.

The ABI exposes fixed-width data and byte requests. It cannot express a
borrowed Rust layout future or an engine's associated capability type.
Rust owns their lifetime, the process and thread measurements, the
revision objects, typed samples, error formatting and the generic
product factories. Retained Rust bodies are explicit gaps. Generated
bindings and source from pinned dependencies are excluded from port
counts. The 13 implementation files contain 894 lines of K. Scaffolding
is 1,164 lines under oracle/adapter, 1,264 in the other oracle scripts,
helpers and test code, and 43 in check.sh. Data files, Cargo.lock and
vendor files are excluded from these totals.
