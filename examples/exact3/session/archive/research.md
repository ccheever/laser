# Session archive study

## Holder identity

The pin uses two wrapping streams over little-endian bytes and six probes.
The key includes both halves of the ticket and generation pair. The RAM
check can compare a typed row, but evicted holders must use exactly the
same probabilistic membership rule. A different hash could give the same
positive answers and different false positives. Compare every probe
position with FixedBloom::hashes on keys from the six embedded tests
and a seeded stream, including nonzero high words.

This work uses the width rule from LLP 0041.004 and the publication rule
in LLP 0041, Parallel handoff. The examples directory and layout_graph
suggested the approach of reserving storage before editing live links.
No external process retains borrowed K pointers. Production Rust stays.

The first 40 seeded edits exposed three survivors. They changed the
choice of ticket versus pair in the retirement hash. A self-consistency
test that inserts and reads with the same changed function missed them.
The harness now asks Rust for both full hash words on both key shapes.
Cargo 1.100.1 in this environment stores private artifacts under build
subdirectories. A first standalone rustc link against debug/deps failed
with E0463. A Cargo example in the scratch workspace resolves that
layout and links the original session API.

## Archive state

K stores one-based slot numbers in a doubly linked FIFO and an intrusive
newest-first chain per hash bucket. Moving an existing pair to the front
of its chain preserves non-monotonic generation order. A cap of one
forces every ticket into the same bucket. Lookup scans collisions. This
changes worst-case costs relative to the reference tree per ticket.
The 132 KiB filter bank is disjoint from the header and rows. The
default archive requires 27,200 u64 words plus foreign payloads and
temporary codec buffers.

A completed write publishes the pair into that segment's filter. A
failure requests truncation before descriptor release, disables later
spills and retains separate lost evidence. The read double echoes
chronological rows for complete segments. These vectors cover the
small Rust cases and boundary capacities. They do not prove the wire
format or OS interactions. Carry those checks separately through the
integrated adapter. Cancelling via close while an operation is pending
drains that admitted operation before releasing the directory.
