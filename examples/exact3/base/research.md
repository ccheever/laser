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
