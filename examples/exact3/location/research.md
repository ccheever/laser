# Location experiment

Rust is pinned at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The second audit run uses rustc 1.100.1 (20ddd0171 2026-11-25) and Laser
378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe on macOS arm64.
No shipping source or compiler changes are required.

## What ran

The reference passed 32 unit and four integration tests in release,
35 unit and four integration tests in debug. The scratch adapter passed
the same suites and all 40 release tests in exact-route (14, 24 and two).
The three debug-only index tests exercise both declaration orders, every
shape of a nine-bit capture mask and up to 512 rows. The 24 batch vectors
carry the exact overlap and lookup counts plus every matched route name.
The K shape index selects the least populated candidate position by stored
counts, caches shared-literal projections and then checks typed overlaps.
The runtime trie follows literal edges first and retains the failed typed
candidate for its diagnostic. Static domains preserve source-order priority.

The recorder links the unchanged exact-location crate for public browser
answers. To access private fixtures, a second crate root in scratch includes
the original production modules by path with the same private visibility.
The original candidate implementations, case constructors and generators
supply the trial inputs. The recorder builds with debug assertions enabled
for the observed index. The binary file has 164,728 records and 69,553,066
bytes. Its SHA-256 is in evidence.json. The first 1,962 records and 30 additional
entity cases are new. Omitting those records reproduced the round-one
SHA-256 for all 162,736 earlier records in their original order.
The four additional loan probes live in a separate 5,394,436-byte file.

Each record has little-endian u32 operation, redirect status and outcome.
Five length-prefixed byte fields follow in order, carrying input, auxiliary
key, table, answer or detail, and suggested fix. Outcome 0 means success,
12 means absence and 1 through 11 preserve the Reason order. The K comparator
also checks absent versus present-empty results. Projection traces include
pane counts, reversed addresses, typed stack entries and each pop.

| Check | Observed |
|---|---:|
| Optimized native C, -O3 and -ffp-contract=off | 164,728 matched |
| Forced checks, ASan and UBSan, -O0 | 164,728 matched |
| Node, freestanding Wasm with a 1 MiB stack | 164,728 matched |
| Existing K tests on all three arms and separately on Wasm | 43/43 |
| Full browser vectors under laser test | 23,823/23,823 |
| Focused laser test vectors, including 13 browser records | 642/642 |
| Distinct three-arm vectors | 24,452 |
| Lean-approved CheckIr sites, both targets | 2,911/3,476 |
| Residual sites kept checked | 565 |
| Seeded K source mutations refused by an output mismatch | 59/59 |

All 19,999 declared seeds, the 1,848 exhaustive values, all 11 acceptance
values, four codecs, altered encodings, Unicode, binary corruptions, cold
Back and the large root names run in the full native and Wasm set. There
are 1,916 serialized states and 2,603 restore-to-URL answers. A native ABI
probe separately checked 10,000 policy conversions, 1,231 short loans
followed by successful retries, four invalid UTF-8 values and four ordered
callback requests. Each named mutation in oracle/mutate.py compiles with Lean, then runs on
all records of its operation in Wasm. A compile error, trap or capacity
mismatch cannot kill a mutant.

The completed audit run took 8 minutes 34 seconds in one check.sh
invocation from outside the checkout on macOS arm64. The Cargo target
and Laser cache were warm. It groups at most eight URL
comparisons per test, with one fixed array sized for the largest loan in
the group. Every call resets the header. The first mismatch returns the
one-based record ID. The URL pass takes 24 batches with two simultaneous
workers. Evidence joins test counts to the actual IDs in passing source
files and removes overlap between the two passes. Each batch contains
the complete joined implementation, with the existing tests made private.
The original tests run once on their own. The reviewer measured 1,479 seconds on a loaded Linux host for the
round-one revision with 24 URL batches. The expanded revision has no new
Linux timing.

Large-input probes use the original 8,000,000-word native and 6,400,000-word
Wasm initial loans. Before the retry change, 1,048,576 copies of x produced
`trap=0 mismatch=1` on location_of in native and `FAIL 2 0 0 1` and
`FAIL 3 3 0 1` in Wasm. The replay drivers grow only on explicit short
loans. Each matched canonical and location_of at 300,000 and 1,048,576
bytes with one workspace growth per driver. The ABI probes exceed the
Pilot array bound and have no Pilot claim. The adapter checks lengths,
caps its initial allocation, uses fallible reservation and stops doubling
at the u32 limit. A host still needs sufficient address space and memory.
No near-gigabyte run was attempted.

