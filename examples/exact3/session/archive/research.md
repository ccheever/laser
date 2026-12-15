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

## Wire and native boundary

K visits the three-element spill tuple with an iterative stack over
a finite acyclic schema. The largest sequence affects count, never
schema depth. Fields are indexed before projection so named records can
arrive in a different order. Unknown fields use base_ignore. Strings,
numbers and UTF-8 use base 006. The Studio operation branch uses the
unchanged studio/api/board.lsrk member table. The other field rows are
local to the spill projection. The session API port consumes an existing
JSON frame, and the engine port represents authority and effects. Neither
provides a typed tape visitor for this tuple. SesCapability and SesAbandoned
use the parent declarations. No other session implementation is linked.

The adapter converts between Rust payload types and a positional tape,
including lengths, discriminants and option presence. It does not import
serde for the implementation. It holds the typed slot backing, lock,
directory descriptor, files and temporary loans. K decides slot reuse,
loss, chronological precedence and which descriptor action comes next.
The random directory name uses two OS random words directly in place of
two randomly keyed hashes of process and clock data. The spelling,
exclusive creation, collision retry bound and descriptor policy remain.
The Rust test constants mirror the K defaults for the unchanged tests.
