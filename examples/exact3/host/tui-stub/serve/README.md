# Serve group

Run `./check.sh` to rebuild from the pinned sources and `./check.sh mutate`
to renew the sampled changes. The dependency list in order points to the
unchanged text modules in the crate's vendor directory.

| Rust operation | K owner | Remaining host work |
| --- | --- | --- |
| extract_authority_from_origin and normalization for build_security_policy, host_allowed, ws_origin_allowed | tui_serve_name | Address formatting, membership sets and origin exceptions |
| BudgetGuard and LatestBinarySlot | tui_serve_step | Atomic compare-exchange, locks, retained payloads, scheduling |
| serve and upgradeWebSocket admission | tui_serve_admit | JS property reads, roots, HTTP upgrade, networking and runtime |
| install, drain, set reload state, dispose generation, clear | Host | Registration and live event loop |

The caller serializes access to a slot and supplies the listener's current
total. Reserve a single temporary guard and release it before reserving
another. Replace returns the wake decision. Consume and destroy return
whether a payload was present, including zero-length payloads. A refused
replacement leaves the previous item, notification and charge intact.
The native probe compares the state directly, without opening a socket.
