# The Exact3 account door in Laser K

This experimental library targets the public surface reexported by
`auth/door/src/lib.rs`. [Coverage](coverage.csv) distinguishes implemented
entries from the interface plan below. Shipping Rust stays in place.

## Interface and ownership

K names below share the prefix `ad_`. Each door owns its engine generation,
queues, attempts and unpublished results. Each store owns one reservation and
its uncommitted rotations. Handle slots keep borrowed objects alive until the
owner releases them. Door IDs cross as two u64 words. Revisions, attempts,
turns, generations and byte counts use u64. Text uses UTF-8 slices with u32
offsets. The host executes requested I/O and lends opaque typed objects.
A trap discards unpublished output. Only explicit success publishes it.

| Rust public item | K entry or representation | Owner and lifetime |
|---|---|---|
| state_name, account_value, outcome_value | state_name, field, record | K projects plan fields in order and suppresses a subject outside signed-in state. Caller receives a new value or the first field error. |
| AccountEngine, Opener, Directories | engine, open_engine, directory requests | Host holds the selected engine, factories and directory handles for the current partition. |
| DoorConfig (auth, envelope, read, base, grants, url, silent) | open inputs | Door retains immutable configuration and borrowed decode and storage providers. |
| DoorCapability (door_id, generation, login, engine, credentialed) | live, credentialed, capability tuple | Issuing door stamps identity and generation. Clones share one resend state. |
| Phase (Outside, Starting, Inside, Closing, Failed) | phase | K hides retry as starting. |
| AccountDoor::open, open_in | open, enter | K orders admission, controller, randomness and initial load. Host supplies the native or injected directory. |
| AccountDoor::snapshot, id, generation | snapshot, identity words, live generation | Controller lends snapshot, door retains identity, host reads the shared generation atomically. |
| AccountDoor::phase, partition, engine, refusal, failure, ended | phase, partition, current, status slots | Only the shown engine can be borrowed. Door retains last refusal, failure and close result. |
| AccountDoor::settled, read_landed, deadline, retry_unlock | settled, landed, deadline, unlock | Door combines lease, start and refresh progress. Host supplies clock and unlock result. |
| AccountDoor::pump, take_calls, deliver, Drop | pump, take, deliver, release | K orders completions and engine swaps. Drop releases the store reservation. |
| Fence::new, passed, holding | passed, hold | Fence captures live generation and committed revision. Host holds the lease across the callback. |
| Engine(AccountEngine), Collection | collection request | Engine forwards opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies and unshown_refusals. |
| Fenced::new, Door, AsyncClose | post, writer request | Writer owns posted work and close, pumped, detach_on_drop, worker_ended and begin_close operations. Refusal returns the original work. |
| FencedDirectory::new, StoreDirectory | directory request | Check before open, open_next, open_next_when and destroy. Close consumes the handle. |
| FencedStore, Store | commit, store request | Check commit under lease. Forward opened_durable, get, get_many, range, maintain and space to the handle. |
| fill | fill, header_error | K scans handles and selects grant and read requests. Release partial headers on first refusal. |
| Product (session, viewport, platform, draw, row_pairs), opener | product | Product retains factories. Per engine the host supplies a fresh platform and live draws. |
| AccountDoor::launch, launch_in | product, open | Launch transfers the product's opener to the door. |
| RefreshTicket, RefreshWork::ticket, refresh_with, Refreshing::result | refresh_ticket, rotation, land | Work or result keeps a flight alive. Ticket binds door, attempt, revision and turn. |
| AccountDoor::take_refresh, refreshed, cancel, parked_visits | take, refreshed, cancel, sort | Door owns parked work, one outstanding flight, delayed completion and debug visit count. |
| Unheld (Moved, Busy, Unreadable), Committed::holding | hold | Store acquires blocking or nonblocking lease and lends it for one matching revision. |
| SharedStore::new, backend, committed, TypedBackend, LeasedBackend | reserve, release, admits, hold, rotation | Store shares backend, pending completions and reservation. Host supplies read_typed, write_typed, lease, try_lease and try_flight. |
| SignInTicket, SignInStep (Authorize {url}, Exchange {endpoint, form}), SignInWork::ticket, step, exchange_with, Exchanged::result | awaiting, exchange | Attempt binds door, generation and sequence. Transport owns the call until answer time. |
| AccountDoor::take_sign_in, authorized, exchanged, attempt | take, awaiting, settle_attempt | Door owns the pending nonce, callback, deferred answer and retry slot. |
| DoorWork::capability, method, url, target, body, forced, header_names | sealed work view, credentialed | Work owns the engine request. Views borrow it and diagnostics omit header values. |
| Outgoing (method, url, headers, body) | outgoing view | Carrier borrows filled headers only during handoff. |
| AccountDoor::take_work, dispatch | take, dispatch | Door retains delayed work. Hand off once under a live lease and wait outside it. |

## Evidence

Run `./check.sh` with the pinned Laser, Lean, Rust toolchain, cache paths and
`RUST_TREE` set to the Exact3 source root. The benchmark uses `./check.sh bench`.

The first checkpoint has 11 lines of Rust vector harvesting, 34 lines of
benchmark and 101 lines of Python driver. No adapter is counted as K.
