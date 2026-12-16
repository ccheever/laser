# Core-plan bytecode audit response

Scope is engine/core-plan/src/code.rs and queries.rs. The reference is
the pinned Rust checkout. The group owns the production K, the harness,
the runtime adapter and the two coverage rows. The compiler and Rust
identities come from the run in [evidence.json](evidence.json).

## Follow-up audit of 45fefc1ec7

The independent audit confirmed both files at rung 2 and found
three gaps in what the checks could detect. Production K and the
runtime adapter are unchanged. The coverage ledger still has two
complete rows, with 1,209 Rust lines and no remaining partial files.

### G1. Resource ordering and representative IDs

The adapter constructs a Rust set that can conceal an out-of-order
K reply. oracle/plans.rs now takes the ordered names from the pinned
Rust function, maps each name to its first pool ID and records the
ID sequence for direct op 28 replay. The 18 cases use 1, 2, 3, 4, 5,
8, 9, 16 and 17 strings. A descending pool makes the last item move
to the front. In the duplicate variant, only the later copy of an
equal name is read. K must return the earlier index. The generated
comparison on the linked archive also exercises powers of two
from 2 to 16 and each successor. The A11 edit shortens the loop to `width<n-1`.

### G2. Per-function Rust fallback

oracle/entries.rs invokes the same expression with the pinned Rust
implementation and with its adapter, including collecting iterator
results, predicate calls, value visits and clipboard cache changes.
It resets the ABI trace for every adapter call. Both the result and
the specific K operation must match. The inventory comes from the
adapter declarations, excluding three internal dispatch helpers.
The positive run uses unchanged adapter files. oracle/probe.py
checks each stock substitution separately and requires the failure
to name the affected entry. It also builds the reviewer's exact
needs_dialogs substitution in a temporary adapter. The unchanged
answer passes the equality check and fails the trace check. The
earlier six ABI bypasses and the retry and trap controls still run.

### G3. Flow and narrowing in the K replay

The Rust harness now emits the reviewer's Number, JumpIfFalse,
BindLocal and LoadLocal 0 program. The path bypassing the bind
leaves depth zero, so Rust refuses. Binding before the jump makes
the read valid. A third case keeps both depths at zero. The suite
also includes the generated counterexample with a backward target.
A1 overwrites the earlier minimum. For A12 the Style 31 cases include
22 and 150, differing only in bit 7. Rust admits 22 and rejects 150.
It also rejects 406, which narrows to 150. The vectors cover the
127/128 boundary and Call operands 64 and 128 in flow.

All three audit edits are exact single-line replacements in
oracle/recheck.tsv. Each runs on the expanded K suite. The tests
therefore cover the behavior independently of random generation.
[The new sweep](oracle/verified-sweep.tsv) records the separate
seed-73 samples for the two files with changed vectors. The other
eight files retain the samples under 91ed8193 in
[the prior sweep](oracle/audit-sweep.tsv).

### Clean check at 4f0036e740

The Update 7 compiler at 3214567e49 reproduced 3,416 Rust results.
All 495 main and 499 extended cases passed across native, sanitizer,
Pilot and wasm32. The exact wasm32 rechecks gave the following counts.

| Change | Passed | Failed |
|---|---:|---:|
| Unchanged | 499 | 0 |
| A11, omit final merge | 494 | 5 |
| A1, overwrite reaching depth | 497 | 2 |
| A12, mask high bit | 498 | 1 |

All 42 entries matched Rust and reached their expected K operation.
The gate rejected each of 42 individual stock substitutions, the
compiled needs_dialogs fallback and all six ABI bypasses. The two
fresh kmutate samples rejected 24/24 changes. The full check refused
29/29 main, 7/7 supplemental and 119/119 exact edits. The generated
comparison passed one million inputs per family for 14 families.

The default run recorded rung2_exit 0 and exited 1. Both Cargo
runs failed only at the pinned census assertion. Every test outcome
and all 16,499 census bytes matched. The stock and overlay results
appear under rung 3 in [evidence.json](evidence.json).

## Earlier findings F1 through F6

1. **F1, arm identity.** The new oracle/plans.rs arm_identity cases
   wrap the optional-display fixture in a region. They compare a
   display, a Prop with ID zero, a different Style and a change to
   written, with both a display and a Prop on the arm. The original
   replay failed on plans 359, 360 and 363 at op 17. domains.lsrk now
   matches kind, ID, expression offset, length and written. Only the
   separate slot test restricts arm rows to displays. The private
   press test had expected IDs 166 and 31 to match. It now checks
   rejection of that pair before checking acceptance of equal IDs.
2. **F2, Call operands.** The same pre-fix run failed the group
   containing Call 63 and 255. The Rust guard reader accepts the
   full byte. flow.lsrk now decodes wire operands with ce_instruction.
   Scan retains its Stdlib validation. The oracle checks 62, 63 and
   255 explicitly, all higher-than-62 operands in the generated
   boundary loop, and arbitrary byte operands in composed programs.
