# exact-explore

The interface below covers the public re-export in lib.rs. Status and evidence are in coverage.csv.

| Rust item (including fields) | K interface | Storage and publication |
|---|---|---|
| Law | Explore law codes in declaration order, RetiredOwner through SynchronousOrder | Immutable tags |
| Failure { law, detail, schedule } | Explore result code, detail table, command prefix | Search owns the first failing prefix until export |
| Exploration { states, transitions, bound, failure } | Explore totals and result | Search charges each edge, publishes counts even on a merged or failing edge |
| alphabet | explore_alphabet | K writes the ordered command list from a borrowed observation |
| replay | explore_replay | K owns replay progress, settled press comparison, law selection and durable snapshot |
| shrink | explore_shrink | K owns candidate deletion and same-law retry |
| exhaustive | explore_exhaustive | K owns roots, exact state keys, breadth-first queue and frontier verification |
| random | explore_random | K owns xorshift64* state, visited set, history and final replay |
| main.rs binary | explore_cli | K owns options and verdict text. Host owns argv, file and process I/O |

The generic DoorSubject and its factory remain the caller's. They supply observations,
responses, records and state bytes on request. K must decide which calls to issue
and which results to publish. Unpublished scratch storage dies with the invocation.
