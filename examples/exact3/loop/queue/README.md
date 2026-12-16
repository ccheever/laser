# exact-loop queue

The interface below follows [the group protocol](../PLAN.md). The
[ledger](coverage.csv) tracks which parts have executable evidence.

| Rust surface in queue.rs | K counterpart | Owner |
|---|---|---|
| SubmitOptions including root, branch, message, owner, owner_override, cache, deny | LoSubmitOptions | Caller lends paths and UTF-8 text until completion. |
| QueueVerdict including schema, passed, wall_ms, phase_seconds, landed, qualification, failures, authorized_rows, budget_misses, gate, gate_not_run, checks_not_run, cleanup and cost | LoQueueVerdict | Job accumulates refusals and phase boundaries, retains the gate projection and publishes one verdict. Caller releases all result tables together. |
| Cleanup including worktree and reason | LoCleanup | After two failed removals the job transfers the retained directory and last diagnostic to the caller. |
| submit | lo_queue_step operation 1 | Single writer acquires and checks the lease. Its qualification precedes compare-and-swap of main. It removes the record on publication failure. |
| check | lo_queue_step operation 2 | Job holds a disposable view and can request the tip message. |
| check_admission | lo_queue_step operation 3 | Same lifetime, admission flag set on the gate request. |
| submit_fixture (crate tests) | lo_queue_step operation 1 with fixture callback | Test owns callback and temporary repository. |

## What runs

The surface table gives the intended ownership. The current source row
is **partial**. K chooses the next operation, validates option spans,
selects Git argument templates, checks out-of-date leases via a request,
orders refusals, verifies the gate and controls the cleanup retry,
qualification and ref update. It scans changed paths and aliases, checks
subsequences and line counts, reads package names, marks duplicates and
looks names up. K constructs the qualification object in wire order from
13 encoded values and an elapsed time. The stepper publishes a fixed
verdict projection and releases the requested handles in order.

K also interprets the merge process result, selects the concurrent
timing check, deduplicates replay errors and tracks the three ordered
lists of refusals, authorized labels and denied labels. It converts
elapsed clock readings into a phase map and writes JSON for its own
strings, lists and phases. The gate still supplies encoded BudgetMiss,
Cost and GateReport values through Rust.

Rust lends initialized storage, retains paths, handles and Git command
results, invokes callbacks, and converts the final result into the
borrowed crate's public QueueVerdict. QueueVerdict and Cleanup retain
their Rust serde derives. Rust still runs per-file schema, policy,
union and replay loops. It still interprets some conditions such as
a change list being empty, and owns Instant, tempfile, filesystem
and signal operations. K policy supplies Owners and pieces. The joined
archive uses K process for Lease. Gate, tree difference, checks, units
schema, hourly timing conflicts, command execution and interrupt handling
still depend on the pinned callbacks.

The [order](order) file lists nine fragments. Stage types.lsrk separately.
The joined graph imports base_quote from process.lsrk. The standalone
builder stages its JSON, radix and pull fragments from snapshot 007 and
imports base_display from the common base module. The Unicode table is
checked with the Rust pin. No Rust source is needed to build K.

## Queue payloads

The queue owns the written prefix of a byte pool and the row layout in
a separate u64 loan. The first ten words hold the row count, byte count,
refusal mask, denial count, phase presence bits and five binary64 bit
patterns in phase order. Each later pair holds the tag and packed LoSpan
of a LoQueueItem. All spans are relative to the byte pool. K appends and
reads the rows. The adapter grows initialized storage on request with
the old prefix intact. The two buffers live until verdict conversion.
An individual contiguous field or pool above the u32 limit still needs
a streaming interface.

* lo_queue_add takes an ordinary failure, allowed row, denied row, replay
  error or end-of-authorization event. It reserves rows before promoting
  all denied labels. Unless overridden, these become refusals at that
  point in order. Rows 0, 1, 2 and 3 denote ordinary, authorized, denied
  and promoted items. Return 0 accepts, 1 requests row capacity, 2
  requests byte capacity and 3 signals a malformed projection.
* lo_queue_next emits one normalized error or allowed label at a time.
  A short destination leaves the cursor on the same item. The adapter
  converts the final row stream into the public Vec values.
* lo_queue_stamp accepts Duration seconds and nanoseconds. A nested
  FixedArray of five LoQueueItem records orders the phase keys for
  JSON. lo_queue_json encodes these values and the queue-owned fields
  of the qualification. The scalar ABI exchanges float bits unchanged.

## Calling lo_queue_step

