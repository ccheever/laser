# Session evidence

The first slice harvests the exact stateful component and the delta
sequence from tests/state.rs. The other input is apps/hello. The oracle
boots the real Rust session on both paths and compares launch errors,
raw clock bits and presence of mounted state. It exercises negative
and nonfinite deltas, the exact clock limit, 50 seeded increments and
parent slot generation reuse. The K owner stores its own clock and
attachment map. Its linear search differs in cost from the Rust map.
The input needs_session remains admission's responsibility. The K
selection bit gates that decision. A full graph mount is outstanding.

The first 183 operations across 19 traces passed the three arms. Nine
initial source mutations were refused. There is no integrated session
claim. The Rust executable and fixture extraction only collect vectors.

## Ordered effects

The second replay compares all 462 operations from 19 traces, including
real Session::open_modal, close_modal, push_log, restore_commands and
drain_command_overloads calls. The input includes a NUL, non-ASCII text
and several rows wider than one return message. Returning the actual row
words makes separate comparisons of length, contents, order and negative
zero possible. The private twentieth test forces partial allocation
failure on insert and drain, checks both preimages and retries. All
20 passed on all arms. Lean approved 127 sites and retained 93 checks.
All 21 manual source changes failed replay.

K prepends a single row by moving the contents after reserving enough
space. A drain holds the previous result alongside the next until it
can replace the result and compact the kept queue. This costs more
temporary memory than transferring a Rust Vec. Rust still owns arbitrary
Value payloads, arbitrary callback predicates, action hooks and turn
publication. Matching by name and arity and byte storage run in K.
The geometry vectors cover the two usage keys without a live hook.

## Sampled clock

A routed session from tests/routes.rs compares accepted, invalid,
backwards, missing and refused timestamps. A failed set_route must leave
the old time visible, including to the next call. The oracle now supplies
484 operations and 20 traces. With the allocation test, 21/21 passed,
24/24 source mutations failed and Lean retained 93 checks after certifying
133. Sampling owns its tentative value across two messages. The adapter
passes the outcome of the unported graph turn back to K.
