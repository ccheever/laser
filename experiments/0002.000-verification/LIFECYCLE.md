# G11/G12: a lifecycle protocol, finite exploration and induction

[observed] This experiment implements LLP 0002.002's separate stateful
workload ([§4.15](../../llp/0002.002-cheaper-formal-verification.research.md#p067),
G11/G12). It is an abstract protocol experiment. It does **not** prove the Rust
runtime or the Laser subscription implementation refines this model.

[observed] The baseline passes four complete finite reachable-state searches
and an inductive invariant check over mathematical, unbounded generation and
sequence integers. Four deliberate defects produce finite counterexamples and
symbolic counterexamples. No eventual completion, retirement, cancellation
latency, remote rollback, weak-memory, or arbitrary-concurrency claim follows.

## Frozen protocol and observations

[observed] [lifecycle.py](lifecycle.py) models one watch, one selected
registration/callback and one reusable host-operation slot. `State` records
generation, last accepted sequence, the operation's captured generation,
registration open/callback/detach/cancel flags, operation active/completed/
retired flags, buffer/token retention, host access, and token fencing. Initially
the registration is open at generation 0 and sequence -1; no operation is
active and no host state is retained. A slot can be reused only after retirement.
The selected registration cannot reopen after detach.

| Event | Enabled when | Effect |
|---|---|---|
| `advance_generation` | Registration open | Increase watch generation; abstracts another observation invalidating an older response |
| `submit` | Open, not cancelled, no active operation | Capture generation; retain buffer/token; allow host access |
| `cancel` | Not yet cancelled | Block this task's publications; fence its active token; callback capture remains until detach |
| `detach` | Not yet detached | Close registration, remove callback capture, cancel/fence; preserve host state |
| `host_complete` | Active, not completed | End host access; retain buffer/token |
| `retire` | Active and completed | Release buffer/token; mark retired |
| `update(g,q)` | `0 <= g <= current_generation`, `q >= 0` | Accept only current generation and increasing sequence; accepted input advances watch sequence; publish only to the open, uncancelled callback |

[observed] Publication is a Boolean observation **on the update edge**, not a
sticky last-result field. G11 checks that every observed publication has the
current generation and a strictly newer sequence than the pre-state. Accepted
updates advance the watch sequence even when no callback receives them, as in
`apply_update`. G12 checks that host access implies buffer and token retention
and no retirement. Additional targets check callback removal after detach and
buffer/token/fence retention for detached active operations. Host completion
and local retirement are deliberately distinct, allowing arbitrary delay
between them. No action is required to occur eventually.

## Finite result

[observed] Breadth-first search explores **all reachable states and enabled
edges** within each value domain, including rejected-update self-loops. It has
no trace-depth cutoff. Generation increments exceeding the bound are disabled;
input sequence values range from 0 through the declared maximum. These are
finite, bounded-value results without a cutoff theorem. They do not establish
the unbounded result by themselves.

| Maximum generation / input sequence | States | Edges | Maximum shortest reachability depth | Sample development-run seconds |
|---|---:|---:|---:|---:|
| 1 / 1 | 99 | 504 | 6 | 0.007866 |
| 2 / 2 | 264 | 2,340 | 7 | 0.036659 |
| 3 / 3 | 550 | 7,660 | 8 | 0.101092 |
| 4 / 4 | 990 | 20,100 | 9 | 0.232604 |

[observed] Controls search the 2/2 domain and stop on the first failure;
their state/edge counts are partial searches. The JSON preserves complete
shortest counterexample traces, including pre-state, input and post-state.

| Deliberate defect | First failing trace | States / edges before detection | Failed requirement |
|---|---|---:|---|
| Remove generation guard | advance generation; update generation 0 | 12 / 12 | G11 |
| Remove increasing-sequence guard | publish sequence 0; repeat sequence 0 | 24 / 37 | G11 |
| Permit retirement before completion | submit; retire | 19 / 22 | G12 host-access retention |
| Release buffer/token during detach | submit; detach | 17 / 20 | G12 retention and detached pending retention |

## Inductive result and its added work

[observed] Concrete exploration and symbolic verification invoke the same
transition function. The symbolic route uses `z3-solver==4.15.3.0` (Z3 4.15.3),
with deterministic solver seed 0 and a 5-second timeout per obligation. It uses
unbounded `Int`, not fixed-width machine integers. The query checks the initial
state and, for each event, searches for a state satisfying the invariant whose
enabled successor violates it. Publication is checked separately on the update
edge.

[observed] The three target invariant groups alone are not inductive: 25
queries yield 22 `unsat`, 3 `sat`, 0 `unknown`. The JSON retains these failures:
submission can start from a fictitious open-but-detached registration; detach
can start from an active operation with no buffer; retirement can start from a
completed operation whose host still has access. These are counterexamples to
the *candidate inductiveness*, not reachable failures of the baseline protocol.

[observed] Eight structural groups strengthen the invariant: counter domains,
registration shape, detached implies cancelled, active/retired complement,
host-access/completion relation, buffer lifetime, token lifetime, and active
cancellation fencing. The resulting eleven groups pass **89/89 `unsat`**
queries: 11 initial-state checks, 7 × 11 step checks, and one G11 edge check;
0 `sat`, 0 `unknown`. Thus, trusting this model, VC construction and Z3,
ordinary induction establishes the stated safety properties after any finite
number of allowed protocol events. This is an unbounded protocol safety result,
distinct from the finite searches above. No proof certificate was exported or
independently checked; this is solver-trusted, model-proved evidence.

[observed] Applying the same strengthened queries to the four controls yields
respectively 1, 1, 2 and 4 `sat` results, with 0 `unknown`. The finite control
traces establish that these seeded defects also have reachable witnesses.

[observed] Extra implementation beyond enumeration was 47 lines across symbolic
state construction, solver querying and induction, plus a 15-line concrete/SMT
logic adapter and eight strengthening groups. This excludes documentation and
the source/model correspondence review. The first recorded planning timestamp
was 2026-10-23 20:32:51 UTC; inspection of the first full result was at 20:35:50
UTC: an observed 179-second agent-work interval including model construction
and runs, excluding earlier orientation and later review/documentation. It is
not a human-hours estimate. Shared environment setup took 5.602 seconds as
reported by the coordinating session; it was not timed again in this script.

[observed] One recorded development run took 0.813685 seconds wall time and 0.770746
seconds process CPU. The target-only induction took 0.033307 seconds and the
strengthened baseline 0.052442 seconds. These are one warm local run, not a
performance distribution. [lifecycle-results.json](lifecycle-results.json)
contains the latest run's query, search, wall and CPU timings; rerunning changes
those measurements, while the sample above remains a historical observation.

## Correspondence and remaining assumptions

[observed] Source hashes in the JSON pin the inspected versions, including
existing uncommitted work in the shared tree. The table is a reviewable mapping
and test evidence, **not a proved simulation relation**.

| Model item | Actual source / existing fixture | Difference or unverified premise |
|---|---|---|
| Generation capture/advance | [client.lsr](../../examples/subscription/client.lsr): `observe`, generation captured before `http.get` | Model permits arbitrary repeated advances; it does not represent all other registrations |
| G11 update guard and sequence advancement | `apply_update`, `deliver`; [subscription tests](../../examples/subscription/tests.lsr): “older generation cannot replace a newer response” | Actual counters are checked `i53`; model uses unbounded integers, with no wrap or overflow semantics |
| Open callback check | `Registration.close`, `detach`, `deliver`; “listener A closes B during delivery” | One Boolean stands for one capture; no heap-graph proof or callback-body/reentrancy semantics |
| Cancellation and fencing | [outcomes.rs](../../crates/laser-pilot/src/outcomes.rs): `cancel_wait`; [world.rs](../../crates/laser-pilot/src/world.rs): `detach_fetch`; `cancellation_detaches_without_waiting_for_host_completion` | Actual cancellation immediately detaches the pending fetch; registration cleanup can occur later. Model separates task cancel from registration detach. Its cancel guard abstracts this task's inability to publish; it is not a rule for arbitrary direct callers of `apply_update` |
| Buffer/token ownership | `submit_fetch`, `detach_fetch`, `census`; [lifecycle_tests.rs](../../crates/laser-pilot/src/eval/lifecycle_tests.rs): `cancelled_fetch_pending_roots_are_only_buffer_and_fenced_token` | Retention flags abstract actual heap ownership; allocation failure, payload integrity, roots and aliases are not proved |
| Host completion and retirement | `World::complete`; `parked_task_cancellation_releases_app_before_pending_io_retires` | Actual `complete` combines host completion, delivery decision and release. The model splits completion and retirement; no formal stuttering/refinement proof connects the split |
| Late completion cannot invoke callback | `World::complete` tests `detached`, world validity, scope/task openness and task cancellation | Model combines these mechanisms with the subscription guard; real delivery wakes a task and does not itself call the listener |

[observed] Existing correspondence checks run on this tree:

```text
cargo test -p laser-pilot runner::lifecycle_tests
12 passed; 0 failed; 0.02s test execution

cargo run -q -p laser-cli -- test examples/subscription
15 passed; 0 failed; 0 errors; 51ms reported by Laser
```

[observed] An initial filter `eval::lifecycle_tests` selected zero tests;
the corrected `runner::lifecycle_tests` command above ran all twelve. These
tests support the reviewed examples but do not close the source/model bridge.

[inferred] To transfer the theorem to the runtime would additionally require:
an abstraction relation for registration, task and operation ownership; a proof
that every implementation step preserves it; validation of actual checked
counter behavior; and a host contract that a completion identifies the right
operation and ends **all** host access before retirement releases storage.
The current model assumes atomic event steps, one active matched operation,
no completion delivered to a reused slot under an old identity, and no host
access after `host_complete`. Those host-access/completion assumptions remain
unverified. It does not model real network I/O, multiple operations, multiple
listener interleavings, session reset/fault recovery, write commitment, or
unknown-outcome obligations. `operation_generation` records a submission but
does not constrain the independent update input to originate from that slot.

## Reproduce

[observed] No CI check, runtime dependency or production edit was added.
Finite exploration requires only Python's standard library:

```sh
python3 experiments/0002.000-verification/lifecycle.py --finite-only --output /tmp/laser-lifecycle-finite.json
```

The complete recorded command used the shared temporary pinned environment:

```sh
/var/folders/yp/_12yp6653wn7x0_vvt87c5q80000gn/T/laser-verification-20261023-i6td36jw/venv/bin/python experiments/0002.000-verification/lifecycle.py
```

Its default result path is
`experiments/0002.000-verification/lifecycle-results.json`. With a different
Python environment, install exactly `z3-solver==4.15.3.0` outside the repository
and use that Python for the same command. Exit status 0 means baseline searches
and induction passed and all expected negative controls were detected; it does
not mean the negative controls passed safety.