Operation 1 submits, 2 checks and 3 checks admission. Start with 35 zero
u64 words and at least 112 initialized output bytes. Input starts with
22 little-endian u64 words. The first seven are the LoSubmitOptions
indices in declaration order, followed by use_tip_message and seven
start/count pairs relative to the remaining byte pool. Index 0xffffffff
means absent for owner_override or deny. Paths may be opaque. Other
fields are UTF-8. Submit disallows use_tip_message. Keep each loan valid
during its call and do not modify private words between calls.

| State words | Meaning |
|---|---|
| 0–10 | LoRequest with op, sequence, handle, generation, continuation, two parameters and ranges. The handle identifies the continuation. |
| 11–15 | LoProgress status, published bytes, charged attempts, remaining credit (starts at u64 max), first error (continuation plus one for failed effects). |
| 16–18 | Operation, tip flag and blank-field mask for owner, override and supplied message. |
| 19–25 | Lease, temporary directory, interrupt guard, cancellation, unpublished record, reserved, registered temporary worktree. |
| 26–34 | Gate available, reserved, landed, retained cleanup, nonblank override, conflict, two reserved words, any refusal. |

Action 0 starts. For each nonzero request execute the effect once and
resume with action 1. Supply six words for sequence, result, error,
handle, generation and returned byte count. Result bit 8 latches a
refusal. The low byte distinguishes conflict, existence or a failed
update-ref command as appropriate. A mismatched completion returns zero
without advancing the waiting sequence. Action 2 requests cancellation.
The outstanding request still needs its acknowledgement. A successful
ref update wins a cancellation race. Status 3 requests initialized
capacity. Status 4 waits. Terminal status 0, 1 or 2 means success,
refusal or cancellation. Inspect status and published bytes before
reading a result. On a trap discard unpublished work and treat charge
as unknown.

| Continuation in word 4 | Host effect |
|---|---|
| 0–6 | Grow, monitor interrupts, resolve deny path, validate submission, canonicalize root, find common directory, acquire 1,320 second lease. |
| 7–15 | Resolve main, inspect worktrees, validate branch, resolve tip, optionally read and validate message, find merge base, diff, merge. |
| 16–21 | Union checks, replay bounds, authorization, interrupt check, override, candidate commit. |
| 22–31 | Create and resolve cache, allocate preview or probe reusable integration view, reset and clean it or remove stale storage, prepare parent and add view. |
| 32–37 | Gate with 1,200 second build and 30 second gate allowances, verify with 30 second difference budget, remove preview up to twice, check interrupt and lease. |
| 38–43 | Create qualifications directory, persist record, check interrupt, update ref, recheck interrupt on bounce, unlink failed record. |
| 45–49 | Append first error, preserve failed cleanup, release temporary directory, lease and monitor. |

Output starts at byte zero. The 14 little-endian words follow
LoQueueVerdict. Zero references the single host-owned table for the
corresponding field, with 0xffffffff for absence. The wall time slot is
a placeholder populated by the Rust clock. The caller must retain all
payload tables until it drops the result. The 112 bytes alone cannot
reconstruct a public verdict.

## Reproduction

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN and RUST_TREE set
by the pinned environment. The harness needs Python 3, Node, Git,
the locked offline Cargo dependencies and the other landed Loop groups.
Use the stock test environment including Bun for a full receipt run.
Read [evidence.json](evidence.json) for commands and case results.
A green group comparison requires matching failure sets across stock,
observer and overlay. Rung 3 separately requires all tests passing,
complete ownership and a real dependent.

* `bash check.sh quick` builds both targets, replays the three arms,
  validates the fixed Wasm cases and runs the seeded native comparisons.
* `bash check.sh harvest` refreshes stable observations with the original
  Rust tests. `bash check.sh capture` refreshes the literal and union
  vectors before attempting the full check. Regenerate the mutation
  results if any hashed input changes.
* `bash check.sh iterate` uses 4,096 generated cases in each of the
  manifest and payload comparisons. The normal check uses a million.
* `python3 -B oracle/sweep.py payload.lsrk` runs kmutate on that file.
  It tries the payload-only Wasm replay first, with the complete Wasm
  replay for survivors. The group check verifies hashes of both the
  new sweep and the original eight files with their archived order
  and check driver. See mutation-survivors.tsv for equivalences.
* `bash check.sh bench` writes paired refusal classification timings and
  peak process RSS under oracle. It excludes Git and the gate.

Scaffolding comprises 1,875 lines in oracle's top-level Python, Rust,
JavaScript and K test files, 822 Rust lines in oracle/adapter and the
10-line shell entry point. The archived sweep driver adds 175 lines.
Generated bindings, generated tests, fixture data,
vendored modules and borrowed sibling adapters are excluded. None of
the scaffolding counts toward the port.
