# Independent audit response

## Round two

The reviewer confirmed all 13 files and 3,203 Rust lines at rung 3.
The audit found two gaps in the checks. No confirmed row needs new
K logic or a coverage change. No assigned file remains partial.

### F1′ · Installed answers and Rust fallbacks

The original check covered the accessory entry and 26 predicates. A
trace and a regenerated source hash both passed when the adapter called
K and returned a Rust answer. The two new checks examine the answer
at the Rust function boundary.

* The differential build tests 33 entries and then reinstates ten real
  Rust bodies immediately after their K calls in a disposable build.
  The required failure is `discarded K replies [1, 4, 5, 6, 9, 22, 42, 45, 46, 49]`.
  This includes the auditor's yielded, input_type and said faults,
  the four prior faults and three grouped edits. A compilation error,
  a missing native call or a shorter failure list cannot pass.
* The integration stage now runs oracle/entries.py before checking
  installed.sha256. It expands the adapter registrations and their
  flag combinations, adds the hand-written accessory, row, section and
  symbol entries and checks exact membership against the replay corpus.
  These are operations 0 through 86 excluding the unused number 53.
  Operations 78–81 run through row, 82–85 through sections and 77
  through the actual Lowerer method on a fresh compilation state.
* The test crate contains the installed functions and a private copy
  of the original Rust modules. The only reference changes are a
  private name for the second class_with_sides method and a path to
  the original row_look module. Both sides use the same witness source.
  The comparison observes materialized return values and in-place
  changes. It checks normal equality, changes the selected reply only
  after a successful native call, checks the hook ran and requires the
  public result to change. Edits receive decodable alternatives such
  as keeping the original expression or omitting the sheet.
* Each operation gets its own const-generic specialization that
  discards the installed result and invokes the original Rust function
  on the same input. The 86 positive and 86 faulty variants share one
  compiled test binary. A second Cargo invocation explicitly selects
  the negative tests. Every one must fail with its own discard
  diagnostic. A trap or an unrelated panic fails the gate.
  evidence.json records the names, ids, counts and refusal set under
  installed_entries. The production suites use a fresh installation
  without the reference copy or challenge switch.

This checks one witness per operation for dependence on the result.
The full differential and generated comparisons still check correctness
on the larger corpus. The receipt hashes are an additional drift check.

### F5′ · Simultaneous scope exits

I first rebuilt D2 with the old corpus. Changing the pop loop to an
if passed all 18,885 ABI vectors. The Rust harvest now includes
`[a => b => 0, a]` and `f(a => b => c => c, a, c)`, a single
scope, shadowing, reads on both sides and enclosing live binders.
The 84 extra projections comprise 56 styled and 28 free_reads cases.
D2 produced eight styled mismatches on the new cases and dropped
the five-byte encoded read of a. The committed K passed unchanged.

The default regression stage builds the mutant and requires both
operation 6 and operation 7 to fail. It still requires M3, M5, M8
and the original two regressions to fail. The changed disabled.lsrk
corpus was resampled with kmutate on 3214567e. Both sampled faults
were refused. The other 17 files retain their previous campaign
records and pins as instructed. Those are historical samples.

### N1 and N2 · Scratch storage and compiler checks

The 4,096-byte restriction in update 7 applies to arrays of records.
The two shadow buffers are fixed arrays of scalar f64. Both paths
ran on optimized native, sanitizer, Pilot and Wasm. The previous
transition, animation and growth fixes were confirmed by the audit.
The missing heading noted in N2 has no code dependency. The check
uses the current compiler guidance and Rust rules R1–R13. All 17
base inputs match snapshot 007 by content, including the nine local
libm files. No stale-base entry names this group.

### Clean checkout verification

The full `./check.sh` ran from a git archive of 4716328933 on macOS
arm64 with Laser 3214567e and pinned Rust 1.100.1. All 125 group
files retained their original hashes. A separate `./check.sh k`
passed with RUST_TREE unset. Linux was not exercised here.

| Check | Result |
| --- | --- |
| Lean | 4,696 certified, 3,035 retained checks |
| Native optimized, sanitizer, Pilot and Wasm | 1,085 passes on each |
| ABI | 18,969 matches on 85 operations, 2,766 exact and short checks |
| Reference corpus | 18,370 Rust projections and 34 separate accessory cases |
| Edit plans and complete answers | 599 plans reproduced, 656 complete response hashes matched |
| Generated comparisons | 7,000,000 matches including 473,976 invalid wire inputs and 326,005 animation refusals |
| Installed results | 86 normal comparisons passed, 86 Rust fallbacks detected |
| Other controls | 10 body restorations, 86 poisoned results, 9 binding bypasses and 85 skipped results detected |
| Regression mutants | All six refused, including D2 on both operations 6 and 7 |
| Unmodified contract-lower | 205 passed, 3 upstream ignores |
| Unmodified exact-core-eval | 25 passed |
| Live fixtures | 14 passed, 3,151 replies across 76 operations, zero extra projections |

