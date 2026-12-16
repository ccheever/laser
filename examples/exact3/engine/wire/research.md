# Wire port study

## Build ownership on 3214567e

The old parser could mistake a bracket inside a string for an array
delimiter. The shared TOML tree lets all three emitters use the same
typed integer conversions, key order and decoded names. The variant
index uses a heap sort with ordinal tie breaking. Rereading the
original key text would lose escaped characters and duplicate values.

The native comparison embeds the complete unmodified build.rs in a
module. In-memory files intercept only the table read and two writes.
Cargo rerun output is checked in a macro. The harness uses unwind for
this binary to observe panics as rejections. The ordinary file-based
reference still supplies the committed vectors. Neither output is used
to build the K implementation. The one-million-input generator includes
invalid UTF-8, controls, arrays, dotted and inline tables, a 65536-byte
name, a deep value, empty fields and a 5000-element ignored array.
The original build script panics on bad input. K returns zero to its
caller and leaves any temporary bytes unpublished. Diagnostic text of
private build-time panics is outside the file interface.

The integration harness runs a control test on the pinned crate and
on the adapter. It injects a failing return at one binding at a time in
scratch and requires the same test to fail at each binding. The emitter
has separate bypass mutations. See evidence.json for executed counts.

## Earlier audit revision

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) and evidence.json for
current ownership, counts, toolchains and limits. Earlier results
below are historical. Their Rust compiler version was unrecorded.
The timing samples predate the audit fixes and do not measure them.

## Earlier experiments

At the first checkpoint 10,000 allocation decisions matched Rust, including
saturating multiplication. Lean approved 5/5 sites on both targets. Changing
the ratio to 63 failed the prefix test. The cap is computed without allocation.
The baseline will compare five alternating pairs of repeated budget operations
on identical seeded input with checksums and separate peak process RSS.
This measures the callable boundary, excluding file I/O and compilation.

The workspace command failed with "can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
The reduced workspace keeps the six packages unchanged. Offline resolution
initially lacked serde_json 1.0.157. One Cargo fetch supplied the missing
registry entries. The first native test failed with "ld64.lld: error: could
not load TAPI file" and "unknown architecture" for arm64e.x1-macos.
Selecting the system linker works. Static archive generation reported
"ar: illegal option -- D". Compile emitted C directly with contraction off.

The tracker matched 30,000 post-call snapshots. The Rust public counters
were read directly. Bytes and depth were reconstructed from accepted calls.
Two initial mutations survived (the multiplication guard and item clamp).
A 127-byte cap with two bytes left and two items with one byte left isolate
them. One million default check_alloc calls per arm gave the following
Rust/K nanosecond pairs with 694111 acceptances each.

    840000 1337417
    840542 1351208
    821166 1295667
    832208 1358042
    835125 1323667

Peak RSS was 2064384 bytes for both processes. K was slower in all pairs,
with an external ABI call versus inline Rust. Neither path allocates per check.

The K table reader targets the bare keys, single-digit ids, quoted arrays
and ASCII of the pinned table. K generates field layouts in place of Rust
struct source. The ES reader template preserves the literal from build.rs.
A byte comparison covers the whole generated ES module. A loop over span
fields failed with "generator.function 4 failed Lean cutpoint check".
Binding both endpoints locally restored certification. Generator Lean
approved 189/218 on both targets, leaving 29 runtime checks each.

Runtime Lean approved 178/231 on each target with 53 residual sites.
All eight runtime tests and the generator test passed the three native/Pilot
arms and Wasm. Tests caught 20 runtime mutations and one generator change.
32,000 native frame outcomes matched, including random corruption, truncation
and trailing data. All 1,024 enum results matched. The ES module matched
PAGE_MODULE byte for byte and Bun passed the original acceptance assertions.
The Rust oracle compares valid frames after re-encoding. Exact field tests
also check decoded slots directly. No timing claim covers integrated delivery.
Local UTF-8 validation is a consolidation candidate. Portable counters use
u64 even on Wasm. Host addressability still bounds each slice.

The new gate captures six Rust fixtures, including the JS byte inputs,
and records each cumulative step in little-endian vectors. It checks the
complete JS artifact under laser test. All 17 K tests including two in
the generator passed on both targets. All 21 mutations failed. The
adapter passed six original tests and five exact-data-actor-api tests.
Lean approved 192/222 generator and 319/376 runtime sites on each target.
The single check.sh bench repeat gave 2080768 bytes RSS each and these
Rust/K nanoseconds on the same workload.

    1408083 2201542
    1349334 2180375
    1330208 1726250
    977625 1526958
    974208 1524333

The final pass vendors base/text.lsrk unchanged at ede7efbc and drops
the private scalar decoder. The original benchmark predates that change
and exercises budget checks only. Runtime Lean now approves 373/457
on each target. All 19 tests pass including two from base. Native flat
record imports at dc92ac9b still exclude nested records, functions
passing records and Wasm, so the generator and runtime keep their joins.
