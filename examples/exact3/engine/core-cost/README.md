# Incremental engine costs

The interface below is the port plan. See coverage.csv for what actually
runs in K. The prefix is cc_. A scalar tag follows Rust declaration order
unless the wire format says otherwise. Indices are u32, charges and byte
totals u64. A writer returns the published byte count or UINT32_MAX.
Discard scratch on refusal and retry with a larger buffer. A trap discards
the entire unpublished operation and its exact charge is unknown.

| Rust surface | K counterpart | State and publication |
|---|---|---|
| build.rs main | cc_product | Build driver lends source and stores compiled plan and links per request |
| sources scroll, list, parent, keyed, repeated, signed_nan (also exported as *_source), press | cc_source | K checks anchors and writes the replacement into caller storage |
| decode, missing, notes_plan, hello_plan, core | cc_product, cc_session | Host holds opaque shared plans, admission map and engine handles across calls |
| Font, viewport, VIEWPORT | ec_font, cc_viewport | Immutable metrics and copied viewport |
| product::{hello,press,rows,scroll,parent,list,window,notes}::{BYTES,LINKS,Core,core,core_with_layout} | cc_product, cc_session | Static build assets, one session and optional layout factory per construction |
| counts, delta | cc_counter, cc_delta | K selects named readings and nonzero differences |
| classes::Class, coordinate, classes/grid::coordinate | cc_grid | Value 0 equal, 1 unit, 2 differs |
| classes::Identities, Frames, Frames::compare, classify | cc_preorder, cc_renumber, cc_compare, cc_point | One persistent ordinal table per subject, fresh pair for classify. Scene owns snapshots and hit tests |
| drive::phase, instructions, find, Options (layout, frames, blocked), APPLICATION, BLOCKED | cc_phase, cc_present | K requests counter and engine calls. Caller retains closures |
| drive::present, changed | cc_present, cc_changed | One publication at a time until empty take. Apply then optionally probe blocked take before ack and frame |
| drive::Op, name, matrix, body, rows_fixture | cc_name, cc_row, cc_body, cc_product | Indexed op and target. K writes reply JSON |
| rows_op, rows_op_with, window_exchange_op, scrolled | cc_drive, cc_scroll | K requests setup, observation, measured event, drain and capture. Engine owns journal |
| repeat, type_repeatedly, notes_phases, NotesStep, notes_turn, notes_reply | cc_drive, cc_repeat | Host supplies elapsed time, observers and opaque replies |
| agree, cheapest, total, by_kind | cc_compare, cc_minimum, cc_phase | K compares results and groups charges, caller lends samples |
| Consecutive, name, consecutive, NotesTurn, ALL, name, notes_consecutive | cc_name, cc_turn, cc_drive | K chooses alternating inputs, fresh or continuing engine and shown reads |
| judge::DECODE, NOTES_DECODE, FLAT, SIZES, Law, NOTES, Subject | cc_size, cc_row, cc_turn, cc_growth | Immutable matrix and bounds |
| Attempt, Reading, Reading::of | cc_phase, cc_reading | K bills phases in order and pairs each attempt with its changed count |
| growths, judge, brackets | cc_growth, cc_judge | Four borrowed readings, ordered failures of whole, input, acknowledgement, shape and attempts |
| rows_laws, rows_name, rows_whole, judge_rows, judge_notes | cc_row, cc_name, cc_whole, cc_judge | K selects callback arguments and checks readings |
| calibrate::start_layout_capture, stop_layout_capture, capture_layout, rows_layout, notes_layout | cc_capture, cc_dirty | One capture per thread. Driver retains layout handle and root space until retirement |
| judge_calibrated, judge_layout_only, calibrate_list_decoder | cc_calibrate, cc_growth, cc_minimum | K selects samples and thresholds. Host polls futures and reads process counters |
| notes::Run (lines, frames), Driver (e, run), new, open, press, type_into, back, reply, finish, Answer | cc_notes, cc_held, cc_present | One snapshot and ordered request slots per driver, retained on duplicate delivery |
| list, SCHEDULES, schedule, compare | cc_body, cc_schedule, cc_compare | K chooses actions, compares lines and frames |
| examples hello_core main and open, hello_core_all, hello_core_flex, hello_core_flex_buttons, hello_core_inline, notes_core, rows_core main | cc_example, cc_metric | One engine per run. Host owns layout factories and retained handles |
| examples launch_core main and launch::report::launch | cc_launch | Host measures to first ack, process retains engine until exit |

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUST_TREE set. The benchmark
is ./check.sh bench. Its primary workload is a fixed sequence of grid
classifications including exact, fractional and nonfinite coordinates.
Report raw paired elapsed times and process high water marks, with no
speed gate. No workspace manifest depends on exact-core-cost.