### File sweep

The per-file mutation command is in README.md. The sampled totals and
explanations are in mutation-sweep.tsv and mutation-survivors.tsv.
All 26 implementation files were submitted, including the vendored text
helper and the string-only cases file, for which kmutate found no edit.
The 6,119 committed records allow testing a mutated copy without a Rust
checkout. Each run joins and recompiles its own K. The runner also tries
all 481 loans from 32 to 512 words on a one-owner call, checks private
state and injects synthetic length and failure cases. See AUDIT-RESPONSE.md
for the distinction between sampled refusals and named answer mismatches.

## Evidence limits and ownership

Only the fully covered operation sets can promote a row. URL and redirect
reach rung 3. Entity reaches rung 2 because Rust const fn cannot call the
generated policy binding. The other 19 rows stay at rung 1 even though
many of their calls passed the original integrated tests. The three-arm
suite leaves 140,276 records without Pilot evidence. The whole-corpus
native and sanitizer drivers use the same K comparator as the generated
tests. They cannot establish Pilot parity by themselves.

The diagnostic for the 196,620-byte URL at original vector 24675
(now 27824) used a 983,638-word
fixed test array. It exceeded a 60-second diagnostic deadline in laser test.
The independent five-million-iteration reproducer reports Pilot
`Trap(FuelExhausted)` while both compiled arms succeed. The CLI fixes
the budget at 5,000,000 per test. The measured maximum request across the
corpus was 983,651 words, below the 1,048,576-word fixed-array cap. The
timeout is an observation, not a fuel diagnostic for that specific URL.
Full Pilot coverage remains open. No speed or adoption conclusion follows.

All nine production modules have K counterparts, covering 3,553 Rust
lines. The ten private trial files are tests. Four have K counterparts
for the three alternate spellings and the ticket lifetime model, adding
386 lines of test code. Six trial files and the other three test files
are replayed, covering 2,513 lines. Counts use wc -l. The supplied manifest
included one extra line per file. K does not own the Markdown renderers,
Rust fixtures or representation conversions. The original K tests predate
the revised test policy. New guard tests cover private state, ABI misuse,
allocation, call order and boundary refusals.

The generated ABI lends a mutable word store. K allocates and releases
temporary state by request, owns sorted maps, hash chains, catalogues,
typed numeric and enum conversion, ELV, the traversal stack and the first
refusal. Each byte in the store costs one u32. URL normalization allocates
intermediates. The adapter copies values, rebuilds indices per call and
replays a callback prefix for arbitrary Spelling, web filters and one-shot
redirect hooks. It preserves unmodified Rust tests. Unused original private
helpers in the overlay produce dead-code warnings. The generated ABI and
the std test adapter have no no_std integration claim.

K implements the portion of serde used by Reason as ordered unit-variant
names and ordinal tags, with the request protocol reserving zero for success.
The display vectors check all 11 spellings and the detail and fix. The Rust
adapter retains the derived Serde traits and const policy methods. There is
no generic serializer framework in this library.

## Shared helpers and authoring

There is no Exact3 workspace dependency. Base snapshot 001 supplies
vendor/base/001/text.lsrk unchanged, SHA-256
bd2ec48f8c864cb320dd677ed9525b14764567256acb38f4e75a8428edd3e5cc.
The boundary uses base_validate. The word store needs its own scalar decoder
for lossy percent-decoding and ELV field checks. Other local helpers include
ordered linked maps, shape and trie buckets, decimal conversion, UTF-8
ordering and whitespace, percent coding and little-endian numbers. Snapshot
001's Arena vector needs a hosted target. This implementation shares a
freestanding store across native and Wasm.

