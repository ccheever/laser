# Game asset experiment

The first slice uses the encoding and level inputs in compressed_model_picture.rs
and adds small sides and a deterministic LCG. It checks 268 rows, including the
ASTC block size mutation. See evidence.json. The chain loop has at most 32
levels. Explicit u64 operands preserve lengths on both targets.

See [the audit response](AUDIT-RESPONSE.md) for the independent review,
new Rust packets and the distinction between runtime and constant use.

The initial optimized [run](oracle/baseline.txt) alternated Rust and K for
200,000 chains per sample after warmup. Median elapsed times were 2.184 ms
and 3.091 ms. Both are scalar with no heap allocation in the loop. Combined
process high water was 2,500 KiB. The boundary is in the K time. This is a
loss on one workload without a noise control or integrated measurement.
Keep Rust in production.

The host's versioned clang linker needs the rustup wasm-ld frontend on PATH
and compiler_builtins for checked wide multiplication. Both are already
installed. Cargo builds under the Exact3 root toolchain, with dependencies
located from Cargo compiler-artifact messages.

## Records and catalogue

The wire replay uses the unmodified hostile helpers. Row and whole-image
decoding share one K loop. Separate little-endian byte planes preserve the
low 16 bits after three differences. K owns binary search and its comparison
count. K uses linear palette lookup with a fixed 256-colour limit, trading
the Rust sorted index for less storage. No speed claim. The host still
owns the original tests. The replay includes all 29 hostile cases.
An early join mixed two snapshots of game/data and a complete copy of
core chance. Certification failed for unused functions. The final join uses
the vendored game/data types, codec, shape, digest and text and only the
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
requests, and keeps foreign buffer identities stable. Animation owners keep a slot and byte count, reject repeated opens and
lend 14 validated ranges. Rigid models copy additional aliases before
taking the original. Animated records and pictures copy every matching slot.
The portable ABI passes slot numbers across the allocation boundary. Family and
record descriptors are triples sharing a byte store. This can add copies
relative to Rust. The dependency search and metric deduplication can take
quadratic time. Base snapshot 006 supplies the fact permutation.

## Silent results and verification

The first review found a 36 KiB motion-count temporary in the example.
Immutable case inputs replaced that local. The test calls the example
again after the count check to catch overwritten data. I bound float
operands to typed locals and added matrix threshold cases. The join
rejects oversized fixed arrays, nonliteral byte needles, unknown calls,
duplicate names, unbound float operands and signed 64-bit slices in this
source style. No signed slice or dynamic needle was needed. This scan
checks source patterns and cannot replace a compiler diagnostic.

The first full wasm replay failed with `error: wasm32 Lean certify gate
failed (1801/3917 sites Lean-certified)`. The detailed verifier named
the transfer and fact replays. Separating the alias loop, two transfer
rounds and row reader kept the same inputs and added a cancellation
assertion. The rebuilt suite passed with 1,858 of 3,923 sites approved.
The library counts below exclude replay code.

## What the tests establish

[Evidence](evidence.json) records the Exact3 pin, compiler pin, host, joined
library digest and replay digest. The [file inventory](coverage.csv) covers
6,994 lines measured with wc -l. All 27 files have integration evidence. The 13 source files and the
example have K counterparts. The 13 test and fixture files stay Rust.

The 2,212 packets include regular and seeded refusals, all 384 truncated
triangle lengths, motion count attacks, exact writer bytes, metadata, raw
matrix bits, palette and PCM outputs, bundle prefixes and sixteen variants
of the device mask. The small delivery traces use zero, one, two and eight
owners. They compare the missing handle, wanted digest, digest refusal,
retry, bound refusal, two grants, target order, rectangles, bytes, visits,
row progress, completion, readiness and lookup visibility. K-only checks
also cover remaining credit and the cancellation release list. The Rust
owner's drop is implicit. There is no Rust cancellation-event API.

All 164 groups passed optimized native, forced checks with ASan and UBSan,
Pilot and Node wasm32. The Rust wasm example and K returned identical
hostile and model hashes and three count refusals. Node displays the model
hash as a signed i64. The 51 independent mutations all yielded false in
all three native arms. Lean approved 1,228 of 2,826 library sites on each
target. The remaining 1,598 sites limit the proof. No assembly verification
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

