# Engine API public K interface

Vendor **[shared/api.lsrk](shared/api.lsrk)** unchanged. It is a single
production module with no other imports. Keep one copy for the whole
consumer graph. Import the required record types from the same sibling
as their operations, including records nested in a function signature.
[shared/consumer.lsrk](shared/consumer.lsrk) is an executable caller.
The names and field order in the production file are the layout contract.
Use the K record types directly. Do not serialize their native padding.

## Apple viewport

Start with `ea_live_viewport`. Copy its `EaLiveViewport` to prepare
a candidate. Set its `EaViewportSample`, `EaContentOwnerId` and
`EaOwnerSample` together. `ea_sample` converts an `EaViewport` to an
unplaced sample. Use `EaSafeAreaInsets`, `ea_regions` or `ea_no_regions`
for its `EaLayoutRegions`. The five regions are in Rust declaration order.
`ea_validate_sample` returns the original validation code. Pass the
layout verdict to `ea_apply_viewport`. Only Accepted publishes. A bad
sample yields AppRefused. Idle and refusals preserve the previous owner,
placement, fold and dimensions. Read `ea_live_size` and `live.sample`
after the operation.

## Apple workers and session archives

* Create `EaEngine` with `ea_engine`. The handle names the retained
  implementation. An engine owns a distinct `Arena[EaSlot]`. The
  construction authority is `EaReplyEpoch`. Keep its opaque nonzero
  stamp, even if a generation happens to repeat.
* `ea_archive` takes an append position or a released slot, the nonzero
  original engine capability handle and its `EaCapability` projection.
  The returned `EaKey` pairs a zero-based slot with a nonzero archive
  generation. Zero generation means refusal. `ea_borrow_authority` checks
  that pair, engine, session, construction generation and stamp before
  lending the original and its `EaCapabilityInfo`. The ticket is u64.
  The issuer keeps the original object alive until release.
* `ea_deliver_begin` takes the owner's lookup result and the typed
  `EaReply`. The receiver table uses the method numbers in api.lsrk.
  Slot 7 delivers and 8 replays with an arrival. Queued means the engine
  holds one request. Its argument is the original handle, its row the
  archive slot. Read the reply there until `ea_deliver_end`. Match both
  serial and receiver. A nonterminal stream completion keeps authority.
  `ea_cancel` fences the next lend. In-flight cancellation defers release
  through completion. A terminal completion returns the handle to drop
  once. Use `ea_release_slot` when there is no outstanding borrow.
* `ea_push_work` and `ea_push_call` check exact capability equality before
  enqueueing `EaWork` and `EaCall` with their keys. `ea_take_work` and
  `ea_take_calls` transfer ordered rows to the caller's arenas. A failed
  append restores both counts. `ea_take_cancelled` returns the required
  ticket count and preserves the queue on a short destination.
* Use `ea_response`, `ea_failure`, `ea_called` with `EaCallFailure` and
  `ea_unavailable` for responses, injected fetch and call failures and
  overflow. The latter writes the source, a colon and space, then the
  reason into the caller's buffer. `EaRange` is a zero-based start and
  count in a caller-retained byte or row store. Keep the ranges live
  through completion. Keys and byte ranges have distinct lifetimes.
* Verdict numbers follow exact-model. The public selector `ea_select`
  borrows the registered receiver and checked payload range. Execute
  the selected method once, then pass the receiver's actual verdict
  to `ea_finish`. `EaQuestion`, `EaAnswered`, `EaRefusal` and
  `EaEngineResult` carry synchronous requests and answers. Tags use the
  Rust declaration order starting at zero. A site or row index names a
  value in the caller's matching table.