The new integer-only public record import does not remove a join here.
The graph shares private helpers and opaque checked offsets, with no
duplicate plain record declaration. The build expands tabs only in the
scratch join to combine the base snapshot with two-space sources. Fixed
argument labels make nested store reads verbose. Function-valued loop bounds
and a short-circuit trim condition initially failed Lean cutpoint checking.
Hoisting bounds and putting a guard inside the loop removed those failures.
Pilot copies large edit and read views. The evidence generator measures
actual peak words before sizing a test.

## Failures encountered

- Before the legacy fix the native comparison reported
  `FAIL #0 op=25 trap=0 mismatch=3 raw=/nope` and
  `expected=5 home actual=0`. There were 119 mismatches over 20,767 calls.
  The corrected implementation matched all 20,767.
- In a development run, guard tests with inline array indexing left the
  verifier repeatedly evaluating zero-argument functions. I stopped that
  run after over three minutes in verification (exit 143). Each test now
  lends its fixed workspace to a helper that runs the same assertions.
  The full joined source verified in under one second in isolation.

- The mutation sweep uncovered an additional arithmetic boundary in
  loc_join_query. With path length zero and payload length 1,431,655,765,
  the old expression evaluated 4,294,967,293 minus three times the
  payload. A scalar reproducer gave `Trap(Overflow)` with `-2 outside
  Scalar(U32)` in Pilot and trap 2 on both compiled arms. I stopped an
  intermediate check during focused replay to include the fix. The new
  loc_query_fits adds both separators in u64 before checking the u32 limit.
  Its test covers the last representable size and the first excessive one
  without constructing a multi-gigabyte buffer.
- The first portable link omitted the proc-macro directory and failed with
  `E0463: can't find crate for exact_location`. The linker now includes the
  dynamic libraries in Cargo's artifact list.
- Removing the overflow guard alone caused a checked arithmetic trap,
  `FAIL 4 13 2 0`. The audit mutation wraps arithmetic. The seeded m07
  now uses wrapping multiplication and addition, so the gate requires a
  real result mismatch.

- Initial SDK linker output included `unknown target arm64e.x1-macos`.
  The caller supplied the Command Line Tools 26.5 SDK via SDKROOT. Apple ar rejected
  `illegal option -- D`. Compiling emitted C and using ar rcs works.
- Rustc outside the reference toolchain returned E0514. Missing dependency
  paths gave E0463 and the system linker returned `Unknown attribute kind
  (105)` for LLVM 23 bitcode. The adapter's first dependent build reported
  `error[E0463]: can't find crate for exact_location`. Pinned rustc, thin
  LTO and a dependency search path for the binding fixed the links.
- An early differential run matched 98,096 of 158,407 records, failing
  60,311 unimplemented spellings. First failure was record 64990, operation
  40, mismatch 7. The declaration pass first missed 95 and then 27 cases
  per mode. Preserving the empty name of an invalid parent and traversing
  the actual ancestor chain restored Rust refusal precedence.
- The default Wasm stack produced `RuntimeError: memory access out of bounds`
  on test_loc_root. The 1 MiB stack passed. The first generated sample
  reported `FAIL test_loc_vector_65054: pilot=Ok(1)` and 57/58. Both
  compiled arms also returned 1. The guessed workspace was too short.
  Measured sizing passed 58/58 and the later expanded groups.
- The first benchmark link stopped before executing with
  `the crate exact_location requires panic strategy abort which is
  incompatible with this crate's strategy of unwind`. The direct Rust
  drivers now use panic=abort. Only one workload execution took place.

## Single workload from the initial port

`bash check.sh bench` checks four incoming locations and alternates the
execution order of optimized Rust and native K. Each sample covers 20,000
location_of calls and returns 355,000 bytes. These are raw nanoseconds on a
shared machine.

| Pair | Rust ns | K ns |
|---|---:|---:|
| 1 | 11,236,333 | 9,391,917 |
| 2 | 9,747,000 | 8,979,375 |
| 3 | 9,506,833 | 9,428,209 |

K used 1,812, 556, 1,032 and 684 bytes of its reusable 8,192-byte loan.
Combined maximum resident size was 2,539,520 bytes and peak memory footprint
was 1,753,496 bytes. The driver compares results before timing, then consumes
the K span length in the loop. Rust materializes and drops an owned String.
The figures exclude copying a K result into a Rust String. There is no
per-language RSS measurement.
