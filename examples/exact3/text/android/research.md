# Android text port study

## Evidence and boundary

[Observed](evidence.json) on macOS arm64. The mobile-facing interface
is `Shaper` plus the public font catalogue, offset maps and wire decoder.
K owns the algorithms and storage for these APIs. Rust supplies the stock
test bridges, the caller's argument lifetimes, the public Rust values
and their conversions. K owns the JNI protocol and session state.
The host executes the selected foreign call. Neither ART, the NDK
nor Tier2Shaper.kt ran here.
The independent review confirmed the rung 3 results. See [the response](AUDIT-RESPONSE.md) for follow-up tests and changes.

The first differential was the monotone cluster column. The 24 cases
cover both scan directions, empty and singleton columns, equal indices,
out-of-order indices and seeded values. That slice alone could miss a
broken surrogate map. The next slice took the original tests' wire inputs
and generated every truncation of a small mixed-bit run. The decoder
checks the face count before allocating its offset index, validates
each name, preserves IEEE words, and permits trailing data. A zero return
means failure, including a bad glyph index late in the run. The borrowed
output is untouched on failure or insufficient capacity. For a successful
empty run one word still carries the advance.

The [observer](oracle/trace.rs) wraps the unmodified Rust crate and
records the test bridges' requests, replies and returned runs. A temporary
copy of the test source calls that observer. The harness records a new
session at each owner boundary, so two interleaved shapers do not share
cache state. [Additional inputs](oracle/extra.rs) include custom and
generic fonts, replacement, clamping, an offset tie after a leading gap,
cache keys, invalid ranges and size bits, empty replies, and the inclusive
64-byte and 4,096-byte limits. Twelve sessions contain 1,084 events. The final session changes glyph IDs on each host call so cache reuse order is observable. It also registers an empty family stem followed by Display.
The K replay compares every recorded word. The native comparison compiles
the observer a second time against the adapter and compares its entire
output with the stock run. The separate integrated run uses unchanged
test sources and the Tier-2 feature with both cfgs. It passed all 5 crate
tests and 104 dependent tests. Upstream ignores 11 SDK, JVM or device tests.

A separate seeded native comparison covered one million maps and one
million composed or corrupted buffers, including arbitrary float payloads.
The reference and K agreed on 410,246 successes and 589,754 refusals,
including order, face bytes, glyph values and advance bits. The large
face-count boundary is in the fixed suite. The native suite also tests 512 buffers with a 65,535-byte
name, every final byte value and both complete and truncated glyph records.
These probes do not measure exhaustion of a host address space.

## Android JNI follow-up

The earlier port left the whole platform file in Rust. Separating the
JNI table calls from the behavior around them moved all 370 source lines
into scope. The [owner](jni/bridge.lsrk) holds each opaque handle as a
u64. The only changing fields live in this one owner. There is no second
declaration of its state in the driver and no shared row type needed
across K files. A named K operation cannot stand in for an arbitrary
foreign function pointer. The driver executes the exact slot selected
by the owner and supplies its result to the next turn.

An [instrumented host](oracle/jni.rs) runs the unmodified stock module
via a path import. VM and environment pointers become symbolic tokens
only after checking the actual receiver. Other handles retain high bits.
The observer reads the active member of each Java argument, checks the
null pointer for an empty NewString and records UTF-16 units, lookup
strings, exception checks, array sizes, releases and result payloads.
[Seventy traces](oracle/jni.jsonl) cover null arguments and results,
failure of each lookup, nonzero ExceptionCheck, unavailable environments,
signed lengths, short metric arrays and drop. The replay drives K on all
three builds. A separate Cargo client compares the integrated driver with
the same stock vectors. The unchanged crate and dependent tests exercise
the portable boundary and their own host doubles.

