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
