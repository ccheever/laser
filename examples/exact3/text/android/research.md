# Android text port study

## Evidence and boundary

[Observed](evidence.json) on macOS arm64. The mobile-facing interface
is `Shaper` plus the public font catalogue, offset maps and wire decoder.
K owns the algorithms and storage for these APIs. Rust supplies the stock
test bridges, the caller's argument lifetimes, the public Rust values
and their conversions. The Android-only JNI file remains untouched under
the platform rule. Neither ART, the NDK nor Tier2Shaper.kt ran here.
No independent audit or shipping replacement is claimed.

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
64-byte and 4,096-byte limits. Eleven sessions contain 1,072 events.
The K replay compares every recorded word. The native comparison compiles
the observer a second time against the adapter and compares its entire
output with the stock run. The separate integrated run uses unchanged
test sources and the Tier-2 feature with both cfgs. It passed all 5 crate
tests and 104 dependent tests. Upstream ignores 11 SDK, JVM or device tests.

A separate seeded native comparison covered one million maps and one
million composed or corrupted buffers, including arbitrary float payloads.
The reference and K agreed on 410,246 successes and 589,754 refusals,
including order, face bytes, glyph values and advance bits. The large
face-count boundary is in the fixed suite. The generator uses small
inputs. It does not measure exhaustion of a host address space.

## State, failure and allocation

K uses a retained owner with arenas for names, stack stems, language
tags, metrics, offsets, runs, window slots and replies. The native owner
has generated teardown. The catalogue and shaper have separate lifetimes.
The public fonts field can move between shapers. A private catalogue
transfer keeps cached runs with the shaper and metrics with the fonts.
The exchange case is checked against both native APIs. This costs two
catalogue copies on a host miss and one on a hit. The API also requires
Rust projections for `faces()`, `face_key()` and `lang_tag()`.

A direct byte-indexed table implements stable grouping. After equal
offsets the last face owns the following interval. The first face still
owns any prefix before the first offset. This uses more memory per byte
for sparse runs. Fallthrough after a consumed window must keep the FIFO
slot until eviction. K clears the live bit, retaining backing storage.
The cache arenas use linear search. Full-cache lookups and repeated
catalogue copies are candidates for a later performance study.

Raw input uses UTF-8 with u32 indices. The native binding rejects loans
longer than i32::MAX, and arena and slice extents are fixed width. Public
Rust usize indices beyond u32 are projected to the out-of-range sentinel.
The tests cover invalid indices, short loans, malformed data, forced
arena refusals and out-of-order completions. The step protocol is private
to a synchronous driver. It assumes a matching request and typed bridge
completion. A malformed external command packet or continuing after an
allocation failure is outside that interface. Driver assertions surface
internal failures. Recovery from a panicking host callback was not tested.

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

[Raw sweeps](oracle/mutations/) used kmutate with seed 1, at most 40
seeds per implementation file. Use `kmutate FILE.lsrk --root . --run
'./check.sh codec'` for clusters and codec, and `--run './check.sh wasm'`
for the other files. Each sweep checked an unchanged copy first. The first
codec pass left 14 survivors including the output loan and allocation
branches. After adding bounded-arena probes and an incomplete second face,
the codec rerun left two equivalent length changes.

The recorded seven samples contain 257 faults, with 217 refused during
sampling. The check rebuilds the 36 non-equivalent survivors with stronger
witnesses. Where the report omits a column, all matching operator
positions are exercised. The other four changes have [equivalence
arguments](mutation-survivors.tsv). A separate set exercises specific
rules such as one-shot reuse, cache eviction, custom weights, surrogate
width and word-cache reset. Six native adapter bypasses must also fail.
The sweep is sampled. It is not an exhaustive fault proof.

An early mutation runner failed with `AssertionError: surrogate`. Its
generated source lacked a newline after a comment, giving `K line 329:
declare fields and private records before methods`. The runner requires
test failures and refused to count a compilation error. The corrected
join rejects the surrogate mutation through the replay.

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
