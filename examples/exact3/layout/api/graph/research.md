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

[Observed] The first adapter runs all 115 API checks and 22 column checks
in debug, including ignored tests. Its K cache has four layout, four
measure, four indefinite and eight definite intrinsic entries. Rust still
owns the peer services and a mirror of payloads needed by receipt readers.
The first 383 Rust cases passed 38 three-arm batches after correcting a
misspelled helper and encoding negative four as raw bits.

[Observed] Eight alternating [pairs](oracle/baseline.csv) on the shared
Linux host measure 8 x 8,192 new empty fragments, releasing the whole
batch and draining 256 at a time. Both processes check every ID, the total
steps and zero survivors. All checksums were 268533760. Peak RSS includes
the process, all tables and the adapter. The adapter was slower and used
roughly 2 MiB more at peak. It still keeps a second copy, does conversions
and crosses the ABI per operation. This is a baseline without an isolated
compiler comparison or a noise control.

[Observed] The observation mirror logs public inputs and returns in order.
The first comparison missed 11 releases performed inside K cache updates.
The instrumented build now records those IDs at the two K release sites.
The full stock and adapter streams then matched all 58,376 events. There
are six publication tests and four reuse tests with graph activity. The two
remaining reuse tests exercise tree and space operations outside graph.
The instrumented binaries and the uninstrumented suites run separately.

[Observed] Integration a4758abd added core PageKey and page operations and
lists normalization. The graph now uses them directly. The shared record
join remains necessary for nested LaFragment and LaConstraintSpace. The
first expanded Wasm replay failed Lean verification on la_graph_test_child.
Moving drain loops into separate helpers and spelling out two releases and
three child ID writes preserved the assertions and cleared the cutpoint.
