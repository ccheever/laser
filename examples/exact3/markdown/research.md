# Markdown port observations

## Initial slice before the revised instructions

The original video workload used 256 passes over 4,096 validated
strings with Unicode prefixes and nine suffixes. Both programs first check
all results. K includes UTF-8 validation and a generated binding, Rust has
a typed str. This is a boundary baseline on a shared machine. It cannot
establish shipping parity.

Video samples in execution order (milliseconds, maximum RSS bytes)

    Rust 33.053417 2768896   K 52.248042 2801664
    K    30.881417 2752512   Rust 21.346208 2752512
    Rust 22.902167 2703360   K 30.849750 2801664

K was slower. Both saw 466176 hits. Neither predicate allocates.
The first slice passed all three arms and 4,096 differential inputs.
Changing webm to webo failed all three arms. Lean approved 25/31 sites,
leaving six runtime checks including test code. The scalar decoder is
copied locally from examples/grapheme/kernel.lsrk.in.

The workspace command failed before compilation with
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The dependency is outside markdown. The isolated manifest links the pinned
sources, tests and document corpus, with the pinned workspace version and
edition. Release Cargo passed 20 units, 68 integration tests and one
doctest, with one ignored wall-clock test subsequently included in capture and integration.

The block and segment checkpoint matches 1,431 recorded calls (12 embeds,
1,418 ordinary and one split-fence call). The compiler rejected computed
for-loop cutpoints in initialization and figure iteration. Binding bounds
once made both pass. Lean then approved 452/945 sites. The indexed word
region trades memory for stable scalar references across helpers.

Inline reading matched 9,653 calls excluding atom configurations. Scope and
refusal/retry tests passed all three arms. The checked-in Unicode boundary
table stores transitions in char::is_alphanumeric for non-ASCII scalars.
The scanner stores partial code runs and pairs before resolving emphasis.
Lean approved 797/2045 sites including all reader outputs.

Toolbar samples matched 525 recorded calls. Before implementing newline,
the 28 seeded wire calls for that command failed with empty replacement
lists. After the split and renumber logic landed all 6,474 edit results
matched, including direct apply and the wire error strings. The byte
draft is sorted before mapping the final caret through the new text.

The initial literal fallback returned its write cursor as status. This
failed 447 reply vectors (first case expected 0:0:0: and got status 1493).
Returning the publication status fixed all of them. All 19,229 calls then
matched optimized native, forced-check ASan/UBSan and Wasm32. The full
Pilot run is limited by fixed storage and fuel (lane BLOCKERS.md). This
checkpoint does not claim rung 2.

## Current experiment

The new [gate](check.sh) records the pins, host, commands and counts in
[evidence.json](evidence.json). It follows the updated [port rules](../PORTING.md).
All counters below are observations of this lane on the shared host.
No part of this experiment replaces shipping Rust.

The single permitted Cargo fetch populated scratch/cargo for the full
pinned workspace after the offline failure above. The isolated reference
uses stock markdown/src and markdown/tests with links to the same corpus.
The observer builds a second test binary. Only that binary redirects calls
through logging functions, preserving the assertions and linking the stock
rlib. Its worker threads have no test names, so their requests use the tag
documents. The original private style test uses the K selection rows in
the overlay. The doctest runs through Cargo there as well.

The capture binary ran 92 tests, with 88 public test bodies and four
additional boundary and random generators. Seeds 1045 and 777 generate
512 and 8,192 strings respectively, each checked in eight operations.
The larger seed initially reported

    matched 65532 ... failed 4 Counter({1: 1, 2: 1, 3: 1, 7: 1})

One quote continuation added emphasis in both styles, removed an underscore
from plain text and changed piece weights. The first differing span included
[60,62,2,""]. The preceding character of a continuation is a logical newline
even when a quote marker immediately precedes its first byte. The scanner
and URL checks now use the content column at that boundary.

The initial mutation run reported

    widget replayed 84838 vectors on Wasm32
    refused 34/35 mutations

The corpus did not distinguish one of the widget aliases. The observer now
includes that fence between identical text runs. It records offsets and
lengths for nonempty segment borrows and distinguishes owned from borrowed
image targets. Comparing text alone would miss an adapter that borrowed
the first duplicate every time. Wire command names also use byte lengths,
so embedded NULs reach command validation.

The final native library and K replay driver were checked with Lean.
1,660 of 4,184 CheckIr sites were approved and 2,524 retained dynamic checks.
There are no entry postconditions. Lean checks eligible safety obligations,
while behavioral evidence comes from the oracle. Optimized native, the
forced-check ASan/UBSan executable and freestanding Wasm32 each matched
84,849 operations. The stream contains input bytes, configuration,
selection, ordered outputs, literal errors and bit patterns for floating
fields. Counts can change when an upstream stress test retries. Mutation
indices are local to the captured stream because thread order varies.

## Ownership and compiler limits

The crate has no host work or workspace dependencies. K handles line
grouping, emphasis and link pairing, UTF-16 offsets, JSON strings, atom
configuration, the face index, rendering, selection and editing. The
adapter copies declarations and test bodies into a scratch workspace and
marshals the concrete Rust types. It does not call the pinned parser.
Rust still allocates returned Rust vectors, strings and maps. One K call
validates the input and partitions a caller-owned region, with a directory,
per-byte columns, row tables and an append cursor. Region reuse releases
all temporary values. No in-flight work survives a failed call.

Local helpers include UTF-8 validation and scalar decoding in offsets,
Unicode whitespace and byte search in base, alphanumeric boundaries in
unicode, decimal output in base, JSON escaping in wire and string decoding
in json. Regenerating the Unicode table with oracle/unicode.rs matched
byte for byte. There was no numbered base snapshot in the merged tree.
The updated compiler pin dc92ac9bdf9c69cb80b57c2959c232341494323a permits
native declaration-only integer records. The only record here is MdScalar,
private to offsets. No duplicate declaration or record-driven join could
be removed. The portable build joins helpers and shared constants in a
fixed order for test, native and Wasm.

Flat storage simplifies lending, but even ASCII inputs allocate a full
UTF-16 column. The maximum replay region was 53,646,336 u32 words, about
205 MiB, before the vector buffer or Rust materialization. Large faces
use a sorted linked index with linear search. The adapter re-encodes
materialized Atoms for each call. These are costs to revisit for adoption.
The adapter expects well-formed public values such as sorted disjoint
replacements and valid atom declarations. Arbitrary inconsistent structs,
all pathological sizes and a memory exhaustion trap are outside the evidence.

## Single baseline after the rule change

One invocation of check.sh bench, video-suffix, 4,096 strings times 256.
Both optimized programs checked 4,096 results and counted 466,176 hits.
Loop times exclude setup. Process peak RSS includes it.

| Arm | ms | peak RSS bytes |
|---|---:|---:|
| Rust | 24.973125 | 2,834,432 |
| K | 34.815750 | 2,785,280 |

K took longer on this run. Both programs include the two implementations
for the equality check. The sample overlapped gate work on a shared host.
It says little about full reader or editor cost. No timing gate was used.
