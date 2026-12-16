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

[Observed] Fourteen private tests cover publication, malformed scalar
loans, cut tables, provider order, archive and entitlement failures,
startup slot order, Notebook assets, plist bytes and fragmented grants.
All 356 cases passed on optimized native, checked sanitizer, Pilot and
Wasm. Lean approved 407/514 sites in the standalone image, 7,651/12,467
in the joined image and 2,229/2,338 in the Wasm replay. Residual checks
remain enabled.

[Observed] The second replay runs 102 observations and a separate
credit test. A fixed array of nine checkpoints carries account spans in
the original order. K compares those lists and emits a bitset for the
13 journey laws. The host interns the fixture vocabulary, projects
unknown keychain records, supplies digests and parses the checkpoints.
This tests law membership only. The map comparison projects live names
from the original ledger. A K arena inserts sorted spans, eliminates
duplicates and reuses storage after rendering each group. Check results
include 38 journeys, 45 product rules, two bundle comparisons, 13
account maps and four absence checks. Lean approved 4,886/5,053 sites
in this Wasm image. All 103 tests passed on all four paths.

[Observed] The generator ran 1,000,000 inputs per query at seed
07248ae9304b. It extracts the pinned Rust record and source span bodies
with projected field types, the actual bundle and probe validity guards,
catalogue flags, both AppKit substitutions, and the registry and hook
expressions. A second comparison forces record windows of 4 to 12 bytes.
The generator saw 906,673 record refusals. No floating-point parameter
or overflow-setting-dependent Rust calculation occurs in these eight
comparisons. Wide offsets have a synthetic boundary case. This does
not establish behavior on arbitrary four-gigabyte Swift or map inputs.

[Observed] The compiler baseline at a24e2fc92d preserved the original
17 seeded and 29 targeted refusals. Each receipt now records the
compiler, relevant source, fixed cases, shared declarations, vendored
files and replay scripts. New kmutate passes try at most four faults
per file and two jobs. They run file-specific fixed vectors first and
stop on failure. The final receipts have 26 production and 12 test
projection mutations refused. A separate edit per public function
caught 32 production and five test projection faults. The ROM edit
also failed replay. Initial survivors exposed the Notebook path, an
identifier validated as a probe, complete clock maps, bare object
paths, absent archive suffixes and the foreign-symbol budget. Rewriting
the final newline scan removed an unnecessary conditional increment
at end of input. No unresolved survivors remain in the bounded runs.

[Observed] The joined bridge calls selection for the original envelope,
registry, native views, alerts, field submission, key handlers, completion,
field policy, separator keys and drawer requests. It uses the symbols
group's live reader and three unchanged catalogue declarations. The
selection provider supplies the projection. The host retains raw storage.
The K archive job requests completions and publishes once. Rejection
does not overwrite a prior candidate. A zero process exit still requires
an artifact. The device completion is controlled in the supplemental
fixture with 32 successes and four errors.

[Observed] The runtime audit found K calls in 20/21 origin, 11/13
account and 6/7 product tests. The offline suite separately observes the
bundle test. The adapter inventory covers 25 public Rust methods including
three overloads which forward directly. Seventeen upstream and eight
fixture controls restore original Rust bodies one at a time, including
three internal methods. Each kept the answer and reduced the required
call count. Another control changes the result after each of the 32 K
entries ran. The separate output check detects ignored K results even
when the call trace is present. Trace-key deletions test the observer
alone. The checks are finite. The untested physical jobs still block
integration evidence.

## Dependencies and friction

[Observed] The vendored 007 text, kernel/style debug data, byte writer
and Contract CLI edits/span are unchanged. The group joins private
providers in scratch using the lead's projection. The earlier local
column calculation was deleted. A maximal source length can make a
valid packed range collide with the absence marker. The bridge uses
the provider's independent status and pair directly at that length.
No allocation of a four-gigabyte fixture was attempted.

[Observed] An earlier implementation measured the record before
writing it, then measured it again in the shared text bridge. Reserving
an upper bound removed both extra scans. The fragment path uses u64
field offsets and matches raw comparison bytes even when the comparison
loan cuts a scalar. The input to decode always ends at a character
boundary. K emits the separators and decides rollback. Rust retains
the output and drops rejected fields at the mark. The host also owns
Contract compilation, manifest and target checks, resource cleanup and
the diagnostic object. See BLOCKERS.md for the untransferred work.

## Timings and memory

[Observed] Each measurement uses rustc -O and a release K archive, one
warmup and 21 alternating pairs on the shared arm64 host. The ratio is
K elapsed time over Rust in each pair. The central interval is the 6th
through 16th sorted ratios. It describes sample variation. The control
repeats the Rust arm. Raw values include outliers.

| Work per sample | Median ratio | Central interval | Control median | Slower pairs |
|---|---:|---:|---:|---:|
| [One million transport decisions](benchmark.csv) | 1.55 | 1.52–1.62 | 1.00 | 18/21 |
| [20,000 owned records with adapter](record-pairs.csv) | 1.57 | 1.51–1.75 | 1.00 | 21/21 |
| [Earlier single-write trial, 20,000 records](reserved-pairs.csv) | 1.68 | 1.54–1.83 | 0.98 | 21/21 |

[Observed] Transport borrows a projected one-field Origin. Both arms
consume 250,000 true results and allocate no dynamic storage in the loop
by inspection. The test omits a present origin without an account. The
Rust predicate is extracted verbatim. Record construction uses the
original record body with projected AuthManifest fields, the same
preexisting strings and the same 90-byte returned String. The K arm
includes packing, the checked boundary and result ownership. The record arm
was rerun after adding the fragment path. This 90-byte fixture measures
the small writer. Transport is the prior unchanged predicate baseline.

[Observed] A second binary counted Rust allocation and reallocation
requests outside the timed run. Rust requested 373 bytes over six calls.
The [adapter](record-memory.csv) now requests 245 over three, the
same as the [earlier trial](reserved-memory.csv). The prior result was
506 over nine with a median elapsed ratio of 5.23. Allocation requests
measure the 90-byte fixture in the untimed executable.
These are cumulative requested bytes. The measurement excludes allocator
overhead, stack space, peak RSS, whole plan projection and device launch.

[Inferred] Retain the checked ABI and validate once per owned input.
Move the loan upstream to avoid repacking fields when a shared job can
lend them. Recheck realistic plan sizes, peak live storage and the full
build against shipping Rust before adoption. The observed microbenchmarks
cannot establish integrated parity. No language change or sub-RFC is
proposed. The brief excludes reviewers. Astra 6.3, Fable and Neon seats
remain open.
