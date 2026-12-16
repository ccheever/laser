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
| WebSocket send and close | tui_serve_outbound | Coerce Ibex values, read socket handles, apply the requested charge and enqueue the message |
| Net event loop and callback delivery | Partial | Rust retains live maps, binding, scheduling, VM dispatch and transport |

The slot lock spans one credit transaction. A refused increase leaves
the old frame, notification and charge intact. A successful increase
publishes the new length only after the exchange. A take can deliver an
empty payload. Its presence bit distinguishes it from no queued frame.
See [EXPORTS.md](../EXPORTS.md) for the loans and command values.

Run `./check.sh` for the private Rust reference, the three original K
operations and their generated comparison. The original tui_serve_step
remains a sequential model. The adapter uses tui_serve_credit with
actual atomic completions. Run `../check.sh` for all four controllers,
real VM objects, the net library and an in-memory channel comparison.
This includes the admission checks, 30 send and close comparisons and a
byte-for-byte check of the 29 observable Rust vectors. When the
receiver has gone away only the charged counter is observable.

Run `./check.sh controllers` with a changed controller name to update
its sample. The names are credit, inert, lifecycle and outbound. Matching inputs
reuse the saved results. The older serve.lsrk has its own focused
`./check.sh mutate` command for a change to that file or its vectors.
Run `../check.sh credit-bench` to time credit and slot operations.
Run `../check.sh outbound-bench` to time send and close with Ibex and
in-memory channels. See [research.md](research.md) for the limits.
