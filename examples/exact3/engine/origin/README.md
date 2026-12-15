# exact-engine-origin

Experimental interface for the origin collection engine. The table names
the intended K boundary. [Coverage](coverage.csv) records the implemented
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
| PlainPlatform(pub Box<dyn Platform>), StyledPlatform::measure | EoPlatform, eo_measure | Caller owns measurer, K joins runs and selects size and width |
| Origin {app_id, epoch, draws} | EoOrigin | Pending startup transfers these to the hook on first open |
| Capability::{Engine, Source}, SourceCapability | EoCapability, EoSource | Core and source own separate one-shot tickets |
| CollectionCapability, kind | EoTicket, eo_kind | Session door owns issuance, generation, op, read and spent flag |
| Collecting | EoSession | Sole owner of door, hook handle, pending plan, viewport and served load |
| field_number, port_write | eo_field_number, eo_port_write | Borrow a point, transfer owned fields to the writer |
| catalog, descriptor, shape_id | eo_catalog, eo_descriptor, eo_shape_id | Catalog owns ordered fields, key numbers, projections, source and digest |
| reads_wall_clock, reads_elapsed_clock, development_plan | eo_reads_wall_clock, eo_reads_elapsed_clock, eo_development_plan | Borrowed plan units, decoder returns admitted plan or refusal |
| ClockEntries {wall, elapsed, wake}, for_plan, bits, from_bits | EoClocks, eo_clocks, eo_bits, eo_from_bits | Copy value, waking implies elapsed on derivation only |
| CollectionLinks, FLAT, NOTEBOOK | EoLinks, EO_FLAT, EO_NOTEBOOK | Immutable link selection, stamped capture only for notebook |
| for_admitted_plan, for_plan, with_mapped_fields, with_paging, with_composite_window, with_served_order, with_projected_order | eo_for_admitted_plan, eo_for_plan and eo_with_* | Copy configuration, paging freezes the decoder at selection |
| interim_edit, has_projected_order, decode, select, SelectCollection::Checked and select | eo_interim_edit, eo_has_projected_order, eo_decode, eo_select, EoSelected | Validate features before transferring the plan |
| SelectedCollection, plan, paging, Borrow::borrow | EoSelected, eo_plan, eo_paging, eo_plan | Checked selection lends plan and optional paging |
| PagingLinks::{PAGED, PAGED_MAPPED}, PageSlot, PageLoop, counts | EO_PAGED, EO_PAGED_MAPPED, EoPage, eo_page_counts | Load owns token set, next URL, committing batch, ack and counters |
| PageCounts {requests, commits, answered, most_out}, page_counts | EoPageCounts, eo_page_counts | Snapshot. Load charges on request, commit and settlement |
| ServedCounts {requests, bytes, numbers, reread, kind_inspections, converted, replaces, replaced_rows}, served_counts, close_served, unstored_replies | EoServedCounts, eo_served_counts, eo_close_served, eo_unstored_replies | Source owns request, cancellation, staged rows and outstanding batches |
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

## Verification

Use the environment specified in [PORTING.md](../../PORTING.md) and set
`RUST_TREE` to the pinned Exact3 tree. Run `./check.sh` for evidence and
`./check.sh bench` for paired baseline samples. Oracle and adapter code
are scaffolding and earn no coverage.

The first slice covers field numbering and the clock codec. The original
crate supplies the vectors. Oracle and benchmark scaffolding currently
total 168 lines with no adapter yet.
