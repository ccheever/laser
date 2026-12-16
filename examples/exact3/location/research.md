# Location experiment

Rust is pinned at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The fourth run uses rustc 1.100.1 (20ddd0171 2026-11-25) and Laser
3214567e49a7c269f30b969994aa3e2fde1541a2 (update 7) on macOS arm64.
No shipping source or compiler changes are required. Round four, at the
end of this document, finishes model.rs.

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
for the observed index. The binary file has 164,836 records and 69,576,104
bytes. Its SHA-256 is in evidence.json. The first 2,070 records are the
round-two (1,962) and round-three (108) additions.
The four additional loan probes live in a separate 5,394,436-byte file.

Each record has little-endian u32 operation, redirect status and outcome.
Five length-prefixed byte fields follow in order, carrying input, auxiliary
key, table, answer or detail, and suggested fix. Outcome 0 means success,
12 means absence and 1 through 11 preserve the Reason order. The K comparator
also checks absent versus present-empty results. Projection traces include
pane counts, reversed addresses, typed stack entries and each pop.

| Check | Observed |
|---|---:|
| Optimized native C, -O3 and -ffp-contract=off | 164,836 matched |
| Forced checks, ASan and UBSan, -O0 | 164,836 matched |
| Node, freestanding Wasm with a 1 MiB stack | 164,836 matched |
| K tests on all three arms and separately on Wasm | 50/50 |
| Full browser vectors under laser test | 23,823/23,823 |
| Focused laser test vectors, including 13 browser records | 748/748 |
| Distinct three-arm vectors | 24,558 |
| Lean-approved CheckIr sites, both targets | 3,191/3,771 |
| Residual sites kept checked | 580 |
| Seeded K source mutations refused by an output mismatch | 65/65 |
| Generated declared and entity cases against Rust, native | 9,000,000 matched |
| Generated URL, wire, stored and typed-table cases against Rust, native | 26,000,000 matched |
| Generated model tables, values and Reason serde cases against Rust, native | 11,000,011 matched |
| Skip-K seeds refused by the integrated suites | 4/4 |

The declared generator draws a million cases for each of nine entry
points on generated tables. It compared 808,935 successes and 8,191,065
refusals. The URL generator draws a million for each of eleven URL
functions, two byte readers and thirteen typed-table calls. The typed
calls use four fixed tables, and 3,348,415 of those 13,000,000 cases
returned a value. Neither generator runs on the forced or Wasm builds.

All 19,999 declared seeds, the 1,848 exhaustive values, all 11 acceptance
values, four codecs, altered encodings, Unicode, binary corruptions, cold
Back and the large root names run in the full native and Wasm set. There
are 1,921 serialized states and 2,614 restore-to-URL answers. A native ABI
probe separately checked 10,000 policy conversions, 1,231 short loans
followed by successful retries, four invalid UTF-8 values and four ordered
callback requests. Each named mutation in oracle/mutate.py compiles with Lean, then runs on
all records of its operation in Wasm. A compile error, trap or capacity
mismatch cannot kill a mutant.

The round-four run (scratch/check-final3.log, 19:46:29 to 20:01:05
Pacific on 2026-12-15, commit e977d48c28, joined K 8cde62ee) took 14
minutes 36 seconds and exited 0. The completed third run took 13 minutes
34 seconds in one check.sh invocation on macOS arm64, of which the two
generators took about four.
The Cargo target and Laser cache were warm. The round-two run took 8
minutes 34 seconds. It groups at most eight URL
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
The 6,232 committed records allow testing a mutated copy without a Rust
checkout. Each run joins and recompiles its own K. The runner also tries
all 481 loans from 32 to 512 words on a one-owner call, checks private
state and injects synthetic length and failure cases. See AUDIT-RESPONSE.md
for the distinction between sampled refusals and named answer mismatches.
The round-three sweep used `--max 40 --seed 1` and ran twice. The
compiler binary was replaced by 91ed8193 while the first pass was
running, so that pass mixes two compilers. The second pass ran wholly at
91ed8193 after the full check. Both gave 997 changes, 970 refusals, no
timeout and 27 survivors, with the same verdict on every change.

## Evidence limits and ownership

Only the fully covered operation sets can promote a row. URL and redirect
reach rung 3. Entity reaches rung 2 because Rust const fn cannot call the
generated policy binding. The other 19 rows stay at rung 1 even though
many of their calls passed the original integrated tests. The three-arm
suite leaves 140,278 records without Pilot evidence. The whole-corpus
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

