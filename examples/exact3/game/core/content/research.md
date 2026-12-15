# Game core content experiments

LLP 0041 parallel handoff and LLP 0041.004 target widths apply. The private
record calls and explicit wasm target require the ordered join in PLAN.md.
Use the lead's vendored game data digest and text directly. No new dependency.
The source hashes a length-prefixed byte slice, including for empty input.
15 Rust Content.add vectors matched, including two lifecycle blobs of 1024
bytes. Omitting the length failed the comparison. The first rustc invocation
failed with E0463 because Cargo used a separate dependency directory. The
harness now reads artifact paths from Cargo.

Measure 20,000 calls over one 1028-byte encoded lifecycle Blob per sample,
alternating order for nine pairs after a warmup. Compare checksums. Count
borrowed bytes and process peak RSS. This is a shared-host baseline only.

[Observed] The first nine pairs in oracle/baseline.txt gave median Rust
6.05 ms and K 7.71 ms, with identical checksums. Peak RSS 10752 KiB
covers the whole paired process including launch overhead. Each side
borrowed the same 1028 bytes and used scalar SipHash state. No parity claim.

## Command shapes

[Observed] 229 command byte cases and 44 shape roots matched the Rust
decision categories on all three builds. Each of 16 independent edits to
the command or extent walks made its original case fail on all three.
The stack retains path steps on refusal. The ABI adapter translates the
typed result to Rust strings. Rust still owns the public description
projection and floating-point display. The iterative walker uses six u32
words per active level. The extent traversal has another three u32 words
per node and checks defaults before descending to siblings in reverse.
The first shift count written as 8 *% i inferred u64 and failed LSR0105.
Putting i first fixes the type.

## Presentation rows

[Observed] The two listing fixtures, missing key, asset and collision cases,
8 and 64 row replacements and 89 part vectors brought the total to 384
tests. Work counts were 32 and 448 initial probes, then 4 and 7 for the
changed reader. K stores 48 directory bytes per live row plus spelling and
canonical bytes. Replacement compacts the byte store, so write cost grows
with retained data. Rust's typed adapter retains an Rc slot per row. The
first integrated command-only run failed suite registration (558 passed,
one failed, 17 ignored) with "Bun 1.3.14 is older than the pinned Bun 1.4.5".
The runner now prefers the installed pin. The fixture macros need
CARGO_PKG_NAME set when invoked via rustc.

## Content lifecycle

[Observed] 403 passing cases, 48 rejected mutants and 105 wasm calls.
The harness reads Blob and Supplied from scratch copies of the test
modules, appends harvesters and supplies Cargo's package name to rustc.
The initial reproduction of the content tests also required passing
exact_game_store and exact_game_data to rustc for their counting allocator.
A local replay run passed the comparisons but had no native64.json for
the receipt. Full check.sh regenerated both Lean files successfully.

K owns the append-only bytes, duplicate checks, canonicalization, ledger,
resolved handles, stable queue and admission for the tested specialized
plans. The directory uses 48 bytes per source. A session adds 40 bytes per
active or pending handle. The admission test crosses tick 5 without an
extra decode. Repeated restores reuse the starting value. K supports scalar,
low-bit, text and blob codecs and the Blob resolver variants. Full Rust
integration still calls arbitrary registered maker and resolver functions
and retains the Rust world, session capture, fault hooks and Rc roots.
The 256 MiB threshold case uses directory lengths in Pilot. The original
Rust integration tests exercise the actual payloads.

## Description writer

[Observed] 405 cases and 52 mutations. The K writer produces the complete
tool export from separate word arrays and a text pool, including both
name modes. It matched the Rust asset game's 2857 bytes and the synthetic
command graph. Names are spans, including a separate array for vectors of
names and facts. It keeps enum tags in declaration order and normalizes
NaNs while retaining negative zero. A zero return discards the entire
scratch buffer. The development adapter has to project the generic Rust
description into words. This is extra copying outside the benchmark.

## Command diagnostics and decimal conversion

[Observed] The prior adapter formatted the structured error. K now produces
the complete UTF-8 diagnostic, including the numeric values and field path.
The adapter supplies spans for the field names alongside the tag/child
pairs. It returns the generated string or grows the scratch buffer and
retries. The 229 byte cases check the complete message in all three builds.
A first trial of a path punctuation mutation used a failure after leaving
the array. It survived as seed 59 in a 66-seed run. The nested truncation
case exercises both array indices and both record fields.

[Design] Display uses the exact rational represented by the binary
significand and exponent, with two margins to adjacent midpoints. The
stopping rule includes an exact boundary only for an even significand.
For equally close shortest decimals choose the greater absolute value.
The widest subnormal denominator is 2^1076. Five arrays of 36 u32 limbs
and 17 significant digits suffice. The Wasm linker rejected a checked
u64 product with an undefined __multi3. The factor and carry bounds prove
the product plus carry fits, so the limb code uses explicit wrapping
operators. No Rust decimal implementation or tables are linked into K.
The extra native harness checks both signs, all exponent fields and four
significands against Rust Display, including all-ones and a seeded sample.
This is sampling, with no claim of exhaustive IEEE coverage.

## Runtime integration

[Observed] The first complete adapter run passed 887 core and 127 scene
cases. The final pin check refused to issue evidence because compiler-pin
changed during the run, with "compiler-pin /dev/fd/63 differ: byte 1, line 1".
The subsequent fresh build uses 378c10b8 and records rustc --version.
Plain record sharing does not replace the required game core join. The
group relies on the lead's existing data text, FNV and hash implementation,
schema comparison and world resource and allocator code. Local functionality
that could be shared is decimal output, sorted byte directories, the
bounded command stack and the explicit little-endian description writer.
The codecs for single-field resources and the Blob fixture specialize the
game data contract. No additional external crate was required.

[Design] Integrated tests use production K at the native ABI for the
subsets listed in README.md. Only a disposable Cargo tree is patched.
The unmodified reference produces the data, including the order of
responses. Running its harvest again on the adapted library checks the
same byte stream. Coverage tracing records one production binding per
test thread, excluding calls to unrelated providers in the join.
It can establish reachability, not full ownership. Empty-game cases,
registration errors and tests that call a different group may have no
observed call. Generic callbacks, the value lifecycle, reflected metadata,
scope handling and actual histories remain Rust. Full details and minimal
language probes are in BLOCKERS.md.