3. **F3, callback locals.** Map and Filter programs now read locals
   1 and 2 on opposite sides of the index limit. A separate case
   drops below the callback floor and rebinds before returning.
   oracle/seeds.tsv changes the two-local increment to one. The
   recheck also changes the floor comparison.
4. **F4, narrowing.** Guard cases include 255, 256, 278, 2^32+22,
   2^64−234 and the maximum u64. The reference uses the low byte.
   The named fault inserts the reviewer's early rejection above
   255 before the conversion. Random u64s exercise this too.
5. **F5, independent exit.** Run `./check.sh rung2` to check the
   archive, fresh Rust vectors, native and wasm replays, generated
   comparisons, adapter probes and mutations. The exit covers those
   checks and the record is rung2.json. The full `./check.sh` runs
   the same checks, records rung2_exit and also enforces both Cargo
   suites. The stock census discrepancy still fails that command.
6. **F6, capacity and failure.** The adapter now limits growth by
   projected row and code sizes, counting shared spans per reference.
   try_invoke checks allocation, capacity exhaustion, traps and
   invalid replies before exposing any output. The live probe tests
   a real short-loan retry and separately injects persistent status
   3 and a trap. The original infallible Rust signatures still fail
   loudly on a broken ABI contract. They cannot express an allocation
   failure or trap as a normal plan answer.

## Earlier findings in AUDIT-2.md

The new region cases cover both directions of the arm mismatch.
The flow reader and tests cover the same Call boundary. For the
resource query, an eligible name now duplicates string ID zero,
which the adapter's conversion back to strings had hidden. The
oracle compares the numeric ID directly. A stable bottom-up merge
of string indices followed by one pass through equal-name groups
replaces the repeated linear canonicalization and insertion sort.
The existing workspace holds two words per pool entry. The ID zero
vector and exact rechecks cover ID zero, stable ties and deduplication.
The generated runner checks reversed names at 500, 1,500, 3,000 and
6,000 rows against Rust and records timings. It also compares one
million generated resource read sets.

The lead removed both copied coverage rows in the merged tree.
The parent retains the inventory. Only bytecode/coverage.csv claims
these two files. The assignment excludes Rust test files.

## Cross-cutting checks

- The group checks the vendored base text file byte for byte against
  published snapshots and requires the newest. It matches 005,
  006 and 007. The checked projection and K instruction tables build without
  the Rust source tree. Cargo artifact paths come from its JSON stream.
- oracle/generated.rs runs one million inputs per reported comparison.
  They share streams where several operations read the same input.
  It compares raw instruction operands, NaN results by class, signed
  zeros by bits, command order and replies, invalid UTF-8, all tag
  bytes in the boundary sweep and local depths 65,535 through 65,537.
  Unvalidated input can panic in Rust. The K entry points use their
  documented malformed status. No panic is treated as a matching
  successful answer.
- oracle/probe.py instruments only the temporary generated bindings.
  The real adapter must call all six K exports. The probe then skips
  each one separately and requires its specific output comparison
  to fail. The integration runs use the untouched bindings. Rust
  lends memory, builds foreign return types and invokes host
  predicates. No serde derive or host service implements a claimed
  decoder.
- The new seed-37 kmutate sweep ran eight edits on each of ten
  implementation files. It caught 72 of 80 with no timeouts.
  [The raw sample](oracle/audit-sweep.tsv) includes every outcome.
  Added tests cover the empty guard, terminal Map target, numeric
  token collision, first route hold, JumpIfNone and a string index
  just past the table. [The equivalence ledger](mutation-survivors.tsv)
  explains the equal-depth store and no-read fast path. It retains
  two earlier equivalent edits. The exact recheck list includes
  mutation sites from the earlier sweeps as well.

## Earlier verification at 5b1959fac

The full check ran from a Git archive using compiler 91ed8193 and
Rust 1.100.1. The reviewer’s native linker issue did not recur.
The main suite passed 476/476 on the three native test arms and
wasm32. The expanded suite passed 480/480 on the same targets.
All 3,387 reference results reproduced. The generated comparisons,
bounded refusal probes and six bypass controls passed.

Removing the binding kind and ID comparison failed five tests.
The callback increment and wide-operand edits each failed one.
The earlier run had missed a separate region guard because the
press test changed two fields at once. The new membership case
keeps the binding identical when it toggles the region flag.
That edit now fails with 479/480. All 29 main faults, seven
supplemental faults and 116 exact wasm edits were detected.

The default command recorded `rung2_exit` 0 and exited 1 for
integration alone. Both Cargo runs had 492 passes, 17 ignored and
one failure at tests/census.rs:344. All named results and the
16,499 census bytes matched. The pinned ledger expects 81 apps
and 101 plans. Both runs find 83 and 103. No ledger or Rust test
was changed. The parent ledger confirms one claim for each file
at rung 2, totaling 1,209 lines. See [REPORT.md](REPORT.md) for
the exact failure and [research.md](research.md) for the earlier
miss and the repeat procedure.
