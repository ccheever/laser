# Exact core data in K

This is an experimental interface for Exact3 fa6a2bcc. Shipping Rust remains
the reference. The table specifies destinations, including outstanding work.
See coverage.csv for implemented behavior and evidence. Names in groups
expand individually with the stated prefix. Module reexports retain the
same destination as the original.

[EXPORTS.md](EXPORTS.md) lists the frozen K module for core-plan,
core-engine and difftest. It owns the typed facts, sorted retained
answers and mounted viewport snapshots. Core owns the corresponding
layout environment. The standalone importer and linked reader test
exercise these loans. No downstream checkout is changed.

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
| host_facts.MAX_SURFACE_BYTES, DeliveryFacts, HostFacts, Project, plan_reads_surface, validate_surface_record, is_host_resource, surface_name, project, reads_window, project_with_page, project_page | CD_MAX_SURFACE_BYTES, CdDeliveryFacts, CdHostFacts, cd_facts_ and cd_host_ methods | Book owns delivery, locales, clocks, activities, page and named surface text. Decoder owns temporary JSON storage. |
| kept.KEPT_ENTRY_BYTES, KEPT_IMAGE_BYTES, KEPT_VALIDATOR_BYTES, kept_declared, has_kept_declared, fetch_uses_secret, request_key, request_key_scoped, valid_validator, extract_validators, says_no_store, says_vary_star, forbids_keep | CD_ constants, cd_ functions | Borrow plan and headers. Return owned key or validated ranges. |
| kept.KeptEntry (key, value, etag, last_modified), KeptImage (account_key, entries), for_account, match_resource, match_entry, entry_by_key, remove_resource, update_validators, record, record_with_validators, encode, decode, decode_for_account | CdKeptEntry, CdKeptImage, cd_image_ and cd_kept_ methods | Account image owns sorted entries. Decode publishes only after checking the full image. |

Use u32 indices and lengths, u64 byte charges, tickets and generations.
A trap discards unpublished work with unknown charge. The host never retains
a slice across a turn. See the reproduction steps below. Harness and adapter lines are excluded from coverage.

## What runs

The table above is the interface plan. Several grouped method names
describe destinations that still lack a callable K equivalent. Consult
[coverage.csv](coverage.csv) before using one. All 14 sources are partial. Three Rust test files supply
replayed inputs. All 17 rows are at rung 2. The shipping implementation
remains Rust. See [the audit response](AUDIT-RESPONSE.md) for each
finding and the limits of the runtime evidence.

