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
