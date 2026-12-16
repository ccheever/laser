# Scene audit response

This response covers three independent reviews. The section labels
pair the later report with the earlier one. The gate is `./check.sh`.
Use `./check.sh build` for the native and WebAssembly production artifacts
without the Rust source tree. No shipping Rust file or test expectation
was edited.

## F1 in both reports and later F4 · Motion validation

The Rust recorders landed before the implementation fixes in 597de43c8.
The new wire replay failed on the old K in Pilot, optimized native and
sanitizers. It now covers offset 2 with bezier x1 of 2, descending 0.8
to 0.2 with NaN x1 and the accepted sequence of negative then positive
zero. K validates offsets and monotonicity first when encoding. Decoding
retains wire error priority. The two competing errors now yield
`invalid keyframe stop offset` and
`keyframe stops are not monotonically ordered`.

The seeded comparison in oracle/generated.rs now packs one million typed
motion inputs with combined errors and compares both raw and base64
encoders with Rust, including the refusal text. It also checks names
of 65,535 and 65,536 bytes. The fixed mutations include dropping sign
normalization, altering the mask limit and relaxing the leave count and
easing flag.

## Later F2 and earlier F4 · Native source

The new UI vectors failed on the old emitter. They include a quote and
backslash in the same command, quotes in a keyboard token, control bytes,
a soft hyphen, an apostrophe, an accented letter, a combining mark and a
joiner. K now quotes commands and each space-separated trait alternative
as a Rust string, preserving the original Swift handling. The byte
comparison covers both generated languages.

The check rebuilds the escape transitions from the pinned Rust Debug
formatter for every scalar and compares them with debug_table.lsrk.
The K build only reads the committed table. Native schema normalization
still happens in Rust, including converting names from strings or objects,
packing integer command IDs and collapsing absent and empty version
strings. The row is partial.

## Later F3 and earlier F2 · Row pairing

Before the fix both catalogue replays failed. The recorder now includes
the swapped text and button case with nine visits and the swapped
header and error rows with 20 unindexed and 12 indexed visits. The
measured results include both replacement identities and order.
K walks all leaving candidates once for the counter and caches their
preorder shapes in the caller's scratch buffer. Small loans may require
an additional walk using a private counter. The direct equality search
and indexed callback restarts still have quadratic worst cases. The
row is partial.

## Earlier F3 · Layout counts

The later reviewer traced the actual input domain through
`scene/build.rs` lines 42–49. Rust's stored-field expansion requires
counts in 1 through 32 before layout. K retains that guard. The layout
boundary test now supplies full packets at 0, 1, 32 and 33. It checks
the size for valid counts and the refusal for invalid ones. The fixed
count-to-64 mutation must fail. No equivalence is claimed for a
synthetic direct layout helper that bypasses Rust's field expansion.

## Later F5 · Widths in generated sources

The old EXGL, shadow and motion source tests all failed with the new
wrapping vectors. K narrows version endpoints before validating the
version list and masks numeric substitutions and combined flags to the
Rust field widths. The third specification per family wraps RTL and
version bounds by 65,536 and decorations, inset and selected motion
fields by 256. The replay compares whole sources for every target.

## Earlier F5 · Linking and clean builds

The gate disables Cargo release LTO so the raw rustc recorder links
native objects using the current Cargo JSON artifact paths. Paths come
from the checkout and environment. The Linux run cannot validate the
Apple linker or the separate macOS 27 SDK incompatibility with the
compiler's LLD. The port contains no compiler or linker shim.

## Earlier F6 · Shared code

The old base rejected the new +a and U+A7DD tests on all three arms.
Both files matched base snapshot 006 byte for byte. The check lists
matching snapshots and rejects a private fork, a stale file or an
inconsistent marker. The direct comparison checks whitespace and both
case mappings for all 1,112,064 Unicode scalars.

## Earlier F7 and later mutation table

All 16 reviewer faults are in oracle/mutate.py. The added K boundaries
also cover the last valid and first overflowing field spans, record
indices, form feed, invalid hex, negative zero and an EXGL run missing
its decoration byte. These controls require a failing K test.

