# Shared K interfaces for exact-core-plan

Copy these modules unchanged as siblings. Import a record directly
from its defining file and functions from the implementation file.
The layouts below are fixed. The original catalogue in `types.lsrk`
retains its own pin.

## Root settings

`shared/settings_types.lsrk` exports `CpRootSettings`. Its fields in
order are `store`, `phase`, `size`, `next`, `slot` (all u32) and
`waiting` (bool). One cursor serves one ordered request batch. A store
id is private to the session. Zero means no host store.

Import the following functions from `shared/settings.lsrk`.

- `cp_settings_start(store, phase, size, committed)` constructs a
  cursor. Phase 0 is idle, 1 selects loads, 2 selects saves. An absent
  store or an uncommitted save disables the batch.
- `cp_settings_next(edit cursor, rows)` borrows the same ordered
  `Slice[u64]` throughout the batch. Supply at least `size` rows.
  The low word is the slot id. High-word bits 0 and 1 denote
  persistence and component ownership. K requests only persistent
  roots. It returns 0 at end, 1 for load, 2 for save and 3 for a
  pending request or invalid active phase. Read the id from `slot`.
- `cp_settings_answer(edit cursor, store, slot, present, conforms)`
  returns 0 for an initializer fallback, 1 for an accepted load, 2
  for a completed save and 3 for an unmatched response. A mismatch
  preserves the outstanding request. Finish a call before continuing
  the batch. Discard the cursor after completion.

The caller supplies the host store and loans its value to the schema
checker. K retains no host pointers. Native and wasm32 tests are in
`shared/settings_tests.lsrk` and run in `./check.sh joined`.

## Admission and boot

Use the original `CpAdmitted` from the crate's `types.lsrk`. Put
that file beside `shared/admission_types.lsrk` and
`shared/admission.lsrk` at build time. The former exports
`CpBootCursor` with `entry: CpAdmitted` and `step: u32`, in that
order. Import the following calls from the latter.

- `cp_admitted_new(links)` starts with a nonzero links handle. Each
  cursor refers to a separate table of typed provider loans.
- `cp_admitted_answer(edit boot, reply, handle)` accepts the
  outstanding request number and result. Step 1 transfers the plan.
  Step 2 obtains the admission and counts. Step 3 requires support
  for that same admission. Step 4 makes the pairing public. A zero
  handle returns 5 and drops the private association. Return 8
  rejects an out-of-order or mismatched completion without an edit.
- `cp_admitted_member(boot, member)` returns a handle for plan (1),
  links (2), counts (3) or store (4). Zero means absent or unpublished.
- `cp_admitted_set_root_settings(edit boot, store)` changes only
  the store and returns false before publication.
- `cp_admitted_boot(boot, entry, offered)` selects loans for a
  repeated boot. The entry values 0 through 3 select boot, facts,
  options and kept. Low bits 0 through 3 select facts, explicit split
  geometry, rooted launch and kept answers. An invalid entry or
  unpublished admission returns `0xffffffff`.

The cursor owns the association. Providers own the referenced plan,
links, counts and host store. A session can retain its own loans when
the caller drops the admission.

## Image reads

Import `CpImageSlot` and `CpImageReads` from `shared/image_types.lsrk`.
A slot has an `id` (u64) and five bools in order, `local`, `owned`,
`readable`, `staged` and `pending`. Reads hold a u32 `size`. The caller
lends a strictly increasing prefix of that length in a u64 key slice.
Keep IDs wide enough for the synthetic clock and alias wait keys.

Import these functions from `shared/image.lsrk`.

- `cp_image_reads(size)` describes the prefix. Start with zero for an
  empty set. All key operations require size at most the slice length.
- `cp_image_find(reads, keys, id)` returns the first index at or above
  the id, or size. Check equality before indexing an associated value.
- `cp_image_insert(edit reads, edit keys, id)` inserts once in order.
  A duplicate succeeds even when full. A new key without room returns
  false and preserves the entire set.
- `cp_image_source(slot)` chooses an owner (1), committed value (2),
  direct write (3), staged value (4), malformed cell (8) or missing
  component owner (19). A staged value takes priority over a direct
  write. Both need a real source cell.
- `cp_image_read(edit reads, edit keys, slot)` makes that choice and
  subscribes only for 2, 3 or 4. A capacity refusal returns 0.

The graph and context loan the payloads. The caller must finish any
external mutable loan before invoking the next K edit. See
`shared/image_tests.lsrk` for direct native and wasm32 calls.

## Evaluator dispatch

Import `CpRunLink` (provider u32) and `CpRunCall` (provider and request,
both u32) from `shared/run_types.lsrk`. Import the four functions from
`shared/run.lsrk`. A handle is local to the evaluator loan table of
the calling session. An action hook has a separate loan.

- `cp_run_link(provider)` binds a loan. Zero means absent.
- `cp_run_resolve(link, site)` returns a loan in the high word with
  tag 3 in the low word. Use site 0 for an optional caller, 1 for an
  expression, 2 for stateful boot, 3 for page settlement and 4 for
  timers. Absence returns respectively 0, 8 (Malformed at pc 0),
  9 (missing boot evaluator), 10 (InvalidPlan) and 11 (MissingRouter).
- `cp_run_start(link, action, marked)` opens a call. Only actions
  may be marked. Serve request 1 with the scalar interpreter, 2 with
  the value interpreter, 3 with the selected linked evaluator and
  4 with the matching action hook. A missing expression returns 8.
- `cp_run_answer(edit call, request, reply)` accepts 0 for success,
  1 for a trap and 2 for unsupported. Only interpreters 1 and 2 can
  decline a call. A stale, terminal or inadmissible reply returns
  false without changing the cursor. A new request may follow.
  Terminal 5 succeeds, 6 propagates the trap, 7 appends the hook's
  extra writes and journal and 8 reports a missing evaluator.

The payload and trap stay with the selected provider until the
terminal result. The host must preserve the same scope through all
attempts. An unsupported attempt may publish nothing.

## Committed and pending timer slots

Import `CpTimerWords` and `CpTimerEdit` from `shared/timer_types.lsrk`.
These are the seven u64 words used by clocks, in order, and a u32
slot index paired with those words. The fields are armed, tag,
payload, deadline, base, beat and rearmed. Deadlines and bases
carry f64 bits. Tags 0 through 3 identify absent, text, number and
Boolean keys. The clock functions validate and normalize these
inputs. The slot table retains the text bytes with their version.

Import the following calls from `shared/timer_table.lsrk`. Give the
table one empty Arena[u64] and keep it private to the owner. Pass
only validated clock output and UTF-8 key loans. Never modify the
arena outside this interface.

