# Consumer lifecycle experiment B

[confirmed] ccheever authorized the bounded consumer experiments and Hetzner
execution on 2026-10-21; scope is in [the plan](../PLAN.md). This directory has
no production edits, network use, package installation, or Laser implementation.

[observed] `oracle.json` was written before implementation. Its SHA-256 is
`cff89c0b14f8124ad2673aea7d07be4595f4b2ee55a3ab23aac97ccda06cfdd8`.
The unchanged `drafts.ts` is copied from
`/Users/ccheever/projects/interview/src/drafts.ts`, SHA-256
`a48586af96803b4784bb34b0e139970b1c24481d1b0ad06dad54dbcea4d24d66`.
This pins the bytes observed in that working tree, without claiming they match
its Git HEAD. Node 24's built-in TypeScript stripping executes those bytes;
the module's original mutable globals are preserved. New state lives in
function closures or SQLite, without new mutable module globals.

## Reproduce

[observed] From `experiments/0001.011-consumer-apps`, with Node 24 or later:

```sh
node lifecycle/run.mjs --out /absolute/path/to/a-new-result-directory
```

The output directory must not already exist. The runner writes `result.json`,
which contains every independent scenario result, every broken-control
assertion failure, original-source observations, Node version, command, hashes,
and child PIDs with commands, IPC checkpoints, exits/signals, and stderr.
It exits nonzero on any good-case mismatch, exception, or undetected broken
control. SQLite databases are retained alongside that result for inspection.
There is no separate gate or test dependency. The parent runs repository checks.

## Two separate probes

[observed] `original.mjs` adapts the original module's storage interface to real
`node:sqlite` connections. The overlapping-write probe pauses the *older*
transaction before BEGIN, commits the newer transaction, then releases the
older transaction. It checks the persisted body directly, then reads via a
fresh child process (empty original-module cache). It also checks three
account/backend partitions, the publication marker for the saved revision,
and a late marker for an old revision after a newer edit. It does not model
Interview's UI, network publication, subscriptions, or server authorization.

[inferred] `coordinator.mjs` is a new experimental protocol, independently
judged against the fixed expected state in `oracle.json`. Every operation
explicitly contains immutable ID, actor, backend, prompt, body, and durable
revision. SQLite serializes ID binding and permission checks with the server
publication commit. An existing identical operation is acknowledged on retry;
a conflicting binding is rejected. The client durably queues before delivery,
retains drafts on refusal, and applies completion feedback only to the active
actor's matching revision. Successful publication clears only its own revision.
A durable increasing revision clock prevents reusing a deleted draft's revision.
The actor is a trusted authenticated input in this model; session authentication
itself is outside this slice. Client and server use separate SQLite files, with
an in-process server adapter inside each child, not an HTTP service.

[observed] Each coordinator action runs in a real child process. Parent IPC
barriers interrupt after draft commit, enqueue commit, server commit before
client acknowledgement, and client acknowledgement commit. Other barriers
revoke authority and edit newer text before delivery, or switch accounts after
server commit before callback. The recorded PIDs receive SIGKILL only after
reporting the named checkpoint. No timing sleep establishes ordering. A 15s
watchdog is solely a liveness failure guard. WAL/FULL commits plus process death
exercise SQLite recovery; this does **not** simulate power loss, disk failure,
or a distributed server deployment.

[observed] The nine coordinator scenarios cover interrupted acknowledged draft
and queue saves, unknown acknowledgement with retry, interrupted local receipt,
revocation before publication, account switch with late completion, old refusal
after a newer edit, offline queue progress after connectivity/authority return,
and operation ID/payload/actor binding. Seven deliberate controls respectively
lose the queued operation, duplicate a publication, bypass authority, expose
completion in another account, delete newer text, stop queue progress, or
accept conflicting ID bindings. Each must produce a concrete state mismatch;
a thrown exception alone does not count as detection.

## Local results

[observed] Local correctness only: macOS, Node v24.21.0, 2026-10-21.
Commands used output names `raw-local-1`, `raw-local-2`, and `raw-local-3`
under this directory. Round 1 exited 1: the binding scenario's setup created
a newer draft revision while its frozen expectation required clearing the
published revision. The harness was corrected to submit an explicitly altered
operation payload without editing the draft; the oracle was unchanged.
Round 2 exited 0. Round 3, after making revision allocation persist monotonically
across deleted drafts, exited 0: original source assertions passed, all nine
coordinator scenarios passed, all seven controls were detected, and 58 child
process records were retained. The final local result is
[raw-local-3/result.json](raw-local-3/result.json). These are correctness runs,
not latency or throughput measurements. Node emitted its ordinary warning
about TypeScript module detection; no repository package setting was changed.

[observed] Control mismatches in round 3: lost queue count 0 versus 1; duplicate
post count 2 versus 1; unauthorized post count 1 versus 0; cross-account callback
count 1 versus 0 and wrong feedback; newer draft removed versus retained;
queue stayed queued versus publishing; conflicting-binding refusals 0 versus 3.

[inferred] These observations support the tested SQLite/host-language behavior
and the explicit experiment protocol under these schedules. They establish no
Interview/Snapback defect, actual production protocol behavior, Laser checker
property, Laser runtime performance, UI quality, or full-product readiness.
The coordinator is bounded experimental code, not a production library or
migration recommendation. Arbitrary schedules, multi-device synchronization,
network framing, authentication, and physical power-loss recovery remain untested.
