# Plan semantics lane

This report covers the two assigned source files at Exact3 fa6a2bcc
on Laser 378c10b8 and Rust 1.100.1. Both reached native rung 3. The experimental port
remains off the shipping path.

| Highest rung | Files | Assigned Rust lines | Status |
|---|---:|---:|---|
| 3 | 1 | 244 | components.rs complete |
| 3 | 1 | 1,499 | lib.rs partial |
| 1, 2 or 4 | 0 | 0 | No other rows |

The 1,743 lines describe the assignment. Only the 244-line file is
complete. K owns component lookups, region indices, traversal, graph
storage, validation order and errors. In lib.rs K owns semantic checks,
predicates, list and page queries, lookups, edits, data compaction,
design selection, remapping, code error attachment, icon redaction
and PlanError display. README.md identifies the adapter and
type boundaries. No test files are assigned to this lane.

## Checks

Run ./check.sh in examples/exact3/plan/semantics. The harness uses
unmodified Rust tests, a scratch adapter and offline locked Cargo.
See evidence.json for commands, exits and digests.

- Stock and adapter each passed 164 exact-plan tests with 3 ignored
  and 28 exact-plan-analysis tests with none ignored. Another
  75 lines of output agreed. Native K matched the Rust refusal on
  the 20,000-definition chain.
- Each of optimized native, forced ASan/UBSan and Pilot passed 435
  checks. The breakdown is 84 paths, 66 source and CSS cases, 45
  diagnostics, 10 edit and surface checks, 56 semantic validations
  and 174 component checks. Of these, 431 compare Rust answers and
  4 exercise private K behavior. All 40 manual mutations failed.
- Lean approved 95 sites with 47 residuals in the predicate module
  and 2,341 with 637 residuals in the joined test library. The modules
  overlap. The residuals retain runtime checks.
- ./check.sh build passed with an absent RUST_TREE. Standalone and
  imported native layouts built. The record audit qualified 48 flat
  records and imported 37 in the test consumer. The Wasm predicate
  module passed 480 Node comparisons.
- Separately, kmutate sampled 40 of 262 possible component faults.
  The final run refused 38 with zero timeouts and exited 1 for the
  two equivalent changes in mutation-survivors.tsv. See README.md for
  the command and oracle/component-mutations.tsv for each result.
  The full check validates the receipt and the committed vectors.
- npm run check passed the caps checks, all 22 regression cases,
  issue formatting and all 1,429 references across 271 LLP documents.

## Compiler update and failure history

The compiler findings list had no semantics hit. The manual audit
found no silent-result patterns. See research.md for the checks.

    AssertionError: ('plan_schema_little', 'plan_rows_new', 'plan_schema_wire_row', 'plan_rows_lent')
    kmutate: the command does not pass on the unchanged copy (exit 1 after 0 s); nothing was seeded
    rows.lsrk [LSR0102] line 899:2 (16055..16104): unknown K function `base_validate`
    TypeError: "delimiter" must be a 1-character string

Adding schema/wire.lsrk repaired the merged build and mutation join.
A separate schema/check.sh emit invocation produced identical accessors
apart from a trailing blank line and then failed on its own reader join.
Adding vendor/base/text in a scratch copy passed verification with
1,062 approvals, 113 residuals and a native build. NOTES.md alerts
the lead. No edits were made to that group.

A color-test mutant looped in an exploratory run. I stopped its native
processes and added a forward chain before the reverse-edge checks.
The clean rerun rejected that change on an incorrect answer. I also
corrected an escaped TSV delimiter and wired the focused diagnostic
suite into the main driver before restarting the full check.

## Earlier failures on the previous pin

The following are diagnostic excerpts from failed attempts.

    Unknown attribute kind (105) (Producer: 'LLVM23.1.5-rust-1.100.1-stable' Reader: 'LLVM APPLE_1_2100.4.1.1_0')
    assert query.count('validate(&plan)')==3
    AssertionError
    {"ok":false,"passed":63,"failed":3,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":1379.912}
    {"ok":false,"passed":170,"failed":2,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":3023.578}
    an_over_long_literal_is_refused_before_it_is_copied
    plan/tests/launch_set.rs:1257:9
    13353

Thin LTO fixed the standalone Rust link. The query harness now harvests
all three original cases. CSS cases 34 through 36 exposed backslash
handling before final LF, CR or form feed. Trimming CSS whitespace
before scanning fixed them. The first fetch_parts adapter copied the
string pool and exceeded the launch allocation bound. K now computes the
window from three integers and the iterator retains its loan.
The two failures among 172 component cases came from asking the private validator for a public error.
Rust rejects a settled derive with an owner before component validation.
The full K check now compares the error table, row and field, on both
lent and owned inputs. A separate private check exercises the nested
guard on that same plan. A single scan replaced the nested word
search that failed Lean cutpoint checking. BLOCKERS.md records the
arena lifetime, import and Wasm probe diagnostics and workarounds.

The mutation suite samples failure paths and boundaries. It does not
establish exhaustive branch coverage. The Rust suites retain their
original ignored cases. No claims are made about unexecuted tests.

## Measurements and next steps

./check.sh bench measures portable asset paths on 14 font fixture
inputs repeated 10,000 times per sample. K took a median 5.340 ms
in 15 rotating samples. The median paired ratio was 3.91 times shipping
Rust and 2.69 times Rust doing the same UTF-8 check. Neither kernel
allocates on the heap. See update2.csv and research.md for quartiles,
the repeat control, shared-host noise and graph storage estimates.
Integrated performance and process peak memory remain unmeasured.
Retain shipping Rust.

One dependency keeps lib.rs partial. The codec group must supply
encode, admitted decode, structure and the value mask. Five call
sites out of 1,499 lines (0.33%) are blocked. See repro/codec.lsrk
and BLOCKERS.md. The Rust adapter publishes Plan and Cow, supplies
Rust type declarations, derives and marker traits, and forwards error
formatting and icon conversion to K. Nested records still need the
lead join. Arena-based graph validation runs natively. The Wasm arena
probe fails with "use of undeclared identifier 'LaserArena'".

No shared declarations were changed. No independent review ran under
the lane restriction. The Astra 6.3, Fable and Neon seats remain open.
