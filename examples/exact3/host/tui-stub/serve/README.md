# Serve group

The lead owns this group. helpers.rs is complete at rung 2. serve_js.rs
and net_rt.rs remain partial. The integration tests require TCP.

| Rust operation | K owner | Host operations and remaining work |
| --- | --- | --- |
| Policy construction, host and origin membership, authority extraction | tui_serve_name, tui_policy_make, tui_policy_has | IP display, value conversion and byte loans |
| Helper calls and root lifetimes | tui_helper_literal, tui_helper_view, tui_helper_next | Ibex operations on live heap objects |
| BudgetGuard and LatestBinarySlot | tui_serve_credit | Atomic load, compare and exchange, subtraction, slot lock and buffer move |
| Default methods and empty drain | tui_serve_stub, tui_serve_stub_text | Register, allocate, root, attach and throw the requested VM error |
| Net serve and upgradeWebSocket admission | tui_serve_admit | Project arguments, pending request and server presence |
| Stop, dispose generation and clear | tui_serve_retire | Supply map snapshots and execute detach, close, cancel and unpin requests |
| Net event loop and callback delivery | Partial | Rust retains live maps, binding, scheduling, VM dispatch and transport |

The slot lock spans one credit transaction. A refused increase leaves
the old frame, notification and charge intact. A successful increase
publishes the new length only after the exchange. A take can deliver an
empty payload. Its presence bit distinguishes it from no queued frame.
See [EXPORTS.md](../EXPORTS.md) for the loans and command values.

Run `./check.sh` for the private Rust reference, the three original K
operations and their generated comparison. The original tui_serve_step
remains a sequential model. The adapter uses tui_serve_credit with
actual atomic completions. Run `../check.sh` for all three controllers,
real VM objects, the net library and an in-memory channel comparison.
This includes the K-only admission checks without ever binding a socket.

Run `./check.sh controllers` with a changed controller name to update
its sample. The names are credit, inert and lifecycle. Matching inputs
reuse the saved results. The older serve.lsrk has its own focused
`./check.sh mutate` command for a change to that file or its vectors.
Run `../check.sh credit-bench` for the timing and memory comparison.