- `cp_timer_open(edit rows, count)` creates a positive number of
  slots. `cp_timer_reset(edit rows, count)` also accepts an existing
  table and replaces it after acquiring any needed space.
- `cp_timer_slot(words)` unpacks exactly seven words. Initialize
  each slot with `cp_timer_adjust(edit rows, update)`. Later use
  adjust for edits that leave the key unchanged, outside a batch.
- `cp_timer_read(rows, index, edit dst)` reads the committed version
  into at least eight words. Word 7 gives the byte length. Text starts
  at word 8, little endian. Return 6 requests a larger buffer. Return
  8 rejects an absent index. Return 0 means the whole row fits.
- `cp_timer_begin(edit rows)` discards earlier pending work and starts
  a batch. `cp_timer_stage(edit rows, update, key)` accepts edits in
  strictly increasing slot order. Supply bytes only for a text key.
- `cp_timer_seal(edit rows)` finishes the candidate before commit
  and reports the number of edits, or 0xffffffff on refusal. On a
  false return or a refusal discard the candidate. A read during
  this sequence still returns the prior committed row.
- `cp_timer_publish(edit rows, changes)` requires a complete candidate
  and a matching count. It allocates nothing. On abort call
  `cp_timer_discard(edit rows)`. Release both versions by dropping
  the owner. For wasm32 make the arena local to one invocation.

For capacity checks, `cp_timer_width(count)` gives the header
and slot width in u64 words, or zero on overflow. Opening a table
requires a positive count. `cp_timer_fits(initial, width)` checks
a proposed extension against the u32 arena index limit. The
allocator can still refuse a request that fits.

## Computed style callbacks

Import `CpStyleCall` from `shared/bound_types.lsrk` and the functions
below from `shared/bound.lsrk`. The call holds three u32 fields in
order, binding, kind and request. The binding is the plan-local id
of a provider loan. The parser and tracked declaration remain the
style provider's responsibility.

- `cp_style_start(binding, kind, enabled, literal, linked)` takes
  kind 0 for a property, 1 for an ordinary style and 2 for paint.
  A zero request leaves the property path in place. Request 8 needs
  a missing style unit. Requests 1 and 2 select the ordinary or
  paint binder, respectively.
- `cp_style_answer(edit call, request, prepared)` accepts one answer
  to an outstanding binder request. A mismatch returns false without
  editing the call. A missing binder or failed preparation returns
  request 9. On request 3 keep the call with the typed provider loan.
- `cp_style_publish(call, binding, enabled, present)` selects 4 or
  5 for ordinary and paint publication. Pass the original field,
  turn, value, journal and view to that provider. A stale binding or
  disabled product returns 10 (InvalidPlan) and a missing value
  returns 11 (TypeMismatch). A publication preserves the registration.
- `cp_style_replay(literal, display, grid, field, evaluator, state)`
  selects literal translation (1), a dynamic update (2), or no
  work (0) on design replacement.

## Mounted region handles

Import the frozen CpMountedRegion and CpRegionChange from
`types.lsrk`. Operations are in `shared/mounted.lsrk`. Scope
all handles to one mounted region and keep the provider loans
alive for every use. Zero denotes absence.

- Start with `cp_mounted_empty()`. Call `cp_mounted_register` once,
  lending nonzero links, live instances, position and reader set.
  Supply an optional row handle, a forest flag and the index flag.
  A second registration leaves the existing handles intact.
- `cp_mounted_member(region, member, windows)` returns the public
  program (0), window payload (1), kept rows (2), live instances (3),
  readers (4), links (5), position (6) or index flag (7). Program
  1 selects the outer provider. Program 2 selects the forest's
  nested renderer when windows are enabled.
- `cp_mounted_install(edit region, change)` installs a whole change
  (tag 0) by replacing candidate rows, readers and live instances
  together. Tag 1 checks that a patch has a row provider. The
  patch keeps all loans in place. Resolve a window change in its
  provider before submitting its outer change.
- `cp_mounted_instances(region, window)` selects a nonzero nested
  instances loan only in a forest. Otherwise it returns the live
  outer instances. Drop the region with its session.

## Committed live-time images

Use CpLiveImage from `shared/live_types.lsrk`, the original
CpTimeContext from `types.lsrk` and operations from
`shared/live.lsrk`. Each image has exclusive access to one
word arena and two byte arenas. Keep one image per version.

- Start with `cp_live_blank()`, an empty context and empty arenas.
  Use the clocks provider to validate the rows, obtain compact
  lengths with cp_clocks_layout at zero writes and find the
  earliest deadline with cp_live_times_due.
- `cp_live_keep` freezes the compact clock words, presentation
  bytes and context key. The four metadata words hold epoch bits,
  offset bits, the locale byte count and the key length. A nonempty
  key contains a slash at the locale boundary. The initial empty
  clock has no key. The final arguments carry the provider's due
  result. A failed allocation rolls the new arenas back to empty.
  A second keep on the same image is refused.
- `cp_live_sizes` returns the three lengths. `cp_live_lend`
  requires exact-size buffers and returns the data and all four
  context words. `cp_live_deadline` leaves its destination intact
  when there is no due time.
- Stage a separate image for each turn. The session publishes its
  handle only when the outer turn accepts. A rejected turn drops
  that candidate and continues lending the previous image.

## PlanRef lifetime

Use CpPlanAllocation from `shared/plan_ref_types.lsrk` and the
functions in `shared/plan_ref.lsrk`. All holders must use one
serialized arena. Allocation ids are one-based. A holder can use
an id only while it has a counted reference. The exact-plan
provider owns the payloads and issues distinct nonzero ids.

- `cp_plan_allocate` registers a new payload with one strong
  reference. `cp_plan_payload` resolves a live allocation or
  returns zero. Dereference only through a strong reference.
- `cp_plan_take` accepts the result of cp_links_into_plan.
  For 0 transfer the owned payload, for 1 move a holder, for
  2 share the supplied holder and for 3 pass a new provider
  copy. Supply either a payload or a holder. Zero on refusal
  leaves the input with its previous owner.
- `cp_plan_retain` takes the source and destination weakness
  flags. It cannot restore strong ownership after last drop.
  `cp_plan_release` writes the payload to destroy once on last
  strong release. Other accepted drops write zero. A weak-only
  allocation keeps its id until the final weak release.
- Hold the same exclusive table loan from `cp_plan_edit_request`
  through `cp_plan_edit_answer`. Request 1 grants a unique edit.
  For 2 provide a distinct clone from exact-plan. For 3 move
  the payload away from weak observers without a copy. Pass
  zero for the clone on 1 and 3. Replace the caller's holder
  only when the answer returns a nonzero id. On refusal release
  any temporary clone at the provider. The old holder remains.

