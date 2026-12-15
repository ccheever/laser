# Core-plan catalogue

All six files are implemented and verified at rung 2. They cover
819 Rust lines, including 390 in build.rs and 429 in five runtime
modules. No paths are at rungs 1, 3 or 4. No Rust test files are
assigned here. The reference census blocks rung 3.

The new build tool compiles raw format 7 plan and scene JSON into
typed rows. K selects the entries, field rules and order. The host
reads files and prints Rust declarations for existing consumers.
The standalone runtime and replay use the pinned tables. They run
without a Rust checkout. New kernel ids or Plan field types require
matching consumer bindings.

## Verification

The full gate ran on Exact3 fa6a2bcc and Laser 2f0700f0 with rustc
1.100.1. All 5,367 vector records and the misuse checks passed in
89 batches on optimized native, sanitizer, Pilot and Wasm. Replay
also passed from a clean copy without RUST_TREE.

Lean approved 560 of 886 native library sites with 326 residual.
Wasm including replay had 1,131 of 1,617 approved with 486 residual.
All 60 sampled mutations across ten implementation files were refused
with no timeouts. All 44 independent zero or false replacements of
the K entry points compiled and produced a failing replay.

The native comparison checked one million plan documents, one million
scene documents and one million text cases against Rust. The schema
readers agreed on 460,335 refusals in each stream. Five additional
small schemas use the original build script as the oracle.

Across all 128 target configurations, the comparison checked 140,864
ordered rows in ten tables. SUPPORT, LIST_SUPPORT and UNREAD compare
keys only. This exposed and verified a fix for eight incorrectly
omitted SVG primitives in native targets without scene admission.

## Integration remains blocked

Stock and K-backed Cargo runs had the same cases and outcomes. Their
16,499-byte candidate ledgers were identical. Each run produced these
totals.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-plan | 457 | 1 | 0 |
| exact-core-cost | 25 | 0 | 6 |

The only failure on either side was app_and_declared_fixture_plans.
The two 603-line ledgers contain 83 apps and 103 plans. The reference
fixture expects 81 and 101. The new rows include frame and
web-fixture/routes/appearance. Neither the assertion nor the fixture
was changed. Cargo exited 101 on both sides. The full check exits 1.

```text
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
```

The original dependent candidate exact-core-link fails to build
product_style with E0063 (missing clipboard). The direct dependent
exact-core-cost runs successfully. The lead join at aa1a78cb3
expects schema helpers removed by both sites and native. Links and
display now duplicate lead providers. A scratch join with each symbol
provided once passed laser check on all ten groups. The unchanged
five-group join including catalogue also passed. NOTES.md records the
exact changes for the lead.

## Measurement and files

For 1,048,576 calls the 11-pair integer predicate benchmark medians
were 6,009,721 ns Rust and 7,633,038 ns K. The shared process peaked
at 18,432 KiB. See baseline.txt for all samples. This measures a
single numerical predicate.

The committed files are under examples/exact3/engine/core-plan/catalogue
in the Laser checkout. See evidence.json for pins, counts, hashes and
the two Cargo results, coverage.csv for the six paths, BLOCKERS.md for
reproduction instructions and research.md for inputs and limitations.

Repository check passed all four stages, including 22 cap tests,
issue formatting and 1,673 references across 271 LLP documents.
