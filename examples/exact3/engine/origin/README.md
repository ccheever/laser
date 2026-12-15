# exact-engine-origin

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
storage on drop. Indices and lengths use u32, tickets, clock identities,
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
| field_number, port_write | eo_field_number, eo_port_write | Borrow a point, transfer owned fields to the writer |
| catalog, descriptor, shape_id | eo_catalog, eo_catalog with eo_shape_id, eo_shape_id | Catalog owns ordered fields, key numbers, projections, source and digest |
| reads_wall_clock, reads_elapsed_clock, development_plan | eo_wall, eo_elapsed, eo_development_plan | Borrowed plan units, decoder returns admitted plan or refusal |
| ClockEntries {wall, elapsed, wake}, for_plan, bits, from_bits | EoClocks, eo_clocks, eo_bits, eo_from_bits | Copy value, waking implies elapsed on derivation only |
| CollectionLinks, FLAT, NOTEBOOK | EoLinks, EO_FLAT, EO_NOTEBOOK | Immutable link selection, stamped capture only for notebook |
| for_admitted_plan, for_plan, with_mapped_fields, with_paging, with_composite_window, with_served_order, with_projected_order | eo_for_admitted_plan, eo_for_plan and eo_with_* | Copy configuration, paging freezes the decoder at selection |
| interim_edit, has_projected_order, decode, select, SelectCollection::Checked and select | eo_interim_edit, eo_has_projected_order, eo_decode, eo_select, EoSelected | Validate features before transferring the plan |
| SelectedCollection, plan, paging, Borrow::borrow | EoSelected, eo_plan, eo_paging, eo_plan | Checked selection lends plan and optional paging |
| PagingLinks::{PAGED, PAGED_MAPPED}, PageSlot, PageLoop, counts | EO_PAGED, EO_PAGED_MAPPED, EoPage, eo_page_counts | Load owns token set, next URL, committing batch, ack and counters |
| PageCounts {requests, commits, answered, most_out}, page_counts | eo_page ledger, counters at indices 1–4 | Snapshot. Load charges on request, commit and settlement |
| ServedCounts {requests, bytes, numbers, reread, kind_inspections, converted, replaces, replaced_rows}, served_counts, close_served, unstored_replies | eo_source ledger, eo_source event 3, eo_unstored_replies | Source owns request, cancellation, staged rows and outstanding batches |
| Collecting::new, new_selected, new_with_links, opened_with_accounts, from_selected, opened, opened_selected | eo_new, eo_new_selected, eo_new_with_links, eo_opened_with_accounts, eo_from_selected, eo_opened, eo_opened_selected | Startup validates session, restores fields and prepares the hidden window |
| from_styled_selected, from_styled_selection, from_styled_dynamic | eo_from_styled_selected, eo_from_styled_selection, eo_from_styled_dynamic | Host lends styled measurer. Selection checks write sites before constructing core |
| set_row_pairs, is_open, now_ms, wall_time, slot, derive, resource, failed_resources, account_seal, sealed_handle, timer_deadline | eo_* core views | Core owns clock, values, config and account seal. Caller takes copied results |
| draws, draw_refusal, finish_replay, head, counts, unsaved, unconfirmed, rollbacks_owed, unshown_refusals, window_limit | eo_* hook views | Origin state owns fold, replay, debt and window counts |
| live_clock, clock_to, fits, opening, shape, admit, open_kept_for_account, take_kept | eo_* session operations | Core owns kept bytes and sample callback. Door validates, hook settles and publishes |
| Engine::Capability, info, post, run, sync, deliver, take_work, take_cancelled | EoCapability, eo_* | Session drains core before source. Hook observes concluded turns and retries debt |
| Engine::resize, acknowledge, refuse, take_revision, open, url, turns, next_turn_index, forget_turns | eo_* | Core owns scene, turns and revision. Accepted resize updates window |
| ShownInputs::shown_identity, post_shown, Calls::take_calls | eo_shown_identity, eo_post_shown, eo_take_calls | Core owns shown identity and yields calls once |
| Collections::CollectionCapability, collection_info, take_collection_work, deliver_collection | EoTicket, eo_collection_info, eo_take_collection_work, eo_deliver_collection | Door checks session, epoch, ticket, owner, consumption, kind and op before settlement |
| engine, take_haptics, acknowledge_dialogs, set_presented_dialogs, native_decision, image_sizes | eo_* development entries | Core owns host commands. Session publishes after dialogue and image updates |
| type_from_host, deliver_recorded, style_traced, located, running_plan | eo_* development entries | Drain before typing, admit before recording, publish after callback. Caller takes decoded plan |

