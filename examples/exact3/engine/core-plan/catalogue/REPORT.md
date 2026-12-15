# Core-plan catalogue

Six files at rung 2, 819 Rust lines. Five complete runtime modules
account for 429 lines. The 390-line build.rs row is partial, with
pinned K data and computed target selection. No rows at rungs 1, 3
or 4. No Rust test files are assigned here.

The full gate ran on Exact3 fa6a2bcc and Laser 2f0700f0 with rustc
1.100.1. K builds without RUST_TREE. Lean approved 227 of 290 library
sites with 63 residual. Wasm including tests had 660 of 866 with 206
residual. All 5,362 vectors and the misuse checks passed in 80 batches
on optimized native, sanitizer, Pilot and Wasm. All 54 sampled
kmutate faults and 42 separate zero-return bypasses were refused.

The native comparison also checked 140,864 ordered rows from ten
tables over all 128 target configurations. Three tables compare
keys only. This exposed and verified a fix for eight incorrectly
omitted SVG primitives in native targets without scene admission.

## Integration remains blocked

Both stock and K-backed runs of the unmodified tests produced the
same cases, outcomes and candidate census bytes.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-plan | 457 | 1 | 0 |
| exact-core-cost | 25 | 0 | 6 |

The only failure on either side was app_and_declared_fixture_plans.
The two 603-line ledgers contain 83 apps and 103 plans. The reference
fixture expects 81 and 101. Neither the assertion nor the fixture was
changed. Cargo exited 101 on both sides. The full check exits 1.

```text
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
```

The original dependent candidate exact-core-link fails to build
product_style with E0063 (missing clipboard). The direct dependent
exact-core-cost runs successfully. The shared graph rejects a duplicate
SC_NONE in sites and native. The catalogue with its four provider groups
checks cleanly. The lead has the exact paths in NOTES.md.

The six source rows stop at rung 2 until the reference census is
reconciled. The partial generator provides pinned data and behavior.
It cannot regenerate an arbitrary replacement schema. BLOCKERS.md
contains diagnostics, compiler probes and the K workarounds.

## Measurement and files

For 1,048,576 calls the 11-pair integer predicate benchmark medians
were 18,517,216 ns Rust and 26,979,759 ns K. The shared process peaked
at 18,432 KiB. See baseline.txt for all samples.

The committed files are under examples/exact3/engine/core-plan/catalogue
in the Laser checkout. See evidence.json for pins, counts, hashes and
the two Cargo results, coverage.csv for the six paths, and research.md
for inputs, limitations and the measurements.

Repository check passed all four stages, including 22 cap tests,
issue formatting and 1,637 references across 271 LLP documents.
