# Core-plan catalogue audit rerun

The six assigned files cover 819 lines of Rust. They are complete at
rung 2, with no files at rungs 1, 3 or 4. No Rust test files are
assigned to this group. The unmodified reference census blocks rung 3.

## What changed

The earlier build.rs claim overstated the port. It had a precomputed
admission table with no K compiler for it. K now generates all the
admission groups from the typed macro arguments, kernel data and paint
and SVG lookups. The host checks literal inputs for drift, reads the
two JSON files and renders the K output as Rust declarations. The
runtime uses immutable format 7 tables. New kernel ids or Plan field
types still require matching declarations and bindings.

All eight findings are addressed in AUDIT-RESPONSE.md. The new
regression inputs cover form feed, repeated valued states, shift
overflow, heading literals and refusal causes. When an ill-typed
heading must be emitted, K preserves JSON token spellings. Noncanonical
escapes or numeric spellings there can differ from serde_json's output.
The six audited ill-typed initializers matched the Rust script. The
unmodified Rust compiler still type-checks those declarations.

## Verification

The full check used Exact3 fa6a2bcc, Laser 9d7587d8 and rustc 1.100.1
on Linux. The native library had 708 of 1,094 Lean sites approved
with 386 residual. Wasm including tests had 1,548 of 2,140
approved with 592 residual. Runtime checks remain at residual sites.

* All 5,403 records and the boundary checks passed in 112 batches on
  optimized native, sanitizer, Pilot and freestanding Wasm. A clean
  archive without RUST_TREE also regenerated the runtime cache byte
  for byte and passed all 112 batches on all four executions.
* One million plan documents, one million scene documents and one
  million text cases matched Rust. Each schema stream included
  460,335 refusals with matching labels, codes and byte positions.
* All 183,296 ordered rows across fourteen tables and 128 masks
  matched, including full lowering values, ids and selection bits.
* All 74 sampled kmutate faults in thirteen K files were refused,
  with zero timeouts. The reviewer's m16 and m17 faults both
  compiled and failed the new replay. The remaining equivalent
  edits are explained in mutation-survivors.tsv.
* The check caught all 46 independent K entry bypasses and
  all 32 default runtime adapter binding bypasses.
* The unmodified lead join of eleven groups passed laser check with
  zero diagnostics at 74a884c05. All five vendored base sources
  match snapshot 006.

## Integration remains blocked

Both stock and K-backed Cargo runs had the same cases and outcomes.
Each produced these totals.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-plan | 457 | 1 | 0 |
| exact-core-cost | 25 | 0 | 6 |

The only failure was app_and_declared_fixture_plans. The 603-line
candidate ledgers matched byte for byte. They contain 83 apps and
103 plans. The reference fixture expects 81 and 101. Neither the
assertion nor the fixture was changed. Cargo exited 101 on both
sides. The full check exits 1.

```text
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
```

The original dependent candidate exact-core-link fails to build its
stock product_style example with E0063 (missing clipboard). The gate
uses the direct dependent exact-core-cost, which passes.

## Measurement and files

Over 11 pairs of 1,048,576 calls, the integer predicate medians were
10,878,383 ns Rust and 13,104,525 ns K (1.20 times Rust). The control
Rust median was 12,247,918 ns. The shared process peaked at 23,808 KiB
RSS. This measures a single predicate on a busy machine.

The committed files are under examples/exact3/engine/core-plan/catalogue
in the Laser checkout. See evidence.json for pins and outcomes,
coverage.csv for the six paths, BLOCKERS.md for reproduction commands,
research.md for limitations and baseline.txt for the raw samples.

Repository checks passed, including 22 cap tests, issue formatting
and 1,978 references across 299 LLP documents.