## Action batches

Import CpActionIntents directly from `types.lsrk`, then CpIntentRow
and CpIntentBatch from `shared/intent_types.lsrk`. Operations
are in `shared/intents.lsrk`. The two records require that direct
import of CpActionIntents in the client.

- Use `cp_intent_begin` with an empty private Arena of CpIntentRow.
  Each `cp_intent_push` accepts a kind, key and payload. The six
  kinds are write (0), journal (1), demand (2), send (3), command
  (4) and optional queue head (5). Slot ids fit u32. Resource,
  mutation and queue indices use u64. Journal and command keys are
  zero. Payloads are nonzero typed loans except for a demand tag
  (0 through 4) and the queue head (zero). A second head fails.
- `cp_intent_publish` records the reset bit and reverses the lists
  in place exactly once. Until publication `cp_intent_first`
  returns zero. Afterwards follow each one-based id through
  `cp_intent_row` and its next field to zero. This preserves
  duplicates and submission order within each kind.
- Drop or reuse the batch with `cp_intent_discard` after consumption
  or a callback refusal. Never change its private arena directly.
  Keep each typed loan alive until the consumer or its provider
  releases it.

## Settlement write callback

Use CpWriteCall from `shared/write_types.lsrk` and the operations
in `shared/writes.lsrk` with the action batch above. Plan and state
are nonzero immutable loans. Validate any incoming reply before
creating the callback.

- `cp_write_start` uses tags 0 for an empty callback, 1 for a
  queue head, 2 for resource refresh, 3 for slots and journal
  lines, and 4 for evaluator-backed actions. Phase 0 denotes an
  absent plan or state. Phase 1 permits one invocation.
- `cp_write_invoke` takes an empty batch, its private arena,
  the input keys and a journal count. Supply one key for the
  queue and no keys for an empty or evaluator call. Only tag 3
  takes lines. The per-row operations assign refresh tags or
  one-based value loans. Slot keys fit u32. A local success
  returns 0 with a published batch at phase 3. Refused insertion
  returns 6 and discards partial lists at phase 4.
- Result 2 requests the action evaluator at phase 2. Use the
  original loans to fill the batch. Submit the same two ids,
  error loan and reset flag to `cp_write_answer`. Zero error
  publishes. An error drops the batch and retains the error loan
  in the call for the original ActionError at the outer boundary.
  Status 8 rejects an invalid invocation or mismatched answer.

## CLI admission for exact-plan and exact-core-plan

The three callers are `cli/src/ops/check_admit.rs`, `check.rs` and
`release.rs` (1,999 lines together). The two interfaces below can
be used independently. Both preserve zero-based Exact3 row ids.

### exact-plan loans

Vendor `shared/admission_plan_types.lsrk` and
`shared/admission_plan.lsrk`, plus the unchanged `records.lsrk`,
`rows.lsrk` and `tables.lsrk` from `vendor/plan/shared/`. Use one
copy of each provider file, including when opening a plan with
`plan_open` from exact-plan's `shared/plan.lsrk`.

`cp_admission_plan(tables)` returns `CpAdmissionPlan`. Its five
fields in order are `nodes`, `arms`, `regions`, `handlers` and
`locales`, all original `PlanTable` descriptors. Keep the validated
plan's bytes, cells, spans and owned strings alive and unchanged.
Use the same ids as the core-plan bytecode projection.

* `cp_admission_node(plan, cells, data, id, edit dst)` writes the
  node type wire, parent and enclosing region parent at words
  0 through 2 of the supplied slice. Pass the tail beginning at
  `3*id` of the CLI's extra columns. An absent parent is 0xffffffff.
  An invalid node, arm, region or short destination returns false
  before any write. Read the underlying rows with the provider's
  `plan_nodes_read`, `plan_arms_read` and `plan_regions_read`.
* `cp_admission_handler(plan, cells, data, id)` returns the provider's
  `PlanHandlersRow` for `id < plan.handlers.rows`. Use `event.wire`
  for identity. Converting that wire to Debug text for a diagnostic
  remains the consumer's presentation step.
* `cp_admission_locale(plan, cells, data, spans, id)` returns the
  name's `PlanText` for `id < plan.locales.rows`. Its offset and
  length index data when lent and the owned string arena otherwise.

### AdmissionSite and ordered refusals

Vendor `types.lsrk` at the crate root unchanged beside
`shared/refusal_types.lsrk` and `shared/refusals.lsrk`. Refer to
the same frozen `CpAdmissionSite` declaration throughout. If your
build stages it under an alias, select one canonical file at join.
`cp_admission_site(tag, primary, secondary)` checks the variant
and constructs that record (u8, u32, u32).

| tag | variant | primary | secondary |
|---:|---|---|---|
| 0 | Node | node | 0 |
| 1 | Handler | node | handler |
| 2 | ModuleSource | string | 0 |
| 3 | Send | string | 0 |
| 4 | Binding | binding | 0 |
| 5 | NodeBinding | node | binding |
| 6 | Resource | resource | 0 |

`CpRefusal` has fields `key` (u32), `uses` (u64), `listed` (bool),
`first` and `count` (u32). Start with two empty private arenas of
`CpRefusal` and `CpAdmissionSite`. Use the ordinal in the sorted
union of construct names as key. Keep its spelling in the caller.

1. `cp_refusal_set(edit rows, key, uses, listed)` inserts or updates
   a refusal, preserving the original occurrence count independently
   of the number of unique sites. Set listed for a present set,
   even if empty. Clearing listed on a nonempty set fails.
2. `cp_refusal_add(edit rows, edit sites, key, site)` inserts in
   variant and id order, sets listed, and accepts duplicates once.
   Missing keys, malformed sites and capacity failure return false.
3. `cp_refusal_find(rows, key)` returns a row index. To visit each
   refusal, including both kinds of empty set, pass a zero cursor
   to `cp_refusal_next(rows, edit cursor)` and repeat. Both return
   0xffffffff for absence or end. Finish edits before retaining
   indices or borrowing rows.
4. For each `row = rows.at(index)`, read `cp_refusal_site(row, sites,
   i)` for `i < row.count`, or supply exactly `3 * row.count` u32
   words to `cp_refusal_ids(row, sites, edit dst)`. Pass those
   triples and `row.listed` to `xcli_admit_requests`. A missing
   construct with an explicitly empty set suppresses range lookup.
   The caller still selects the missing or refusal diagnostic path.

See `shared/admission_plan_tests.lsrk` and
`shared/refusals_tests.lsrk` for native and wasm32 clients.

## Mounted state

Copy `types.lsrk`, `shared/state_types.lsrk` and
`shared/mounted_state.lsrk` together. The original state and font
records stay in the root file. `CpMountedState` has three bool fields
in order, `installed`, `with_font` and `font_present`.

