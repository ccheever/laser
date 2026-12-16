# exact-engine-origin

Catalog, development and styled startup have file-level rung 3 evidence.
Five source files still depend on mixed implementation paths. The port
does not replace the whole engine.

Experimental interface for the origin collection engine. The table names
the intended K boundary, including proposed entries that still require
dependency work. [Coverage](coverage.csv) records the implemented
subset and its evidence. Until a path has been replaced, its state and
failure handling stay with the Rust reference. No shipping changes.

## Interface and ownership

Names in grouped method rows map in order to the same spelling with the
`eo_` prefix unless another name appears. Each session has its own door,
pending selection, hook and optional source. The caller lends immutable
plan facts and returns host operation results. The session releases its
storage on drop. Slot offsets use u32. Styled site counts, tickets, clock identities,
byte counts and operation numbers use u64. A failed admission leaves the
ticket live. A superseded read consumes it. Only an accepted publication
releases the backup. Discard unpublished work on a trap.

| Rust public surface | K counterpart | Owner and transfer |
|---|---|---|
| RowPairConfig, Draws (Live, Replay), notebook_write_stamps | core engine row pair input, origin-state draw stream, plan stamp predicate | Reexports. Plan owns stamps, session takes config and draws |
| PlainPlatform(pub Box<dyn Platform>), StyledPlatform::measure | eo_run, eo_measure | Caller owns measurer, K joins runs and selects size and width |
| Origin {app_id, epoch, draws} | EoOrigin | Pending startup transfers these to the hook on first open |
| Capability::{Engine, Source}, SourceCapability | EoCapability, EoSource | Core and source own separate one-shot tickets |
| CollectionCapability, kind | eo_mint, eo_admit, eo_read, eo_settle | Session door owns issuance, generation, op, read and spent flag |
| Collecting | EoSession | Sole owner of door, hook handle, pending plan, viewport and served load |
| field_number, port_write | eo_field_number, eo_write | Borrow a point, transfer owned fields to the writer |
| catalog, descriptor, shape_id | eo_catalog, eo_descriptor, eo_shape_id | Catalog owns ordered fields, key numbers, projections, source and digest |
| reads_wall_clock, reads_elapsed_clock, development_plan | eo_resources, eo_elapsed, eo_envelope | Borrowed plan units, decoder returns admitted plan or refusal |
| ClockEntries {wall, elapsed, wake}, for_plan, bits, from_bits | EoClocks, eo_clocks, eo_bits, eo_from_bits | Copy value, waking implies elapsed on derivation only |
| CollectionLinks, FLAT, NOTEBOOK | EoLinks, EO_FLAT, EO_NOTEBOOK | Immutable link selection, stamped capture only for notebook |
| for_admitted_plan, for_plan, with_mapped_fields, with_paging, with_composite_window, with_served_order, with_projected_order | eo_for_admitted_plan, eo_for_plan and eo_with | Copy configuration, paging freezes the decoder at selection |
| interim_edit, has_projected_order, decode, select, SelectCollection::Checked and select | projected slot, link bit 3, eo_reader, eo_select, checked plan handle | Validate features before transferring the plan |
| SelectedCollection, plan, paging, Borrow::borrow | EoSelected, eo_plan, eo_paging, eo_plan | Checked selection lends plan and optional paging |
| PagingLinks::{PAGED, PAGED_MAPPED}, PageSlot, PageLoop, counts | EO_PAGED, EO_PAGED_MAPPED, EoPage, eo_page_counts | Load owns token set, next URL, committing batch, ack and counters |
| PageCounts {requests, commits, answered, most_out}, page_counts | EoPage, eo_page | Snapshot. Load charges on request, commit and settlement |
| ServedCounts {requests, bytes, numbers, reread, kind_inspections, converted, replaces, replaced_rows}, served_counts, close_served, unstored_replies | EoFlight, eo_source event 3, eo_unstored_replies | Source owns request, cancellation, staged rows and outstanding batches |
| Collecting::new, new_selected, new_with_links, opened_with_accounts, from_selected, opened, opened_selected | eo_new, eo_new_selected, eo_new_with_links, eo_opened_with_accounts, eo_from_selected, eo_opened, eo_opened_selected | Startup validates session, restores fields and prepares the hidden window |
| from_styled_selected, from_styled_selection, from_styled_dynamic | eo_style_open routes 1, 2 and 3 with eo_style_host | Host lends styled measurer. Selection checks write sites before constructing core |
| set_row_pairs, is_open, now_ms, wall_time, slot, derive, resource, failed_resources, account_seal, sealed_handle, timer_deadline | eo_* core views | Core owns clock, values, config and account seal. Caller takes copied results |
| draws, draw_refusal, finish_replay, head, counts, unsaved, unconfirmed, rollbacks_owed, unshown_refusals, window_limit | eo_* hook views | Origin state owns fold, replay, debt and window counts |
| live_clock, clock_to, fits, opening, shape, admit, open_kept_for_account, take_kept | eo_* session operations | Core owns kept bytes and sample callback. Door validates, hook settles and publishes |
| Engine::Capability, info, post, run, sync, deliver, take_work, take_cancelled | EoCapability, eo_scroll, eo_drive and host forwards | Session drains core before source. Hook observes concluded turns and retries debt |
| Engine::resize, acknowledge, refuse, take_revision, open, url, turns, next_turn_index, forget_turns | eo_drive and core forwards | Core owns scene, turns and revision. Accepted resize updates window |
| ShownInputs::shown_identity, post_shown, Calls::take_calls | eo_shown_identity, eo_post_shown, eo_take_calls | Core owns shown identity and yields calls once |
| Collections::CollectionCapability, collection_info, take_collection_work, deliver_collection | EoTicket, eo_collection_info, eo_take_collection_work, eo_deliver_collection | Door checks session, epoch, ticket, owner, consumption, kind and op before settlement |
| engine, take_haptics, acknowledge_dialogs, set_presented_dialogs, native_decision, image_sizes | eo_development, eo_record, eo_running | Core owns host commands. Session publishes after dialogue and image updates |
| type_from_host, deliver_recorded, style_traced, located, running_plan | eo_development, eo_record, eo_running | Drain before typing, admit before recording, publish after callback. Caller takes decoded plan |