The independent kmutate run used seed 1 and four changes per authored
implementation file with oracle/fault.py joining each copy against the
committed packets. The generated Debug data had zero eligible mutations.
Of 112 changes in mutation-audit.tsv, 105 were refused initially and six
after boundary tests. The remaining change removes a check in a fixed
symbol test whose inputs always satisfy it. Its explanation is in
mutation-survivors.tsv. The sample is separate from the fixed suite
and does not establish exhaustive branch coverage.

## Earlier F8 and later Q1 · Skipped calls

The skip gate enumerates every scene export in the generated ABI,
requires an exact match to the probe list and verifies the clean control.
For each binding it substitutes a default result and requires both a
hit and an assertion failure. The original 19 probes use the direct
comparison. The additional 31 cover emitter bytes, scalar calls,
mutations of state and ABI refusals. A refusal probe only establishes
that skipping that entry is detected.

The separate Cargo overlay checks reviewed file digests, including
the result of inserting an early return at each forwarding call site.
This is a structural check. The runtime evidence comes from the
instrumented binding after a successful foreign call. The integration
gate checks the set of observed symbols even when the suite fails.
In preflight the stock suites reached 33 of 35 required bindings.
The gate refused that result. A separate Cargo example exercises
Facts::count_input against the original counter and ImageStyle::for_image
against 64 recorded styles. Its results are separate from the stock test
counts. The integration uses a dedicated Cargo target and a per-run
environment dependency so cached scripts must relink the K library.
A symbol hit proves execution somewhere in the run. It cannot
establish which branch every individual test took. No integrated
coverage is claimed.

## Earlier F9 · Scaling gaps

Entry index inserts and deletes shift a sorted slice. Row pairing still
compares candidates linearly, and a callback completion restarts the
pairing traversal. Both files remain partial. The index fixtures check
results and the pair replay checks work counts. The sparse grid follow-up
below replaces the repeated scans that originally limited pixel_grid.

## Earlier F10 and later G1 · Work in Rust

The four generator rows remain partial. Rust identifies scalar types
and earlier records and formats padding names for layout. Rust maps
schema keys, field types, versions and easing names for the wire
generators. The vector selector still receives interned names, the
image comparison and feature classifications from Rust. Rust also
materializes the selected JSON. Those branches are excluded from the
K coverage claim. The original JSON reader remains under build.rs.

## Coverage

Of 46 files, seven are complete, five replayed, 16 partial and 18
untouched. Rung 2 applies to the stated portions of 28 files. The
remaining 18 have no rung. See coverage.csv for individual scopes and
evidence.json for the run, including failed integration targets.

## Verification on Update 6

Both compiler runs produced the same standalone results and the same
integration failures. On Update 6 the 28 groups matched all 3,020 Rust
records. All 72 three-arm tests and 67 WebAssembly tests passed. The
fixed suite rejected 121 mutants and the skip gate rejected 50 early
returns. All 35 required integration symbols were observed. The probe
example matched all 64 styles. All 20 original test files in the
integration copy matched the pinned tree byte for byte.

The full check exited 101 with 180 Cargo tests passed, five failed and
five ignored. The stock Switch expectations for AppKit presentation
and generated Swift still fail. The painted pixel test reports two
obsolete AWAITED entries for the hidden cases. The other two failures
require the unavailable aarch64-apple-ios target. The original expectations
and the integration exit status are preserved in evidence.json.

## Third review on compiler Update 7

### G1 · Clean checkout

The original build with RUST_TREE unset stopped at “refresh codec.lsrk
from base 007”. Both K files already matched snapshot 007. I recopied
them, advanced SNAPSHOT and required each local file to match both the
named snapshot and the newest one. A new snapshot containing identical
bytes no longer invalidates a good provenance marker. An unknown marker,
an unrecognized file or superseded bytes still fail. The check lists all
matches and records the latest matching version for each file.

### M1, M3 and M9 · Reorder replay

