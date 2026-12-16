# Response to the independent audits

## Round 3

The reviewer confirmed all eleven source rows at rung 3. The two
findings concerned what the tests could detect. No production K
algorithm or coverage status changed. The current [report](REPORT.md)
and [receipt](evidence.json) record the Linux rerun.

### F1. Does each answer depend on the result from K?

A call counter alone accepted Q1a. The probe now replays each native
entry with the same arguments and changes one successful K output
before the adapter reads it. It flips a flag, changes a tag or supplies
another decodable payload, skipping intermediate pack operations.
The public answer must differ. A control that makes the call and then
returns the cached correct answer must fail that comparison. The
existing early-return control still checks that execution reached K.
The normal result goes through the stock comparison in either case.

The two const methods also receive valid replacement Wasm bodies that
store the opposite tag, in addition to the existing trap probes. The
driver requires both refusal sets to equal the generated entry set.
See the entries, discard, bypass and const_probes lists in the receipt.
The native probe samples the first successful call per entry per thread.
It cannot prove data dependence for every branch of an entry.

* Q1a in a scratch copy called pa_scans and substituted the exact stock
  instruction scan in tools::sends. The integrated check exited 1
  at bridge with "discarded K output in lib::sends:1".
* Q1b returned true from production without calling K. The focused
  adapted_limits run failed with "K bypass in delivery::production:1".

### F2. Which fixed vectors reject the two surviving mutations?

Both faults passed the previous Pilot corpus. The new vectors come
from the stock Rust crate and run in the K-only replay. I also ran each
new case alone against its corresponding fault. Indices below start at
zero and count the answer file before the panic file is appended.

| Mutation | New controls and results |
|---|---|
| M1 raises the heap-sort shortcut from two to three | Scans 62, 63 and 66 cover zero, one and three slots and still pass. Case 64 loads 1 then 0 and requires [Slot(0), Slot(1)]. Case 65 loads 3 twice and requires [Slot(3)]. Both independently reject the fault. |
| M2 shrinks the AVL path from 48 to eight links | Surface 105–108 insert 255 and 256 zero-padded sorted keys through both decode modes. They still pass. Cases 109 and 110 each insert 257 keys and trap at link index eight in the mutant. The original K returns the expected answer bytes. |

The permanent table also seeds M3 through M7 for the receipt limit,
grid column divisor, heap child boundary, duplicate rejection and
shape depth. The two affected kmutate samples rejected 76 of 80 faults
with no timeouts. All four survivors passed the additional Wasm replay.
Their individual explanations remain in mutation-survivors.tsv.
The current input hashes cover the compiler pin, all vendors, K,
private tests, vectors and replay code. The other 25 samples retain
their historical source revisions and pins. I reproduced all 27
digests from those revisions and the current archive. Scratch changes
to the compiler pin, vendor, K, test, vector, Pilot harness and mutation
script each invalidated the current sample.

### F3. Reproducibility and scaling

The independent reviewer reproduced the previous Linux receipt on
macOS arm64 with Wasm. They observed zero differences on four million
generated JSON inputs and 59 edge cases, including 200,000 keys and
a duplicate separated by 100,000 keys. Those are independent results
for the reviewed revision. The new checks ran on Linux x86-64.
The local base copies still match all six files in 007. The check
uses the newest snapshot by content even if a later directory has
identical bytes. I tested a scratch snapshot named 008 with identical
content, then added a newline to its text.lsrk. The first passed and
the second failed the content check.

### Additional checks from the coordinator

* The adapter caps final loan growth at u32::MAX. An arithmetic test
  checks 1 GiB, 2 GiB and the last representable length without huge
  allocations. The packed request must fit one portable slice.
* The build pairs the checked-grid operation with the Rust overflow
  setting. Five grid inputs compare the original and adapted libraries
  with overflow checking on and debug assertions off, then vice versa.
  Both APIs borrow their inputs and publish no state after panic.
* No float min/max tie or platform math binding applies. Stock Cargo
  passed every test. Its successful test names are compared with the
  original test modules on the K adapter. The extra loan test is counted
  separately. Each Rust file has exactly one coverage row.

## Rounds 1 and 2

The following sections retain the earlier findings and fixes. “Later”
refers to round 2 and “earlier” to round 1.