## Implemented boundary

Only the functions listed below are available in the K build. The
interface table above also names the remaining target surface. Each K
call operates on the calling session's loans. No global handle table or
process-wide state is shared between sessions.

| Module | What crosses the boundary |
|---|---|
| catalog | eo_field_kind, eo_layout, eo_position, eo_descriptor, eo_catalog, eo_part_fits and eo_shape_id operate on an admitted schema. K hashes and lays out the 14-word header, projections and field triples. Rust supplies typed plan facts and the static Rust view |
| links, clock, opening | eo_with preserves builder order. eo_bind resolves EoBindings from the product word. eo_reader and eo_envelope choose dependency decoders. eo_resources and eo_elapsed scan byte projections. eo_bits, eo_unbits and eo_clocks encode clock choices. Rust binds selected slots, reads admitted instructions and queries never_wakes. Exported functions cannot run during Rust const evaluation |
| lib, rows | eo_slots, eo_drive, eo_write, eo_field_number, eo_set_places, eo_turn, eo_window, eo_row, eo_signed, eo_measure and eo_run drive delivery, select point fields and reads, generate code, convert rows and prepare text. Rust owns live core operations and typed values |
| door | EoDoor and EoIssued define the issuer and every slot. eo_reservation, eo_mint, eo_read, eo_admit and eo_settle select a 256-ticket page and check the full ticket. Rust lends the page, checks ReplyEpoch and asks whether the origin state accepts the answer |
| session | eo_debt, eo_publish, eo_launch and eo_scroll own pending causes, fallback and log requests, sample checks and scroll effects. The core calls back while Rust holds the live backup |
| served | EoSlots carries primary, secondary and projected positions from opening. eo_source, eo_unstored_replies, eo_delivery, eo_decode, eo_account, eo_inexact, eo_key_error and eo_http_ok decide flight, refusal precedence, retry and cost. Rust retains typed requests, source conversion, formatting and dependency calls |
| paged | eo_first, eo_next, eo_page_result, eo_recover, eo_hash, eo_bins, eo_index, eo_candidate, eo_cursor, eo_store_cursor and eo_page control cursor history, routing, counters, commit and settlement. The linked build calls eo_authority before core-fetch normalization. K chains and rehashes EoCursor rows. Rust lends initialized storage and per-token frames |
| hook | eo_prepare, eo_executable, eo_place, eo_override and eo_capture index EoRange values into EoSite rows, order lowering and capture, select indices, report malformed PCs and govern write publication. Rust lends typed Step and Scope values to nested dependency operations |
| development, styled | eo_development, eo_record, eo_running, eo_style_open and eo_style_host choose every host request and completion. Rust supplies native trait objects and carries the requested values. A second Rust build selects native dialogs and canvas images |