* `cp_state_selection(stateful, rooted, command)` gives 0 for no
  state, 1 for plain state, 2 for an empty root font option and
  3 for a populated one. `cp_state_view(mount, stateful, rooted)`
  also checks the installed product before returning a loan kind.
* Start with `cp_state_empty()` and two exclusive empty arenas of
  `CpState` and `CpRootFont`. `cp_state_install(edit mount, edit
  states, edit fonts, state, font, stateful, rooted, command)`
  returns false without publishing on a refused installation.
* Use `cp_state_get(mount, states)` on an installed state. Use
  `cp_state_set(mount, edit states, state)` for updated handles
  without changing the root font link. Only kind 3 permits
  `cp_state_font(mount, fonts)`. `cp_state_resized(mount, edit
  fonts, accepted, host)` changes a present font on success only.
* Release nested provider handles before
  `cp_state_drop(edit mount, edit states, edit fonts)`. Reuse
  the two arenas only after a successful drop.

## Executable and action step tables

Vendor `shared/step_types.lsrk` and `shared/steps.lsrk`. To lower
a body directly, add `shared/step_eval.lsrk` and the provider's
`eval_types.lsrk` and `eval.lsrk` in `vendor/engine/core-eval/shared/`.

`CpStepSpan` contains `id`, `first` and `count` (u32). First is
a word offset. Count is the number of instructions. `CpStepTable`
contains `actions`, `sealed` (bool) and `holders` (u64). Keep each
table with its own empty `Arena[CpStepSpan]` and `Arena[u64]`.
Serialize edits to all three.

* `cp_steps_start(actions)` opens the session's initial holder.
  Install actions in dense plan order from zero. For executable
  derives, install only unsettled rows by increasing plan id.
  The shared predicate `cp_steps_accept(table, size, previous, id)`
  also checks this order for paged installs from a typed provider.
  In that case the session stores a pair of full pc and operand
  words per step and lends a separate callback ordinal. See
  session/README.md for the mounted protocol.
* `cp_steps_lower(table, edit rows, edit words, id, code, edit scratch)`
  uses the provider's lowering and returns its instruction count
  or original error. A refused installation has 0xffffffff in
  the high word and the id below. The scratch can be reused on
  return. For an already lowered body call `cp_steps_install`
  with the exact three words per instruction from `ce_eval_lower`.
  Keep the trailing program counters after the instruction pairs.
* `cp_steps_publish(edit table)` seals a table. Use
  `cp_steps_find(table, rows, id)` to get a one-based handle or
  zero for absence. `cp_steps_read(table, rows, words, handle,
  edit dst)` copies that program, refusing a short destination.
  Give `rows.at(handle-1).count` to `ce_eval_job`.
* `cp_steps_retain(edit table)` keeps an executable available
  across nested calls. `cp_steps_release(edit table, edit rows,
  edit words)` clears both arenas on last drop. Release the
  initial holder even if mounting fails before publication.

## Exceptional value loans

Vendor `shared/value_loan_types.lsrk`, `shared/value_loans.lsrk`
and the original `records.lsrk` and `values.lsrk` in
`vendor/plan/shared/`. Use one store of `PlanValuesSlot` rows
and `PlanValue` cells. The caller retains the original inputs.

`CpValueLoan` contains `slot` (u32), `present` (bool) and
`value` (PlanValue). One private arena follows the session's
pending candidate indices. Use the index returned by op 116.

* `cp_loan_write(edit loans, edit slots, cells, index, slot,
  present, value)` appends the next index or replaces a slot at
  the same index. Use present for an exceptional value. Otherwise
  the row reserves the position with no retained payload. The
  operation retains the replacement before releasing the old one.
* `cp_loan_get(loans, index, slot, edit value)` borrows until the
  next write or clear. `cp_loan_clone(loans, edit slots, index,
  slot, edit value)` returns a new holder. Pass an unowned output
  slot and release each successful clone with `plan_value_release`.
  Failed reads preserve the output.
* `cp_loans_clear(edit loans, edit slots, cells)` releases all
  outstanding table holders. Clear with the pending prefix.

## ActionHook

Vendor `shared/hook_types.lsrk` and `shared/hooks.lsrk` alongside
`shared/run_types.lsrk` and `shared/run.lsrk`. A provider is a
session-local hook loan. Zero represents absence.

`CpHookCommit` stores `provider` (u32) and `closed` (bool).
Create one `cp_hook_commit(provider)` at each settlement boundary.
After restoring pane styles on a failed turn, before installing
an accepted turn, call `cp_hook_commit_concluded(edit commit,
refused)`. High bits select the hook. The low word is 1 for
success or 2 for refusal. Zero skips the notification. A second
call returns zero. This applies even to turns with no marked action.

`CpHookAction` stores `provider`, `action` and `phase` (u32).
Use `cp_hook_action(provider, action)` for one action. Phase 1
requests the provider's markers. Return the presence of the
list through `cp_hook_markers(edit call, provider, action, present)`.
A present empty list selects the marked path too.

* Phase 2 selects an ordinary action. Phase 3 selects a marked
  action. For phase 3 call `cp_hook_snapshot(call, roots, pending,
  payloads, edit dst)` with root value loans in slot order and
  parallel pending slot ids and value loans. Use the same length
  for dst and roots. It ignores private slots.
* Call `cp_hook_eval_marked(edit call, link, edit run)`. Request
  4 lends the action, steps, scope, markers and snapshot to the
  hook. Otherwise follow the normal evaluator requests.
* Complete a marked action with `cp_hook_answer(edit call, edit run,
  provider, action, trapped)`. Request 7 appends extra writes
  and journal lines. Request 6 discards both and propagates the
  trap. The settlement notification remains independent.

## Derived slots and aliases

Vendor `shared/derive_types.lsrk` and `shared/derives.lsrk`.
`CpDerived` stores `kind`, `slot` (u32) and `cell` (u64).
`cp_derived_start(edit rows, count)` allocates an absent row
for every derive. Use one private arena per state.

* `cp_derived_install(edit rows, id, slot, authored, paginated,
  alias, cell)` writes a successful subscription or graph alias.
  Pass zero for a computed row's cell. The full graph cell index
  of an alias is independent of its slot.
* `cp_derived_get(rows, id)` returns kind 0 computed, 1 slot
  alias, 2 projection alias or 3 absent. `cp_derived_kind`
  classifies installed rows by slot and pagination selection.
* `cp_derived_flags(id, deriving, alias, linked)` takes the row
  kind as alias. Bit 0 subscribes to the forward wait source
  and bit 1 requests the projected value. An absent row returns
  8 for malformed. A projection miss falls back to the slot.