## Adapter calls and ownership

**Later F1, earlier F5, Q1 and Q2, R9 and R10.** The previous oracle
could detect a wrong answer but accepted the reviewers' two correct
Rust replacements. The generated wrapper surrounds each native entry and Default
implementation before appending any tests. The two const methods use
separate Wasm execution probes, explained below.
A per-thread count increments after a call to a K analysis entry.
Packing a request or calling the size preflight cannot increment it.
A normal return with no increment fails with the entry name.

The probe build also injects an early return of the correct answer
into each wrapper. Every such invocation must be rejected by the same
counter check. The driver requires equality between the instrumented
entry set and the observed bypass rejections. This covers 65 native
entries and two Wasm entries.
A separate scratch rerun of the two exact stock substitutions failed
with `K bypass in device::is_device_line:0` and `K bypass in lib::sends:1`.
The guard detects omitted calls. A call alone cannot establish that its
result matters, so the byte comparisons and negative K tests remain.

The adapter converts input representations, lends storage, retries
short loans and rebuilds typed results. Rust supplies existing public
types, presentation traits and backing allocations. K owns the parsing,
ordering, shape checks, error selection and answer bytes. The generator
rejects serialization derives in the declarations it copies. The tool
input is already a serde_json::Value at the public Rust boundary.
No socket, thread, clock or file implementation is delegated by this API.

## Missing mutation coverage

**Later F2, earlier F2, R5 and R12.** The following changes are permanent
in the replay, with negative tests in oracle/mutations.tsv.

| Reviewer case | Check |
|---|---|
| P11 and M11, depth 64 | Nested Each regions at depths 62 through 65 with shallow and far LoadItem operands compare the complete input set, mask and opaque flag. Changing the shift guard to greater than 64 fails. |
| B4, canvas maximum | The values suite now compares the K u64 limit with Rust's public constant. The native boundary driver also compares the exported tables and constants, including the canvas limit. |
| B1 and M01, surface and compatibility limits | The Rust generator builds actual texts at limit minus one, limit and limit plus one. Compact K and Wasm cases call the same size predicates as decode and production. Native integration additionally processes the full texts at 16 MiB and 1 MiB. |
| B2, hex digit g | Delivery includes valid escaped f and malformed g in the id. Accepting g changes the compatibility result. |
| B3 and M06 | See the last two rows of mutation-survivors.tsv for the strict JSON precondition and all-ones shift identity. |

The combined kmutate survey covers all 27 local implementation files.
It seeded 861 changes, rejected 840 and timed out on none. The per-file
table retains the original compiler pin for each unchanged source.
The two authority files were tested again with Update 7, followed by
the two vector changes described above.
The remaining 21 have individual equivalence arguments. The additional
tests cover a longer trust token, empty store fallback, AVL height on
a left-heavy subtree, missing data and short loans. Trap probes reached
all 146 local functions. This campaign samples mutations. It provides
no proof that every possible change would fail.

## Shared code and portable checks

**Later F3 and F5, earlier F1, Q5, R1–R4, R6–R8 and R13.**

* The old JSON, number and text copies were stale. The six required
  base files now match snapshot 007, including fields, radix and pull.
  Each run prints and records every matching snapshot and requires the
  newest one. An edited text.lsrk in a scratch copy failed with zero
  matches before compilation.
* Cargo runs offline and locked. Its artifact messages supply the exact
  library paths. The check disables release LTO, avoids Python 3.10's
  strict zip and checks field counts explicitly. Python 3.9 grammar
  validation passed. Execution here used Linux x86-64.
* The tests compare the host's actual stock and replacement test-name
  lists. The count comes from the run. The duplicate and missing-name
  guard now checks every assembled suite and both library links.
  Deliberate duplicate and missing references both failed validation.
  Every positive and negative Laser test checks the version 2 report for
  the requested path and completed entry. A timeout is never a pass.
* The new receipt identifies the compiler from the environment, records
  the executable digest and rustc version and measures the Lean sites.
  The coverage check compares all eleven file names and newline counts
  to the pinned Rust tree. There are no separate Rust test files.
* The device-line comparison enumerates every Unicode scalar as a
  possible whitespace prefix against the pinned Rust implementation.
  No platform transcendental or libm function is needed.

