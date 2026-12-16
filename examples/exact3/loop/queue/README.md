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

The adapter still stores paths, strings, the candidate, findings,
ordered rows, clocks and the nested Rust result. It owns initialized
storage loans, converts process results to completion tags and runs
per-file schema, policy, union and replay callbacks. It still interprets
some errors, including an empty change list and the merge process exit,
and deduplicates replay errors. The Rust wrappers, derives, nested
serde_json encoding, named temporary file, handle implementations and
Git executable remain. K policy supplies Owners and pieces. The extra
joined run uses K process for Lease. Gate, tree difference, checks, units
schema, hourly timing conflicts, command execution and interrupt handling
still use the pinned callbacks. These are integration gaps.

The [order](order) file lists the eight private fragments. Stage
types.lsrk separately. The standalone builder joins the imported base
text, number, fields and TOML modules and uses the shared tree digest
with the vendored digest. K builds from committed data. The Unicode table
is cross-checked with the Rust pin.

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
* `python3 -B oracle/sweep.py` runs kmutate on every implementation
  file. The group check validates the stored sweep against input hashes,
  compiler and the documented survivors. The full sweep is separate.
* `bash check.sh bench` writes paired refusal classification timings and
  peak process RSS under oracle. It excludes Git and the gate.

Scaffolding comprises 1,336 lines in oracle's top-level Python, Rust,
JavaScript and K test files, 710 Rust lines in oracle/adapter and the
10-line shell entry point. Generated bindings, generated tests, fixture data,
vendored modules and borrowed sibling adapters are excluded. None of
the scaffolding counts toward the port.