| Actual path | What is owned here | What still crosses the boundary |
|---|---|---|
| directory.lsrk, index_types.lsrk | CdDirectory stores sorted source, fetch and mutation IDs, full capability identities and destinations, canonical ticket numbers and the family key index. K chooses the first signature or last assignment, validates live identities, sweeps absent spellings and orders sends. | Rust lowers steps, calls Turn, converts values and rebuilds a public map. The family draft transfers surviving key bytes between sessions. |
| names.lsrk | Deduplicates type and field names by Plan ID in first-use order. | The bridge passes the Plan string pool. Only the reference harness retains the old BTreeMap implementation. |
| cancellations.lsrk, transitions.lsrk, swaps.lsrk | K sorts cancellation tickets in place without allocation, computes page lengths and release policy and prepares sweep swaps. | Rust passes opaque page and edit payloads and applies the selected effects. |
| owner.lsrk, due.lsrk, charges.lsrk | CdBook allocates linked sample indexes, terminal sample bytes, wide deadline nodes and sorted tables for charges, derive positions and staged mutations. K controls growth, mutation and teardown of each arena. | The generated Session allocates the native owner shell. The Rust overlay creates independent sessions for trees and charge tables. |
| tickets.lsrk, book.lsrk | K indexes sample rows, formats account seals and holds ticket history, a private suffix for staging, cancellation marks, event flags, work IDs and pending refusal rows. install exposes a prefix. discard reverts staged marks and releases the suffix. | An issuing record ID must identify the entire immutable capability, including scope and session. CdDirectory checks the full identity. Payloads still live in Rust. Drain cancellations between batches. |
| mutations.lsrk, queue.lsrk | Candidate rows, bounded journal, queued work, correlated request and completion IDs, supersession, deadlines, conclusions and refresh counts. | The caller supplies resolved work and owns the common transaction. On refusal discard the journal, row drafts and staged tickets. Rust still combines rows and invokes FetchLink. |
| family.lsrk, members.lsrk, sweeps.lsrk | A caller-owned K draft retains stable ordinals, duplicate positions, sparse updates and aggregate handles. K resolves parameters, forwards outer reads by tag and computes producer order. | Scope supplies argument reads. Replay uses numeric keys. The integrated path visits complete key bytes in a separate owner. K has no mutable reference to a Rust family. |
| pages.lsrk, page_store.lsrk, views.lsrk, projection.lsrk | K resumes gate and query results, tracks cursor generations and charges, recognizes projections and flattens Plan values with retained handles. | Arbitrary item trees, root execution, lazy borrowed views and the common commit remain with Rust. |
| polls.lsrk, modules.lsrk | A CdPoll arena retains time, marker, period, resource and sequence. K parses substitutes, selects deadlines and regenerates typed values. | The binding packs current editable Entry fields, applies returned mutations and lends the caller’s stored Value at the K-selected index. |
| fields.lsrk, terminal_surface.lsrk, terminal_reload.lsrk, viewport.lsrk | K builds records from resolved schema loans, handles geometry and old-snapshot replacement, and selects settled resources by ID. | Rust owns source strings, both const constructors, layout conversion, field schemas, callback slots and live reload downcasts. |
| host_facts.lsrk, surface.lsrk | K owns record selection, JSON tree, string and number validation, strict activity projection and default expansion. | Rust supplies the live facts and surface map, scalar defaults, platform settings and Plan tables including list maxima. Selectors, fields and names must come from a validated plan. |
| kept.lsrk, image.lsrk, store.lsrk | A K index and byte arena own sorted keys, serialized values and validators. K validates account, membership and types, prints type graphs, hashes declarations and emits images. | K assembles request declarations from Plan tables, names and argument bytes. Typed decode returns an index into the input. Rust materializes the public mutable BTreeMap from those spans. Old spans survive until arena drop. |
| lib.lsrk, evaluation.lsrk, plan.lsrk | Failure reports, argument validation, gate and mount transitions, scalar ask choices and type checks. | Rust still drives lowering callbacks, scoped reads, account state, canonical book traversal and the common prepare and install transaction. |

The generated scalar ABI is an internal boundary. The caller must
validate plan indices, shape ranges, counts and name offsets first.
Input and edited output must be disjoint. A returned zero size or
sentinel discards uncommitted bytes. Only consume the returned prefix.
For host projections and poll events, CE_SPACE requests a larger output.
Grow the buffer and retry from the original inputs. A zero result is a
semantic refusal. A failed poll conversion can still advance the sequence.
Keep the borrowed input alive for every span derived from it. A native
trap discards the draft. No queue or owner loan is exported as an arena.

### Retained terminal state

A linked terminal gets one independent CdBook slot. K admits resource
IDs in order, searches them and owns the current sample. It validates
each UTF-8 field separately, compares lengths, bytes and full-width
counters, reserves space before publication and preserves the old
logical length on failure. The generated host accepts at most
2,147,483,647 elements per slice. K bounds the combined payload and
row count so they can be read back. Allocation may still fail earlier.
The Rust path has no recoverable allocation result for replacement.

Rust retains the runtime Project pointer, publishes a stable row slice once at the end of lowering for
Book callers and reconstructs the old sample for the public return type.
The known terminal projector and schema selection execute in K. The
mutable viewport loan, host storage, open callbacks and mixed-effect
Book transaction still require Rust.

## Reproduction

Run in this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set. The lane provides these in lane-env.sh.
Supply RUST_TREE pointing to the pinned Exact3 checkout for the oracle,
set EXACT3_PIN and K_PIN (or LASER_PIN) to the corresponding revisions,
and select Rust 1.100.1. The lane example runs the full check and timings.

```sh
source "$LANE_ROOT/lane-env.sh"
export RUST_TREE="$LANE_ROOT/rust"
./check.sh all
python3 -B oracle/ratios.py "$CARGO_TARGET_DIR/core-data-oracle"
```

