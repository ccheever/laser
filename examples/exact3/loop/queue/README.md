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

The adapter owns OS handles and lends initialized buffers on request.
K must choose effects, validate results and sequence cleanup. Policy owns
row authorization. Gate owns its checks, budget misses and cost. The
caller discards unpublished work on a trap. See Exact3 LLP 1172.025 B1
and B5 and Laser LLP 0041 on cancellation and publication.

Run `bash check.sh` with the pinned compiler and checker, RUST_TREE set
to the pinned source and both cache directories set. The planned baseline
times classification of a mixed batch of queue refusals with the optimized
Rust and K functions, alternating order and recording raw elapsed times and
memory. This workload makes no claim about Git or gate latency.