Inputs such as names, text runs, cursor tokens and resource names are
loans from Rust str or String. They have already passed UTF-8 validation.
The digest's app identifier goes through ca_utf8. Internal plan and log
projections are private trusted inputs. A rejected row's scratch buffer
is unpublished. The host must drop a trapped call's work. The issuer names the next page before the host lends its storage.
An undersized loan leaves the issuer unchanged.

## Verification

Set LASER, LASER_LEAN_CHECK, LASER_PIN, EXACT3_PIN and RUST_TREE as in
[PORTING.md](../../PORTING.md). RUST_TREE defaults to EXACT3_BASE.
Provide CARGO_TARGET_DIR and LASER_CACHE_DIR to reuse build output.
Otherwise the driver creates temporary directories. Select
the Rust toolchain pinned in that tree. The scripts need Python 3, Node,
Cargo and the pinned compiler. Paths in the evidence use $WORK for
CARGO_TARGET_DIR/engine-origin. The check leaves the checkout untouched.
It writes fresh evidence.json, reach.tsv, vectors.txt and observations.txt
under $WORK. The linked report goes to $WORK/linked/linked.json and
the automatic mutation table to $WORK/mutations/mutation-results.tsv.
The checked-in copies record the last verified run.

* `./check.sh` verifies Lean, checks regenerated Rust vectors and observer
  events against the committed data, runs all three native arms and the
  wasm32 tests, refuses the named faults and compares the two Cargo
  suites and nine example programs. It also runs both ignored model
  tests. See [evidence](evidence.json) and [runtime calls](oracle/reach.tsv).
* `./check.sh refresh` runs the full suite and writes candidate evidence
  under $WORK after tool or source changes. The ordinary check compares
  its fresh compiler pin, source digest, Lean counts, generator statistics
  and mutations with the committed evidence.
* `./check.sh generate` runs the seeded byte and scalar differential alone.
  The normal check also runs it, compares endpoint outputs and requires
  each direct adapter entry to fail a real test when skipped. Twenty-seven
  challenges also change successful results. A separate two-key
  endpoint challenges each of 23 words for catalog and descriptor
  and checks a renamed schema loan with the Rust plan unchanged. Every command
  verifies all shared base files against the latest published snapshot.
* `./check.sh linked` runs a separate combined build with the vendored
  K core-eval, origin-state and core-fetch adapters. This uses a second
  disposable mirror below $WORK/linked. See [combined results](oracle/linked.json).
* `python3 repro/check.py` checks availability of the pending entries and
  compares both sides of the URL limit. The old cleaned-path limit now passes.
  The cleaned empty port and authority cases also agree. See [the reproducer](repro/paged.rs).
* `./check.sh replay` uses the committed corpus without a Rust checkout.
  This includes 553 origin checks and four additional Plan cases.
* `./check.sh plan` runs the Plan replay and three negative controls.
  The full suite also regenerates these candidate inputs from the three
  original Rust tests that return before any origin entry runs.
* `./check.sh all` runs the Core controls, normal check, automatic audit,
  combined dependency suite and timing benchmark.
* `./check.sh mutate` checks the stored pin and fingerprint per implementation.
  The ordinary check verifies the [manifest](oracle/mutation-inputs.json)
  without sampling. The mutation command resamples changed inputs and
  checks the list of [equivalent faults](mutation-survivors.tsv).
* `./check.sh controls` runs the three Core-only binaries. Hello uses the
  pinned app. The memory driver uses a supplemental one-note input in
  oracle/memory.contract. None invokes origin.
* `./check.sh bench` prints eleven optimized pairs and checksums.

The observer and adapter are separate builds in a disposable mirror.
The observer adds read-only taps and two supplemental test functions.
The integrated build restores the original source before installing the
adapter. It leaves the tests, fixtures and dependent unchanged. A generated
forwarding layer records each successful K entry once per test thread.
The ordinary mixed results cover only the slices above. The compile-fail
doctest, manifest checks and clients of Core alone cannot report K calls.

The field-number API uses zero to signal overflow. Callers with overflow
checks on panic with the original Rust message. Callers with checks off
receive zero. The suite exercises both settings independently of debug
assertions. The clock clamp maps NaN input to positive zero. No
floating operation under test produces NaN. The text protocol copies
raw font and width bits, including any NaN payload, without arithmetic.

The 1,185 local K lines exclude scaffolding. The adapter, wire projection,
call recorder, probes and linked installer occupy 1,643 lines.
The remaining oracle code and private checks occupy 2,603 lines.
The launcher, diagnostic reproducers, generated bindings and data are
separate. The 645 vendored inputs include 4,642 lines of Python and Rust.
