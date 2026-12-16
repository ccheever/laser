# exact-origin-state

Experimental port of the collection and launch owners. See [the port rules](../../PORTING.md)
and [coverage](coverage.csv) for the evidence behind this interface. The six implementation
files and the replayed Rust test file reach rung 3. [Evidence](evidence.json)
records both pins, commands, approved and residual sites, and test counts.

The [launch interface](EXPORTS.md) for `semantics/difftest` lives in
[shared/launch.lsrk](shared/launch.lsrk). It operates on K records and a
caller-owned text buffer. Consumers need only this file.

## Interface and ownership

One OsState per collection owns a word arena. Zero denotes absence. Local
indices are u32, operation, read and sequence numbers are u64. A row is an
immutable vector of field handles. Identity follows the handle across compaction. A run owns its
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
| Draws (Live, Replay), RecordedDraw {turn,site,bytes}, DrawRefusal (Missing, Extra, Truncated, Order), capability | os_draw, os_extra, messages.lsrk, capture log |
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
| notebook_write_stamps | plan_collection_notebook_write_stamps via os_notebook on admitted columns |
| time, MAX_CLOCK_MS, time::{SOURCE,FIELDS,SEED_LIMIT,TimeError} | time.lsrk, OS_MAX_CLOCK, OS_SOURCE, os_field, OS_SEED_LIMIT, validation status |
| WallTime {epoch_at_zero,utc_offset}, validate, field | os_wall, os_field, launch frame |
| Place {locale,time_zone,seed,format_locale}, launched, validate, field | os_launched, os_place, os_field, launch frame |
| agent_seed, posix_locales, reads_wall_clock | os_seed, os_seed_message, os_locale, os_source and os_call 48, borrowed environment and resource strings |
| Launch {time,place,clock,window_name,rooted}, NONE, launching, launching_with, without_launch_time, extending_launch | os_launch, os_restore, per-thread frame stack, host invokes closures and unwind guard |
| launch_time, launch_place, launch_clock, launch_window_name, launch_rooted, current_launch | active K frame and host snapshot |

## Storage and calls

[types.lsrk](types.lsrk) fixes the root slots and the shared search result.
A vector stores length, offset, capacity and tag. Run slots 3 and 4 carry
the cutoff and known prefix. A Set step keeps two extra handles for the
input and output of its last merge. K owns the allocation cursor, index,
queues and handles. The host can only use offsets from the same live
session. The generated owner interface is a private transport for the
[typed adapter](oracle/adapter/state.rs). Arbitrary offsets and command
sequences are outside its contract.

[bridge.lsrk](bridge.lsrk) dispatches typed operations serialized as
scalar commands. A capture asks for live bytes with status 100. The
binding calls the producer once and resumes the same site, then invokes
the argument evaluator and sends the value back. K consumes replay draws
before point validation. Answer validation and application use separate
calls. Callers normally check admission before applying an answer.
On direct application a row without an admissible key enters anew on
each refresh and cannot contribute a leaving key. K returns
status codes and retains progress on ordinary refusal. Missing posted
edits or page links on unchecked application, out-of-range markers
and slots, and invalid stamp shapes produce K invariant refusals.
The adapter raises the corresponding panic. Input sizes and indices
are checked before conversion to the K word domain. A host allocation
or bounds trap aborts the job. Drop the whole session in that case.

The adapter converts values, interns Rust row identities, mirrors marker
slices for borrowed returns, holds the declaration for the caller and
downcasts opaque trackers. A thread-local owner stores launch facts. A
Rust drop guard requests restoration even during unwinding. K rewinds
launch storage on pop. At a typed call boundary, K requests collection
when the cursor reaches both 65,536 words and twice the last live size.
[The collector](collector.lsrk) pins the declaration prefix and copies
the reachable graph with a forwarding map. The binding rekeys only the
surviving record mirrors. A single call still needs room for its inputs,
live data and working storage. Physical capacity may stay at a high-water
mark. Equality uses a growable stack on native and Wasm.