* `cp_derived_next(rows, edit cursor, edit cell)` visits alias
  cells from cursor zero in declaration order. Retain each for
  settlement and stop on the first refusal.

## Index reservations and read loans

Copy `shared/index_types.lsrk`, `shared/index_views.lsrk` and the
frozen `types.lsrk` as siblings. Import CpAnchor, CpRowHeight and
CpSpan from the frozen file. CpMeasurementToken, CpWindow and
CpIndexError also remain there. The owner and tree stay private to
[index](index/README.md).

- `cp_index_reserve(first, limit, length, entries, narrow)` computes
  CpIndexReserve before appending nodes. Supply the current node
  count, exclusive node budget, required leaf count, logical work so
  far and whether the reference target is 32-bit. A zero base means
  status 6. Otherwise append through end exclusive. On allocation
  failure pop back to first and retain the saved work charge. The
  caller still handles allocation and publication.
- `cp_index_observe` adds each call's word 9 once to a CpIndexWork
  shared by all owners on the calling thread. Include refused calls.
  The host owns the binding of that observer to a thread.
- `cp_index_request` takes the captured CpAnchor and viewport, zero
  for retarget. Resolve only when CpIndexResolver.waiting is set.
  `cp_index_answer` consumes the matching old row once. Pass answer
  to op 31 word 6 or op 32 word 7. A missing row is 0xffffffff.
- `cp_index_ordered_key` returns the byte span for one row of the
  ordered snapshot. Supply exactly the live exclusive ends and the
  live byte count. A count of 0xffffffff together with first of
  0xffffffff indicates failure. Keep the snapshot alive and unchanged
  through the last read.
- `cp_index_debug` validates the extent of an exact fingerprint loan
  and publishes CpIndexDebug offsets. Read generation and epoch at
  words 1 and 2, ordered positions from word 3, then use
  `cp_index_debug_row` for the three-word height rows. Each tree
  occupies twice base words. The work field indexes the final charge.
  Borrow the corresponding ordered keys for the entire view. The
  adapter still supplies Rust Debug formatting.

## Destination bindings

Use `shared/destinations.lsrk` with `bound_types.lsrk`, `bound.lsrk`
and `types.lsrk`. Append an immutable CpDestination per graph binding
with `cp_destination_resource`, `cp_destination_field` or
`cp_destination_derive`. Tags 0 through 3 identify resource, field,
prepared style and derive. Pin the field table and parallel CpStyleCall
arena for the binding lifetime. Only a prepared style carries a one-based
style id and view ordinal. `cp_destination_style` resolves that call.
`cp_destination_trap` returns 0 on invalid input, 1 for a refused
unsettable field and 2 to propagate. Only 2 writes the four-word
reader frame consumed by ce_chain. Supply the original field's unset
policy and the byte span of the reader's label.

## Route guards

Use `shared/guard_types.lsrk` and `shared/guards.lsrk` with
`image_types.lsrk`, `image.lsrk` and `types.lsrk`. At mount call
`cp_guard_add` in plan order with an immutable nonzero step handle.
Rows own a one-based resource span. Hold slot 0xffffffff means absent.
`cp_guard_hold` returns the first present slot. `cp_guard_union`
returns the number of sorted distinct keys or 0xffffffff on refusal.

Start with `cp_guard_empty` and two separate u64 buffers. Use the
right buffer as live exactly when CpGuardSet.right is true. Call
`cp_guard_begin` with live and inactive buffers, then
`cp_guard_settle` for delivered resources and owed failures.
`cp_guard_finish` publishes on acceptance, clearing the published
set for a redirect reset. Discard a failed batch with accepted false.

Start `cp_guard_walk` per route. Pass the chosen set and its bank
to `cp_guard_next`. A returned program needs one `cp_guard_answer`
with that handle. Only a successful Bool(true) allows the next rule.
Verdict 0 means unfinished, 1 allows, 2 holds and 3 redirects to
the saved target. The router owns URL construction and reset policy.

## Action demand map

Copy `shared/demands.lsrk` with `vendor/base/order.lsrk` and
`vendor/engine/core-eval/shared/{eval,eval_types}.lsrk` as siblings.
`cp_demand_map` takes one u64 resource key and u8 tag per callback.
Tags 0 through 4 are Observe, More, Retry, MoreOrRetry and Refresh.
Lend a u32 permutation buffer of at least the input count and two
u64 output words per input. The returned count selects the prefix of
ascending unique resource and merged tag pairs. Status 0xffffffff
rejects invalid tags, inconsistent sizes or short storage before
writing any pair. All buffers belong to the caller.

## Split panes and modal bounds

Copy `shared/pane_types.lsrk` and `shared/panes.lsrk` alongside
`types.lsrk`. The session owns a CpPaneStyleState and two arenas of
CpPaneRow. Start with `cp_pane_empty` and both arenas empty.
`cp_pane_find` looks up a packed core SlotId and returns an index
or 0xffffffff. `cp_pane_bounds` takes the modal group and returns
a width and height in the high and low words, or zero. Saved panes
precede groups. The pane key swaps the id words so the order is by
slot and then generation. `cp_pane_key` also inverts that transform.

Before a turn call `cp_pane_begin` with the current and empty backup
arenas. Use `cp_pane_save` on the current arena for installation,
replacement or withdrawal and `cp_pane_modal` to install a positive
pair or clear with zero. Use `cp_pane_blank` for a new row. The
style provider keeps CpSavedPane handles immutable while either
arena can reference them. At `cp_pane_finish` pass the winning arena
as live and the other as discarded. On refusal the backup becomes
live and the edited arena becomes empty. On acceptance retain the
edited arena. Release retired style loans after finish.

## Journal and command loans

Copy `shared/view_types.lsrk` and `shared/views.lsrk`. Keep the
complete reply alive until the last read. Skip the one-word length
for a full op 50 journal reply or the two-word size and count for
a full op 121 command reply. Give `cp_view_next` the remaining
words and a CpQueueView initialized by `cp_view_start`. Mode 0
walks journal lines, 1 walks command names with arities and 2 walks
complete commands. Status 1 publishes one row, 2 finishes and 0
rejects malformed input without moving the cursor. The ABI form
`cp_view_step` takes seven words starting with zero. Its outputs
are next offset, name offset, name byte length, arity, exceptional
loan id, wire offset and wire byte length. Offsets count words
relative to the borrowed body. Call `cp_view_copy` with the exact
byte length and chosen offset. A nonzero loan replaces the wire
payload and stays valid until the owning queue releases it.

## Kept values and enclosing frames

