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

## What runs

The table above is the interface plan. Several grouped method names
describe destinations that still lack a callable K equivalent. Consult
[coverage.csv](coverage.csv) before using one. Only the deadline tree
and sweep algorithm are classified complete. Twelve source files
remain partial. Three test files supply vectors. No whole-crate
integration or production adoption is claimed.

| Actual path | What is owned here | What still crosses the boundary |
|---|---|---|
| owner.lsrk, due.lsrk, charges.lsrk | A CdBook session allocates deadline nodes and an ordered charge table. K controls growth, mutation and teardown of each arena. | The generated Session allocates the native owner shell. The Rust overlay creates independent sessions for trees and charge tables. |
| tickets.lsrk, book.lsrk | K holds ticket history, a private suffix for staging, cancellation marks, event flags, work IDs and pending refusal rows. install exposes a prefix. discard reverts staged marks and releases the suffix. | An issuing record ID must identify the entire immutable capability, including scope and session. The caller owns this ID mapping and payloads. Drain cancellations between batches. |
| mutations.lsrk, queue.lsrk | Candidate rows, bounded pending journal, active and queued work, supersession, deadline choices, conclusions and refresh counts. | The caller supplies resolved work and owns the common transaction. On refusal discard the journal, row drafts and staged tickets. Rust still combines rows and invokes FetchLink. |
| family.lsrk, members.lsrk, sweeps.lsrk | A caller-owned K draft retains stable ordinals, duplicate positions, sparse updates and aggregate handles. K computes producer order. | Scope supplies argument reads and interned scalar keys. The replay uses numeric keys. K has no mutable reference to a Rust family. |
| pages.lsrk, page_store.lsrk, views.lsrk, projection.lsrk | A K candidate owns cursor state, generations, pending decisions, charges and a numeric collection. The Plan reader recognizes projections. | Arbitrary item trees, root execution, lazy borrowed views and the common commit remain with Rust. |
| polls.lsrk, modules.lsrk | A CdPoll arena retains time, marker, period, resource and sequence. K parses substitutes, selects deadlines and regenerates typed values. | A Rust caller can mutate a public Entry value directly. The regenerated representation cannot lend that value. |
| fields.lsrk, terminal_surface.lsrk, terminal_reload.lsrk, viewport.lsrk | K builds records from resolved schema loans, handles geometry and old-snapshot replacement, and selects settled resources by ID. | The Book owns external source strings, layout conversion, callback slots and live reload downcasts. |
| host_facts.lsrk, surface.lsrk | K owns record selection, JSON tree, string and number validation, strict activity projection and default expansion. | Host-supplied facts and the live surface map remain external. Selectors, fields and names must come from a validated plan. |
| kept.lsrk, image.lsrk, store.lsrk | A K index and byte arena own sorted keys, serialized values and validators. K validates account, membership and types, prints type graphs, hashes declarations and emits images. | The caller supplies plan names and assembled declaration values. Typed decode returns an index into the input. It does not restore a public mutable BTreeMap. Old spans survive until arena drop. |
| lib.lsrk, plan.lsrk | Failure report bytes, finite validation, scalar ask choices, type bounds and equivalence. | Rust still owns full lowering, scoped reads, account state, canonical book traversal and the common prepare and install transaction. |

The generated scalar ABI is an internal boundary. The caller must
validate plan indices, shape ranges, counts and name offsets first.
Input and edited output must be disjoint. A returned zero size or
sentinel discards uncommitted bytes. Only consume the returned prefix.
Keep the borrowed input alive for every span derived from it. A native
trap discards the draft. No queue or owner loan is exported as an arena.

## Reproduction

From this directory in the lane, with the pinned environment available,
run the following commands.

```sh
source /Users/ccheever/k-port/lanes/engine-core-data/lane-env.sh
./check.sh
./check.sh bench
python3 -B oracle/ratios.py
```

The first run copies the pinned Rust checkout to scratch/work. The harness
builds offline and locked, uses temporary examples and trace probes, then
restores source and checks test bytes before integration. It joins order,
then hosted, and separately builds the generated CdBook owner. The
scalar files include portable projection and value functions. Hosted
arenas require native builds. Use a single check invocation per scratch
directory. The Wasm run is limited to the portable test prefix. Native
replays run optimized, ASan/UBSan and Pilot. The additional Rust oracle
probes inspect private state. The three named Rust test files remain
unchanged in the overlay. The source hash covers the joined K module,
with a separate owner hash. The vector hash includes generated private
state checks as well as the two tracked replay files.

The overlay replaces selected Rust functions in a disposable copy.
The generated binding logs which functions each suite reaches. Its
test counts show partial linkage only. Most Book methods, object
graphs and side effects remain Rust. See [research.md](research.md)
for comparison limits, failed attempts and measurements.

Scaffolding counts exclude generated bindings and vendored dependencies.
The oracle root has 1,053 Rust lines, 353 Python lines and 11 JavaScript
lines. The adapter has 135 Rust lines and 143 Python lines. K test inputs
and helpers occupy 2,035 lines, including 1,769 generated public vectors
in two files. The private trace is 96 lines. None counts as ported code.