## Implemented boundary

Only the functions listed below are available in the K build. The
interface table above also names the remaining target surface. Each K
call operates on the calling session's loans. No global handle table or
process-wide state is shared between sessions.

| Module | What crosses the boundary |
|---|---|
| catalog | eo_shape_id and eo_catalog take admitted schema bytes. K hashes and lays out fields, keys, ordering and source. The output begins with 14 u32 words followed by field triples. Rust builds the plan projection and allocates a static descriptor mirror |
| links, clock, opening | eo_for_plan, eo_for_admitted_plan, eo_select and the clock functions operate on feature bits, resource names and decoded instruction pairs. eo_bound, eo_prohibited, eo_web and eo_matches check startup inputs. Plan decoding, never_wakes, const tables and callback binding stay in Rust |
| lib, rows | eo_field_number, eo_set_places, eo_turn, eo_window, eo_row, eo_signed, eo_measure and eo_run choose reads, generate code, validate and convert rows, and prepare text. Rust stores the typed slot and values, lends buffers, invokes the measurer and maps points to port writes |
| door | eo_mint, eo_read, eo_admit and eo_settle own the ticket log. A five-word slot stores kind, operation epoch and counter, read and spent state. Rust grows the backing vector, checks ReplyEpoch and asks the origin state whether the reply fits |
| session | eo_debt, eo_publish, eo_launch and eo_scroll control the pending cause, fallback and log requests, clock range and scroll effects. The real CoreEngine owns the turn and calls back for fallback facts. Rust holds the backup across that call |
| served, paged | eo_source, eo_unstored_replies, eo_inexact, eo_http_ok, eo_next, eo_cursor, eo_store_cursor and eo_page own transitions, cursor membership and selected counters. Rust holds the payloads, URLs, data decoders, diagnostics and source converter |
| hook, development, styled | eo_argument and eo_override select borrowed values. eo_development and eo_styled issue host and site-check requests. Rust supplies the scope, lowering, marked evaluation, CoreEngine calls and native trait objects |

Inputs such as names, text runs, cursor tokens and resource names are
loans from Rust str or String. They have already passed UTF-8 validation.
The digest's app identifier goes through ca_utf8. Internal plan and log
projections are private trusted inputs. A rejected row's scratch buffer
is unpublished. The host must drop a trapped call's work. A full ticket
loan requests growth and retries without issuing a ticket.

## Verification

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, LASER_PIN,
EXACT3_PIN and RUST_TREE as in [PORTING.md](../../PORTING.md). Select
the Rust toolchain pinned in that tree. The scripts need Python 3, Node,
Cargo and the pinned compiler. Paths in the evidence use $WORK for
CARGO_TARGET_DIR/engine-origin.

* `./check.sh` verifies Lean, checks regenerated Rust vectors and observer
  events against the committed data, runs all three native arms and the
  wasm32 tests, refuses the named faults and compares the two Cargo
  suites and nine example programs. It also runs both ignored model
  tests. See [evidence](evidence.json) and [runtime calls](oracle/reach.tsv).
* `./check.sh replay` uses the committed corpus without a Rust checkout.
* `./check.sh all` runs the Core controls, normal check and automatic audit.
* `./check.sh mutate` repeats the additional kmutate audit, one fault per
  copy, checking the list of [equivalent faults](mutation-survivors.tsv).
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

Scaffolding line counts are 619 for the adapter, including the shared
wire projection and call recorder, and 1,247 for the oracle, test driver,
K-only private checks and benchmark. The shell launcher, generated
bindings, vector data and 459 dependency files are excluded. The 622
lines in the local K modules are counted separately. No scaffolding
counts toward the port.
