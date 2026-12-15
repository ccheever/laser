# Game asset experiment

The first slice uses the encoding and level inputs in compressed_model_picture.rs
and adds small sides and a deterministic LCG. It checks 268 rows, including the
ASTC block size mutation. See evidence.json. The chain loop has at most 32
levels. Explicit u64 operands preserve lengths on both targets.

The initial optimized [run](oracle/baseline.txt) alternated Rust and K for
200,000 chains per sample after warmup. Median elapsed times were 2.184 ms
and 3.091 ms. Both are scalar with no heap allocation in the loop. Combined
process high water was 2,500 KiB. The boundary is in the K time. This is a
loss on one workload without a noise control or integrated measurement.
Keep Rust in production.

The host's versioned clang linker needs the rustup wasm-ld frontend on PATH
and compiler_builtins for checked wide multiplication. Both are already
installed. Cargo builds under the Exact3 root toolchain, with dependencies
under build/*/*/out.

## Records and catalogue

The wire replay uses the unmodified hostile helpers. Row and whole-image
decoding share one K loop. Separate little-endian byte planes preserve the
low 16 bits after three differences. K owns binary search and its comparison
count. K uses linear palette lookup with a fixed 256-colour limit, trading
the Rust sorted index for less storage. No speed claim. The host still
owns the original tests. The replay includes all 29 hostile cases.
An early join mixed two snapshots of game/data and a complete copy of
core chance. Certification failed for unused functions. The final join uses
the current game/data types, codec, shape, digest and text and only the
three required functions from core chance. GPU tags come from the device schema.

## Models

K admits geometry and motion in sequence and returns 15 boundaries for
14 borrowed spans. One validation suffices across owner moves. Record errors
on all triangle prefixes and indexed motion mutations agree, including
hostile key counts. The math dependency is a selection of unchanged
functions from vendor/game/math/vector.lsrk, joined with its types.
Scalar and record calls among those helpers require a join even with
native record imports. Use typed f32 locals for the rounding thresholds.

## Publication

K allocates slots by catalogue index and keeps a separate ordered list.
A refusal leaves the current record unpublished. Taking model bytes is
gated by sealing the entire group. The write callback is a request and
acknowledgement pair. The host lends storage, implements the allocation
requests, and keeps foreign buffer identities stable. The portable ABI
does not transfer Rust allocations. See lane BLOCKERS.md. Family and
record descriptors are triples sharing a byte store. This can add copies
relative to Rust. The dependency search and metric deduplication can take
quadratic time. Base snapshot 002 supplies the fact permutation.

## What the tests establish

[Evidence](evidence.json) records the Exact3 pin, compiler pin, host, joined
library digest and replay digest. The [file inventory](coverage.csv) covers
7,021 physical Rust lines. 24 files have integration evidence and three stop
at differential evidence. Six are complete, eight partial and thirteen Rust
test files replayed. Rung and status measure different things.

The 1,148 vectors include regular and seeded refusals, all 384 truncated
triangle lengths, motion count attacks, exact writer bytes, metadata, raw
matrix bits, palette and PCM outputs, bundle prefixes and sixteen variants
of the device mask. The small delivery traces use zero, one, two and eight
owners. They compare the missing handle, wanted digest, digest refusal,
retry, bound refusal, two grants, target order, rectangles, bytes, visits,
row progress, completion, readiness and lookup visibility. K-only checks
also cover remaining credit and the cancellation release list. The Rust
owner's drop is implicit. There is no Rust cancellation-event API.

All 63 groups passed optimized native, forced checks with ASan and UBSan,
Pilot and Node wasm32. The Rust wasm example and K returned identical
hostile and model hashes and three count refusals. Node displays the model
hash as a signed i64. The 29 independent mutations all yielded false in
all three native arms. Lean approved 1,061 of 2,459 library sites on each
target. The remaining 1,398 sites limit the proof. No assembly verification
or timing equivalence follows.

For complete case coverage the stock and overlay Cargo runs use the test
bodies themselves as input generators. The scripts retain normalized
case/outcome pairs under scratch and compare them by multiset. All 60
asset tests and 99 clips tests agreed. Two ignored documentation examples
and four ignored clips timing, search or wide-law tests stayed ignored.
The input corpora differ in granularity. Full Rust allocation counters,
pointer identity, large texture payloads, dependency discovery, panic
messages and callbacks are exercised in native integration. The portable
vectors cover selected operations on those inputs and compact analogues.
They do not serialize every call made by every Rust test. A passing
case transcript alone does not imply byte equality for unobserved fields.

A useful miss was the truncation seed. The original Rust test accepts
any result that differs from the original refusal. The first K reader
returned Bound instead of reproducing the Rust panic. The oracle now
captures the outcome of all 16 seeded cases separately. A K status lets
the adapter reproduce the panic without indexing outside a loan.

## Derive expansions and dependencies

There are no external Rust libraries to replace. Vendor paths record the
sources used from game/core, game/data, game/math, gpu/device and base 002.
The GPU dependency supplies capability bit positions. The data dependency
supplies hash, UTF-8 and shape traversal. Named imports on this pin cannot
move the float records, return a cross-module record or transfer an owner.
The fixed join retains one declaration of each record. No shared type was
forked. The join checks missing callees before compilation. An earlier
core snapshot carried its own SipHash definition, which was removed when
the shared data types became the single source.

The derive crate only emits Rust. The hand expansion in facts.lsrk and
lib.lsrk implements declaration hashes, the last-# split, high-bit frames,
RollKey words and declaration metadata, canonical scalar and sequence bytes,
six record shapes and field tags, name and ownership metadata, skip via
game/data, and the list id with a single supplied Facts resource. The
shape test compares every field name and the actual encoded Shape against
the derived Rust types. The K registration descriptor is the local
stand-in for the missing game/core registry. The Rust overlay still needs
the typed registry, const functions, assets! source expansion and Data
implementations. Rust's evolving Reader and tool descriptions remain in
that host path. The K codec covers the canonical encodings here.

A native equivalent would need access to type declarations, variant and
field order, explicit names, module identity, file and line, ownership
annotations, and const evaluation. It must emit ordered slots, canonical
codec and skip operations, a type id, inline and ownership checks, field
forms for tools, resource installation with a resolver, and a delivery
mode that strips authoring strings. A game should get a build error for
an invalid rectangle or a field that cannot be saved.

## Costs and limits

The [final benchmark](oracle/final-bench.txt) again has 11 measured pairs.
Median Rust time was 2.368 ms, K 3.348 ms and median paired excess 0.980 ms.
The combined process high water was 2,568 KiB. Both checksums were
191147861056 in every pair. This scalar measurement includes the binding
call and ran on a shared host. It says little about whole-game delivery.
The linear palette lookup, repeated catalogue validation on construction,
temporary flattened writer inputs, bundle copies and the extra FFI calls
for a padded Fact row are possible regressions. Fact probes preserve
binary search and require no temporary table. Empty slots and staging
are sized by K and backed by Rust. The owner keeps its original Vec to
satisfy the zero-copy identity tests. No count here treats the Rust
scaffolding, vendored dependencies or generated bindings as ported lines.

The portable ABI has u32 slice lengths. The tests cover the crate's normal
limits and selected overflows. A host allocation above that ABI range,
foreign allocation failure and reentrant callbacks during cancellation
are outside the demonstrated evidence. Keep the shipping implementation.