The generated comparison runs a million sessions, each constructing a
bridge, requesting version, shape, metrics and word boundaries, and
dropping it. Seed 0x9cd43210 generates valid Unicode including surrogate
pairs, embedded NULs, large indices, raw floats, negative and duplicate
word offsets, and valid and corrupted runs. The oracle compares arithmetic NaNs by class and all
other arithmetic results by bits. Both zero signs, infinities, subnormals
and quiet and signaling NaNs occur in the inputs. Copied data retains the
exact NaN payload and sign. K retains raw Java words, flips the sign bit for the
ideographic baseline and quiets NaNs with their original payload for the
fallback multiplication on this host. The stock version string is built
at construction and cloned. K instead retains the level and formats it
when queried. This changes allocation timing.

The traces preserve even unusual short circuits. A null class or method
can bypass the exception check. NewString always checks. A nonnull array
with an exception is released after the string references. When a global
cannot be released because GetEnv fails, the original does no further
work. K follows the same sequence. These results establish the behavior
with a simulated VM. They give no Android ABI, device lifetime or Kotlin
shaping guarantee. The trusted driver is synchronous. A caller cannot
resume a request on another thread or submit an arbitrary slot.

## State, failure and allocation

K uses a retained owner with arenas for names, stack stems, language
tags, metrics, offsets, runs, window slots and replies. The native owner
has generated teardown. The catalogue and shaper have separate lifetimes.
The public fonts field can move between shapers. A shared handle
normally addresses one K owner. Rebinding after a swap transfers run
state from the original owner and catalogue and metrics from the new
fonts. This exchange is checked against both native APIs. Ordinary
calls have no catalogue transfer. Open addressing and a direct offset
index replace name scans. The hash chooses the starting slot and the
stored UTF-8 bytes decide equality. The index doubles when half full. The API also requires
Rust projections for `faces()`, `face_key()` and `lang_tag()`.

A direct byte-indexed table implements stable grouping. After equal
offsets the last face owns the following interval. The first face still
owns any prefix before the first offset. This uses more memory per byte
for sparse runs. Fallthrough after a consumed window must keep the FIFO
slot until eviction. K clears the live bit, retaining backing storage.
The bounded run caches and the metrics arena still use linear search.
The growth probe isolates the catalogue by using nonisolated requests
with one new host face per call.

The native owner rejects individual loans above i32::MAX elements.
[The adapter](oracle/adapter/parts.rs) lends long strings in pieces.
The host retains byte projections, scalar-aligned loan boundaries and
public buffers. K controls offsets, identity, exact comparisons, style
and range decisions. The normal page size exceeds the largest reusable
fallback window. [The small-page client](oracle/pages.rs) forces cuts at
64 bytes, including supplementary characters, a combining mark at a
page seam, duplicate names and literal NUL prefixes. It compares maps,
host requests, resolved names, segmentation, shapes and fallback ranges.
[The K probes](oracle/pages.lsrk) use logical positions across 2^32.
No multi-gigabyte string was allocated. An enormous glyph column, raw
packed wire buffer or catalogue snapshot remains subject to its own ABI
and arena extents. JNI jsize narrowing follows the reference.

## Public entry and unwind audit

[The client](oracle/entries.rs) runs the same transactions against stock
and the linked port. [The driver](oracle/entries.py) discovers the public
functions and trait methods in both adapters and requires a one-to-one
match with the observed calls. It counts successful returns from the
generated bindings in a scratch build, with setup and subsequent calls
outside the interval. It also repeats the stock transaction for each
selected entry after running K. The transcript must still be identical,
and the missing binding for that producer must cause exit 42. This covers
all 30 entries, including the previously unchecked default constructor
and the extent of the borrowed face slice. It complements the 17 direct
skip controls. The boundary challenge links the same client to an
altered K owner, then repeats it with a seeded independent Rust answer.
Both calls return in each run. Only the actual adapter publishes the
altered answer. A separate manifest pins all adapter sources.

