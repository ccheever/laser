# Asset transfer experiment

Preserve a two-byte index at 65535, including at odd offsets. Reject
the original maximum before narrowing, invalidate cached reaches only
after a successful nonempty edit and widen only when needed. K returns
the aligned dirty range, including the untouched neighbour. The host
lends the corresponding region of the live Mirror. Widening retains
the old allocation until the new one is filled. For n live elements
that costs 4n plus the old 2n rounded up to four bytes. Normal rewrites
allocate no index scratch.

The texture queue stores a region and progress, never a pixel snapshot.
Every upload reads the producer again. Mip offsets are u64 and the
format provider returns the current block width and stride. The queue
head takes 36 bytes and the plan takes 32. The oracle checks 24 copies
including a compressed bottom edge and the deliberately repeated
first row. Initial fault survivors prompted checks for short buffers,
empty plans, oversize strides and invalid progress. The comparison
uses 1,383 rows and a seeded million additional index sequences with
454,637 empty or refused plans. Both targets keep runtime checks at 81
of 137 sites. No trap or short write is accepted for a valid request.

## K versus Rust on 2f0700f0

Each paired sample packs 2,048 slices of 31 or 4,096 indices into a
reused 16 KiB allocation. All arms read the same 16 KiB source and
agree on checksums. Twenty-one rotating triples follow three warmups.
The first comparison in paired-generic.csv showed median savings of
48.1% against shipping Rust and 45.6% against a checked wrapper over
the same split-at loop. The wrapper missed a much stronger comparison.

In paired.csv the checked equivalent branches once per slice and copies
two or four bytes through chunks_exact_mut. K took 52.2% less time
than shipping Rust (bootstrap 95% interval −59.9% to −43.6%) but
1,761.5% more than that specialized Rust (1,519.0% to 2,107.8%).
This excludes map traffic, GPU work and queue growth. Retain Rust.
Profile the integrated code separately. Compare specialization and
bulk writes with the same little-endian and ownership guarantees.

## RFC candidate for checked chunk writes

A mutable chunk iterator over a checked range could prove once that
every element has two or four bytes. Test a partial tail, an odd
starting element and widening under the existing refusal vectors.
Measure machine code, residual checks and frame time against the
specialized Rust path. The lane excludes reviewers. The Astra 6.3,
Fable and Neon seats remain open.

## Cache and world tracking trial

The primary section workload remains the 21 rotating packing triples
in oracle/bench.rs. Compare median paired percent changes with a seeded
95% bootstrap interval against both Rust arms. Equal output is required.
The frame path must also clear the same rule before adoption. A noisy
interval across zero leaves parity unresolved. Record bytes per live
row and spare capacity separately. Recheck stock output with the
unmodified tests, including device readbacks and work counters.

[observed] On the cache slice 1,385 cases passed 20 native and Wasm
tests, including the end-of-buffer empty reach. All 30 seeded changes
were detected. The ordered cache holds a 16-byte pair per entry plus
vector capacity, borrows no index bytes on a hit and retains capacity
when the K cursor invalidates it. It can shift every entry on a miss.
The packing control in paired-cache.csv measured −42.0% against stock
and +1,820.7% against checked chunks. This control excludes cache
lookups. It gives no speed claim for a renderer. Retain Rust.

## World geometry recordings

[observed] The three native arms and Wasm passed 24 tests over 1,419
vectors. The new Rust harvest uses the original WorldUsers methods
and frame filter. Thirty-two traces have 24 operations each. Both
draw traversals include overlay, invisible and repeated geometry.
Private tests check capacity retry, changed membership, rebuild events
and the all-ones ViewId. The inline header occupies 12 bytes. A
promoted set requires four bytes per reserved id in addition to the
host vector header, freed at demotion. A frame key takes eight bytes.
The K storage index maps ViewIds to recorded vectors. The Rust facade
still holds nested backing and live seats.
[inferred] Reverse order can shift a quadratic number of keys. Sorted
producer order appends cheaply. Check the integrated work laws before
drawing any performance conclusion. The packing baseline is unaffected.

## Queue and cache correction

[observed] Rust unit/reaches.rs requires an instrumented index and
bounds comparisons plus moves on descending ranges. The ordered
reference in shared/contracts/reach.lsrk shifts the suffix on insert.
The first adapter also lacked set_fault, moves and comparisons. The
live path now uses the shipped K game-data AVL via gd_pack and gd_op.
Only the SortedVec fault exercises rc_assets_cache in the adapter.
Each AVL node has six u64 words and the header is 72 bytes. K counts
rotations and inserts. The development control counts actual shifts.

[observed] Ten queue traces run the original rewrite_layers and
write_layers with a mock device and producer, including a 4 by 4
two-layer mip chain, the last short compressed stripe and an unchanged
epoch fault. Each trace checks all nine fields per row and every
frame's command count, written and retained byte totals, epoch,
queue length and next block row. An initialized loan holds 36 bytes
per slot. Rebuild asks once per level before publishing that level.
No queue operation stores a pixel buffer.
