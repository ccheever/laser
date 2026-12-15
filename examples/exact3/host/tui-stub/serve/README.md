# Serve group

Run `./check.sh` to rebuild from the pinned sources and `./check.sh mutate`
to renew the sampled changes. The dependency list in order points to the
unchanged text modules in the crate's vendor directory.

| Rust operation | K owner | Remaining host work |
| --- | --- | --- |
| extract_authority_from_origin and normalization for build_security_policy, host_allowed, ws_origin_allowed | tui_serve_name | IP display and raw argument conversion |
| BudgetGuard and LatestBinarySlot | tui_serve_step | Atomic compare-exchange, locks, retained payloads, scheduling |
| serve and upgradeWebSocket admission | tui_serve_admit | JS property reads, roots, HTTP upgrade, networking and runtime |
| install, drain, set reload state, dispose generation, clear | Host | Registration and live event loop |

The caller serializes access to a slot and supplies the listener's current
total. Reserve a single temporary guard and release it before reserving
another. Replace returns the wake decision. Consume and destroy return
whether a payload was present, including zero-length payloads. A refused
replacement leaves the previous item, notification and charge intact.
The native probe compares the state directly, without opening a socket.

## Update 6 integration

The helper module is now replaced by the command adapter in oracle/adapter.
The policy lives in K as typed arena rows and an opaque published table.
K also owns header presence, the allow flag, host and origin membership,
effect ordering, temporary root disposal and conversion error selection.
Rust performs the requested VM calls, reads heap cells, converts SocketAddr
to its IP text and returns the resulting values. The linked private
helper probe runs from ../check.sh, including on hosts with TCP disabled.
The standalone ./check.sh still exercises its original serve decisions.
Use ../shared/check.sh for the additional K tests. The full runtime
and live socket lifecycle remain Rust.