The corpus includes 7,266 wire corruptions grouped into 117 packets
with competing errors. These comprise 1,012 pictures, 71 sounds,
1,443 catalogues, 1,947 models and 2,793 animated models. There are
also 280 length and stride decisions. The
length tests pass counts without allocating a multi-gigabyte buffer.
Counts that fail the u32 capacity check stop before conversion. The
adapter recreates the Rust panic at interfaces that panic. The suite
uses an explicit 1 MiB wasm stack. Three test functions need larger
arrays than the 4 KiB production limit. Their aggregate array budgets
are checked separately, including the 43,808 bytes for the complete
compressed mip round trip.

The [kmutate results](oracle/mutation-results.tsv) use seed 1 and a
limit of 40 per file. The check regenerates this table and checks the
[reason table](mutation-survivors.tsv) for both missing and stale
entries. A source edit can change the sample. The literal inputs and
type declarations have no eligible edits. The totals and digest in
evidence.json come from the current sample.

Each run joins the copied implementation and selects packets by file
before compiling a single entry point. The selection is fixed before
any fault runs. Some private-state checks supplement the packets.
For example, a three-generation hierarchy distinguishes the nearest
joint from the root. Truncated motion checks inspect the last span
published, and a failed dependency admission checks the release list.
The example-specific campaign extends a real name pool to put a count
exactly at the end of the buffer and one byte past the end. The sweep
omits large motion payloads above 4 KiB in its motion group. The full
check includes them. A fault that traps counts as refused by kmutate.
The 51 hand-written cases separately require a normal false result.

Changing the array target to a producer target at first passed the
selected test. That case already sent a producer write. The replacement
selection covers the array path with zero registered keepers. The test
also verifies termination of the callback sequence.

A useful miss was the truncation seed. The original Rust test accepts
any result that differs from the original refusal. The first K reader
returned Bound instead of reproducing the Rust panic. The oracle now
captures the outcome of all 16 seeded cases separately. A K status lets
the adapter reproduce the panic without indexing outside a loan.

## Derive expansions and dependencies

There are no external Rust libraries to replace. Vendor paths record the
sources used from game/core, game/data, game/math, gpu/device and base 006.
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
the derived Rust types. The adapter constructs the closed table of typed
callbacks from K field tags. An extra client compares 271 output lines
from the two libraries, including short reads, reordered or missing fields,
shapes, compile-time uses, refusal arguments and supplied ids. The 129
cursor vectors compare positions and refusals separately in portable K.
The adapter uses core's existing Cursor for reading an evolved save, just
as it uses core's registration object to accept the ordered K requests.

The core registry helper comes from `game/core/schema/registry.lsrk`.
It consumes four-word rows. This replaced the missing-registry stand-in.
The unchanged data codec and text snapshots correspond to `5d29ef6f` and
`2c09ebf9` respectively. The base text and ordering files are from 006.
No dependency types file was forked. Local helpers such as `ga_order`
and `ga_insert` implement the digest ordering that used a Rust tree.
A bounded scan implements palette lookup. No external package is required
by the K library.

Rust constant evaluation cannot call the generated ABI. The native scratch
adapter enables the pinned compiler's internal `const_eval_select` only
for `exact_game_asset`. This keeps compile-time calls valid and forwards
runtime invocations to K. The `assets!` bridge takes its syntax parser
from game/derive and calls K to produce the declared handles and text
ranges, including file and line. Rust resolves names and attaches the
static types. Alias names unknown to the macro use the type's Rust const
constructor. The adapter targets the pinned native tests. It would need
a stable constant-evaluation interface to serve as a production binding.

A native equivalent would need access to type declarations, variant and
field order, explicit names, module identity, file and line, ownership
annotations, and const evaluation. It must emit ordered slots, canonical
codec and skip operations, a type id, inline and ownership checks, field
forms for tools, resource installation with a resolver, and a delivery
mode that strips authoring strings. A game should get a build error for
an invalid rectangle or a field that cannot be saved.

## Costs and limits