## Scaling and overflow

**Later F4, earlier F3, Q4 and R12.** An AVL index in reader.lsrk
replaces the duplicate-key and field linear searches. The sibling
chain preserves document order. For row dependencies K now appends
compact keys, heap-sorts once and deduplicates in place. The measured
checks compare both implementations on 2,000 through 64,000 distinct
object keys with and without a duplicate at the end, and 1,000 through
16,000 descending slot loads. The raw times are in the generator output.
Timings on this shared host are observations, not pass thresholds.

**Later F6, earlier F4, R4 and R12.** The release regressions were
captured before the fix. At 65,536 by 65,536 with gap 1, K returned
PA_LIMIT where Rust gave a gap diagnostic. At 65,537 by 4,294,901,761
with gap 0, Rust returned an empty grid. A release multiply now tests
the low word for the shortcut and uses the full product to enumerate
cells. The debug operation still reports checked overflow, which the
adapter maps to panic. The panic oracle compares the category. It
does not require equal Rust panic text.

A u64 offset and 1,024-cell pages remove the previous 134,217,727-cell
output cutoff. K checks the old cutoff and its successor with short
loans, then reads the final two cells and rejects an invalid cursor.
The native comparison checks every coordinate at 1,023, 1,024, 1,025
and 2,051 cells. No multi-gigabyte Vec was allocated. Callers still
need storage for their final result. NaN grid results compare by class.
Every other coordinate compares bit for bit, including signed zeros.

## Generated comparisons

**Later F5, earlier F5, Q3 and R11.** oracle/generated.rs links the
stock release library and the K adapter side by side. Each of a million
seeded rounds exercises the following entry points. Assertions include
the offending input and round. The generator runs inside the full check.

| Inputs | Comparisons |
|---|---|
| Compatibility receipts with nested, escaped and repeated keys, malformed strings, controls, numbers, whitespace, truncation, store and executors | production, refuse_analysis, development_admitted, with_compat |
| Multiline device specs with Unicode whitespace, CRLF, repeated grants, conflicting purposes, quotes and unknown names | is_device_line, device_grants, granted, keeps_no_answers, permissions_policy |
| Surface records with missing and duplicate keys, escaped keys, nested arrays, malformed numbers and scalar values | decode, decode_published, answer |
| Typed JSON values, nested lists, records and options with large integers, floats and unusual keys | tools::check, including diagnostic text |
| Literal arguments and placeholder payloads with all tag bytes, bad UTF-8, nested values, truncation and trailing bytes | surface_name, resource_placeholder |
| Selected and full code streams with field comparisons, sends, loads, malformed endings and varying lengths | tools::sends, rows::repeated, row_dependencies, Reads::of_codes, Reads::of |
| Valid and unknown words | orientation::types and Posture::from_keyword |

A separate seeded float comparison covers each size, ratio, keyboard
height, gap and comparison operand. It includes signed zeros, infinities,
NaNs and positive and negative subnormals. Grid outputs and viewport
fields preserve non-NaN bits. The comparison and media predicates cover
all six comparison operators.

## Const API

**Later F6 and earlier F6.** The previous adapter used direct Rust tag
construction and inspection in a separate const build. Stable Rust
rejected calling the native K export inside a const function with E0015.
The new adapter uses one implementation for both evaluation contexts.

The K development link supplies pa_development_linked. Both links supply
pa_authority. At build time the check extracts the compiled Wasm
function bodies by export name without evaluating them. Both const
methods run these instructions through the same small interpreter.
The development constructor stays absent from production. Native K
continues to decide admission. There is no Rust policy branch or
build-time lookup table of results.

* The same rlib supplies the full Rust replay, the generated comparison
  and the consumer with genuine const declarations and runtime calls.
* Node executes the original modules on all byte tags and three wide
  values. The test compares these results with the interpreter and
  checks the linked constructor separately.
* A trap in the compiled body proves runtime entry. The probe replaces
  each method with its direct Rust answer and requires detection of the
  missing trap. Inserting each replacement into the genuine method in a
  separate scratch run also caused the probe to exit 101.
* The K-only replay covers both tags, the production link and the
  development link. The additional inverted predicate must fail the
  delivery suite. Both changed K files rejected every kmutate seed.
