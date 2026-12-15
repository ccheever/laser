# Native group

Only engine/core-plan/src/native_tables.rs and presentation.rs are
assigned. Two partial source files, 1,322 Rust lines. The highest
passed rung is 2 for both. Rungs 0, 1, 3 and 4 have zero rows as
the highest rung. No Rust test files or complete replacements claimed.

On 2f0700f0 with rustc 1.100.1 the K replay passed 80/80 tests on
522 vectors and private checks, with the same exports passing on
wasm32. All 29 targeted faults were refused. Release ABI comparisons
passed 70,352/70,352. The separate kmutate sample of 82 faults had
six survivors. Five now have refusing tests and the zero comparison
is equivalent. The release library has 858 Lean approvals and 694
residual checks. The suite has 1,753 approvals and 744 residuals.
The Settings scan's median paired K/Rust ratio was 1.465 and each
arm peaked at 1,536 KiB. npm run check passed including 22/22 budget
tests and the reference check.

## Integrated result and blockers

The final default check exited 1. Both unmodified Cargo suites exited
101 with 457 core-plan passes, one failure and 25 core-cost passes,
six ignored. All 489 test outcomes agree. The candidate census files
match byte for byte. The only failure is app_and_declared_fixture_plans.
The unmodified reference includes frame and web-fixture/routes/appearance
and writes 83 apps and 103 plans. The default ledger expects 81 and 101.

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`

The native-only callback table and mounted scene insertion lack an
integrated K caller. Rust still supplies the const descriptor, plan
and property projections, diagnostic strings and publication storage.
The default adapter routes policy decisions to K. It cannot certify
an exact_native application. The original Rust reference must stay.

At 9a723f226 the agreed combined source lacks base_read_decimal,
base_padded and PLAN_CODE_LAYOUT. The four-provider scratch recipe
in NOTES.md passes laser check with zero diagnostics after excluding
the second base_float. The parent ledger still carries the initial
group claim and reports “coverage.csv differs from the pin or group
ledgers”. Only the lead can edit those shared files. See BLOCKERS.md
for diagnostics and research.md for the evidence boundaries.

The branch-wide `git diff --check` flags 20 records in fixtures.tsv,
for example “oracle/fixtures.tsv:40: trailing whitespace.” Each ends
with the delimiter before an empty eighth field (no policy rows).
The delimiters must remain for the byte comparison and TSV decoder.
