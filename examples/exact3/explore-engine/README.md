# exact-explore-engine

Experimental port at Exact3 fa6a2bcc. The interface below fixes the division of
work. See coverage.csv for the subset implemented and verified so far. Every
row starts in Rust. The public names include the re-exports in lib.rs.

| Rust surface | K counterpart | State and lifetime |
|---|---|---|
| CannotTake { transition, lacks }, Clone, Debug, Eq, Ord, Display, Error | ee_reason, ee_cannot_take | Refusal owns its UTF-8 pair. Compare in field order. No subject change on refusal. |
| HostPolicy::{Discard, Keep}, parse, as_str, Copy, Clone, Debug, Eq | ee_policy, ee_policy_text | Tags 0 and 1. Prepared owns the selection. End clears retained work only on discard. |
| Prepared, Clone, compile, source, subject_id, plan, host, with_host | ee_prepare, ee_source, ee_config | Immutable fixture bytes in K. Compiled plan shared by clones. Caller releases the last reference. Host selection changes one handle. |
| catalogue_replays | ee_catalogue | K reads the embedded finding list then appends both stream cases in order. Caller owns decoded schedules. |
| schedules | ee_schedules | K owns the unmerged breadth-first frontier, model workspace and emission order. Caller takes the whole result on success. |
| Shipping, open | ee_open | Selected lifecycle over the clock engine. The caller owns the engine. Measurement uses the first run's size. |
| Harness, new | ee_controls, ee_harness | Harness retains two plans. Local controls belong only to the instrumented root. Discard intermediate trees on failure. |
| Harness::subject, clock_subject, subject_with | ee_subject | Subject borrows the harness and owns one model and optional host. Only the selected lifecycle accepts activity. |
| Boundary and blanket impl | ee_host request protocol | Backend owns Engine, Calls, Deadlines and ShownInputs and opaque capabilities. No private state access. |
| Subject, can_step, try_step | ee_gate, ee_drive, ee_project | K checks the input before stepping. Subject retains senders, pending FIFO, settlements, ticket bindings, posted presses, projected observation and trace. Host owns shown revision, controls, timer identity, turn cursor and effects. |
| Subject::problems, cancelled_work, not_driven | ee_project diagnostics, ee_drop, ee_reason | Last admitted step owns diagnostics. A refused step preserves them. |
| DoorSubject for Subject, step, observe, records, state_key | ee_drive, ee_project, ee_state_key | Refusal in step is misuse. Export copies of observation and trace. Join command text in admitted order. |
| Harness::compare | ee_compare, ee_expect | Separate reference and engine owners. Each stops on its first refusal. Count every subsequent blocked step. |
| Comparison { differences, reference_cannot_take, engine_cannot_take, not_driven, compared, blocked_steps }, Default, Debug | ee_compare report | Caller owns ordered differences, first refusal on each side, skipped steps and counters. |
| Difference { kind, step, detail }, Debug | ee_difference | Comparison owns the UTF-8 kind and detail and zero-based index. |

Lengths and indices are u32. Sessions, tickets, byte totals and raw IEEE
deadline bits use u64. The caller lends disjoint initialized storage. On a
capacity refusal retry unpublished work with a larger loan. Discard trapped
work with unknown charge. No state survives in a process global.

## Reproduction

Source lane-env.sh, set RUST_TREE to the pinned Rust workspace and run
`./check.sh`. The benchmark entry is `./check.sh bench`. The primary
microbenchmark measures elapsed nanoseconds over equal mixes of valid and
invalid policy inputs, checks the same output and alternates order. Record
raw pairs and process peak RSS. No performance gate.

Scaffolding at interface freeze is zero lines of oracle and zero of adapter.
The workspace has no dependent package for the second integration gate.
