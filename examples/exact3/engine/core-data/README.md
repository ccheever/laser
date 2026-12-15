# Exact core data in K

This is an experimental interface for Exact3 fa6a2bcc. Shipping Rust remains
the reference. The table specifies destinations, including outstanding work.
See coverage.csv for implemented behavior and evidence. Names in groups
expand individually with the stated prefix. Module reexports retain the
same destination as the original.

| Rust interface | K counterpart | State owner and publication |
|---|---|---|
| Lower, Run, DataLink, SOURCES, MEMBER_SOURCES, READS, MEMBER_READS, HTTP_SENDS, MEMBER_HTTP_SENDS, paginated | cd_lower with sends, calls, members and pages bits, cd_paginated | Book owns lowered programs and validated rows. Plan and evaluator lend input and return scope effects. |
| Demand | evaluator demand tag | Caller lends one observation. |
| RootReads (cells, derive, after_alias) | CdRoot | Scope lends root dependencies during prepare. |
| Failure (page_limit, new, unspecified, option, message), Answer | CdFailure, cd_failure_ methods and CdAnswer | Candidate owns report until install. Page limit refuses staging. |
| FetchRequest, FetchReply, PageReply, FetchLink (request, page, reply, failure) | CdFetchLink with request and completion tags | Fetch provider owns external work. Book owns admission and decode choice. |
| HttpRequest (method, url, headers, body), HttpWork (target, request, forced, cacheable), IssuedHttp, Call (target, source, args), Issued, Work (Call, Http) | CdHttpRequest, CdHttpWork, CdIssuedHttp, CdCall, CdIssued, CdWork | Book queues immutable payloads and transfers on take. Issued pairs work with capability. |
| Capability (ticket, record), Target (Resource, Member, Mutation), TicketState (Live, Consumed, Cancelled, Unknown), Events (released, cancelled) | CdCapability, CdTarget, cd_state, CdEvents | Core turn mints records. Book maps tickets and retires them once. |
| ListChange, Question (Sample, Baked, Family, Pages, Close, Unmount, Reuse, Rejected, Ask), pending, failed, list_changed, page_flags, appended_page, page_lengths | CdChange, CdQuestion, cd_question_ accessors | Question owns a draft until prepare consumes it. |
| finite, cell, PAGE_CELLS, TYPE_DEPTH, STAND_IN_VALUES, stand_in_fits, same_type | cd_finite, cd_cell, CD_PAGE_CELLS, CD_TYPE_DEPTH, CD_STAND_IN_VALUES, cd_stand_in_fits, cd_same_type | Borrow plan and values. Temporary traversal stacks die on return. |
| Book, ResourceRows, stand_ins, stand_in, resources, retained_work, member_work | CdBook, CdRows, cd_ methods | Session owns rows and debug counters. Stand-ins are borrowed. |
| Book.sampled_rows, viewport_sample_mut, surface_rows, replace_terminal_surface, host_fact_rows, replace_window_page, host_facts, replace_host_facts | cd_ methods | Book retains each snapshot until replacement or drop. |
| Book.enable_accounts, account_seal, note_account_answer | cd_ methods | Session owns seal and last answer. Entropy is external. |
| Book.due, step_poll, reschedule_poll, set_follow, defer, waiting | cd_ methods | Book combines mutation and poll clocks. |
| Book.binding, bind, cell, is_current, question_current, failure_readers, failure_message, cause, ask, state, target, is_http, resource_asked, reply_type, decode, body_failure | cd_ methods | Book owns bindings and held arguments. Caller owns the scope and question. |
| Book.member_answer, indexed_changes, aggregate, failed_family, member_value, members.Edit, Land | cd_ methods, CdEdit, CdLand | Family owns IDs, positions, failure order and lazy aggregate. Settlement owns sparse updates until install. |
| Book.page_budget, page_answer, page_projections, page_materialized, projected | cd_ methods | Pages owns chunks, cursor generation, outstanding request and lazy aggregate. Charge before continuation. |
| Book.take_calls, take_http, take_cancelled, take_events, reserve_failure, pending_failures, settled_failures, spent | cd_ methods | Book releases work in issue order and retains refused replies through settlement. |
| Book.mutations, prepare, install, canonical_encode | cd_ methods | Prepared turn reserves all outputs before publishing. Book discards failed drafts. Encoder owns temporary ticket IDs. |
| Send (pc, index, source, args), check_arguments, Due (Then, Queue, Timer, Poll, LiveTime), MutationEffects (flags, value, refresh), MutationChanges, flags | CdSend, cd_check_arguments, CdDue, CdEffects, CdMutations, cd_flags | Mutation row owns active and waiting work. Candidate owns deltas and refresh counts. |
| projection.Costs, length_index, Cache, full_reads, keys, committed, resource_at, KeyCharges, get, record, Landing (cell, keys, append), landing | CdCosts, cd_length_index, CdCache, cd_full_reads, cd_keys, cd_committed, cd_resource_at, CdCharges, cd_charge_get, cd_charge_record, CdLanding, cd_landing | Cache owns committed and deferred views. Landing borrows staged costs. |
| polls.Entry (resource, ty, period, next_ms, seq, marker, value), Samples (entries), value, due, step, reschedule_live | CdPoll, CdPolls, cd_poll_ methods and cd_beat_after | Sample table owns phase, sequence and replacement values. |
| terminal_reload.SettledResourceArgs (index, source, args), extract_settled_resources, drain_live_tickets, queued_work_count, set_initial_terminal_surface | CdSettled, cd_ methods | Terminal book lends snapshot and live ticket IDs. Reload owns copies. |
| terminal_surface.Sample (mode, images, colors, log, printed, seq), Project, project | CdTerminal, cd_terminal_project | Book owns strings. Projection builds a fresh value. |
| viewport.Sample (points, safe_area, keyboard_height, preferences, fold, ios_accessibility_text_size), with_host_body, resize, from_points, from_env, Project, project | CdViewport, cd_viewport_ methods | Book retains geometry and preference bits. Host lends layout sample. |
| host_facts.MAX_SURFACE_BYTES, DeliveryFacts, HostFacts, Project, plan_reads_surface, validate_surface_record, is_host_resource, surface_name, project, reads_window, project_with_page, project_page | CD_MAX_SURFACE_BYTES, CdDelivery, CdFacts, cd_host_ methods | Book owns delivery, locales, clocks, activities, page and named surface text. Decoder owns temporary JSON storage. |
| kept.KEPT_ENTRY_BYTES, KEPT_IMAGE_BYTES, KEPT_VALIDATOR_BYTES, kept_declared, has_kept_declared, fetch_uses_secret, request_key, request_key_scoped, valid_validator, extract_validators, says_no_store, says_vary_star, forbids_keep | CD_ constants, cd_ functions | Borrow plan and headers. Return owned key or validated ranges. |
| kept.KeptEntry (key, value, etag, last_modified), KeptImage (account_key, entries), for_account, match_resource, match_entry, entry_by_key, remove_resource, update_validators, record, record_with_validators, encode, decode, decode_for_account | CdKeptEntry, CdKeptImage, cd_kept_ methods | Account image owns sorted entries. Decode publishes only after checking the full image. |

Use u32 indices and lengths, u64 byte charges, tickets and generations.
A trap discards unpublished work with unknown charge. The host never retains
a slice across a turn. Run ./check.sh in the sourced lane and ./check.sh bench
for paired samples. Harness and adapter lines are excluded from coverage.
