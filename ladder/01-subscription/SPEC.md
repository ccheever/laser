# Rung 1: a live subscription client

A client keeps watches on server queries, delivers updates to registered
listeners, fences late and stale responses, and performs writes whose
outcome may be unknown. This is the application slice of Laser's design
(LLP 0001.002 §17.1); here it is specified language-neutrally so that one
program can be written in Laser and in TypeScript against the same
contract and the same fake harness. Everything below is binding on every
arm; the harness is part of the deliverable.

## Protocol

A watch on query `q` issues `GET q` against the client's origin and waits
for a response. A `200` response body is a UTF-8 text of lines ending in
`\n`: the first line `seq=N` (N a non-negative integer), then zero or more
lines `row=KEY` with a non-empty KEY that contains no `;`. Anything else (bad UTF-8, a missing
trailing newline, a header that is not `seq=`, a negative or non-numeric
seq, a line that is not `row=`, an empty key) is a **decode failure**: the
response is ignored and the watch fetches again. A non-`200` status is
ignored the same way. A network failure other than cancellation or closure
is also ignored and the watch fetches again after yielding. Cancellation
or closure of the connection ends the watch's loop.

## Lifecycle

- `create_client(scope, net, clock, origin)` returns a client bound to a
  scope. All of the client's tasks run inside that scope.
- `observe(client, query, listener)` returns a **subscription** or fails
  with `Closed` when the scope is closed. A listener is a callback taking
  the rows of an update. Each call creates its own **registration** (the
  same listener may be registered on several queries, each independently)
  and starts, or joins, the single **watch** for that query. Starting or
  joining a watch bumps the watch's **generation**. Each fetch is tagged
  with the generation current when it was issued.
- A response whose generation is no longer the watch's current generation
  is discarded. A response whose `seq` is not greater than the watch's last
  delivered `seq` is discarded. Otherwise the update is **delivered**: the
  listeners registered on the watch are called in registration order with
  the rows; before each callback the delivery re-checks that the
  generation is still current and that the registration is still open, and
  skips the callback otherwise. A listener may close another registration
  during delivery; the closed one is then skipped.
- `unsubscribe(subscription)` closes its registration: the callback is
  never called again, even if a response is already in flight (**fencing**);
  the registration is detached; when a watch has no open registrations it
  is removed from the client and its loop ends. `listener_count(client)` is
  the number of open registrations across all watches.
- Closing the scope closes every subscription the same way, and
  `observe` thereafter fails with `Closed`.
- The harness must be able to show that no callback runs after
  `unsubscribe` or scope close, that pending fetches drain (every fetch the
  fake network saw is eventually answered or dropped and `net.pending()`
  returns to zero), and that `listener_count` returns to zero.

## Writes

`write(client, key, body)` returns a future whose outcome is one of:
`Committed(receipt)` with the status and body of the reply; `Failed(err)`
when the network certified that the request was not performed (for
example `Refused`); `Unknown(obligation)` when the request was sent and
the acknowledgement was lost, so the write may or may not have taken
effect; `Cancelled` only when the request was never submitted. While a
write is in flight the client records it in a **pending** list (key and a
monotonically increasing generation per write); the entry is removed when
the outcome is known or unknown, in all cases, even if the write's task is
cancelled. Removing the pending entry never discharges an Unknown.

An **Unknown obligation must be discharged** before the scope that owns it
ends, by exactly one of: `accept(reason)` (the application takes the
uncertainty), `transfer(resolver)` (handing it to an externally owned
resolver, which later drains it to a resolution; a closed resolver refuses
and hands the obligation back), or `resolve(query)` (asking the network
for the resolution, which returns `Committed` or `NotCommitted`, or hands
the obligation back if the question is cancelled). An obligation that is
dropped undischarged is an error the harness reports at scope end
(`E_RESOURCE_UNCLOSED` in Laser; a thrown error with that name in
TypeScript).

## The fake harness

Every arm ships a deterministic harness used by its tests, with at least:

| Fake | Operations |
|---|---|
| Network | `respond(status, body)` answers the oldest pending request; `fail(err)` fails it; `lose_acknowledgement()` makes the next write's acknowledgement lost (the request is recorded, the outcome is `Unknown`); `resolve_as(resolution)` sets what a later `resolve` or resolver drain reports; `pending()` is the number of unanswered requests; `requests()` lists requests seen as (method, origin, path, body) |
| Console | `print(text)` appends; `output()` returns the list |
| Scheduler | `yield` lets every runnable task make progress until all are waiting; tests call it between steps so that order is deterministic |
| Scope | `new()`, `handle()`, `close()`, `handle.is_open()`; closing cancels the scope's tasks and runs their cleanup |
| Resolver | `new()`, `handle()`, `pending()`, `drain()` returning the list of resolutions once the network has answered |

Fetches issued by watches are requests like any other; the tests answer
them in order with `respond`.