The native comparison detected all three mutations. Thirteen additional
Rust records bring those boundaries into the K replay. They include low
surrogates DC00 and DFFF, the invalid units DBFF and E000 on either side,
a CR alone and within trailing CRLF whitespace, and invalid vertical tab,
form feed and U+000E. An empty item with null, empty and distinct before
keys distinguishes absence from equality. All three exact mutations are
fixed controls in oracle/mutate.py. The payload adapter now propagates a
K trap as a failed test. Only a successful status of zero means refusal.

### G2 · Colliding visit IDs

Before the change, constructing an exact-size index for IDs i*n at 5,000,
20,000 and 80,000 visits took 20.18, 340.25 and 4,578.74 ms locally.
The replacement in presented_stack.lsrk partitions a permutation in place
by the 64 visit bits. A range of equal visits puts its greatest order
last. A binary search finds the final match. The local focused run took
0.39, 1.48 and 7.18 ms respectively. These timings vary with host load.
The bound comes from the fixed depth, with at most one deferred partition
per bit. The stack adapter now lends one slot per visit.

The Rust callback count still records each insertion and each active
lookup. It does not measure partition or search steps. The new comparison
in oracle/positions.rs calls the original index_counted and checks every
indexed result and count, plus three misses at each size. The check saves
the new timings. A private K test checks slot ordering, duplicate IDs
and the 31-bit order boundary. M4 and M5 have fixed controls for the new
last-duplicate rule and the old stack on misses. The linear adapter now
returns the original error for an overflowing matched order. I exercised
the packing boundary directly, without allocating a 16 GiB visit list.

### Sample and compiler reporting

The third review confirmed the other replay mutations and found no
wrong answer in its generated input comparisons. The Update 7 sample
in mutation-update7.tsv repeats the affected implementations. All four
payload faults and eight of twelve stack faults failed their tests.
mutation-survivors.tsv explains the four equivalent edits. Unchanged
files retain the Update 5 sample and pin documented in README.md.
The replay gate now requires a successful version 2 JSON report with
the complete joined path, every named vector and only passed tests.
Lean approval totals come from each actual verification run.

### Verification before further porting

The first Update 7 run stopped when a mutation searched for a former
linear lookup expression. I retargeted the same equality fault to the
new helper and checked the targets before restarting the full gate.
The repeated check passed 73 three-arm tests and 68 Wasm tests.
All 3,033 Rust records matched across 28 groups. Each target certified
1,789 of 3,037 sites. The check rejected 127 fixed faults and 50
skipped bindings. The 35-call integration audit passed, including
41 forwarding controls. The five Update 6 Cargo failures recurred,
with 180 passed, five failed and five ignored. check.sh exited 101.

## Follow-up · PixelGrid

The sorted index now belongs to K. It compacts retained origins,
incorporates new IDs, moves keys and origin triples together, links the
validated snapshot and resolves frame parents by binary search. The
adapter lends buffers and enumerates the snapshot. The K update reads
the full forest. It has no performance claim for small dirty sets.

The direct comparison exercises 12 updates and 86,052 frames at three
sparse sizes in addition to the prior dense and recorded cases.
The initial sweep accepted dropping the unindexed-loan path. A new
K test supplies that loan in unsorted order before removing an interior
key. It checks sorted slots, reuse, absent parents and the full u32
range. The repeated sweep rejected all eight edits. The fixed suite
also changes the import guard, search direction and heap child choice.

Together the samples for the current files comprise 100 retained
Update 5 changes and 24 Update 7 changes. Tests reject 119. The five
equivalents comprise the earlier symbol test and the four stack entries
explained in mutation-survivors.tsv.

### Final verification after PixelGrid

The relocated run passed all 74 tests on three arms and 69 Wasm tests.
The check rejected 130 fixed mutations and 50 skipped bindings. Native
and Wasm verification each certified 1,816 of 3,087 sites. All 28 packet
hashes matched the audit run. All 20 original test sources matched the
reference. The native archive and production Wasm were byte-identical
to a separate build with no Rust tree configured.

The call audit observed all 35 required symbols. Cargo passed 180 tests,
failed five and ignored five. The AppKit and Swift Switch expectations,
painted hidden pixels and two iOS configuration checks still fail.
The full check retains exit 101 and grants no integrated rung.
