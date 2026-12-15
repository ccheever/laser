# exact-origin-state

Experimental port of the collection and launch owners. See [the port rules](../../PORTING.md)
and [coverage](coverage.csv) for the evidence behind this interface. Names below
describe the intended interface, including work still at rung zero.

## Interface and ownership

One OsState per collection owns a word arena. Zero denotes absence. Local
indices are u32, operation, read and sequence numbers are u64. A row is an
immutable vector of field handles. Identity is its arena index. A run owns its
own vector of row handles and frontier. The fold alone creates replacement
rows and caches a Set's last input and output on the step. The origin owns
the FIFO, staged and retained edits, draw cursor, base, presentation and
publication debt. Only a successful publication opens the first window.

The Rust boundary supplies typed Plan projections, closure results, entropy,
thread identity, opaque Any payloads and object mirrors needed by the VM.
K requests these operations and owns transition and refusal decisions.
Unexpected traps invalidate the failed job. No claim is made about its charge.

| Rust public item (OriginState unless qualified) | K counterpart and owner |
|---|---|
| Head {seq,last_op}, Op {epoch,counter} | os_head, os_op immutable arena entries |
| Field (Text, Number, Bool), Point (Add, Put, Set, Remove) | os_text, os_number, os_bool and os_step, capture arena |
| OriginWork (Open, Edit, Read), OriginAnswer (Opened, Committed, Refused, Reconcile, Window, Sourced, Served, Paged), PortRefusal {code,message,reason} | os_work, os_answer, os_failure, owner messages |
| MAX_POINTS, MAX_WINDOW, WINDOW_LEAD, RECOVERY | OS_MAX_POINTS, OS_MAX_WINDOW, OS_LEAD, OS_RECOVERY |
| Draws (Live, Replay), RecordedDraw {turn,site,bytes}, DrawRefusal (Missing, Extra, Truncated, Order), capability | os_draw, os_extra, os_message, capture log |
| OriginCounts (edits, head_uses, reads, read_rows, entering, changed, leaving, captures, add_result_values, stamp_floor_reads, stamped_points, probes, shifts, diffed, copied, validated, updates, publications) | OS_COUNTS range, charged at operation |
| WindowLinks::{EXTENDED,DOUBLE_VALIDATION,DOUBLE_DIFF}, ProjectedOrderLinks::PROJECTED | os_validate, os_based, os_projected, mode selected per state |
| PageLinks::PAGED, PageWindow (Unchanged, Delta, Reset), PageSeed (None, Refold, Publishes, StrictHead, Strands, KeepsCurrent) | os_page, os_index, OS_PAGE_SEED, page index belongs to state |
| OriginState, new, declaration, window_slot, markers, marker_sites | OsState, os_new, os_site, os_markers. Borrowed Rust plan and slice mirrors |
| with_window_links, with_paging, with_projected_order, set_window_links, set_page_links, set_limit | owner configuration fields, selected before use |
| kept_current, unfenced, no_retake, retake_kept, page_seed | development flags in owner |
| set_viewport, limit, take_owed_read, force_demand_read, live_read, superseded | os_viewport, os_retake, os_demand, os_superseded, live read fields |
| take_work, draws, draw_refusal, finish_replay, head, counts | os_take, draw history and refusal, os_extra, head and cost fields |
| unshown_refusals, ask_is_out, waiting, unconfirmed, rollbacks_owed | ask and rollback fields, os_waiting, os_posted |
| capture_with, concluded, turn_ended_pure | os_capture, os_concluded, os_turn. Host calls evaluator |
| fits, apply_answer_pure | os_fits, os_answer. Only the latter settles work |
| has_owed, owe, clear_refused_publication, begin_publish, conclude_publish | os_owe, os_begin, os_publish, publication debt and latch |
| projection_reads_ref, set_projection_reads, take_projection_reads, reply_status_ref, set_reply_status | owner presence tokens, host holds and downcasts Any |
| notebook_write_stamps | os_notebook on projected plan facts |
| time, MAX_CLOCK_MS, time::{SOURCE,FIELDS,SEED_LIMIT,TimeError} | time.lsrk, OS_MAX_CLOCK, OS_SOURCE, os_field, OS_SEED_LIMIT, validation status |
| WallTime {epoch_at_zero,utc_offset}, validate, field | os_wall, os_field, launch frame |
| Place {locale,time_zone,seed,format_locale}, launched, validate, field | os_launched, os_place, os_field, launch frame |
| agent_seed, posix_locales, reads_wall_clock | os_seed, os_locale, os_source, borrowed environment and resource strings |
| Launch {time,place,clock,window_name,rooted}, NONE, launching, launching_with, without_launch_time, extending_launch | os_launch, os_restore, per-thread frame stack, host invokes closures and unwind guard |
| launch_time, launch_place, launch_clock, launch_window_name, launch_rooted, current_launch | active K frame and host snapshot |

## Reproduction

Run `./check.sh` in this directory in a lane with lane-env.sh and the pinned
rust tree. `./check.sh bench` compares optimized wall-time validation on
the same input bit patterns, including the binding call. Use raw alternating
paired samples, equal accepted counts and peak memory as a baseline only.