The combined trace includes all 86 operation IDs. The lower suite
alone exercised 33 and its dependent exercised nine. The wider set
includes the differential and live fixtures. The optimized accessory
benchmark in baseline.txt measured a median K/Rust time ratio of 3.71.
Keep shipping Rust in place.

## Round one

The first audit refuted grouped/shadow.rs. Commit ce556a2d85 marked
it partial and saved 156 additional Rust answers before the K fix.
The initial F1 check is superseded by the per-entry controls above.

## F2 and F3 · Oversized linear timings

The new direct reference cases use box-shadow transitions on both the
card and the section and the shade animation with a shadow keyframe.
The original K failed on these inputs before shadow.lsrk changed.

| Operation | Stops | Rust | Original K | Corrected K |
|---|---:|---|---|---|
| 69 and 70 | 695 | 1,416 bytes preserving the text | 4,294,967,295 | 1,416 identical bytes |
| 71 | 692 | Success, zero bytes | 250 diagnostic bytes | Success, zero bytes |

The parser stages stops before validating their count. Even with a
ninth staging row, eight accepted entries with at most 64 stops per
entry need at most 1,251 transition slots or 1,305 animation slots.
Both buffers have 1,400 slots. Exhausting this private scratch space
therefore means rejected syntax. K preserves an invalid transition
and allows an unparseable animation, following Rust.

The committed cases include 2, 63, 64, 65, 691 through 696 and 1,200
stops. The generated comparison calls the reference implementations
for every size from 2 through 1,200 in both transition modes and for
animation. The live fixtures exercise the installed adapter. The ABI
and K replay test zero, short and exact output lengths.

## Memory and failure

Only a short destination requests a retry. The adapter refuses a
malformed wire or internal storage failure immediately. Shadow byte
edits have at most one retry with room for inserted selectors.
Animation replies fit the initial diagnostic allowance. The differential
test injecting a permanent short result verifies those bounds, a
successful retry and immediate refusal of malformed lengths and
workspace errors. The buffer uses checked reservation. Other byte
edits have a bounded expansion allowance. Column choices can expand
a shared tree, so that path retains the representable ABI limit.

An invalid producer, allocation failure or unrepresentable value is
still a contract failure at an infallible Rust API. No fallback answer
is published. The checked syntax producer supplies typed shapes and
u32 offsets. A projection over 4 GiB and process exhaustion remain
untested. K borrows the generation synchronously and keeps no arena
after return.

## F4 · Wide free reads and paint dependencies

disabled.lsrk now walks preorder once with an active binder stack.
It removes binders at the exclusive end of each scope. It preserves
duplicates and order for free_reads. styled indexes the disabled
offsets once and probes by hash and full spelling while scanning paint
attributes. Work can still depend on lexical depth and hash collisions.

oracle/generated.rs compares the ordered output against Rust at widths
1,000, 10,000 and 40,000. At each width it also checks a missing name
and a match at the last name with either operand wide. evidence.json
records all 15 pairs in nanoseconds. These compare debug Rust and
release K on a prepared projection. They diagnose growth only.

## F5 · Mutation coverage

The Rust harvest adds sibling and nested scopes with initial binders,
ASCII endpoints including ZIP, non-ASCII characters and checkbox roles
including switchy, a trailing space, a NUL and shorter spellings.
The default regression stage rebuilds each faulty copy. M3 now fails
operation 6, M5 fails 9 and M8 fails 10. It also repeats the two
previous regressions on operations 37 and 44. M10 is equivalent
because an empty SF suffix never resolves to an accessory. Its reason
is in mutation-survivors.tsv alongside the two equivalent sampled edits.

The seed 371 campaign refreshed two mutations apiece in column,
disabled, dispatch, grouped, inputs, lines, rows and shadow. Of 16,
14 were refused and two were equivalent. The other ten files retain
their recorded sample and compiler pin. The combined ledger records
34 refusals and two equivalents across 18 files. This is a sample.
It cannot establish that every possible mutation will fail.

## Reproduction and ownership

Run `./check.sh` as described in README.md. Run `./check.sh k` with
RUST_TREE unset to build the committed K independently. The group
uses the parent sources from the same checkout and the tools supplied
by the caller. All nine newly needed math sources match snapshot 007.
The 41 remaining vendored files match the lead byte for byte.
The seven million generated comparisons include a populated icon
context as well as the no-context symbol path.

K owns the decisions, lexical state, style selection, parsing, edits
and failure selection. Rust supplies syntax projections, class and
function providers, and materializes the selected Rust representations.
The host remains Rust pending integrated performance evidence.
