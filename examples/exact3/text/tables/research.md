# Unicode table study

## Second audit follow-up, 2026-12-15

[observed] The second audit of a4758abd agreed with the previous five
complete source rows and one partial test row. The coordinator then
authorized downloading the [official Unicode 18.0.0 files](https://www.unicode.org/Public/18.0.0/ucd/).
I fetched the twelve files into scratch and retained their SHA-256
values in the [manifest](oracle/ucd18.sha256) and [evidence](evidence.json).
The official test passed on pinned Rust and through the adapter.
Native and Wasm K each checked 13 properties on all 1,112,064 scalars
and rejected all 13 seeds. The generator reproduced all five K files
exactly. This closes the test row for the pinned data.

[observed] The old reader rejected a replaced unknown line-break
class with 0x110005 and a replaced unknown default with 0x110004.
Both failures reproduced on both targets before db82bd40. Unknown
aliases now leave markers in the dense column. A later value can
overwrite the marker. Only surviving scalar values can cause the
lookup error. This also covers surrogate-only rows. The K reader
still bounds the alias index, uses ASCII field delimiters and compares
columns separately. It can report a different first error when more
than one property is corrupted. Its contract concerns the original
test on the pinned files and the exercised directory variants.

[observed] The original two invalid glyph deltas did not pin the
surrogate upper boundary, the first out-of-range open bracket or
the mirror-only lower boundary. The expanded probe includes all
three in eight cases. The weakened contracts n3, n3b and n3c each
exposed the expected wrong scalar under native64 and wasm32.

[observed] The separate [mutation survey](oracle/kmutate.tsv) used
one invocation per handwritten implementation file with seed 1 and
the default maximum of 40. Of 209 changes, 201 returned nonzero in
the initial run. The 8 survivors (six reader, two script) all built
and failed assertions when individually replayed against the added
tests. See [audit response](AUDIT-RESPONSE.md) for the witnesses.
This sample is separate from the 45 three-arm mutations in the gate.

[observed] The first standalone reader rebuild used a stale Rust
archive and reported `error[E0514]: found crate exact_text_tables
compiled by an incompatible version of rustc`. Rebuilding the
reference with rustc 1.100.1 resolved the mismatch. A scratch module
called r2-sanity.lsrk caused `error: expected ';' after top level
declarator` in Clang. The emitted C identifier contained a hyphen.
The same 11 fixtures passed all three arms with an underscore.
The earlier results below are historical.

## First audit follow-up, 2026-12-15

[observed] The [audit response](AUDIT-RESPONSE.md) supersedes the
early results below. I fast-forwarded to c1d03708. The active compiler
pin was dc92ac9bdf9c69cb80b57c2959c232341494323a. Its record import
support does not change the need to share private constants here.
The production build joins the committed K modules. Library verification
on native64 and wasm32 reports 55/150 approved sites each, zero
counterexamples and 95 remaining runtime checks. Compared with the
earlier 63/132, more checks remain after splitting the shape-dependent
accessors and introducing new boundaries and the scalar contract.
No proof of table correctness or absence of traps follows from Lean.

[observed] The previous build took bytes from the Rust files and the
adapter projected extension answers during its build. The current
library requires only K sources. The upstream Python gen_tables.py
has a local maintenance counterpart that emits K. The gate regenerates
all five files from a model built from Rust scalar results, enum order
and surrogate rows. This tests compression and rendering. The check
shares its inputs with the lookup oracle. The runtime adapter calls
K for the extension start, count and all elements. Rust keeps typed
constant storage for the borrowed slice. It allocates no per-call data.

[observed] Before the parser changes, both targets returned 0x41 on
the empty extension and 0x110005 on each of the surrogate and empty
range cases. The new directory tests exercise those cases alongside
17 others. The synthetic corpus cannot establish Unicode conformance.
The hourly test lacks its official input directory. The reader uses
one column at a time and an alias capacity of 1,024 entries per property.
Rust grows its map and checks properties in scalar order. The K test
reader also assumes ASCII UCD field syntax and resolves ordinary
property names when painting rows. Malformed, overridden or conflicting
alias inputs can therefore differ from the Rust test. The library
has no UCD reader and no mutable state.

[observed] The merged base snapshot 002 supplies the test validator.
An isolated file using an import produced
`--target requires a standalone K or Beam source file` under laser test.
Joining the unchanged snapshot for the test image passes with the
original three arms. The test image includes unrelated case data as a
result. The production image excludes it. The first attempt to run the
upstream type annotations on Python 3.9 gave
`TypeError: unsupported operand type(s) for |: 'type' and 'types.GenericAlias'`.
The local generator defers annotations.

[observed] The clean replay uses 1,124,203 inputs, 226 entries per arm,
45 K source mutations and three independent adapter relinks. With a
corrupt glyph delta, the original native return was
`(40, 'laser_tt_bidi_mirroring_glyph', 0, '0xd800')`. Both targets
now report a contract violation. The new run retains the no-zero
mirror convention and checks it while recording the Rust answers.
The 6 active crate tests and 81 active engine tests passed. Seven
engine cases remain ignored. See evidence.json for the input digest.

[observed] The post-audit benchmark smoke used three samples on
a busy host (one-minute load 74.75 at start) during other checks.
The checksum was 233ec7dc52fd4eca in each arm. Median elapsed time
was 123.594 ms Rust, 83.191 ms K and 132.236 ms Rust control. Median
peak RSS was 2,048,000, 2,064,384 and 2,048,000 bytes respectively.
The samples show the command runs. They do not support a speed claim.

```csv
order,R_ns,K_ns,control_ns,R_RSS_B,K_RSS_B,control_RSS_B
RKC,153692791,90788667,114702292,2048000,2064384,2048000
CKR,123594167,83190625,132252708,2048000,2064384,2048000
RKC,98042375,81710542,132236250,2048000,2064384,2048000
```

## Earlier development results, before the audit

[observed] The first slice implements East Asian Width. The five Rust
assertions pass in one three-arm K test. Both targets match the oracle
on 1,124,123 inputs (all code points including surrogates, 11 boundaries
and 10,000 LCG draws). Forcing tag zero fails the test. Lean approves
6/16 sites on each target. The remaining 10 keep their checks. The
input arrays are immutable and the lookup certifies no allocation.

[observed] The root offline Cargo command failed before building this
crate with `failed to get ibex-bc` and `can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The isolated workspace links the original files and copies workspace
metadata and the release profile. Six Rust tests pass, one hourly test
is ignored. `--static-lib` also failed here with `ar: illegal option -- D`
and `ar rcsD failed (exit status: 1)`. Compiling the emitted C directly
gives the same ABI and leaves the compiler and toolchain unchanged.

[inferred] Packed private literals like the grapheme trial's avoid
per-call table loans. Transcribing the original byte arrays preserves
the reference's data budget and exercises K indexing independently
of the Rust implementation. Timing and memory follow the full crate.

[observed] Line break adds run leaves. The low 16 bits need only a
small population count. The four staged masks are K arithmetic. Both
targets match the same inputs and version. Two tests pass, four mutations
fail, and Lean approves 11/38 sites per target.

[observed] Bidi passes three tests cumulatively and both exhaustive
comparisons. Adding the signed entry to the scaled code point in K keeps
the two kind bits intact. The oracle checks that no mirror maps to zero.
Lean approves 23/62 sites per target.

[observed] Grapheme, Indic and category tags share a single byte in the
pin. Extended pictographic uses independent flat leaves. The four tests
and two differential runs pass, including the invalid scalar guards.
Lean approves 39/88 sites per target.

[observed] All five library cases plus a boundary test pass. Both
targets agree with Rust on 1,124,123 rows, including extension counts,
all elements, the first excluded index and the 46,591-byte total.
All 21 source mutations fail tests. The checked indexed interface
preserves order and avoids a long-lived slice across the ABI. It
repeats the extension lookup for each element. Lean approves 61/130
sites per target. No shared helpers or external dependencies.

[observed] The offline UCD fixture is generated only for tests. Running
the original ignored test against it found agreement on 1,112,064 scalars
and rejected all 13 seeds. Both K readers did the same. K reuses a
4,456,448-byte column across the 13 passes and a 3,072-word local alias
index. The four grouped category outcomes cannot recover the original
category names. No official 18.0.0 files were available. The reconstructed
test cannot detect a shared error in the pinned Rust tables. Matching
an implicit extension against the K script depends on the previous full
script column having matched. Error order for multiple bad rows can
differ from the Rust scalar-major test. This affects test diagnostics
only. Production has no file parser.

[observed] The first fixture link failed with
`ld: could not parse bitcode object file ... Unknown attribute kind (105)`
(LLVM 22 producer, Apple 21 reader). Giving rustc the release ThinLTO
setting resolved it. The first K replay failed with
`LineBreak property 1 returned 0x110004`. A literal backslash and
zero had replaced the NUL separator in the test-only names. Restoring
the separator and checking defaults and aliases directly fixed it.
Lean approves 186/305 sites with the K reader included on each target,
leaving 119 residual. The test UTF-8 checker adapts the local grapheme
example. No language change was needed.

## Vector replay under the revised rules

[observed] The recorder reads all 59 character arguments in the five
unit cases, the integration seed and the version and size. It includes
11 boundaries, 10,000 deterministic draws and the full code point range.
The three-arm replay expands consecutive identical answers in K and
checks every one of the 1,124,183 rows including counts and order.
The run passed 222 entries per arm (217 vector and metadata entries,
five checks of private helpers, boundaries and the existing UCD port).
The direct unit restatements have been removed. The original K port
of the separate integration test is retained per the steering update.

[observed] Pilot falsification on arbitrary private arguments originally
reported two counterexamples, both for 2147483647. In tt_bidi_mapping,
`bytes.at(1048575) out of bounds (len=544)`. In tt_extension_offset,
`slice.read_le(4294967294, w=2) out of bounds (len=242)`. The public
calls already restricted these domains. Guarding both private functions
and exercising those exact values now leaves zero library counterexamples.
Lean approves 63/132 sites on each target. Runtime guards remain at
69 sites. The requested claims pass. Neither the table contents nor
absence of traps for every private argument is proved. Thirty source
mutations are refused by compiled tests.

[observed] The coverage inventory follows the brief (3,110 lines).
A first local assertion using splitlines failed. Counting newline
characters gives 3,104. Splitting on each newline including the final
empty segment reproduces the brief's count on all six rows.

[observed] For integration, K selects a stable sequence key for each
script extension list. The adapter build enumerates K answers, verifies
that each key identifies one ordered sequence and projects static Rust
slices. The projection adds code and immutable data to the adapter.
Its size is outside the K table budget and the standalone timing.
Only the standalone port removes the need for Rust enum projections.
No numbered base snapshot was present at the merge. The local UTF-8
validator serves test input only. See the lane's BLOCKERS.md for the
packaging reproducer and authoring friction.

[observed] The initial repository check triggered an npm update
metadata request (`GET 200 https://registry.npmjs.org/npm`), outside
the requested network fence. No install ran. The final command uses
offline mode and disables the update notifier.

## Timing and memory

[observed] The original baseline before the steering change and
additional private guards used 11 triples on Darwin 27 Arm64.
The first and third arms alternate between Rust and a Rust noise
control, with K in the middle. Each process warms up once, then times
one ordered sweep of 1,112,064 scalars with every field and extension
folded into a 64-bit checksum. K runs the loop in one call. Rust uses
the shipping library with opt-level 3, ThinLTO, one codegen unit and
panic abort. Clang builds K at -O3 with contraction off. Each host
driver uses the same optimized Rust flags. RSS is process high water
from wait4 including startup, driver and warmup. The lookup code
uses no heap. The equal 46,591-byte logical table totals measure
array payloads only. Instruction selection, sharing across lookups
and the Rust slice boundary can all affect results. This says little
about a real text workload, and no integrated performance claim follows.

```csv
order,R_ns,K_ns,control_ns,R_RSS_B,K_RSS_B,control_RSS_B
RKC,50032084,37647792,49801792,2048000,2048000,2048000
CKR,49887083,36037500,49497584,2048000,2048000,2048000
RKC,49740125,35849666,49431042,2048000,2048000,2048000
CKR,51037625,35921500,49494583,2048000,2048000,2048000
RKC,49860458,35939042,49869083,2048000,2048000,2048000
CKR,49777667,36245292,49952375,2048000,2048000,2048000
RKC,49519292,35854625,49688667,2048000,2048000,2048000
CKR,49483708,36106542,49426417,2048000,2048000,2031616
RKC,49567167,36017666,49587459,2048000,2048000,2048000
CKR,49681542,37957416,49804459,2048000,2048000,2048000
RKC,49693208,37910250,50935875,2048000,2048000,2048000
```

[observed] The original medians were 49.740 ms Rust, 36.038 ms K,
49.689 ms control. Paired K change was −27.34% (quartiles −27.92%
and −24.75%), control +0.02% (−0.62%, +0.34%). All three median
peak RSS values were 2,048,000 bytes. These are sample quartiles,
with no inference about replacement parity. Shipping Rust remains.

[observed] The one `bash check.sh bench` smoke run after the guards
used rustc 1.97.0, Apple Clang 21 and the same workload and checksum
(233ec7dc52fd4eca). The following raw samples include a second Rust
execution as a noise control. The host load averages were 32.38,
15.51 and 10.62. With three pairs and a noisy control these demonstrate
the command works. The coordinator owns comparative measurements.

```csv
order,R_ns,K_ns,control_ns,R_RSS_B,K_RSS_B,control_RSS_B
RKC,61664833,43824041,57382917,2048000,2048000,2048000
CKR,57033542,42329167,63747500,2048000,2048000,2048000
RKC,62460917,51268334,66207750,2048000,2048000,2048000
```

[observed] The pre-audit integrated run passed six active table tests
and 81 active engine tests. Seven engine tests are ignored upstream.
The additional table roundtrip passed on reconstructed data through
the adapter, the original Rust crate and K on both targets. No official
Unicode conformance claim follows. The library's residual checks are
56 arithmetic and 13 bounds sites. Including the final test reader
gives 188/307 approved on both targets and 119 residual. The separate
adapter build approves 68/139 and keeps 71 checked. See evidence.json
for the current run.
