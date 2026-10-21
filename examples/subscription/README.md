# Subscription oracle

[inferred] This is the independent M0 program of LLP 0001.002 §17.1, written
against `std/prelude.lsr` before any checker accepts it. It uses a line protocol:
`seq=3\nrow=a\nrow=b\n`. The first line is a nonnegative i53 sequence; each
remaining nonempty row line holds a UTF-8 key. A final newline is mandatory.
Malformed UTF-8, headers, sequences, or rows are refused. Decode allocates in
`scratch`; retained rows cross the boundary through explicit `promote`.

[inferred] Each registration owns a polling task. Watches share a sequence and
generation fence. Listener delivery snapshots the registration list and checks
the open flag immediately before calling each listener. Listener close disables
delivery and replaces its callback; unsubscribe removes closed entries and
cancels/drains its task. A task-local resource detaches the registration during
scope cancellation. Empty watches are removed by identity so an older cleanup cannot remove a
replacement watch. No listener or subscriber capture remains after unsubscribe
and drain.

[observed] `tests.lsr` specifies registration order, repeated updates, close
while pending, A closing B, generation fencing, scope cancellation, `Err(Closed)`,
and listener/pending-request counts after drain. `retention.session.jsonl`
specifies the additional heap inspection. `negative/` contains ten independent
counterexamples with conformance headers; each is currently unverified.
`orphan_cycle` normally returns successfully: its failure belongs to the session
census, not a fabricated language assertion. `noop_mutator` normally succeeds,
but differs from the real mutator's independently specified post-state trace.
The reversed-listener test deliberately fails its registration-order assertion.

[observed] A directory argument to the CLI includes **every** `.lsr` below it,
as required by the lane brief. Consequently this directory also includes its
intentional negatives. To run positive tests after integration, copy only
`package.json`, `client.lsr`, and `tests.lsr` into a temporary package directory
and run `laser test <that-directory>`. `laser check` also accepts both positive
file paths explicitly. No manifest exclusion semantics have been invented.

[inferred] Pending integration: parser/checker acceptance; generic/function
clone support; closure ownership through task-local cleanup; task close/drain
semantics; concrete trace goldens and session root selection. `Net.respond`
completes the oldest request (or queues a future response), so generation fencing
is tested directly through `apply_update` for a late generation with a higher
sequence. A true out-of-order host completion needs the scripted session fake.
A queued response after task close does not by itself establish host retirement;
require the corresponding `retire` event in the session trace.