Use `shared/kept_types.lsrk`, `shared/kept.lsrk` and the value loan
modules with the same plan store and frozen CpKept. The session
assigns each CpKeptBatch a fresh nonzero u64 generation. Start
`cp_kept_begin` with private empty row, frame and value loan arenas.
`cp_kept_append` accepts a row with unbound key and item. It retains
both PlanValues and installs one-based handles together. Zero
`cp_kept_enclose` result means refusal. Append frames outermost
first and pass the previous frame id as outer. To render, start at
the last frame and follow outer to zero. A missing value has id zero.
An absent index has indexed false. Context and lazy call handles,
node names, slot lists and nested row stores stay with the providers.
Pin them while any batch holder can reach them.

Publish once with `cp_kept_publish`. Check `cp_kept_live` before
reading the arenas and call `cp_kept_value` for the borrowed key,
item or enclosing value. Pin the batch with `cp_kept_retain` across
a replacement. `cp_kept_release` drops one holder. At final release
or unpublished discard it drops all retained plan values and empties
the three arenas. Retire the other provider handles at that point.

## Before settlement

Import CpBefore from `shared/before_types.lsrk` and functions from
`shared/before.lsrk`. Call `cp_before_issue` after staging work.
Supply nonzero turn and state handles and the full command count.
Phase 1 lends the turn exclusively and state read-only for a single
callback. Return its fault handle or zero with `cp_before_answer`.
Phase 2 requests validation of command next, starting at zero. Reply
with `cp_before_dialog` in order. Phase 3 proceeds to panes and
effects. Phase 4 returns the original fault immediately. Zero
indicates a bad call. The native `cp_before_step` form keeps four
cursor words initialized to zero per turn. Its first call requests
the callback. Later calls take its answer or the next validation.
Keep the provider pair and command count fixed until termination.

## Prepared candidate and effects

Use `shared/prepared_types.lsrk` and `shared/prepared.lsrk`
alongside `types.lsrk` and `before_types.lsrk`. Start with
`cp_prepared_empty` and two empty arenas. `cp_prepared_stage`
takes a phase 3 CpBefore, a CpPrepared with unbound effects and
a CpPreparedEffects. Supply handles for the candidate and names.
Zero denotes any absent optional product. Staging consumes the
callback on success, leaves it retryable on capacity failure and
records the full evaluation count in CpInstall. Only nonempty
effects consume a row. `cp_prepared_decide` takes the same turn
and state ids. A refusal drops both descriptors before a request
can escape. Providers release the referenced products on refusal.

After acceptance, call `cp_prepared_next` to exhaustion. Each request
packs a step and provider id in the high and low words. Steps 1 to 9
are names, journal, commands, candidate, timers, data work, settled
failures, region change and live times. Apply in order, then call
`cp_prepared_finish`. A native host that already owns its accepted
typed products can use `cp_prepared_order` with a stack cursor.

## Region changes

Import CpRegionDraft from `shared/change_types.lsrk` with
`shared/changes.lsrk`, the image modules, `mounted.lsrk` and
`types.lsrk`. Call `cp_change_begin` with the mounted region,
outer change and optional window handle. Tag 0 replaces the whole
region and requires a distinct read bank. Tag 1 applies a patch
to existing rows. Tag 2 carries only a window update. Phase 0
rejects invalid combinations. For a whole change, supply the
same private bank to every `cp_change_read` and use the resulting
sorted prefix. Abort on capacity failure. `cp_change_decide`
discards on refusal. On acceptance phase 2 requires installation
of the window product followed by `cp_change_windows` with its id.
Phase 3 allows `cp_change_install` to publish the outer handles.
The row provider consumes a patch against existing instances.

## Time context

Import CpTimeContext from types.lsrk and the three functions from
shared/context.lsrk. Pass the four metadata words and exactly the
key bytes returned by cp_time_context to cp_context_open. It checks
the split and stores offsets. The caller retains the key through
cp_context_changed. Each context has its own backing bytes.
cp_session_time_stage takes the four number bit patterns and separate
locale and zone slices directly. Without a live clock it returns
false. A tick always stages a live clock.

## Live presentation

Import cp_present_open, cp_present_issue and cp_present_reply from
shared/presentation.lsrk. Start a fresh eight-word cursor per turn
with nonzero loan ids for the Turn and Names providers.
Use cp_session_present in the joined session to advance the five-word
clocks cursor. It checks the byte span and selects the provider.
Call words 0 through 5 hold the operation, provider, full slot id,
start, end and enabled bit. Operations 1 through 5 select reservation,
presence, text, role lookup and show. Command 0 completes an unchanged
turn, 11 completes a changed turn and 10 returns the provider fault.
Command 12 is an invalid loan. Return the operation, provider, slot
and result to cp_present_reply. Result 0 acknowledges a write or an
absent role, 1 reports a present role and 2 retains a fault. A stale
answer returns 3 and leaves the original request outstanding.

## Region dispatch and bound edges

Import shared/region_dispatch.lsrk beside types.lsrk, links/links.lsrk
and vendor/base/text.lsrk. cp_kept_target uses cp_links_forest with
operations 0 render, 1 rows, 2 occurrences and 3 occurrence. The
high word selects a provider in the operation's own table. Zero is
the standard entry. Low words 1 and 2 mean absent rows and a malformed
program at pc zero respectively. Keep the plan and all typed loans
alive for the provider call.

cp_edge_missing takes the CpProduct and the index and little-endian
u16 bytes of its bound edge table. It returns 0 for covered or
inapplicable, 1 for missing and 2 for an invalid loan. This admission
check is independent of the Repeated field callback.

Start cp_repeated_step at phase 0 and retain all loans for the call.
Operation 1 mounts description margins, 2 reads the declaration,
3 publishes the supplied style value, 4 publishes Option(None) and
5 publishes an ordinary field. Supply the previous operation as
phase, whether the declaration was found and any failure. Stop on 6
for completion, 7 for InvalidPlan or 8 to propagate the original fault.

## Timer startup diagnostic

Join shared/boot_error.lsrk once with the core-eval provider blocks
from session/oracle/source.py evaluator(). The provider keeps its
debug writer private. cp_timer_boot_error accepts the four-word leaf
and outermost-first four-word reader or question frames used by
ce_chain. Text is the original UTF-8 capability or constraint.
An empty word slice and empty text select MissingRouter.
The function returns the byte length, CE_SPACE for retry with a
larger buffer or CE_BAD for malformed input. Publish bytes only on
success. See session/oracle/adapter/timer_wire.rs for tag projection.

## Session consumers of clocks and data

