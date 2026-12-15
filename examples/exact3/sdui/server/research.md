# SDUI server findings

## SDK URL checks

The Rust harness links the unmodified release crate and extracts all 14
calls in first_party.rs. Another 27 boundary cases and 48 seeded cases
cover scheme, authority, Unicode and loopback behavior. K walks borrowed
UTF-8 with snapshot 002 base_scalar and compares spans without allocation.
It parses only the address forms needed to decide loopback. The ordering
of character, authority and scheme refusals is observable. Lean leaves
runtime checks, so mutation refusal and all three executions still matter.
See evidence.json and oracle/vectors.txt. No network was used.

In nine alternating pairs on the shared host, 140,000 calls through the
generated binding took 15.20–16.70 ms in K and 7.67–8.56 ms in Rust.
The extra Rust control ranged from 7.70–8.63 ms. The K call includes the
ABI and UTF-8 scan. The difference cannot be assigned to one cause.
Separate invocations of the same binary peaked at 2312 KiB K and 2332 KiB
Rust. Process RSS includes startup and shared pages and does not resolve
small stack differences. Both operate on borrowed strings. See
oracle/bench.csv and oracle/memory.json. No shipping change is justified.

The workspace's Rust release profile needs panic=abort when linking the
oracle. The initial invocation reported `requires panic strategy abort
which is incompatible with this crate's strategy of unwind`. The runner
uses the matching profile. See the lane BLOCKERS.md for Wasm tool lookup.