All nine production modules have K counterparts and all nine are
complete, covering 3,553 Rust lines. `model.rs` (1,394 lines) became
complete in round four. The ten private trial files are tests. Four have K counterparts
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

K implements what serde's derive generates for Reason (serde.lsrk): the
type name, variant index and variant name given to serialize_unit_variant,
and the identifier visitor for text, bytes, unsigned and signed integers
with serde's exact refusal messages, including String::from_utf8_lossy for
bytes. The adapter replaces the derive with Serialize and Deserialize impls
that only convert K's reply; serde's own Formatter-based messages for other
visitor methods (booleans, floats and so on) are not reached by any format
Exact3 uses and stay serde's. The Rust adapter retains the const policy
methods. There is no generic serializer framework in this library.

## Shared helpers and authoring

There is no Exact3 workspace dependency. Base snapshot 006 supplies
vendor/base/text.lsrk unchanged, SHA-256
dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866.
The check compares it with the newest snapshot on every run. Earlier
revisions vendored snapshot 001.
The boundary uses base_validate. The word store needs its own scalar decoder
for lossy percent-decoding and ELV field checks. Other local helpers include
ordered linked maps, shape and trie buckets, decimal conversion, UTF-8
ordering and whitespace, percent coding and little-endian numbers. The
base Arena vector needs a hosted target. This implementation shares a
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

- Round three: the reviewer's five declared inputs, recorded as vectors
  and replayed on the unfixed K, gave `vectors 164729 matched 17 failed`
  across operations 25 to 29, for example
  `FAIL #1963 op=25 ... expected=1 detail actual=5 item`. After the
  changes listed in AUDIT-RESPONSE.md all 164,836 match.
- Rust panics at model.rs:638 (`&pattern[1..]`) on a live declared row
  with an empty pattern and static pages. The declared generator clears
  the pages for that row, so K is not compared on it.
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
  Earlier runs set SDKROOT by hand. The check now finds the Command Line
  Tools macOS 26 SDK through pkgutil. Apple ar rejected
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

## Round four: model.rs on generated typed tables

Compiler 3214567e (update 7). The merge of origin/port/exact3 brought it;
the crate directory did not change in that merge.

### Rerun before changes

The whole check ran on the unchanged K at 18:11 Pacific (joined K
e3f64d23, the hash of the third round). It exited 1. Every Rust suite,
the three replays of 164,836 vectors, the loan probes, the ABI probe,
9,000,000 declared and 26,000,000 URL cases, 65 named Wasm mutations, the
adapter suites and three skip-K seeds passed. `laser test` produced no
result: its native link failed with
`ld64.lld: error: could not load TAPI file at .../MacOSX27.sdk/usr/lib/libm.tbd: malformed file`,
so the K tests and both Pilot batch passes did not run. An earlier run
on the same compiler and K, by the previous session at 17:00, passed them
(44/44). The cause is the host toolchain, not K: Homebrew clang 23 reads
`/opt/homebrew/etc/clang/arm64-apple-darwin27.cfg`, whose
`-isysroot .../MacOSX27.sdk` overrides `SDKROOT`, and the pinned linker
cannot read that SDK's stubs. `SDKROOT=...MacOSX26.sdk clang -###` still
links against MacOSX27. My shell reaches Homebrew clang first on PATH.
check.sh now wraps Homebrew clang for every non-Wasm compile with
`--no-default-config -isysroot "$SDKROOT"`; a one-test file then passed
`1/1 (Native -O3 == ASan/UBSan == Pilot)`. The full rerun after the
changes below used the wrapper.

Lean approval at 3214567e on the unchanged K was 3,011 of 3,584 sites
(one more than at 91ed8193).

### What moved from Rust to K

