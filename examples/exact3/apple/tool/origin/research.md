# Apple origin qualification

**Type** Research
**Status** Experimental, retain shipping Rust
**Systems** Exact3, Compiler, Interop
**Author** Codex
**Date** 2026-12-15

## Question and decision

Can the Apple tool move account selection and product qualification to
K while preserving the original failure order and keeping the build cost
at or below optimized Rust? The portable decisions agree on the measured
cases. Both named timing comparisons regress. The outer product still
needs providers and an owner across calls. Retain Rust.

## Correctness and ownership

[Observed] The private harness in scratch calls the pinned implementations
beside their test helpers. It obtains the original fixtures, manifest,
plan and envelope. The 342 rows include 40 sign-in records, 45 source
ranges, 40 startup outputs and 84 argument lists. Some rows project
provider replies, enum codes or individual helpers. A command row uses
the Rust archive and flags helpers without launching device Cargo.
The counts measure comparisons, not distinct upstream tests.

[Observed] The K byte writers count using u64. The replay first submits a
zero-length window for each nonempty result and checks the exact retry.
Both the secret's initial grant and later nonadjacent repetitions survive.
The earlier draft of the test driver missed the field policy bit on a
submit callback. The original returned the extra refusal. Reading the
provider's actual predicate restored agreement without changing Rust.

[Observed] Eight state tests check private publication, malformed UTF-8
and cut tables, provider order, account and build choices, entitlement
completion, link and archive failures. The 350 tests passed on optimized
native, checked sanitizer, Pilot and Wasm. Native Lean approved 356 of
452 sites, the 227-source join 7,600 of 12,405, and the Wasm test image
2,117 of 2,213. The remaining checks stay enabled. The seeded native
driver ran a million inputs per query. Record and range call extracted
original bodies with projected data types. Identifier and probe compare
against projected predicates. The run saw 906,673 record refusals.

[Observed] An early simultaneous fault changed 67 outcomes among 293.
It could conceal interactions. The final bounded kmutate run seeded at
most three individual faults per production file, 17 in total. All were
refused. A separate change to an asset name exercises the constants file.
A third campaign altered each of the 29 public origin functions in
its own Wasm build. All 29 compiled and a replay test rejected each
change. See faults.json for the first failing test per entry.
The earlier equivalent change to the range comparison disappeared with
the switch to the published Contract code. These samples cannot establish
exhaustive branch coverage.

[Observed] The joined bridge calls selection for original envelope bytes,
the registry, native views, alerts, field submission, key handlers,
completion, field policy, separator keys and the drawer request. Selection
supplies its projection and the caller retains raw storage. The symbol
provider reads live map entries. The group does not claim these bodies.
The 16 single-method Rust fallbacks run only in the negative overlay.
All kept their original test green and removed their required entry.
The 42 additional checks remove a trace key from captured data. They
check the observer only. Seven product entries missing from the focused
upstream run occur in the supplemental linked fixture. The latter compares
342 rows plus 32 successful and four rejected archive requests on both
arms. Only the external device Cargo completion is supplied in the 36
additional cases. Physical linking and host cancellation remain open.

## Dependencies and friction

[Observed] The vendored 007 text, kernel/style debug data, byte writer
and Contract CLI edits/span are unchanged. The group joins private
providers in scratch using the lead's projection. The earlier local
column calculation was deleted. A maximal source length can make a
valid packed range collide with the absence marker. The bridge uses
the provider's independent status and pair directly at that length.
No allocation of a four-gigabyte fixture was attempted.

[Observed] The K caller must retain byte buffers, field cuts and stage
numbers separately. Calling a size query then writing the result works,
but the adapter's independent control-character check adds another scan.
A caller may discard short output. Never publish it. The Rust diagnostic
and owned product outlive these scratch loans. The current experiment
does not transfer the host job, its cancellation or its cleanup into K.

## Timings and memory

[Observed] Each measurement uses rustc -O and a release K archive, one
warmup and 21 alternating pairs on the shared arm64 host. The ratio is
K elapsed time over Rust in each pair. The central interval is the 6th
through 16th sorted ratios. It describes sample variation. The control
repeats the Rust arm. Raw values include outliers.

| Work per sample | Median ratio | Central interval | Control median | Slower pairs |
|---|---:|---:|---:|---:|
| [One million transport decisions](benchmark.csv) | 1.55 | 1.52–1.62 | 1.00 | 18/21 |
| [20,000 owned records with adapter](record-pairs.csv) | 5.23 | 5.09–5.34 | 1.01 | 20/21 |
| [20,000 records with reserved windows](reserved-pairs.csv) | 1.68 | 1.54–1.83 | 0.98 | 21/21 |

[Observed] Transport borrows a projected one-field Origin. Both arms
consume 250,000 true results and allocate no dynamic storage in the loop
by inspection. The test omits a present origin without an account. The
Rust predicate is extracted verbatim. Record construction uses the
original record body with projected AuthManifest fields, the same
preexisting strings and the same 90-byte returned String. The K arm
includes packing, the checked boundary and result ownership. Timings
precede the independent switch of the range and selection providers.
Neither measured function changed in that switch.

[Observed] A second binary counted Rust allocation and reallocation
requests outside the timed run. Rust requested 373 bytes over six calls.
The [adapter](record-memory.csv) requested 506 over nine. Reserving
the input lengths and an output bound including another copy of the
auth name reduced the [trial](reserved-memory.csv) to 245 over three.
The trial matched Rust on a million additional generated records.
These are cumulative requested bytes. The measurement excludes allocator
overhead, stack space, peak RSS, whole plan projection and device launch.

[Inferred] Retain the checked ABI and validate once per owned input.
Move the loan upstream to avoid repacking fields when a shared job can
lend them. Recheck realistic plan sizes, peak live storage and the full
build against shipping Rust before adoption. The observed microbenchmarks
cannot establish integrated parity. No language change or sub-RFC is
proposed. The brief excludes reviewers. Astra 6.3, Fable and Neon seats
remain open.