- `./check.sh build` verifies and builds the three release libraries and the shared client from
  committed K alone. It does not require a Rust tree or lane variables.
- `./check.sh` compares regenerated outputs to the committed vectors,
  checks these libraries and the standalone imports, runs the three test arms, seeded mutations,
  portable and full Wasm replay and Rust integration, and writes evidence.json.
- `./check.sh bench` writes three paired CSVs. The `all` mode runs
  benchmarks and checks in one copy. All modes write generated outputs
  under `$CARGO_TARGET_DIR/core-data-oracle`. The `refresh` mode stages
  regenerated vectors there for comparison. Copy desired results into
  the checkout explicitly after reviewing them. Run ratios.py without
  arguments to analyze the committed CSVs.
- The scratch tree under CARGO_TARGET_DIR/core-data-oracle is private
  to one invocation. Cargo runs offline and locked. The check uses
  temporary Rust probes in a copy, restores the originals before
  integration, checks test bytes and restores the source on exit.

oracle/join.py concatenates order then hosted. The manifest selects
whole declarations for CE_WORDS and ce_rem. Snapshot 007 supplies
the base routines, including the fields imported by the decimal reader.
The join resolves this import and normalizes digest indentation in
memory. The vendored files remain byte copies. With the sibling tree
present the runner verifies each base file against the latest snapshot
and compares other K dependencies to upstream. A standalone export
uses the committed base digest manifest.

The shared client imports core_data.lsrk as a sibling. The check
regenerates its Rust fixture, compares it with the committed test,
runs that importer in three arms and Wasm and runs the fixture again
through the existing K decoder and viewport operations. The shared
benchmark stages a second importer beside a byte copy of that module.
The directory owner imports its shared types directly. The Book owner joins the Core evaluator's UTF-8 decoder declarations,
types, due, tickets, charges and owner separately. On Darwin native tests
use the compiler and linker selected by xcrun. The SDK linker avoids
incompatible stub formats with older lld. Test reports must include the
expected complete entry with all three arms. An invalidated process
cannot count as a rejected mutation.
The portable Wasm run covers the original scalar prefix. A second
Wasm module runs the entire replay, including arena and dependency
tests, at the default stack size. The vector digest covers all
text appended to the joined module, including private observations.

The Rust platform probe uses the workspace's locked libm. It checks
whitespace and upper/lower case for every Unicode scalar. It compares floor
by NaN class or exact bits, including the sign of zero. It also records
the native math difference in ULP. An empty writable output buffer
is tested at the generated binding. The test-only budget variants in
harvest.py constrain one arena at a time and inspect a projection's
last reference before destruction. They are absent from the libraries.

The integration overlay logs entries to generated bindings at runtime.
The two original suites, public example replay, private probes and
binding controls have separate traces in evidence.json. The runner
compares them with oracle/expected_bindings.json. It forces an early
return at every observed entry, one per process, and requires a failed
test or probe and a skip marker for that entry. The adapter also
checks altered results across the same 112 bindings. It compares
observable bytes and fields, scalar decisions or state read after a
write. The two cancellation callers must each observe a reversed pair.
The page checks change the count and the invalidation mode in separate
runs. Const constructors retain their Rust interface. Their K checks
are comparisons against the compiled Rust constructors. A dependent
call to a single binding gives no evidence for unrelated methods.
The check compares installed bodies with expected_overlay.json before
adding probes. The fallible live reservation probe injects both a false
result and a wrapper error and expects CoreFault::AllocationRefused.
When intentionally changing an adapter, review the installed code
and update its digest. The dependent only calls cd_failure_new.
Public examples check generated bytes and private probes check the same
observations as Rust for tree updates, sweep order, reload and polling.
The generated session test checks two independently created owner slots.
The terminal probe covers an unlinked Book, initial installation, equality,
different string boundaries, high counters, replacement and reload.
Additional controls alter success values from narrow and wide owner methods, schema generation, default values, projection, sweep order, image operations and page transitions. The benchmark in terminal_times.rs uses
the same storage adapter with tracing disabled and compares against
the original Book and direct Rust replacement.
The tagged snapshot interfaces assume a validated Plan and the pinned
native platform. See [research.md](research.md) for the measurement
limits and open integration work.

