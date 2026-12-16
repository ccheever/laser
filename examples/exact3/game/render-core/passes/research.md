# Depth keys and validation

A first run accepted the wrong sign at 0x80000000. The only inputs
with the minimum base lacked a matching unsigned index span.
Add the span from 0x80000000 to 0x80000004. The first post replay
also collapsed an internal encoded-only refusal and u32::MAX
during final validation. Check the internal outcome separately.
These two changes now fail independently. The grid comparison
at equality is equivalent as recorded in mutation-survivors.tsv.

## Optimized comparison

The paired.csv rows cover 262,144 key evaluations each. There are
three warmup triples and 21 measured rotating triples. Each result
includes the moving flag. The K call is 23.67% slower than the
shipping expression (paired bootstrap 95% interval 18.50 to
23.72%) and 4.21% slower than the checked, non-inlined flat Rust
slice version (2.19 to 4.35%). Each loop uses prebuilt inputs,
no heap allocation during timing, and a digest. The flat inputs
are 64 bytes per view and 24 per pair. The adapter must construct
these buffers too. The timings omit sorting and construction,
so cannot establish a whole-frame improvement. Keep Rust.

## RFC candidate for borrowed fixed arrays

Allow length proofs on fixed-array loans to carry through an
exported call without rebuilding the array or checking the length
again. Keep checked entry points for dynamic callers. Compare a
batch operation with a single pair and the inlined Rust expression,
including the cost of packing, the first moving bit and signed-zero
ties. The local-only lane leaves Astra 6.3, Fable and Neon open.

## Stable depth order

The initial slice compares 75 non-spatial traversals with the pinned
shared_sort_by_key, including equal, descending and seeded duplicate keys.
The same-depth tie must preserve traversal order. The K implementation
borrows the unmodified base 007 merge utility. Two u32 work arrays and
one u64 key array cost 16 bytes per instance, plus the result rows. The
adapter allocates those arrays on a cache miss. Its spatial path still
needs canonical owner comparison. See oracle/vectors.txt for the complete
permutations. The scratch provider copy in vendor/passes.lsrk is identical
to the lead's contract. No schema was generated.

The new baseline uses the same depth-key workload as the original run
above. The paired median change is +16.44% versus shipping (+16.37 to
+21.60) and −2.09% versus flat Rust (−2.18 to −1.92). The likely costs of
packing and crossing the ABI remain unmeasured. Keep shipping Rust.

## Fitted depth schedules

The oracle borrows the original merge loop with real ScheduledPass
builders. A tile records its source index in the rectangle so reversing
two otherwise equal tiles is observable. K preflights capacity, groups
tiles in declaration order, emits one clear for an empty atlas, and
chooses the read suffix. Output scratch is 68 words. A refused plan
leaves the destination intact. The producer still supplies matrices.

## Batch construction and publication

Sixteen combinations of the four builders run against the original
Batch implementation. The oracle changes each field independently
including renderer, producer and the ignored counted function pointer.
The checked row uses the shared plan contract after store splitting.
One row borrows the two runs at offset zero. K refuses a malformed loan
before increasing the draw count. The adapter retains the typed
identifiers and the backing vectors for the lifetime of the frame.
The tracer uses a private local named mode, so the phase selector is
called choice to keep its u32 argument intact.

## Pixel configuration

K now owns the probe sequence, tombstones, growth requests, rehash,
publication and removal. Each live lookup charges actual comparisons.
The Rust shell lends 8 bytes of tagged key and 20 bytes of configuration
per bucket. It allocates exactly the length requested by K when the
table reaches half load. The old storage stays available until a
successful resize. The table has no release work beyond dropping both
buffers. Test traces cover 48 sequences of 14 operations. IDs with the
same low bits exercise a wrapped chain, removal, and lookup past a hole.
The oracle executes the original attach body on a Rust HashMap. The
256 bar colours check channel order and the exact little-endian upload.
The GPU still owns the clear pipeline, groups and buffers.

## Post schedules

The 512 transitions cover presence, all four hook tags, the colour-only
bit and changes in kind, name or extent. A row loan plus a logical length
replaces a sliced record window. Calling take on the record view gave
LSR0107. The adapter interns static names by byte equality for the loan,
then consumes K's retirement decision before replacing the schedule.
K also folds successive changes for an unlisted effect. The registered
slot lookup remains the shared K provider. Rust retains the active
presentation, owner identity, external schedule callback and unwind guard.