A real failure mode was a callback that unwound while a session awaited
a reply. K now cancels the pending operation. The adapter refreshes the
public catalogue and resumes the same panic. The unwind-enabled probe
compares all four paths with the unmodified crate, including the panic
payload, resolved faces, a capability query and retry. An early probe
failed with `K refused request 7` because the adapter tried to refresh
the catalogue while a metrics response was still pending. Completing
or cancelling the request first resolved that failure. The release
comparison keeps the reference workspace's abort setting.

## Dependencies and authoring

The fixed join in [source.py](oracle/source.py) uses unchanged layout
shared records, paragraph helpers and shaper operations, Unicode trie and
grapheme data from text/tables and UTF-8 from base snapshot 007. No
stand-ins were needed. The joined library makes dependency exports private
without editing vendor files. The native owner needs executable bodies
in its compilation unit and the layout types include nested and boolean
fields. The narrow shared-record import cannot remove this join.

The directory and layout graph examples informed the arena ownership
pattern. No example code was copied. The most costly syntax surprises
were a grouped edit mode applying only to the first parameter, mandatory
labels on single-argument owner calls and ownership checking of a bounded
arena declared inside a loop. A helper per iteration made refusal testable.
The raw K and compiler diagnostics are in the lane BLOCKERS.md.

## Mutation results and misses

[Raw sweeps](oracle/mutations/) use seed 1, at most 40 faults per
file and at most two jobs. The session group uses Wasm first and
`recover` for accepted changes. The font and page group uses `pages`
first and `page-replay` for survivors. The unchanged codec, cluster
and JNI samples retain their original compiler and input receipts.
The [manifest](oracle/mutations/pins.json) records source, vector,
vendor, test and sample digests. The updated receipts also include
the joined program and the replay driver files. The check rebuilds
non-equivalent survivors with the additional witnesses, including a
forced failure while restoring a run cache. Multiple identical operators
on the same line are tested at each possible position. The remaining
[equivalences](mutation-survivors.tsv) are documented individually.
Of 337 sampled changes, 329 failed during sampling. Three more fail
with the added tests, leaving five equivalent changes. Two survivors
flipped the saved flag for regional indicator parity or an Indic linker.
[The seam tests](oracle/seams.lsrk) split a flag emoji and an Indic
conjunct into successive loans and check the final cluster offset.
The JNI checks include 11 semantic changes and 11 adapter bypasses.
Mutated JNI requests run only against the host table replay.

An early mutation runner failed with `AssertionError: surrogate`. Its
generated source lacked a newline after a comment, giving `K line 329:
declare fields and private records before methods`. The runner requires
test failures and refused to count a compilation error. The corrected
join rejects the surrogate mutation through the replay.

The first full run with the new adapter stopped at
`android/hybrid/tests/tier2_text.rs:554` with
`assertion failed: text_jni.contains("FN_CALL_OBJECT_METHOD_A")`.
The dependent reads the source of the bridge to check its use of the
instance method ABI. The adapter had matched the literal slot 36.
The foreign-call switch now uses the named jni.h constants for all 14
slots. The unchanged tier2_text binary passed all five tests on rerun.
The simulated host independently checks the selected receiver, slot,
method handle and argument representation.

## Catalogue growth after the audit

[The probe](oracle/scale.rs) uses an inner target in a three-byte
context. Each host reply supplies one new name. It compares every
resolved ID and cluster, checks previous IDs across table growth and
compares the full catalogue after timing. [Nine runs](oracle/scale.txt)
record calls, Rust and K nanoseconds, face count and requested allocation
bytes for Rust and the adapter. The table shows medians on this machine.

| Calls | Rust ms | K via adapter ms | Rust bytes | Adapter bytes |
|---:|---:|---:|---:|---:|
| 1,000 | 0.44 | 0.98 | 304,234 | 436,866 |
| 2,000 | 0.80 | 1.39 | 610,946 | 880,414 |
| 4,000 | 0.68 | 1.86 | 1,224,362 | 1,767,498 |
| 8,000 | 1.27 | 5.55 | 2,451,186 | 3,541,654 |