The combined library exposes the clocks group's `cp_clocks_context_chunk`,
`cp_clocks_stage_stream`, `cp_live_times_stage_context`,
`cp_clocks_format_status` and `cp_clocks_boot_error`. For long keys,
start with two zero u32 words and a 704-byte tail. Lend consecutive
pairs of old and new chunks to `cp_clocks_context_chunk` and keep
both buffers until `cp_clocks_stage_stream` returns. The registered
session evaluator also supplies the nested trap for `cp_timer_boot_error`.

`cp_session_data_read` opens a three-word request, kind and address
cursor. Kinds 0 through 3 read a mutation, its failed flag, its
failure and a resource failure. Kinds 4 through 12 are the resource
parts in declaration order. Return each request's tag, result and
cell via `cp_session_data_answer`. Address requests 1 through 4
precede graph read 5 or slot read 6. Only a successful Value slot
can request aggregate 7. Result 8 means malformed, 9 propagates the
slot trap, 10 returns the value, 11 and 12 return false and true,
and 13 returns the aggregate. Zero rejects an invalid reply.

## Paged live context keys

In the combined session call `cp_session_live_count(total)` with
the locale and zone byte lengths plus one delimiter. A count of
one keeps the compact API. Zero refuses an index beyond the
generated u32 owner bank. Otherwise create a single CpLiveStore
bank of that size. The head has index zero. For each index
from one up to but excluding count, `cp_session_live_width`
gives the exact loan length. No page exceeds 65,536 bytes.

- Op 5 seals one page. Pass total, page index, locale length
  and zero in meta and no word or presentation byte loans.
  A partial allocation leaves that owner empty.
- Op 7 seals the head with an empty key, the ordinary epoch and
  offset, zero and total. Publish the bank only after every
  owner accepts its message. Drop the whole bank on refusal.
- Op 1 returns the stream length in word 3, zero for compact
  images. Op 2 keeps its usual compact loan format. Op 6 lends
  the page at the original total and index into a buffer of the
  exact width. A page may end inside a UTF-8 scalar.

The standalone clock tests can continue to use ops 0 through 4.

## Settled guard resources in CpSession

The mounted owner now backs both sets. The guard evaluator can
request membership directly. Each operation takes a ten-word
session message. Unused words can be zero. Status 6 signals a
capacity refusal and 8 rejects an invalid transition.

| Op | Input words | Effect |
|---|---|---|
| 160 | resource | Insert into the boot set when no candidate is open |
| 161 | reset, plan has guards | Begin a candidate with the prefix selected by cp_guard_carry |
| 162 | resource | Settle an owed or delivered resource in the candidate |
| 163 | resource, candidate | Return membership in word zero |
| 164 | accepted | Publish or abandon the candidate via cp_guard_finish |
| 165 | none | Clear the candidate after a redirect reset |

A live membership query stays valid while a candidate is open.
Only boot insertion, copying the live prefix and insertion of a
new candidate id can allocate. Close each successful begin once.

## Derive table in CpSession

The session packs each CpDerived in two words. After launch call op
166 with the derive count in word zero. Op 167 takes id, slot,
authored slot count, pagination flag, alias flag and full cell id.
Only absent rows accept installation. Op 168 returns kind, slot
and cell for the requested id. Op 169 takes a cursor starting at
zero and returns the advanced cursor, presence and cell id. Keep
the cursor between calls. Equal cell ids are independent retains.
Stop on the first refusal from the graph.

## Write declarations in CpSession

Call op 173 with action and write counts. Op 174 takes the
zero-based starting word and a page in args. Supply one word per
action with start low and length high, then one slot id per write.
Op 175 takes action or u64::MAX for absent, operation, flags and
slot. Operations in order are store, send, command and demand.
The low four flags in order are data enabled, data book present,
root cell present and local owner present. On protocol success
read the access status from word zero. Op 176 takes an action and
a relative offset. Word zero gives the number of following ids.

## Combined session storage

The operation numbers above are unchanged. The guard sets, derive
rows and write declarations share a segment after the delivered
commands and attachments. A suspended scene walk or active agenda
follows that segment. Do not retain offsets across a call. Derived
cell ids and guard resource ids remain full width.

### Wide index references and rollback

Use shared/index_limits.lsrk alongside index_types and index_views.
Existing compact readers do not change. The new reservations check
logical addresses only. The index writer owns allocation, storage,
checkpoint generations and their release.

* cp_index_wide_reserve accepts an exclusive limit and returns
  CpIndexWideReserve. A zero base means refusal. Use u64 for offsets
  into the logical tree. The largest power of two that fits both
  8-byte arrays separately on native is 2^58. On wasm32 it is 2^26.
* cp_index_node_ref maps a logical index to a CpIndexNodeRef with
  28 offset bits. The maximum segment is reserved for absence.
  cp_index_node_index rejects it and noncanonical offsets with u64::MAX.
  Use the same addressing for live nodes, level starts, child links,
  preview entries and saved paths. Each address is scoped to its bank.
* CpIndexUndoRef holds the wide row and a payload address in the
  journal. Use tags 0 through 7 for Row, PushBack, PushFront, PopBack,
  PopFront, Tree, Whole and Membership in Rust order. Preserve the
  original sequence. Take the journal before the first pop and call
  cp_index_undo_next with the remaining entry count. Reply 0 supplies
  the next address. Reply 1 permits scalar restoration. Reply 2 stops
  without restoring the remaining entries or the armed scalars.
* Lend CpIndexWorkLoan with the current thread total, overflow setting
  and failed=false at entry. Call cp_index_charge once per count(n),
  before applying the effect guarded by that read or copy. Abort on
  false and publish the successful prefix even after refusal. A bulk
  copy is atomic. Separate reads can fail between updates. Unchecked
  counters wrap. Apply no subsequent word 9 increment to this loan.

## Cross-crate consumers

CLI can use the AdmissionSite and ordered refusals section above
for check_admit.rs, check.rs and release.rs. Vendor types.lsrk,
shared/refusal_types.lsrk and shared/refusals.lsrk. The zero-based
handler id indexes the plan handler table. Iterate keys with cp_refusal_next
even when the site count is zero. Preserve row.listed independently.

### Product image and selected links for Apple, core-engine and Android

Vendor types.lsrk, shared/{product_types,product,admission_types,
admission,plan_ref_types,plan_ref}.lsrk, links/links.lsrk, vendor/base/text.lsrk
and admission/links.lsrk. Place the last file as product_mask.lsrk next
to the others. See shared/product_tests.lsrk for imports in dependency
order. Reuse one plan allocation arena across products.

* CpProductKey identifies engine id, construction generation and compiled
  image id. Never reuse that triple for another construction. CpLinks
  is the original descriptor. Optional provider indices and style column
  use u32::MAX for absence. A table handle is nonzero and belongs to the
  same product. Keep the table, image and counts alive until close.