- The serde derive of Reason. Rust's `#[derive(serde::Serialize,
  serde::Deserialize)]` produced the names, the indices and the refusal
  text; the adapter now has impls whose names, indices and messages come
  from K (interface operations 93 to 97). An adapter test binary
  (`k_reason_serde`) drives them through serde's own `StrDeserializer`
  and `U32Deserializer` and a capturing serializer, and the fourth skip-K
  seed requires it to fail without K.
- Nothing else moved in storage: Rust still lends the caller's `Route`
  rows and keeps the table frame string between calls, and K rebuilds and
  checks the index in each request, as before.

### The model generator

oracle/fuzz_model.rs is part of a binary whose crate root is the
unmodified location source built with debug assertions and unwinding
(only `forbid(unsafe_code)` is dropped, because the K binding calls C).
Debug assertions give `Routes::observed` and `path_visits`; unwinding
lets it count Rust panics. It generates tables of one to six rows from
valid and invalid names, literals, captures, parameter names, enum
variant sets, outlet names and page values. Half the tables use only
well-formed tokens, and some of those are repaired toward acceptance
(contexts that may be contexts, default contexts without required
parameters, earlier parents with their required parameters repeated,
one row nested in its own outlets). Values are built on two accepted
tables and validated on both. Each entry point gets a million cases.

| Entry point | Cases | Answered | Refused |
|---|---:|---:|---:|
| Routes::new | 1,000,000 | 116,235 | 883,765 |
| Routes::with_static_pages | 1,000,000 | 90,915 | 909,085 |
| Routes::observed, lookups, path_visits | 1,000,000 | 43,826 | 956,174 |
| check_path_patterns | 1,000,000 | 735,705 | 264,295 |
| Routes::destination | 1,000,000 | 492,493 | 507,507 |
| Routes::location | 1,000,000 | 248,258 | 751,742 |
| Routes::validate | 1,000,000 | 93,651 | 906,349 |
| Reason serialize | 11 | 11 | 0 |
| Reason from text | 1,000,000 | 104,118 | 895,882 |
| Reason from bytes | 1,000,000 | 15,418 | 984,582 |
| Reason from u64 | 1,000,000 | 228,827 | 771,173 |
| Reason from i64 | 1,000,000 | 0 | 1,000,000 |

Serde's derive refuses every signed identifier, so i64 has no answer by
design. The location refusals include 8-level and 64-destination limits.
The run took 2 minutes 37 seconds alone on the loaded host.

### What it found

Four K defects, each fixed, each with a guard test on both sides
(tests.lsrk) and recorded here with the first input that showed it:

1. An outlet place named `M` or `C`. Rust refuses the row (`M` is not an
   identifier); K read the framed name as Main or Context and refused a
   later row. `rust=Err("Table", "x_1", ...) k=Err("Table", "home", ...)`.
   The place list is now parsed by loc_place_fields, which keeps such a
   name as an invalid outlet. The adapter frame now escapes outlet places.
2. A parent of `Some("")`. Rust looks the empty name up; K treated it as
   no parent. `rust=Err("Table", "page", ...) k=Err("Table", "", ...)`.
   An absent parent is now 0 and a framed empty name is looked up.
3. A page map whose names match no row. Rust then checks static paths
   and does not stop at the first matching row in lookups, so the
   observed lookup count differs: `rust=Ok("8 11 [...]") k=Ok("8 9 [...]")`.
   The adapter frame dropped such entries. It now ends with a `*` line
   for any non-empty map, which sets K's page flag.
4. Limits on a typed tree. K refused `Limit` while reading a value past
   64 destinations or 8 levels; Rust meets those limits in preorder,
   after the refusals of earlier nodes. 3,641 of 200,000 location cases
   differed, for example `rust=Err("Placement", "9", ...)` against
   `k=Err("Limit", "location tree", ...)`. A typed value is now read
   whole and loc_validate applies the limits in preorder. The guard test
   test_loc_depth_boundary asserted the old read-time refusal; its
   assertion now states the corrected rule and its other side is kept.

One Rust panic class, not compared: Routes::checked validates a default
context with `destination(context, {})` before the context's own row is
checked. When that row has static pages and an empty pattern, or one
whose first character is multi-byte, `parts()` panics at model.rs:638
(`start byte index 1 is out of bounds`). 4 of the million
with_static_pages tables reach it; K refuses each with `Table`. The
declared generator's known case (a live declared row with an empty
pattern and pages) is the same line.

### Friction

- Interface operation 85 was the guard tests' example of an unassigned
  operation. The serde operations first took 85 to 89 and broke
  test_loc_call_context; they now use 93 to 97.
- loc_reason_names built serde's list by repeated concatenation, which
  needed more than the 4,096-word test arena. It now allocates the
  names and emits the list once.

### Mutation sweep of the edited files

Same command and seed (`--jobs 2 --max 40 --seed 1`), at 3214567e, on
the six files edited this round; the other twenty keep their 91ed8193
result. The first pass left 22 survivors: 10 in serde.lsrk, 6 in
interface.lsrk, 3 in model.lsrk, 2 in restore.lsrk, 1 in table.lsrk.
Seven of the serde ones were inside test_loc_reason_serde, which then
lived in serde.lsrk; it moved to tests.lsrk, where the other tests are.
Fourteen pointed at real gaps in what the sweep runner exercises (it
replays records through loc_run and calls loc_call only for 56 and 72):
the forwarding of operations below 50, the UTF-8 refusal before
operation 54, operations 77 and 79, loc_stack beyond one pane, the row
index slot table.lsrk writes, non-identifier enum variants, outlet
places that are not identifiers (Rust's `identifier` is lowercase,
digits and `-`, so `X` is refused and `9` accepted), a short
little-endian index, and an index of 2^63 or more printed unsigned. Two
new tests (test_loc_interface_forwarding, test_loc_variant_and_outlet_names)
cover them; their Rust answers come from scratch/probe-visits/sweep.rs
and the model.rs `identifier` function. After them, 1,037 changes over
26 files: 1,008 refused, no timeout, 29 survivors, each explained in
mutation-survivors.tsv. The seven new survivors are equivalent on the
inputs Rust can send, or (restore.lsrk:51) argued from the code.

### Timing baseline

Named before measuring: W1 `location_of` (the earlier workload), W2
`Routes::new` on a fixed four-row table with an outlet, a context, an
enum and a modal (K: operation 66 on the same table frame, held by
Rust as the adapter holds it), W3 Reason deserialization from text over
the eleven names and one unknown (Rust: the serde derive through
`StrDeserializer`; K: operation 94 through loc_call). Timing rule:
20,000 calls per sample, Rust and K once each per round in alternating
order, 11 rounds, results compared before timing, median of the
per-round K/Rust ratio with its range. The noise control times Rust in
both slots. Optimized Rust with panic=abort and thin LTO against K at
-O3, same host, same inputs (oracle/bench.rs, `bash check.sh bench`).
The host's load average was 30 to 33 throughout. Three runs:

| Workload | Median ns per call, Rust / K (runs 1, 2, 3) | K/Rust median ratio (range) |
|---|---|---|
| W1 location_of | 700/620, 563/522, 582/576 | 0.858 (0.70–1.35), 0.911 (0.84–1.08), 1.067 (0.82–5.24) |
| control Rust/Rust | 581/536, 593/571, 657/571 | 1.006 (0.83–1.12), 0.990 (0.90–1.19), 0.970 (0.65–1.66) |
| W2 Routes::new | 1,501/4,026, 1,387/3,548, 1,392/3,426 | 2.777 (1.96–3.60), 2.510 (2.18–2.70), 2.507 (1.81–3.44) |
| W3 Reason deserialize | 27/313, 27/264, 30/264 | 11.325 (4.27–15.81), 9.166 (7.97–11.19), 8.217 (4.10–10.24) |

Raw per-round nanoseconds are in scratch/bench-u7.log, bench-u7-2.log
and bench-u7-3.log. K used 5,720 bytes of its loan for W2 and 3,436 for
W3. The whole process peaked at 3,096,576 bytes resident and 2,130,328
bytes footprint; there is no per-language memory figure, and Rust's
allocations are not counted separately.

W1 is inconclusive: its ratio range crosses 1 in every run, and so does
the control's. W2 and W3 are losses well outside the control's range.
Rust stays in place for both. Where the cost is [inferred] from the
code, not profiled:

- W2: K parses and percent-decodes the text frame and rebuilds and
  checks the index on every request. Rust checks borrowed typed rows.
  Boundary (frame parsing) and algorithm are not separated.
- W3: Rust's derive matches a short string. K's call clears 32 header
  words, copies the input into the word store one word per byte, builds
  an empty table (loc_call runs loc_table for every operation of 50 or
  more), compares names, and for the unknown name builds serde's list.

Candidates for the optimization pass, none tried: a library fix that
dispatches operations 93 to 97 before loc_table; a byte view the
callee can read without copying into u32 words; and a compiler
lowering of a match over constant byte strings to a length switch. W2
needs the table to persist between calls, which the current
reinitialize-per-call protocol forbids; that is a protocol change, not
a K change.

