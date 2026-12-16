# Stable loader interfaces for K consumers

From `examples/exact3/loader`, run `python3 -B oracle/stage_shared.py DEST`
with a new destination directory. Vendor the staged siblings together.
The script copies [shared/loader_types.lsrk](shared/loader_types.lsrk)
and the three modules below unchanged. It stages the engine group's
`types.lsrk` and `shell.lsrk` unchanged and builds `loader_core.lsrk` and `loader_drive_ops.lsrk`
from the same production functions used by the loader library. Keep one
definition of each type per graph. When Apple also has a type-only
`types.lsrk`, concatenate the two type files in that sibling, as
[the consumer check](oracle/shared.py) does. Import records by name from
their defining file, including the records in function signatures.

| Consumer | Rust item | K records in loader_types.lsrk | Operations to vendor |
| --- | --- | --- | --- |
| Apple | Loaded, Faults | LoaderLoaded, LoaderFaults | [loader_loaded.lsrk](shared/loader_loaded.lsrk), loader_core.lsrk and loader_drive_ops.lsrk |
| Android hybrid | Loader, Exchange, Request | Loader, LoaderExchange, LoaderRequest | [loader_exchange.lsrk](shared/loader_exchange.lsrk), [loader_request.lsrk](shared/loader_request.lsrk) and loader_core.lsrk |
| Apple | Exchange | LoaderExchange | [loader_exchange.lsrk](shared/loader_exchange.lsrk) and loader_core.lsrk |

## Live engine and settlement

Give `loader_loaded_new` the product's actual `CeEngine` shell and the
nonzero origin of its loader. The loaded session owns that shell. Its
handles refer to the product's original receiver, queues, journal and
view. Retain the product tables for the life of the session. Borrow
`loaded.engine` into one writable variable, operate on it with the
engine provider and write it back with `loader_engine_store` or
`loader_settle_pumped`. A different session ID or retired owner refuses
the write. Never retain a second writable shell. Apple checks its own
session identity and generation before lending the loaded session.

Use the same mutable backing storage throughout the following steps.
All history and fault words are u64. Start with a zeroed history of
seven words plus two per retained refusal, a two-word clock and slot
allocator, ten words per fault row and a queue of one count word plus
six words per entry. Keep the row text, refusal payloads, engine turn
log and fault reply slots alive in their respective owners. Use
`loader_refuse`, `loader_next`, `loader_turns` and `loader_prune` on this
history. Use `loader_faults`, `loader_fault_start` and `loader_enqueue`
on these rows and queue. A pending entry uses kind 3, the issued
handle as key, the reply slot and the three words returned by start.

1. `loader_settle_begin` sets both clocks to the explicit time, even
   when earlier, clears the held count and enters phase 1. A nested
   settle fails. Outside settle use `loader_clock` with settle false.
2. In phase 1 pump the live engine and loader with `loaded.held` as
   the number already reported. Call `loader_settle_pumped` with the
   updated shell and count. Use `loader_dispatch` from
   `loader_drive_ops.lsrk` with seed zero, a five-word drive initialized
   to [0, held, 0, 0, 0] and event false. Commands 1 and 3 read the
   engine's held flag, 2 takes cancellations and 6 takes new work.
   Return the flag or whether the drain was nonempty as event. Commands
   4 and 5 hold or deliver the group at drive[4], and 7 starts the
   work batch. Command 0 returns the new held count in drive[1].
   The caller supplies engine operations, capabilities and replies.
3. In phase 2 call `loader_settle_scan`. Provide room in each output
   for three words per pending entry. A missing exchange, bad row or
   short output fails before compaction. Retry in place. Each output
   triple gives handle, reply slot and zero-based row. Pending work
   stays in queue order. Starts and aborts remain for the transport.
4. In phase 3 complete the triple at `loaded.faults.next`. Advance with
   `loader_settle_completed` and that index only after handling the
   reply. After the last completion repeat phase 1 with the carried
   held count. Phase 0 ends settlement. Only this scan's parked list
   of `loaded.faults.parked` triples is final.

See [the settlement client](shared/tests/loaded.lsrk) for retries,
teardown, parking, cancellation and repeated pump rounds.

## Request and transport loans

Use `loader_request_loan` to validate all fields before publishing a
view. In the byte slab the half-open ranges method..url, url..body
and body..end give the method, URL and binary body. Header storage
can be elsewhere in the same slab. Starting at word `first` of the
u32 directory, each of `count` ordered triples gives name start,
value start and value end. Use `loader_request_header` to read one
triple. Duplicates and empty values survive. Keep both slices unchanged
until the transport finishes reading. Android owns the packet bytes
it retains and assigns its own outbound ID. See [the request client](shared/tests/request.lsrk).

Use `loader_transport` with a fresh nonzero origin for each loader.
The owner keeps its initialized group, waiter, ready and cache tables
from `loader_init` and `loader_ask`. Use a K `Arena[LoaderExchange]`
for issued wire lives. Issue once per outbound group in creation order
with `loader_exchange_issue`, the group offset and its original ticket
(including zero or a synthetic ticket). A zero result publishes nothing.
Retry a short arena before advancing to another wire. A joined waiter
or cache hit needs no new transport identity. Keep engine capabilities
in the loader's waiter owner throughout.

* Save the returned u64 wire handle and ticket in the owning session.
  Apple stores these in `AppleCarried.exchange.handle` and
  `AppleCarried.ticket`. Use `loader_exchange_live` with the session's
  loader origin and both fields. It returns the original arena index
  or `exchanges.len` on a miss. `loader_exchange_find` also finds terminal
  lives. Re-resolve after edits. IDs from Android and Apple labels only
  select the carried pair.
* `loader_exchange_complete` uses that same row and the live group
  tables. Supply two output words for group offset and oversize flag.
  Keep the original payload in the loader. Retry 22 after 304 synthesis
  and 23 after growth. Verdict 1 queues once, 5 means wrong session,
  11 unknown identity, 12 consumed, 14 cancelled and 17 ended. Call
  `loader_exchange_delivered` on final delivery. A held reply stays live.
* `loader_exchange_cancel` removes one engine waiter by ticket.
  Reserve four output words. On 23 grow and retry. Repeat to drain
  matching waiters until 0. Status 1 leaves the wire active. On 2 or 3
  remember and retire the group with the core operations before
  continuing. The first two words give group offset and waiter ID.
  Only 3 asks for a transport abort. Words two and three then identify
  the cancelled wire's handle and ticket, even if a different waiter
  triggered cancellation. Android removes its pending start or sends
  its already-dispatched ID to Kotlin. For an abort decided separately
  by the loader use `loader_exchange_abort` once on the exact pair.
* `loader_transport_close` marks outstanding lives ended with the
  nonzero failure reply slot during loader teardown. Retain terminal
  rows until all labels, events and transport references have gone.
  Then `loader_exchange_release` compacts the arena. Never reuse an
  origin while a carried pair might outlive the session.

[Exchange tests](shared/tests/exchange.lsrk) exercise shared waiters,
late replies and slot reuse. [Cross-crate tests](shared/tests/consumers.lsrk)
use the Apple and Android providers. Run `./check.sh shared` without Rust.
