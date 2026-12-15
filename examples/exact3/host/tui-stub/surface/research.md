# Surface group findings

The signature probe compiles both unchanged Contract strings from
tui_integration.rs and borrows the resulting source and parameter
tables. Rust supplies all matching names, missing names, prefixes,
a NUL suffix and a non-ASCII miss. The first differential matched
17 lookups. The combined check passed 53 tests per arm and Wasm and
31 explicit faults failed. The linkage audit saw the runtime lookup.
Plan storage and the VM remain live in the Rust reference.

The first sample refused 38/40. A change from end<start to end<=start
excluded an empty name. Disabling name validation had been masked by a
second malformed record in the refusal test. The tests now check empty
names and isolate the invalid UTF-8 row.
