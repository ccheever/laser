# Graph experiments

The first slice compares one allocation followed by release, optional
reacquisition and budgets 0 through 7. Sixteen Rust vectors agree on
identity, spent steps, presence, live count and emptiness. The replay still
dispatches the empty fragment's space itself. The portable join uses
borrowed storage because a native owner cannot build on Wasm. K selects
the slot, manages the free list and rehashes on growth. The API join
already provides layout/unit. No external hash table is needed here.

The baseline workload will time a batch of insertions and bounded releases
of default fragments, measuring elapsed nanoseconds and peak RSS in
separate processes. Alternate the order and compare all returned counts.

The same sixteen traces now take the production insert, drain and space
completion paths. Native64 and wasm32 verify the shared join. The compiler
requires an explicit binding even when a helper returns void. The graph
stores a fixed 26-word fragment with separate presence bits and owner
handles. Reading through an unknown ID is a precondition failure. A
missing child during lookup is an ordinary miss.