The adapter requested 8.11 times as many bytes for eight times as
many calls. The check bounds this ratio and compares answers. Host
timings vary with load and the allocation counter excludes the K
runtime's native allocations. The measurements come from a different
host and harness than the independent review.

## Baseline

[Raw samples](oracle/bench.txt) came from `./check.sh bench`. Each of nine
pairs resets 256 identical glyphs and alternates direction over 10,000
calls, then checks every cluster through the same rolling checksum.
Order alternates across pairs and a second Rust pass measures noise.
Both Rust paths use optimized rustc with release LTO off. K uses a
release Lean build. Median times per batch were 11.68 ms for stock
Rust, 20.81 ms through the K adapter and 3.70 ms for the Rust repeat.
The median paired difference was +6.21 ms. Samples ranged from 3.27 to
30.64 ms for Rust and 5.17 to 35.37 ms for K through the adapter.
The shared-machine noise is large. These observations establish no
performance parity or speedup.

The counting Rust allocator measured zero allocations in the original
loop and 10,000 allocations requesting 10,240,000 bytes per K batch.
The adapter copies each cluster column to a 1,024-byte buffer. The K
loop itself uses scalar locals and a borrowed slice. This count excludes
the input setup and native C allocations. It is not peak memory or an
end-to-end shaping benchmark. Shipping Rust stays in place.


## JNI baseline

The [JNI samples](oracle/jni_bench.txt) time nine alternating pairs of
1,000 complete sessions and a Rust repeat. Both implementations use the
same generated cases, table observer and comparison against saved traces.
Median elapsed times were 3.49 ms for Rust, 4.06 ms through K and 3.47 ms
for the repeat. The median paired increase was 0.57 ms. The first K sample
was 10.53 ms. Each Rust batch made 176,709 counted allocations requesting
14,453,333 bytes. Each K batch made 174,496 requesting 15,759,049 bytes.
These totals include trace storage and exclude the generated native
owner's C allocations. The driver currently narrows a u32 output buffer
to JNI jchar storage and copies the reply into Rust public values. The
comparison cannot isolate their costs from owner calls or host logging.
The extra time and requested bytes argue for retaining shipping Rust.

An initial manual invocation outside check.sh inherited release LTO.
The Apple linker rejected Rust LLVM 23 bitcode with `Not an int attribute`.
Reusing the gate's existing `CARGO_PROFILE_RELEASE_LTO=false` setting
resolved that build. The reference source and toolchain stayed unchanged.

## Sharing AndroidShaper with android/hybrid

The hybrid Tier-2 adapter already calls the K owners. A K client
previously had to rebuild the private command prefixes and convert
the JNI result through a host glyph view. [The shared module](EXPORTS.md)
now copies key bytes directly from the decoded run and keeps f32
payloads as words. It reports the space required for both outputs
before writing either one. An undersized caller can grow its buffers
without issuing a second Java call. One session still owns all IDs,
cache entries and the outstanding request.

A first client test passed a shortened packed run to the decoder.
The saved vector omits trailing zeros. Supplying 87 bytes for the
90-byte run caused the JNI fallback to publish an empty run. Restoring
the declared length reproduced glyphs 72 and 128640 and the byte-3
fallback boundary for the rocket. The client also checks a metrics
cache hit, normalization of out-of-order word boundaries, provider
version and global reference release.

The [shared check](shared/evidence.json) passed seven tests on each
of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 67
sites and left 46 residual. All 40 sampled mutations failed the
Wasm import tests. These results cover the ordinary single-buffer
handoff using symbolic JNI results. The existing paged driver handles
large strings and catalogue tokens. The live VM and TextMeasurer
remain platform dependencies. No dependent coverage is credited here.