The default check also compiles oracle/generated.rs and
oracle/generated_pages.rs beside the original Rust in scratch. It
compares 21 operations on one million inputs each. Related checks
reuse some input streams. These include JSON, delivery schemas,
surface literal bytecode, module numbers, image and typed Value
decoding, header validation and policy, finite arguments, page
bytecode, projection, live directory lookups, deadline selection and clock arithmetic. The last two probes include raw signed zeros, infinities, subnormals and NaNs. Each report includes both outcomes.
A failure records the differing input and its index. See
oracle/audit.txt for the fixed observations required of both builds.

## Mutation audit

The check seeds 84 permanent edits from oracle/mutations.tsv and 12
from oracle/shared_edits.tsv. Only the single-module Wasm edits drop
the shared implementation’s public function visibility. A Wasm ABI
cannot expose an arena. The untouched importer tests retain it. The
unchanged replay runs under Pilot, sanitized native, optimized native
and Wasm. For the edits, seeded.py copies only the changed function
and its callers under distinct names. Each batch of 21 edits shares
unchanged declarations. faults.js runs the unmodified test first and
then the edited path in a fresh Wasm instance per edit, stopping at the
first failed vector. Evidence records that vector by name. An edit
that escapes this stage must fail the focused three-arm check. A
compiler error or missing test is a harness failure.

The separate kmutate sample runs in a copied working directory. Select
one changed file in a sourced lane. For example, for kept.lsrk use

```sh
source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
f=kept.lsrk
fast='source "$LANE_ROOT/lane-env.sh" && python3 -B oracle/fast_vectors.py '"$f"
run='source "$LANE_ROOT/lane-env.sh" && python3 -B oracle/focus.py '"$f"
kmutate "$f" --seed 29 --max 40 --jobs 2 --root . --fast "$fast" --run "$run" --out "$TMPDIR/kept.tsv"
python3 -B oracle/recheck.py "$TMPDIR/kept.tsv"
```

The fast stage compares the file's fixed cases under Wasm. The full
command uses the dependency closure of the tests and runs all three
arms. Book and Directory have separate binding probes in owner_probe.py
and directory_probe.py. Break a stalled clock loop with the CPU limit
in focus.py. The first four 40-edit samples cover cancellations,
transitions, kept and modules. The fifth covers the shared data module.
To reproduce the fifth sample, use the same kmutate command with
f=shared/core_data.lsrk, the output name core_data.tsv and these runners.

```sh
fast='. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/shared_probe.py fast'
run='. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/shared_probe.py'
```

See [pins](oracle/mutation-pins.tsv), the raw tables in oracle/mutations/
and [replay](oracle/mutation-replay.tsv). The raw tool output omits
columns. The six new survivors expanded into 13 operator positions.
Eleven failed the added tests and two still refuse the same inputs.
Across the 36 samples, including two declaration-only files, 403 of
432 edits were refused immediately. Replaying the ambiguous survivors
gave 23 failed and 14 equivalent positions. [Equivalences](mutation-survivors.tsv)
also includes the independent NM11 poll change outside those totals.

The [manifest](oracle/sweep-hashes.json) records the results, compiler
pins and current replay inputs, including vendored files and scripts.
The full check verifies it after running behavioral tests. Archived
samples are historical. The replay inventory does not claim the old
samples ran with today's dependency tree. After reviewing new samples,
vectors, replay and equivalences, record the inventory with
`python3 -B oracle/sweep_manifest.py --record`.

## Inventory

There are 4,381 lines in 36 local implementation and shared type files.
The 178 vendored K files are separate. Scaffolding includes 2,984 Rust,
1,161 Python and 40 JavaScript lines directly in oracle/, plus 1,289 Rust
and 753 Python lines under oracle/adapter/. The 12-line shell driver,
4,759 K test and helper lines (including 1,892 generated public vector
lines), 96 private trace lines and 38 audit observations earn no port
credit. Counts use wc -l and exclude generated bindings.