## Public fixtures (every arm's tests must include these schedules)

Notation: `yield` is a scheduler step; `respond` answers the oldest pending
request; expectations are exact.

1. **One update in registration order.** Observe `/rows` with listener A
   (prints "A") and B (prints "B"); yield; `respond(200, "seq=3\nrow=a\nrow=b\n")`;
   yield → console `["A","B"]`. Unsubscribe both; yield → `listener_count
   == 0`; answer remaining pending requests with `"seq=99\nrow=retired\n"`
   → `pending == 0` and no further output.
2. **Repeated updates while subscribed.** One listener; for seq 1,2,3:
   yield, respond with `seq=N\nrow=a\n`, yield → three prints. Unsubscribe,
   drain → `pending == 0`, `listener_count == 0`.
3. **Unsubscribe fences a late completion.** Observe; yield → `pending ==
   1`; unsubscribe; respond `seq=3\nrow=late\n`; yield → console empty;
   drain → `pending == 0`, `listener_count == 0`.
4. **Listener A closes B during delivery.** Two registrations on one
   watch; A's callback prints "A" and closes B; deliver one update →
   console `["A"]`.
5. **Older generation cannot replace a newer response.** Watch at
   generation 2; deliver (gen 2, seq 20) then (gen 1, seq 21) → last seq
   is 20 and console shows one print.
6. **Scope cancellation closes subscriptions.** Observe; yield; close the
   scope → the handle is closed, the registration is closed, spawning on
   the handle fails, and `observe` fails with `Closed`; `listener_count ==
   0`; drain → `pending == 0`.
7. **Unsubscribe releases the registration after drain.** Observe; yield;
   unsubscribe; yield → the registration is closed, `listener_count == 0`,
   drain → `pending == 0`.
8. **Same listener, two queries.** Observe `/first` and `/second` with one
   listener; unsubscribe the first → the second is still open,
   `listener_count == 1`; deliver to the second → one print; unsubscribe →
   `listener_count == 0`.
9. **Delivery re-checks generation before each callback.** Two
   registrations; the first callback bumps the watch's generation; deliver
   one update → only the first prints.
10. **Committed write records pending state until the reply.** Spawn
    `write("/write", "payload")`; yield → `pending list` has one entry with
    key `/write`, `net.pending == 1`, `requests()[0] == (POST, origin,
    /write, payload)`; `respond(201, "committed")`; the outcome is
    `Committed` with status 201 and body "committed"; the pending list is
    empty.
11. **Failed write certifies noncommitment.** As 10, but `fail(Refused)`
    → outcome `Failed(Refused)`; pending list empty.
12. **Lost acknowledgement, accepted.** `lose_acknowledgement()`; await
    `write` → `Unknown`; pending list empty; `accept("duplicate-safe write;
    reconciliation may retry")` discharges it.
13. **Lost acknowledgement, transferred and drained.** Resolver outside the
    client's scope; inside: `Unknown` → `transfer(resolver)` succeeds;
    pending list empty. After the scope ends: `resolver.pending() == 1`;
    `net.resolve_as(Committed)`; `drain()` → `[Committed]`; `pending == 0`.
14. **Lost acknowledgement, resolved directly.** `Unknown`;
    `net.resolve_as(Committed)`; `resolve(Ask)` → `Committed`; pending list
    empty.
15. **Dropped Unknown is an error.** A test that lets an `Unknown` go out
    of scope undischarged must report `E_RESOURCE_UNCLOSED`.

## Required public API

**Laser arm.** The existing package `laser/` (`client.lsr`, `tests.lsr`) is
the Laser program; it already satisfies this specification and is frozen
as the reference. Change tasks (CHANGES.md) are applied to it.

**TypeScript arm.** A Bun project `ts/` with no dependencies beyond Bun's
built-ins and TypeScript: `src/client.ts` exporting `createClient`,
`observe`, `unsubscribe`, `write`, `applyUpdate`, `listenerCount`, and the
types `Listener`, `Subscription`, `Row`, `WriteOutcome` (a discriminated
union of `committed`, `failed`, `unknown`, `cancelled`); `src/harness.ts`
exporting the fakes of the table above (`fakeNet`, `fakeConsole`,
`scheduler.yield`, `Scope`, `Resolver`); `test/client.test.ts` with the
fifteen public fixtures as `bun test` cases. Strict TypeScript
(`"strict": true`); `bun test` must pass and `bunx tsc --noEmit` must be
clean. The Unknown obligation is an object with `accept`, `transfer`,
`resolve`; an undischarged one is detected when its scope closes and
reported by throwing `Error("E_RESOURCE_UNCLOSED")`.

## Working conditions

You are the only author. You have no network. Stop when the fifteen
fixtures pass and the type check is clean (**green**); then one bounded
pass to make the code idiomatic (**done**). Keep the diary exactly as
`DIARY.md` asks, as you go.