* cp_style_column tags Web, Ios, Mac, Neutral, Material and Terminal as
  0 through 5 in declaration order. cp_product_in_column copies the links
  with an explicit style. Apple supplies the original column there before
  switching host typography to Ios. Android supplies Web as the host.
* cp_product_new takes that key, table handle, links, host, generic mode,
  style flags and scheduling availability. Style bits 0 through 4 mean
  bind, paint, paint.bind, baked and borders. The result retains explicit
  metrics, fills missing metrics from the host, computes admitted Format 7
  tables and features, and keeps SELECT and DATA separately. Generic mode
  enables all selection bits and DATA. Use the actual compiled mode.
* cp_product_take performs IntoPlan via cp_links_into_plan and cp_plan_take.
  Source 0 is Plan, 1 is PlanRef, 2 is a foreign Rc. Supply a distinct
  cloned provider payload when conversion needs a copy. Nonzero return is
  the strong plan id. Issue cp_product_answer for admission (2) and support
  (3) with the same counts id. Zero counts refuses the requested step.
  Only status 4 publishes. Use cp_product_lend for plan, links, counts
  and settings (members 1 through 4). A stale key sees zero.
* cp_product_pairs installs a matching Apple row-pair handle. Generated
  builds use WINDOWS, dynamic builds use actual list presence. Zero clears.
  cp_product_close takes two output words for the final payload to drop
  and installed settings reference to release. Close after failure too.
  Release each nonzero result exactly once. Discard the closed binding.

### Engine-scoped RootSettings for Apple and core-engine

Add shared/{settings_types,settings,host_settings_types,host_settings}.lsrk
to the product files above. Import the original CpRootSettings and
CpHostSettings from their type modules. No second store table is needed.

1. cp_product_settings installs a retained store id on an admitted key,
   or detaches it with zero. On success release the previous nonzero id
   in released[0] even when the new id is equal. On failure retain the
   original ownership. cp_product_close returns the last id in word 1.
2. cp_host_settings captures a session's plan and cursor.store. If plan
   is zero the key was rejected. Retain the nonzero host reference for
   this session before the admission can change. Keep the plan alive.
3. cp_host_batch starts load or save. Supply the actual commit result
   on save. cp_host_request uses the ordered root rows described under
   Root settings. Requests 1 and 2 call load(plan, slot) or save(plan,
   slot, value) for cursor.store and cursor.slot. Return the plan,
   store, slot, presence and schema conformance to cp_host_answer.
   The original reply codes apply. Request 3 rejects an invalid loan.
4. cp_host_release returns the session reference in word 0 exactly once.
   Finish a pending callback first. Deallocate only on final provider drop.

### Live session requests for core-engine and difftest

Vendor shared/{engine_types,engine}.lsrk, session/clock.lsrk and the
admitted product dependencies above under their original basenames.
Keep the admitted product, settings and plan references alive across
the session. One CpEngineSession belongs to one CpProductKey. Use a
fresh mutable owner per boot. Serialize its calls.

* cp_engine_boot checks selection, options and time. Phase 0 refuses
  locally. Phase 1 issues mount with sequence 1 and the supplied inputs.
  cp_engine_loan copies the current CpSessionRoot for that outstanding
  request only. The provider owns the candidate storage.
* cp_engine_send issues one operation on an idle root. A zero sequence
  refuses. Operations 2 through 9 are work, layout, action, measure,
  settle, reveal, shown base and reader. Operations 10 through 19 are
  run due, defer, reschedule, ticket, host facts, intrinsic image batch,
  journal, supply, completions and transaction. input is a provider loan.
* cp_engine_return takes a matching CpTurnReceipt and candidate. On
  success the root changes and the receipt holds ordered changed slots,
  journal, route, surface and result loans. On failure pass only the
  diagnostic handle. A rejected reply leaves the request outstanding.
  cp_engine_drain transfers the receipt once to the caller. A failed
  mount leaves no session. Release borrowed provider results after use.
* cp_engine_step advances an idle clock. cp_engine_close hands the
  idle root back once for teardown. These calls govern publication and
  lifetime. Each operation still needs its owning implementation.

### Decoded plan and slot holders

Vendor shared/{slot_types,slot_values,value_loan_types,value_loans,
plan_ref_types,plan_ref}.lsrk with exact-plan's shared/{records,rows,
tables,values,plan}.lsrk. Use each original basename in one directory.

* cp_slots_open takes the tables from plan_open and a strong PlanRef
  handle for that plan. It retains the handle and initializes one absent
  CpValueLoan per SlotsId. Zero holder means failure. Keep the source
  bytes, spans, owned strings and table cells fixed until final drop.
* cp_slot_row reads PlanSlotsRow by u32 SlotsId. cp_slot_named resolves
  both owned and lent names, skipping component definitions. All ones
  denotes absence. cp_slot_set retains a live PlanValue before replacing
  its predecessor. cp_slot_get borrows until mutation or close.
* cp_slots_fork creates a second session with a distinct empty destination
  arena and the same plan and value pools. A partial failure rolls back
  its references. cp_slots_close drops each value and the plan reference.
  Release the backing plan only for a nonzero dropped[0]. Do not copy
  CpPlanSlots to create a second owner.

### Scope, steps, demand and read sites

Add shared/{scope,value_tags,image_types,image,step_types,steps,
step_eval,demands}.lsrk, the decoded slot modules, base/order.lsrk and
core-eval/shared/{eval_types,eval,redirect}.lsrk using the original names.

* Use cp_steps_lower for the retained three-word step table. Run
  ce_eval_job and ce_eval_resume on its words. Each job keeps a private
  23-word state, scratch and heap until its CeOutcome completes.
* For request 106, cp_scope_slot accepts the graph metadata, committed
  arena and the selected local, staged or pending loan with its ordinal.
  A zero high word gives the reply length in the low word. Retry high
  0xfffffffd with more byte capacity or 0xfffffff8 with more read keys.
  Other high words are cp_image_source errors. Local reads do not subscribe.
  Keep the graph key independent of the u32 plan slot index.
* cp_scope_save and cp_scope_restore preserve the entire sorted read set
  around a nested evaluation. Use one empty scratch arena per nesting
  level. cp_scope_enter passes the parent's work counters and cut. On
  success ce_leave restores the counters. On a trap cp_scope_error writes
  the four-word leaf and returns CeTrapInfo. Use ce_at and ce_asking for
  site and question metadata. Use the provider's ce_chain row layout for
  formatting names. Preserve full-width PCs and indices.
* Demand tags 0 through 4 denote Observe, More, Retry, MoreOrRetry and
  Refresh. cp_demand_map merges each resource with ce_merge in key order.
  Keep data and allowed-action checks at the Image call boundary.