The [final benchmark](oracle/final-bench.txt) again has 11 measured pairs.
Median Rust time was 7.220 ms, K 7.080 ms and median paired excess 0.045 ms.
The combined process high water was 2,500 KiB. Both checksums were
191147861056 in every pair. This scalar measurement includes the binding
call and ran on a shared host. It says little about whole-game delivery.
The linear palette lookup, repeated catalogue validation on construction,
temporary flattened writer inputs, bundle copies and the extra FFI calls
for a padded Fact row are possible regressions. Fact probes preserve
binary search and require no temporary table. Empty slots and staging
are sized by K and backed by Rust. The owner keeps its original Vec to
satisfy the zero-copy identity tests. No count here treats the Rust
scaffolding, vendored dependencies or generated bindings as ported lines.

The paired median and difference of marginal medians can have different
signs. This run does not establish a speedup. Before timing, 48 optimized
size probes compared values and the first failing operation. The workspace
uses checked release arithmetic, so the Rust facade asks K for overflow
status even with debug assertions disabled. Standalone wrapping results
are only for unchecked profiles.

The portable ABI has u32 slice lengths. The tests cover the crate's normal
limits and selected overflows. A host allocation above that ABI range,
foreign allocation failure and reentrant callbacks during cancellation
are outside the demonstrated evidence. Keep the shipping implementation.

## Round 3: generated inputs and exhaustive faults

A differential fuzzer (`oracle/fuzz.rs`) now links the stock crates and
the overlay into one process. It runs a million generated cases for each
public entry inside `check.sh`. It found five things the fixed vectors had
missed. Each is now fixed, with a vector or probe that reproduces it.
- **Facts probe order.** Rust's `binary_search_by` halves from a base,
  while K used a midpoint search. On unsorted decoded tables they returned
  different rows.
- **Staging after a bound.** Rust resizes staging on every bound, even
  after `seed(WrittenWhole)`, and then panics in the next step. K kept
  staging whole.
- **Whole-picture slicing.** Rust's `pixels_into` copies the body only
  when the lengths are equal, panics on a palette picture zero pixels
  wide, and succeeds on a zero-height picture. K treated the whole picture
  as a run of rows.
- **FrameUnchecked.** In Rust only a shelf's `find` honours it. K applied
  it to every seeded catalogue lookup and passed the shelf's seed to the
  catalogue.
- **RectsUnchecked panic text.** The adapter's text differed from Rust's
  slice panic.

Two of the fuzzer's own artifacts needed care:
- Rust code that inlines into the harness takes the harness's overflow
  setting. The harness is therefore built with overflow checks, as both
  crates are.
- The stock `named` scans every frame of a caller-built grid. It is only
  asked on entries with at most 2^16 frames.

The exhaustive kmutate run of `record.lsrk` showed that the wire replay
never compared the public fields of a record it read. That gap is closed
by the `fields` and `soundwrite` groups. Two more remaining costs are
known:
- A sampled campaign is a sample.
- Guards reachable only by a direct K caller, such as the owner's
  start>end pair and a keep error into a short loan, are checked by K-level
  witnesses, not Rust vectors.

## Round 4: per-entry R9 and the last record survivors

A hit counter shows only that an adapter entry enters its K symbol. It
does not show that the entry's answer is K's. The instrumented library now
lets one exported K function at a time change all it answers, and
`oracle/poison.py` runs each of the 161 dispatch calls with its own symbol
changed. 160 results change. The owner's `drop` cannot change, because its
K answer only moves when the bytes are freed. Two seeded bypasses enter K
and answer from Rust. The dispatch check accepts both, and the poison
sweep refuses both. Four dispatch calls had to return more than unit or
`is_ok()` before the sweep could see their effect, which shows how easily
a harness hides what it calls.

The 51 exhaustive `record.lsrk` survivors pointed at six reachable gaps,
now vectors:
- a catalogue entry placed away from the origin;
- data visits of pictures without a palette;
- seeded short sounds;
- a palette header ending at its count;
- a zero-row picture whose row is past u32;
- seven rectangles.
Of the 41 that remain, 21 are equivalent and 13 sit behind an adapter
that never passes the distinguishing value. Seven are untested: six need
4 GiB inputs, and one needs a seeded read followed by a public-field
change (`oracle/exhaustive-survivors.tsv`).
