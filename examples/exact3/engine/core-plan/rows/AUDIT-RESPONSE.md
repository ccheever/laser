# Response to the rows audit

The regression inputs landed first in 08e662c08b. The width fixes are
060d65cf35 and 2c7ef7c9f3. The comparison and output changes are
3644156a24. The exact source claims remain in [coverage.csv](coverage.csv).
Only the coordinator assigns independent confirmation.

## F1. Wide positions, cells and run indices

Before the fix, the map replay failed on the position write with status
1. Running the cell operation first failed the checked conversion with
`TryFromIntError`. The real run wrapper returned `Some(0)` against
Rust's `None` for `map_old(4294967299)` on `[(3,0,1)]`.

- The K position trie stores a raw u64 and a presence bit. The reader
  directory walks two unsigned cell words, including when a low word
  rolls over. The iterator ends after the largest representable cell.
  [Map vectors](oracle/maps.tsv) and the two native drivers compare
  positions, ordered cells, counts, identities and snapshots with Rust.
- The K patch stores u64 triples, length and insertion positions. Lookup,
  selection, weights, visit counts and edit cursors retain that width.
  A run index must be smaller than its logical length. An arbitrary
  position map value has no such restriction. Conversions to narrower
  Rust fields are checked, including the original u32 placement field.
  No `as u32` remains in oracle/adapter.
- [The wrapper comparison](oracle/wrappers.rs) uses Rust's actual
  RunPatch. It covers both hits and misses at 4,294,967,295,
  4,294,967,296 and 4,294,967,299. [Run boundaries](oracle/run_edges.lsrk),
  [patch tests](oracle/patch_store.lsrk) and [owner checks](oracle/adapter/patch_checks.rs)
  also exercise compact representations of long spans, shape and bounds
  errors, maximum endpoints, failed allocation and retry. Physical ABI
  buffers remain bounded by the generated bindings. These tests do not
  allocate a multi-billion-element vector.
- Partial rows now retain wide cells for subscription differences,
  reads and payloads, and wide offsets and positions for traversal and
  installation. Slot and generation fields are separate 32-bit words.

## F2. Integration exit status

[The gate](oracle/integration.py) compares sorted package, suite, test
name and outcome tuples including ignored cases. It requires successful
tests in both packages, Cargo statuses consistent with reported failures
and two identical nonempty census files. It removes stale output before
each run. [Gate controls](oracle/gate.py) check matching passes and
failures, a changed or missing test, an empty run, unexplained Cargo
failure and missing or different census bytes. The two Cargo exits and
the comparison exit appear separately in [evidence](evidence.json).
The stock census failure still prevents a rung 3 claim.

## F3. Output isolation

The full command writes both JSON reports under
`$CARGO_TARGET_DIR/cp_rows`. Scratch source copies, the overlay, frozen
bindings, logs and benchmark also stay outside the checkout. The
committed reports are explicitly copied after review. The K sources
and fixed inputs are committed. The standalone mutation probes use a
committed walk fixture checked against the Rust original on every full
run. No local checkout path is embedded in the harness. A clean clone
of 2507d1a665 finished `./check.sh` with exit 0 and an empty
`git status --porcelain`. All 637 named outcomes and both census
files matched. Each Cargo invocation reported the one stock failure.

## Other observations

- **N1**. Recurring stands now calls cp_rows_identical on the value tags,
  raw bits, bytes or allocation identities of the two arguments.
  identity_index uses the K position owner and recurring operation 4.
  The trace compares these calls, their answers and visit counts with
  the original Rust operations. Raw NaN payloads are identity inputs.
  No floating point arithmetic is involved in that comparison.
- **N2**. Refusals for invalid UTF-8, overlapping spans and uncovered
  positions remain explicit. Rust keys are str loans and the run planner
  supplies a checked cover. [Map tests](oracle/maps.lsrk) and run boundary
  tests exercise both successful and refused inputs. Injecting invalid
  state directly into the adapter can still trigger an assertion.
- **N3**. The oracle instruments generated foreign calls in scratch.
  Each of 17 snapshot and 12 run methods checks the relevant binding
  within the call. A control masks each observation while preserving
  the answer. A separate fault uses the original Rust map_old on a
  borrowed view and must fail for a missing position call. These are
  independent of default-return adapter and binding faults. They
  guard against omission. They cannot exclude a deliberately redundant
  call followed by a second computation. A new empty map still costs
  a native Session. The selection benchmark excludes that allocation.
- **N4**. The product adapter has no serde derivation or runtime host
  services. File copying belongs to the build and oracle, and the
  call counters exist only in the instrumented comparison programs.

## Mutation and scope

The eight audit mutations already failed the independent checks.
Additional probes exposed unchecked output overlap, incomplete span
shapes, rollback after partial growth, unobserved initial state and
exact endpoints. An invalid fresh source could leave a zero in a
transfer slot that a second source could overwrite. Case 29 in
[the transfer tests](oracle/moves.lsrk) reproduced this before the
guard changed. The patch retry exercises the same rollback code as
the native owner with a two-byte arena. The [sample](oracle/sweep.tsv)
and [equivalence ledger](mutation-survivors.tsv) retain the result of
each probe. Of 546 faults across 20 files, tests rejected 540 and six
have equivalent behavior. The checker validates the compiler pin and
92 input hashes before accepting the stored results. Perturbing any
of nine representative inputs, including the pin, made verification
fail. All 120 samples on the final transfer, patch and patch storage
rerun were refused. The generated owner checks use a native driver
for methods that have no freestanding Wasm ABI.

Four source files still depend on the mounted renderer, live context,
staged graph or page provider. The supplied shared value, frame and
kept loans are in use. [NOTES.md](NOTES.md) names the operations needed
to move the rest. [REPORT.md](REPORT.md) records the current runs,
the shared build failures and the outstanding ownership by file.