K validates launch and locale fields and quotes a rejected seed in full.
[The committed table](debug_data.lsrk) classifies nonprinting scalars
and grapheme extenders. The differential check regenerates it from the
pinned toolchain and compares the bytes. The table is a K build input.

## Reproduction

Run from this directory. Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`
and `CARGO_TARGET_DIR` to the compiler, checker and writable caches. For
the differential run, set `RUST_TREE` to the pinned Exact3 tree. Select
the pinned Rust toolchain, supply the offline Cargo cache, and put clang,
wasm-ld, Python 3 and Node on PATH. The runner can also find wasm-ld in
the selected Rust sysroot. Supply the deployed compiler commit in `K_PIN` or via
`COMPILER_PIN_FILE`. The runner also recognizes the pin file under `KPORT`. Source
builds can use the compiler checkout's Git revision. A copied Exact3 tree
without Git metadata needs `EXACT3_PIN`.

```sh
./check.sh
./check.sh launch
./check.sh bench
unset RUST_TREE
./check.sh k
```

The default check includes the launch consumer. The `launch` command
runs that part alone and writes [launch-evidence.json](launch-evidence.json)
in the same work directory as the main evidence. The K-only command
tests the launch consumer using its committed vectors.

The check leaves both checkouts unchanged. Build products and the new
evidence go under `$CARGO_TARGET_DIR/origin-state-work`. The committed
evidence is a snapshot of a successful run. The benchmark prints raw
alternating pairs and process peak RSS. The last command builds and
verifies the native K owner, time library and freestanding Wasm using
only committed K inputs.

The full check compares one million seeded lines from each grammar
binary, with eight entry points per line. It compares NaNs by class
and other numbers by bits, including signed zeros. Either binary accepts the
zero-based index of a failing trial. Separate probes compare 400
refreshes with stock and bound live storage, require every adapter
entry to reach K and reject four substitutions across two entries. Two
return stock Rust answers directly. Two also discard a completed K call.
The dynamic integration pass forces collection even on small sessions.
Run the state drivers with the argument `edges` for the additional
82 comparisons. The full check runs them both normally and with
`OS_FORCE_COLLECTION=1`. Every native test report must list the expected
path, a complete entry and all expected tests. A rejected or invalidated
entry fails the check.

The full check also prepares the dynamic integration executables for
mutation tests. From this same checkout run the following command for
each file stem, changing both occurrences of `answers` to that stem.

```sh
kmutate answers.lsrk --root . --jobs 4 --timeout 90 --run 'python3 oracle/km.py answers' --out "$CARGO_TARGET_DIR/answers.tsv"
```

The mutation driver joins sources from the copy where it is invoked.
Native faults use `--dev --lean` and run the affected component's committed K vectors and
compare the two adapter streams. Plan, collector and heap replay also
exercise failed pushes in a disposable copy of the native runtime. They also run a compiled Notebook
selection and the original crate and direct dependent suites. Add
`--full` after the stem to run eleven extra dependent suites. Wasm
allocator faults run the portable K vectors and direct export probes.

Freestanding Wasm uses an initially zeroed borrowed word region. The caller
seals the initial prefix with command 56, checks command 57 between
calls and passes any weak record handles to os_collect_region. Reserve
space through the next collection and discard the region after a capacity
trap. Reacquire memory views after calls that may grow Wasm memory.
Wasm tests use 65,536 words per replay and for the collection threshold.
Other boundary tests use 8,192 words. Native builds use growable arenas.

## Code counted separately

The owner has 2,442 lines of authored production K and one generated
table line. The standalone launch module has 102 lines, including the
shared validators, and its example consumer has 84 lines. The test and
recording harness has 4,477 lines of Rust, Python, K and JavaScript in `oracle/`,
including the join and integration drivers. The Rust adapter has 1,377
more lines under `oracle/adapter/`, including 267 for private test
fixtures. These counts exclude manifests, shell entry point, lockfiles,
vendor copies, vectors and generated bindings. Only the original 4,465
Rust lines in the seven coverage rows count toward coverage.
