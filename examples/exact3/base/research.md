# Shared foundations experiment

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Exact3
**Author:** Codex
**Date:** 2026-12-14

[observed] The branch starts at aa7cf859, a rules commit on compiler
af0e038d. This lane has no shipping crate. The brief bars external
reviews, so Astra 6.3, Fable and Neon seats stay open.

[inferred] Use fixed widths per [0041.004](../../../llp/0041.004-target-sized-integers.rfc.md#one-decision-before-verification)
and direct result checks per [0037](../../../llp/0037-writing-k.research.md#results-and-decisions).
For each section time one named native release workload from its
differential harness with reused inputs and consumed results. Alternate
order across nine pairs after warmup, add a second Rust run for noise.
Report nanoseconds per batch, median paired relative change and range.
Include the generated boundary. Record storage and working memory.
This baseline cannot establish adoption parity. Keep shipping Rust.

[observed] First slice, 256 equal-prefix bytes differing at the last byte.
[Raw samples](oracle/thin.txt) include 4,096 comparisons. No heap in either
call, 512 shared input bytes. Combined peak RSS 2,949,120 bytes. K took
roughly 17 times as long. Lean approved 8 of 10 sites on each target.
The strict prefix mutation failed. Apple's ar rejected rcsD with
`illegal option -- D`. The runner selects llvm-ar locally.

## Historical baselines before the replay revision

[observed] Columns list three-arm tests repeated on Wasm except for vector, rejected
mutants, approved/total sites for native and Wasm, combined process
peak RSS in bytes and time changes. Remaining sites retain checks.
RSS includes both arms and oracle fixtures, so use the working storage
notes for per-call comparisons. Each CSV preserves the pair and control.

| Workload | Tests | Mutants | Lean | RSS | K vs Rust, range | Rust repeat |
|---|---:|---:|---|---:|---|---|
| [compare256](oracle/text.csv) | 2 | 7 | 55/85, 55/85 | 3588096 | +1717.5% [+1670.9, +1824.3] | -4.0% |
| [float64](oracle/number.csv) | 1 | 4 | 161/299, 161/299 | 2998272 | +309.9% [+302.2, +311.4] | +3.2% |
| [perm256](oracle/order.csv) | 3 | 4 | 87/141, 87/141 | 3522560 | +223.3% [+111.5, +325.4] | -1.0% |
| [lookup43](oracle/table.csv) | 1 | 3 | 16/31, 16/31 | 2736128 | -30.0% [-54.9, -29.3] | -0.4% |
| [extend4096](oracle/vector.csv) | 1 | 3 | 30/44, 30/44 | 3375104 | +6728.1% [+4489.5, +8640.5] | -60.1% |
| [base64_768](oracle/codec.csv) | 1 | 4 | 60/101, 60/101 | 2981888 | +138.3% [+133.7, +212.6] | -0.3% |

### Text

[observed] Both byte comparisons use scalar state and borrowed memory.
Increasing the length guard to >= discharged both disputed access checks.
Rust slice comparison is much faster. The scalar iterator encodes progress
in the high word so imports need no record layout. Every scalar went through
both case maps. This does not exhaust contextual sequences. No syntax change.

### number

[observed] The float64 workload parses 1.2345678901234567e-10. Rust and K use no heap. The K fallback has two 480-byte limb arrays. Display uses four such arrays to check both rounding margins and differentiates Rust Display ties from JSON ties. Explicit edit arguments made scratch ownership visible. No language change.

### order

[observed] perm256 uses 2,048 bytes of keys, 1,024 output bytes per arm. K heapsorts indices with no additional array. Rust uses sort_by_key. Repeating the sift logic for three key types avoids extra conversions or scratch. The compiler emits LaserSliceU8 for an i64 array view and Clang refuses it. The lane reproducer shows the error. Fix lowering without changing syntax.

### table

[observed] lookup43 replays 43 keys in 64 slots (1,024 K bytes). Rust reserves at least 64 entries with its default randomized hasher and bucket rounding. K uses a different hash and fixed storage. The lookup advantage cannot establish parity. Deleted slots must preserve a probe chain through a failed insert. No syntax change.

### vector

[observed] extend4096 compares fresh growth, copy out and release. K reserves 1,024 inline bytes and spills to 2,048 then 4,096. Vec can extend in bulk directly into 4,096 bytes and the optimizer may elide the intermediate copy. Both use 4,096-byte input and destination. One-at-a-time Arena push is much slower. The logical limit is explicit because physical budgets apply only on spill. Actual OOM was not induced. Wasm verification passed but compilation failed on a missing LaserArena declaration (lane BLOCKERS.md). A runtime implementation would be needed. No language proposal.

### codec

[observed] base64_768 encodes 768 bytes into 1,024 reused bytes per implementation with scalar K locals. The strict decode checks unused bits as well as padding and alphabet. ROM literals simplify lookup. No language change.

## Vector replay under the revised lane rules

[observed] After merging ede7efbc the compiler pin remained af0e038d.
No assigned Rust crate, fixture tree, test files or dependent exists for
base. The coverage header has zero data rows. Module evidence uses the
rung 2 protocol. The Rust oracle emits literal expected answers as K
test functions before the builds. Earlier direct regressions live outside
the vendorable sources. The large native comparisons supplement replay.
The timing table above predates this change. The [single run](oracle/bench.csv) of check.sh bench compared
50,000 borrowed 256-byte inputs per sample. Median paired K/Rust
time ratio was 18.45. Last-byte mismatch forces inspection of the
equal prefix. The generated call boundary and Rust's optimized byte
comparison are both included. No replacement is warranted.

### JSON

[observed] The default serde_json 1.0.157 reader stops adding digits
at u64 overflow and scales with rounded powers of ten. Direct use of
a correctly rounded decimal parser for the entire token would implement
a different rule. The K read pass validates the whole input and indexes
decoded keys using one u32 per input byte. A second pass visits surviving
members in lexical order. Sorted insertion can be quadratic. Both passes
use a bounded 127-word stack and reuse number and text. Tests check
acceptance, compact bytes, short outputs, escapes, malformed UTF-8,
duplicate keys and nesting. Finite tests cannot prove all-input agreement.
The [earlier JSON samples](oracle/json.csv) include parsing,
sorting and writing a nested duplicate-key object. The combined process
peaked at 3,375,104 resident bytes. The C backend rejected a public bool parameter named signed on import.
The numeric interface now uses is_signed. No compiler edit was made.

### Digest

[observed] The pinned std directory contains SHA-256 in Beam and no
SHA-512. To support direct K imports, digest.lsrk takes the std
compression and initialization through the K adaptation in
../diag/sha.lsrk at ede7efbc. The SHA-512 constants and compression
come from ../data/crypto/sha512.lsrk at the same merge, specialized
to one contiguous message and 64 output bytes. Both use fixed local
arrays and explicit wrapping adds. No allocation or Rust runtime path.

## Snapshot 002 module evidence

[observed] On af0e038d the full [check](check.sh) rebuilt in fresh scratch
directories and recorded [evidence](evidence.json). Each replay case is
a group of Rust answers. Counts include the direct regressions retained
from before the rules changed. The consumer test calls all 30 exports
through real sibling imports. JSON also passed its direct regression with
imports before the standalone build joined the sources.

| Module | Rust vectors | Total three-arm | Mutants rejected | Wasm tests | Lean approved | Residual |
|---|---:|---:|---:|---:|---:|---:|
| Text | 9 | 11 | 7 | 11 | 183 | 30 |
| Vector | 3 | 4 | 6 | blocked | 221 | 14 |
| Number | 11 | 12 | 5 | 12 | 343 | 138 |
| Order | 3 | 6 | 5 | 6 | 152 | 54 |
| Table | 2 | 3 | 4 | 3 | 40 | 15 |
| Codec | 5 | 6 | 5 | 6 | 132 | 41 |
| JSON | 10 | 11 | 5 | 11 | 403 | 290 |
| Digest | 8 | 9 | 4 | 9 | 169 | 15 |
| Total | 51 | 62 | 41 | 58 | 1,643 | 597 |

[observed] Each target has the same Lean totals. These are sums over
verification units including tests and repeated dependencies. Residual
checks stay in place. Wasm verification succeeded for vector before
Clang failed with `use of undeclared identifier 'LaserArena'`. The
Wasm runtime excludes the type. No heap-backed vector can execute
there under the current pin. The lane root BLOCKERS.md has the entire
diagnostic and reproducer. The signed-slice and C-keyword failures
have working K alternatives documented above. Explicit-target builds
still need a standalone file.

[inferred] Keep Rust in place. Further work on a portable allocator,
C emission and target selection belongs to the compiler team. The library
can retain the existing language. No new language change or independent
review is claimed. Recheck the tables against the chosen Rust toolchain
when changing pins. These samples leave platform costs, actual allocation
failure, extreme slice sizes and all-input JSON equivalence open.

## Snapshot 003 at dc92ac9b

[observed] The leading families in DUPLICATES.md include specialized
subroutines. Whole-slice hex and decimal APIs force a second buffer in
offset-based emitters. Radix checks room before any writes and uses a
20-byte local array. A width is a minimum, so an oversized integer
survives intact. Exhaustive quad decoding and randomized offset writes
agree with Rust. The new import facility shares four record layouts
across base. Constructors and record arguments remain local. Explicit
target checks still join the declarations once in scratch after running
a real import test.

[observed] Scalar output reuses the case writer after rejecting non-scalars
and invalid offsets. The offset guard matters because the internal writer
subtracts from capacity. char::is_whitespace includes vertical tab and
excludes BOM. Keep JSON and language-specific whitespace sets separate.
The Rust oracle walks the whole Unicode range, including surrogate gaps.

[observed] String token extraction now imports radix and scalar output.
A whole JSON reader validates UTF-8 up front. A token reader has to reject
a malformed scalar before adding one to the packed code, since carry
could turn an error into a closing quote. The suffix remains unexamined.
The stream oracle checks byte offsets and mutated input. Destination
scratch can contain a prefix on refusal. Keep it private until success.

[observed] The cursor reserves once before a byte copy or a little-endian
word. This differs from writers that expose the prefix of a failed word.
The state is two caller words because record arguments across modules
still require a slice interface. The claim helper reads a shared BaseCursor
locally. Sticky errors, exact fits and overflows are exercised separately.
No internal buffer allocation is required.

[observed] Streaming FNV-1a needs one u64 across calls. Keep little-endian
serialization and length prefixes in each format. A whole-word xor is
a distinct hash. The oracle splits streams at arbitrary byte boundaries
and compares the final value against fnv with a non-default seed.

[observed] The store/web lookup tables trade 2 KiB of constants for
eight bit steps per byte in store/reader. Both polynomials accept a
finalized prefix. CRC-32C and IEEE agree with their separate Rust crates
under split updates. The oracle includes every byte value and seeded split streams.

[observed] Dense membership uses one u64 per 64 possible items. It avoids
the full map for bounded domains. Out-of-range operations return 2 before
mutation. The BTreeSet oracle checks prior membership and population
after each operation. Retain bounds, reserved bits and diagnostics in
callers. No integrated speed or allocation advantage is established.

### Replay and adoption

[observed] The integrated survey covers 73 crate directories. The top
six families range from 19 to 28 directories. Snapshot 003 extends their
byte-level operations and rechecks the existing conversion, indexing,
ordering and digest implementations. It also covers JSON token extraction,
sticky cursors, FNV, CRC and dense membership. The ranking counts component
reuse. In particular, a point lookup cannot supply sorted traversal.
ADOPT.md identifies callers that must retain their own semantics.

| Module | Vectors | Tests | Mutants refused | Wasm tests | Approved | Residual |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| text | 26 | 28 | 9 | 28 | 241 | 30 |
| vector | 3 | 4 | 6 | 0 | 221 | 14 |
| number | 11 | 12 | 5 | 12 | 343 | 138 |
| order | 3 | 6 | 5 | 6 | 152 | 54 |
| table | 3 | 4 | 5 | 4 | 79 | 15 |
| codec | 5 | 6 | 5 | 6 | 132 | 41 |
| json | 19 | 20 | 7 | 20 | 459 | 297 |
| digest | 8 | 9 | 4 | 9 | 169 | 15 |
| radix | 9 | 10 | 5 | 10 | 119 | 11 |
| cursor | 10 | 11 | 5 | 11 | 140 | 9 |
| checksum | 5 | 6 | 3 | 6 | 22 | 2 |
| Total | 102 | 116 | 59 | 112 | 2077 | 626 |

[observed] The two targets have identical approved and residual counts.
These totals include tests and repeat imported code across verification
units. Lean checks the eligible sites under entry assumptions. It does
not prove Rust equivalence. Native tests ran on optimized, forced-check
sanitizer and Pilot builds. The import consumer passed all 44 functions.
The Wasm vector build still reports undeclared LaserArena at line 1370.
The remaining ten modules ran under Node. See evidence.json for commands
and the lane BLOCKERS.md for exact diagnostics.

[observed] The historical compare256 ratio of 18.45 reproduced at 18.52
paired median (range 12.30 to 22.97) with the mismatch at byte 255 and
0.86 (0.60 to 1.61) at byte zero. Against scalar Rust the long-prefix
ratio was 1.18. The latter control isolates most of the gap to the
scalar scan versus Rust’s memcmp call. Both implementations borrow the
same two 256-byte inputs without heap allocation during comparison.
The lane BLOCKERS.md records the reduction, generated loop and paired
measurements. These measurements do not establish parity.

[inferred] A compiler optimization for slice order merits an experiment
that retains the portable fallback and empty-slice semantics. No language
change is required for these helpers. Shared declarations avoid copying
layouts but callers still need scalar and slice adapters. Keep shipping
Rust, especially for long prefixes. The coordinator owns integrated
comparisons and memory measurements. No independent review ran under
the lane restriction.

## Snapshot 004 audit

[observed] oracle/audit.py scans the 2, 8 and 12 K files in 001, 002 and
003 respectively. No eq_at calls. The calls resolve to declared names,
K casts, array and arena operations, slice methods or scalar builtins.
No f32-typed arithmetic literal, signed i64 slice, exported Arena,
nonzero arena_new budget or reserved record field was found. The largest
sum of explicit local arrays in one function is 1,920 bytes. This static
check is not a stack high-water measurement. Wasm replays exercise nested
paths. A private codec helper and the new public radix helper both used
base_nibble in 003. Normal imports worked, but joining both sources
duplicates that declaration. The private helper is base_codec_nibble
in 004. Older snapshots remain unchanged. The audit records the known
003 collision and rejects a duplicate in the current set.

[observed] The check entry uses environment tools and the Cargo target
directory, with temporary outputs outside the checkout. It consumes no
Exact3 Rust source. Rust supplies only independent answers and data
verification. Keep LLVM ar and the target toolchain on PATH.

[observed] Default serde_json 1.0.157 accumulates into a u64, then
scales by powers of ten. A positive exponent that overflows i32 with
nonzero significand fails on the overflowing digit, even if more digits
follow. A negative one consumes the rest and produces signed zero.
pull.lsrk commits the 309 powers as 2,472 immutable bytes. Rust verifies
their bits. Each numeric result uses two u32 words so a token requires
no allocation or second decimal conversion. The first replay passed
120,038 native numeric cases including three million-digit inputs.

[observed] The pull reader uses 540 bytes of caller state. Opening
offsets supply container type and nesting without heap storage or
recursion. Error coordinates are the slice cursor reconstructed from
serde_json line and byte column. The string reader delays malformed
UTF-8 until the closing quote and preserves escape error priority.
The initial native corpus covered 215,367 documents with 130,597
error kind and cursor matches. It includes every distinct string,
byte-string and numeric literal harvested from the packaged test tree.
These are input replays against Value, not all typed Rust assertions.

[observed] The compact and pretty writers share validation and object
ordering. Both passed 215,367 document pairs, with output compared as
bytes and one-byte-short buffers refused. The first standalone assembly
omitted base_digits from the Display dependency. The compiler accepted
the missing call and the exponent vector failed (20 passed, 1 failed).
The runner now includes base_digits and scans every joined unit too.
All 21 JSON replay tests passed after that correction. Increasing
object keys in sorted order can require quadratic list traversal.
The pull reader skips the index altogether.

[observed] A derived struct that ignores an extra field can accept
1e400, lone surrogates, non-UTF-8 string bytes and deeply nested arrays
in that field. A Value pre-pass rejects these. ignore.lsrk checks syntax
and uses a caller stack of one byte per skipped container. It matched
215,367 IgnoredAny cases. A short stack is a retryable storage refusal.

[observed] The SHA-2 proof includes the data/crypto dispatcher and its
SHA-384/512 implementation unchanged. That lane normally joins Beam
std/sha256.lsr after lowering K. Here a private K sha256_digest supplies
the same fixed array result from the base SHA-256 compressor. Combining
tab and two-space K sources initially failed at line 108 with mixed
indentation. The digest unit and generated digest replay now use two
spaces. The original bodies compare byte-for-byte. All 3,072 digests,
3,072 dispatches and 3,072 short-buffer refusals matched sha2.

[observed] The bulk replay feeds all 954 distinct literal inputs from
the packaged serde_json tests through K, comparing the terminal code
and cursor. Another 100,000 distinct sources exercise the decimal path.
Each expected binary64 is supplied as eight bytes, without a hash.
The 115 batches passed each native arm and Wasm. The five upstream Rust
suites also passed in an isolated Cargo home after fetching the missing
locked dev dependencies. The derive probe found an internally tagged
enum can consume an array with a leading tag. This is independently
checked by oracle/forms.rs along with unknown-field and duplicate cases.

[observed] serde_json’s default release build counts excess integral
digits and retained fractional digits in i32. The scanner now wraps
that counter before applying an explicit exponent. It compares the
arithmetic directly against Rust casts at both signed boundaries and
uses real million-digit documents in the native oracle. Allocating
multi-gigabyte test sources on this shared host was avoided. The
explicit nesting test accepts a full stack of 127 arrays.

### Snapshot 004 verification at dc92ac9b

[observed] Each native arm and Pilot replayed the Tests column. Vectors
counts Rust-generated test groups, including the bulk batches. Bulk
also exercises pull, whose mutations are counted in the pull row.
Approved and residual sites are per target, summed over verification
units including repeated dependencies. Residual checks remain live.
The vector Wasm build still fails at line 1370 on LaserArena, with
the same diagnostic as 003. Hosted vectors passed.

| Module | Vectors | Tests | Mutants refused | Wasm tests | Approved | Residual |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| text | 26 | 28 | 9 | 28 | 241 | 30 |
| vector | 3 | 4 | 6 | 0 | 221 | 14 |
| number | 11 | 12 | 5 | 12 | 343 | 138 |
| order | 3 | 6 | 5 | 6 | 152 | 54 |
| table | 3 | 4 | 5 | 4 | 79 | 15 |
| codec | 5 | 6 | 5 | 6 | 132 | 41 |
| json | 20 | 21 | 9 | 21 | 516 | 277 |
| digest | 8 | 9 | 7 | 9 | 206 | 17 |
| radix | 9 | 10 | 5 | 10 | 119 | 11 |
| cursor | 10 | 11 | 5 | 11 | 140 | 9 |
| checksum | 5 | 6 | 3 | 6 | 22 | 2 |
| pull | 86 | 89 | 15 | 89 | 571 | 116 |
| ignore | 21 | 22 | 6 | 22 | 137 | 41 |
| bulk | 115 | 115 | 0 | 115 | 344 | 131 |
| Total | 325 | 343 | 85 | 339 | 3223 | 896 |

[observed] The final native differential matched 278,160 events
including EOF and 130,597 exact errors over 215,367 inputs, plus
120,038 direct number cases. The compact, pretty and IgnoredAny
comparisons reuse the document corpus. All 112 upstream Rust tests
and 60 derive assertions passed against the pinned oracle. See
[JSON.md](JSON.md) for the distinction between a Value and a typed
visitor. This finite corpus cannot certify all inputs or all derives.

[observed] The pull reader needs 540 bytes of caller state. The
generated native pull.c has no allocation calls. The only undefined
symbols in its archive from nm -u were bzero and the stack guard
and failure routine. Ignore uses a separate caller stack. The writers
require four tape bytes per input byte plus the destination. None
of the new interfaces transfers ownership of the input.

[observed] All 44 function signatures from 003 are preserved in the
same files. The import consumer calls 51 functions. There are 13 rung 2
modules and no assigned Rust files or dependent. At a4758abd the libm
and TOML lanes have published plans only. No delivery or performance
claim is made for them. The prior paired compare256 baseline remains
the lane timing check. Integrated timings, parity and adoption are open.
No independent review ran under the lane restriction. No language
change is proposed in this snapshot.

## Snapshot 005 on 378c10b8 and Rust 1.100.1

[observed] The initial 004 rerun stopped at the case table assertion.
Rust core now reports Unicode 18.0.0. The new tables have 3,078 mapping
rows, up from 3,037, and 1,195 contextual property runs, up from 1,184.
All 41 changed mappings were missing from 004. The new data is confined
to current text.lsrk and snapshot 005. After separating the two Cargo
vector binaries the full previous suite passed on the new toolchains.
The Wasm Arena diagnostic now points to line 1377. The runner records
rustc --version and resolves the compiler checkout from the executable.

### Unicode 18

[observed] The pinned Rust core exposed every mapping and property.
The K constants store unique 256-scalar property pages, sparse changes
and final-sigma runs. Character expansion writes one to three scalars,
without partial publication. The string routine keeps context across
case-ignorable input. The 543 groups of 2,048 values compare char and
single-character str mappings, decoding and all seven properties to
Rust on each build. Native checks also exercise strings in chunks,
invalid scalars, the complete output bytes and one-short destinations.

[observed] oracle/ucd.py independently checks each table against files
downloaded only into scratch from https://www.unicode.org/Public/18.0.0/ucd/
with these SHA-256 hashes. Run python3 oracle/ucd.py UCD_DIRECTORY to
repeat this optional cross-check. Building K needs none of those files.

```text
09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9 DerivedCoreProperties.txt
f438f532e8737bb8a2702126cdf9c4af5e357c58c7acf9d9eb2fc7c1a1d955d6 PropList.txt
0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950 UnicodeData.txt
8538dea57c184f1ef3783885ea79677b10f6efa06423717157e63712f14d1ad2 SpecialCasing.txt

```

### Snapshot 005 checks

[observed] The [base run](evidence.json) used 17 executable modules
and a shared record declaration. Each test column counts one run per
build. Native O3, ASan/UBSan and Pilot passed the same tests. Groups
count Rust-generated K tests. Seeds count deliberate runtime mutations
that failed the tests. The last four columns count Lean obligations,
including dependencies checked in more than one module. Residual
checks remain in generated code. Five Arena tests passed on all three
hosted builds. Clang rejected the freestanding vector build at generated
line 1390 with undeclared identifier LaserArena. The earlier line 1377
was from replaying the 004 tests before adding the shorter vector trace.

| Unit | Groups | Tests | Seeds | Wasm tests | Native approved | Native residual | Wasm approved | Wasm residual |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| text | 53 | 56 | 21 | 56 | 1165 | 42 | 1165 | 42 |
| vector | 3 | 5 | 6 | 0 | 227 | 14 | 227 | 14 |
| number | 23 | 24 | 5 | 24 | 684 | 138 | 684 | 138 |
| order | 3 | 9 | 5 | 9 | 176 | 54 | 176 | 54 |
| table | 3 | 5 | 5 | 5 | 87 | 16 | 87 | 16 |
| codec | 5 | 7 | 5 | 7 | 145 | 41 | 145 | 41 |
| json | 20 | 22 | 9 | 22 | 561 | 289 | 561 | 289 |
| digest | 8 | 10 | 7 | 10 | 208 | 17 | 208 | 17 |
| radix | 9 | 11 | 5 | 11 | 120 | 11 | 120 | 11 |
| cursor | 10 | 12 | 5 | 12 | 148 | 9 | 148 | 9 |
| checksum | 5 | 6 | 3 | 6 | 22 | 2 | 22 | 2 |
| pull | 86 | 90 | 15 | 90 | 589 | 128 | 589 | 128 |
| ignore | 21 | 23 | 6 | 23 | 154 | 41 | 154 | 41 |
| merge | 24 | 25 | 7 | 25 | 741 | 28 | 741 | 28 |
| ascii | 20 | 21 | 9 | 21 | 158 | 18 | 158 | 18 |
| narrow | 19 | 19 | 8 | 19 | 301 | 2 | 301 | 2 |
| sizes | 5 | 6 | 2 | 6 | 16 | 0 | 15 | 1 |
| bulk | 115 | 115 | 0 | 115 | 360 | 143 | 360 | 143 |
| allchars | 543 | 543 | 0 | 543 | 622 | 49 | 622 | 49 |
| Total | 975 | 1009 | 123 | 1004 | 6484 | 1042 | 6483 | 1043 |

[observed] The 543 scalar groups cover all 1,112,064 Unicode scalar
values. Native UTF-8 tests compare 131,328 lead and second-byte cases
plus 170 edge cases. The decoder and validator use the same first-error
rules for an invalid byte and for an incomplete suffix. For ASCII the
oracle compared all 65,536 pairs, 26,624 encodings over 13 masks and
2,048 decode cases. Narrowing had 100,000 trials plus ten native usize
edges and explicit target-width tests. The separate sizes module keeps
the 32-bit and 64-bit contracts visible.

[observed] The JSON rerun compared 215,367 documents, 130,111 errors,
287,394 events including EOF, 120,038 numeric inputs and 954 distinct
test literals. It included 60 derive assertions and 112 upstream Rust
tests. Independent imports of the 71 sibling exports and the JSON
example passed on all three hosted arms from the published directory.
All earlier public declarations survive verbatim, including the signed
key interface even though 378c10b8 now supports Slice[i64].

[observed] The [libm rerun](snapshot/005/libm/evidence.json) covered
34,489 vectors in 312 tests per build, including Wasm. It rejected all
76 chosen mutations. Native sqrtf covered every binary32 word. The
adapter saw 44,588 calls to 60 libm entries. The other 16 entries
target Rust methods. The Rust suites passed 115 unit tests and one
doctest for libm, 22 tests for exact-color and 18 for exact-game-math.
Each Lean target reported 226 approved and 123 residual checks.

[observed] The [TOML rerun](snapshot/005/toml/evidence.json) used
1,234 documents including 783 fixtures, with 188 tests per build and
37 mutations rejected. The Rust suites passed eight unit tests and
nine doctests for TOML and six piece-table tests. Each Lean target
reported 569 approved and 340 residual checks. The owner used an older
vendor directory. The [005 replay](snapshot/005/toml/replay.json)
substituted the published text, fields and number dependencies and
added capacity and partial UTF-8 column checks. It passed 189 tests
per build, two hosted import tests and verification on both targets
with 817 approved and 411 residual checks each.

[observed] The [additional sweep](CHECKS.md#additional-mutations)
applied kmutate to all 32 published K sources, including fields which
has no sites. Of 1,184 seeded trials, 1,150 were refused and none
timed out. Each of the [34 survivors](mutation-survivors.tsv) has
a source-level explanation of equivalent behavior. These are manual
arguments. Replaying the recorded procedure produced the same survivor
set. The 74 extra math tests passed on all four builds. They isolate
private decisions so that a downstream rounding step cannot hide
a changed condition. The supplementary Pilot driver linked to the
compiler's Rust 1.97.0 libraries. Rust 1.100.1 produced all references.

### Ordering, storage and measured cost

[observed] A precomputed key array makes the comparison explicit.
The two tag bits select direction and signedness. Iterative merging
skips ordered boundaries and copies the left run when needed. Each
pass visits at most a linear number of elements and doubles the run
width with an overflow guard. This bounds the worst case by O(n log n).
Search halves its remaining interval, with the same duplicate selection
as binary_search_by on the pinned Rust. The native oracle checked 4,016
permutations and 20,080 searches, including sorted, reverse, constant
and mixed arrays of 100,003 keys. The caller must supply the complete
order. Computing keys for an actual crate remains an integration cost.

[observed] Nine paired samples on the shared arm64 host used optimized
Rust and native K. Ratios divide k_ns by rust_ns within the same row.
The repeat Rust column is a noise check. Ranges show all observations.

| Workload | Calls per sample | Median K per call | Median Rust per call | Median ratio | Range |
| --- | ---: | ---: | ---: | ---: | ---: |
| [compare256](oracle/text005.csv) | 50,000 | 128.46 ns | 6.92 ns | 18.61 | 17.69–20.76 |
| [merge65536](oracle/merge.csv) | 3 | 3.77 ms | 0.64 ms | 5.84 | 4.88–6.66 |

[observed] Text compares two 256-byte slices differing at the last byte
without scratch storage. Both sorts rebuild a u32 permutation over the
same 524,288 bytes of keys. The permutation uses 262,144 bytes. K needs
262,144 more caller bytes and certifies no allocation. The [allocation
probe](oracle/merge_space.rs) measured 262,144 temporary live heap
bytes at peak in Rust sort_by and zero on return. This excludes stack,
allocator metadata and process overhead. Timing includes Rust's
temporary allocation and the K binding call. Both versions pass the
permutation through black_box and read index 123 after sorting.

[inferred] Neither workload establishes parity. Keep Rust in place.
Profile the integrated callers, especially equal-prefix scanning and
permutation moves, before spending more time on isolated operations.
Recheck key materialization, storage lifetime and any shipping order
implementation separately. These samples have no integrated callers.

[observed] The edit marker belongs on each writable slice in merge.
An untyped large boundary literal in a generated expression defaulted
to u32. Explicit u64 locals preserved the intended width. These issues
needed no language change. The lane brief excludes independent reviews.

## Snapshot 006 after the independent audit

[observed] Compiler 2f0700f0, Rust 1.100.1, macOS arm64. The
[audit response](AUDIT-RESPONSE.md) describes the failures, the
[replay instructions](CHECKS.md) identify the commands, and
[evidence](evidence.json) records the base run from a clean archive.
The Linux audit counts apply to 005 only.

### Corrections and evidence

[observed] The plus-sign vectors failed before the change. Rust accepts
a sign in a radix field. JSON escapes require a separate strict call.
The skip routine already had no recursive limit. The new typed test
checks cursor movement through the next known field, with exact and
short storage, against derived Rust results. A preliminary Value pass
would still reject the 200-deep case. Consumers must change that call
sequence. No change to the Value depth limit is warranted.

[observed] The optimized run compared 1,015,754 documents including
596,003 exact errors and 1,412,953 events including EOF. It also checked
1,000,038 numeric inputs. The four builds cover boundary cases and
samples of the larger comparisons, including all 1,112,064 Unicode
scalars. The base suite includes 60 derive assertions, 112 upstream
tests with the dev cache populated and one import consumer. Each of
74 generated binding bypasses broke a comparison. Derives only provide
reference answers. The committed generators and adapters leave no Rust
runtime work claimed for base K.

[observed] Each hosted arm ran the Tests column. Seeds are separate
runtime refusals. Bulk and allchars reuse code, so proof counts
include repeated obligations. A residual is still a runtime check.

| Unit | Groups | Tests | Seeds | Wasm tests | Native approved | Native residual | Wasm approved | Wasm residual |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| text | 53 | 56 | 21 | 56 | 1165 | 42 | 1165 | 42 |
| vector | 3 | 5 | 6 | 0 | 227 | 14 | 227 | 14 |
| number | 42 | 43 | 12 | 43 | 1134 | 138 | 1134 | 138 |
| order | 3 | 9 | 5 | 9 | 176 | 54 | 176 | 54 |
| table | 3 | 5 | 5 | 5 | 87 | 16 | 87 | 16 |
| codec | 5 | 9 | 6 | 9 | 168 | 42 | 168 | 42 |
| json | 26 | 29 | 10 | 29 | 613 | 300 | 613 | 300 |
| digest | 13 | 15 | 9 | 15 | 265 | 17 | 265 | 17 |
| radix | 9 | 13 | 7 | 13 | 131 | 11 | 131 | 11 |
| cursor | 10 | 12 | 5 | 12 | 148 | 9 | 148 | 9 |
| checksum | 5 | 6 | 3 | 6 | 22 | 2 | 22 | 2 |
| pull | 89 | 93 | 16 | 93 | 604 | 128 | 604 | 128 |
| ignore | 62 | 64 | 6 | 64 | 553 | 158 | 553 | 158 |
| merge | 24 | 25 | 7 | 25 | 741 | 28 | 741 | 28 |
| ascii | 20 | 21 | 9 | 21 | 161 | 18 | 161 | 18 |
| narrow | 19 | 19 | 8 | 19 | 301 | 2 | 301 | 2 |
| sizes | 5 | 6 | 2 | 6 | 16 | 0 | 15 | 1 |
| bulk | 115 | 115 | 0 | 115 | 363 | 143 | 363 | 143 |
| allchars | 543 | 543 | 0 | 543 | 622 | 49 | 622 | 49 |
| Total | 1049 | 1088 | 137 | 1083 | 7497 | 1171 | 7496 | 1172 |

[observed] The compiler still emits an undeclared LaserArena when
building the five vector tests for Wasm. The remaining 1,083 passed.
The supplemental mutation pass covered all 32 sources, with 1,146
refusals and 38 [equivalent changes](mutation-survivors.tsv) in 1,184
trials. A second pass reproduced the survivor set. This sampling
cannot rule out other weaknesses.

[observed] The [006 reader](snapshot/006/toml/reader.lsrk) is staged
separately from the TOML owner's working tree. Its suite ran 215 tests
per arm, 1,356 documents and 55 mutation refusals. Native comparisons
included 783 fixtures, 189 edges, a million generated documents,
500,000 edits and 1,260 documents in the Rust tree, with zero
mismatches. Each target had 641 approved and 451 residual checks.
The [math replay](snapshot/006/libm/evidence.json) includes 36,784
vectors, 333 tests per build, 89 guard cases and 76 mutation refusals.
Its native sqrtf sweep covered every binary32 input. NaNs compare by
class and signed zeros retain their bits. These suites have separate
evidence and do not add base coverage rows.

### Writing and checking K

[observed] JSON can reuse links on the caller's tape for natural
merges. Restoring source order first makes the right side of a tie
the last occurrence even for escaped equivalents. The TOML reader
uses spare event words for a splay tree until it publishes the final
sibling links. Only construction gets indexed. Repeated get calls on a
published table still scan siblings. The new tests check reused storage
because zero-filled buffers cannot detect a missing initialization.

[observed] A named argument in a different position produced a type
error and an aliasing diagnostic together. Keeping the parameter order
fixed made the borrowed key and parent index unambiguous. An explicit
contract for each phase of a reused buffer was more useful here than a
new syntax proposal. The remaining compiler issue is the Wasm runtime
declaration. The lane brief excludes a new reviewer panel.

### Nine paired runs per workload

[observed] Times below are separate medians. The last two columns use
the median and full range of within-pair K/Rust ratios. Units are ms
unless marked ns. Raw runs are in [text](oracle/text006.csv),
[merge](oracle/merge006.csv), [JSON](oracle/json006.csv) and
[TOML](oracle/toml006.csv). The wide JSON check times compact ascending
objects and checks both writers in three orders. TOML times sorted
output. All workloads compare against optimized Rust.

| Workload | K | Rust | Ratio | Range |
| --- | ---: | ---: | ---: | ---: |
| compare256, ns | 157.19 | 7.12 | 17.248 | 1.007–31.279 |
| stable permutation 65,536 | 6.762 | 2.643 | 4.591 | 0.479–8.100 |
| small JSON object, ns | 243.35 | 297.48 | 0.815 | 0.806–0.834 |
| JSON 5,000 | 0.646 | 0.506 | 1.178 | 0.963–1.315 |
| JSON 10,000 | 1.333 | 1.383 | 0.947 | 0.815–1.404 |
| JSON 20,000 | 2.957 | 3.303 | 0.849 | 0.210–2.503 |
| JSON 40,000 | 7.938 | 6.127 | 1.010 | 0.555–2.197 |
| TOML 5,000 ascending | 0.57 | 1.51 | 0.367 | 0.312–0.512 |
| TOML 10,000 ascending | 1.12 | 3.06 | 0.368 | 0.293–0.428 |
| TOML 20,000 ascending | 2.33 | 6.31 | 0.371 | 0.293–0.422 |
| TOML 40,000 ascending | 4.00 | 12.85 | 0.301 | 0.279–0.397 |
| TOML 40,000 descending | 4.63 | 11.10 | 0.405 | 0.319–0.504 |
| TOML 40,000 mixed | 13.94 | 16.73 | 0.819 | 0.700–2.140 |

[observed] On 005 the Linux auditor measured compare256 at 26.2×
Rust. The old 18.61× figure was local to macOS. The comparison scans
borrowed slices. For permutation both sides use 524,288 input bytes,
262,144 output bytes and 262,144 temporary bytes. K borrows scratch
and Rust allocates it. At 40,000 keys JSON uses 640,001 input bytes,
a 2,560,004-byte K tape and a 640,001-byte compact destination. TOML
uses 708,890 input bytes, an equally long text buffer and 2,080,052
event bytes. Neither new index requires another caller allocation.
The K buffers are reused. Rust builds and drops a Value or Table per
invocation. Parser heap peaks for Rust were not measured.

[inferred] The wide-object growth agrees with a linear scan of ordered
JSON keys and O(n log n) comparisons in the general case. Key lengths
also affect comparison costs. The TOML tree bounds aggregate indexing
work amortized over operations. Timing noise, storage lifetime and
missing integrated measurements prevent a parity claim. Retain Rust.
Profile equal prefixes, permutation moves and actual consumer buffer
reuse in the integrated pass before deciding on adoption.

## Second audit of 006 and vendor migration

[observed] The independent Linux audit agreed with Rust on more than
6.5 million comparisons across all 17 modules. It found three changes
that the hosted K tests and Wasm missed even though the native Rust
differential rejected them. See [the response](AUDIT-RESPONSE.md)
and [instructions](CHECKS.md). The four-build corpus now includes
the low two bits of the last base64 digit before a single pad, the
pretty writer's exact four-word tape for null, and quoting the empty
string into exactly two bytes. The change to the pretty guard is
scoped to its function because the compact writer has identical text.

[observed] With the faults seeded individually, the normal laser test
output showed Pilot returning false and both compiled arms returning
false on each named test. Codec passed 9 of 10 in its negative control.
Each JSON fault passed 30 of 31. Node identified the same three failed
tests in the corresponding Wasm binaries. No failure to compile earned
a mutation refusal.

[observed] Freestanding Wasm still rejects Arena in the generated C.
The extra test header supplies the Arena implementation emitted into
laser_rt.h by the pinned toolchain, plus a single 64 KiB allocation
for one live owner. The stock failure and both hashes are retained.
K still controls push, pop, rollback, trace and publication. On every
return the Node test checks the heap has been released. The two new
K tests grow beyond both the inline buffer and the first allocation.
A separate [check of the Wasm exports](oracle/arena_rollback.js) filled
the heap with 65,536 bytes or 4,096 two-word records. In each overflow
case, the extension failed after copying a partial tail, restored one
element, logged status 4 and accepted a subsequent push. Destination
bytes beyond the two committed elements retained their original value.
The module had no imports. This explicit test heap does not remove the
stock runtime limitation for a freestanding consumer.

[observed] The [refresh trial](ADOPT.md#what-broke-in-scratch) covered
a scalar-only extraction, a number join with a newly required record
import and a larger join that already strips imports. Every old public
signature remains present. A filename and its bytes can match several
snapshots. The copy tool reports all matches and follows imports to
avoid mistaking an old hand-maintained manifest for a complete source
list. The two edited-in tests already live in the base regression
suite. Replaying them in a sibling test file worked with unchanged 006.

[inferred] The shared record import is useful until a consumer copies
the file into a different directory for assembly. A dependency-aware
copy and an explicit assembly order resolve that friction here. There
is no need for a new language proposal or another snapshot. These
changes only concern adoption and correctness checks. The lane brief
excludes additional reviewers. Integrated timing remains a later pass.

### Clean rerun after the second audit

[observed] The Git archive of a520b9953 used a fresh Cargo target
and the populated upstream dev cache. All 17 generated vector files
matched the frozen 006 answers byte for byte. All 74 skipped bindings
were detected. The 32-file supplementary sweep reran against the
same pinned answers and the additional regressions. Of 1,184 trials,
1,146 were refused and the 38 documented equivalents survived.
No trial timed out. The tests column is per hosted arm. Seven Wasm
tests use the test heap described above. Proof counts include repeated
dependencies. Sites that remain residual retain their checks.

| Unit | Groups | Tests | Seeds | Wasm tests | Native approved | Native residual | Wasm approved | Wasm residual |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| text | 53 | 56 | 21 | 56 | 1165 | 42 | 1165 | 42 |
| vector | 3 | 7 | 6 | 7 | 245 | 14 | 245 | 14 |
| number | 42 | 43 | 12 | 43 | 1134 | 138 | 1134 | 138 |
| order | 3 | 9 | 5 | 9 | 176 | 54 | 176 | 54 |
| table | 3 | 5 | 5 | 5 | 87 | 16 | 87 | 16 |
| codec | 5 | 10 | 7 | 10 | 177 | 42 | 177 | 42 |
| json | 26 | 31 | 12 | 31 | 634 | 300 | 634 | 300 |
| digest | 13 | 15 | 9 | 15 | 265 | 17 | 265 | 17 |
| radix | 9 | 13 | 7 | 13 | 131 | 11 | 131 | 11 |
| cursor | 10 | 12 | 5 | 12 | 148 | 9 | 148 | 9 |
| checksum | 5 | 6 | 3 | 6 | 22 | 2 | 22 | 2 |
| pull | 89 | 93 | 16 | 93 | 604 | 128 | 604 | 128 |
| ignore | 62 | 64 | 6 | 64 | 553 | 158 | 553 | 158 |
| merge | 24 | 25 | 7 | 25 | 741 | 28 | 741 | 28 |
| ascii | 20 | 21 | 9 | 21 | 161 | 18 | 161 | 18 |
| narrow | 19 | 19 | 8 | 19 | 301 | 2 | 301 | 2 |
| sizes | 5 | 6 | 2 | 6 | 16 | 0 | 15 | 1 |
| bulk | 115 | 115 | 0 | 115 | 363 | 143 | 363 | 143 |
| allchars | 543 | 543 | 0 | 543 | 622 | 49 | 622 | 49 |
| Total | 1049 | 1093 | 140 | 1093 | 7545 | 1171 | 7544 | 1172 |
