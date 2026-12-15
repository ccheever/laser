# Plan semantics lane

This report covers the two assigned source files at Exact3 fa6a2bcc
on Laser dc92ac9b. Both reached native rung 3. The experimental port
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
design selection and remapping. README.md identifies the adapter and
type boundaries. No test files are assigned to this lane.

## Checks

Run ./check.sh in examples/exact3/plan/semantics with the lane tools
and RUST_TREE. See evidence.json for commands, exits and vector digests.

- Both stock Rust and the runtime K adapter passed 164 exact-plan tests
  with three ignored and 28 exact-plan-analysis tests with none ignored.
  The two runs used unchanged test sources. Additional probes agreed on
  26 lines of output. The 20,000-definition chain agreed on native K.
- The compiler approved 95 sites with 47 residuals in the predicate
  module and 2,283 with 611 residuals in the joined test library.
  These modules overlap. The residuals retain runtime checks.
- ./check.sh build also passed with an absent RUST_TREE. Both native
  layouts built. The import experiment qualified 48 records and this
  consumer imported 37. The Wasm subset passed 480 Node comparisons.
- 385 tests passed on each of optimized native, forced ASan/UBSan and
  Pilot. These cover 84 paths, 66 word and name cases, five edit checks,
  56 full validation checks and 174 component checks. Of the 385,
  381 compare Rust answers and 4 exercise private K behavior.
  The harness rejected all 35 seeded mutations.
- npm run check passed the caps checks, all 22 regression cases, issue
  formatting and all 1,185 LLP references.

## Failures observed during development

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
inputs repeated 10,000 times per sample. Across 15 rotating pairs K
took a median 4.911 ms. The median paired ratio was 4.01 times shipping
Rust and 2.64 times Rust with the same UTF-8 check. Neither predicate
allocates on the heap. See matched.csv and research.md for quartiles,
the repeat control, graph storage costs and limitations. Whole-plan
performance and peak process memory remain unmeasured. Retain Rust.

The codec group must provide K encode, admitted decode, structure and
value mask production before redecode and design can run end to end
in K. The Rust adapter still publishes Rust Plan and Cow values and
owns the Rust trait implementations and diagnostic presentation. The
lead join is required for nested and boolean records. Freestanding
Wasm lacks the arena implementation needed by graph validation.
NOTES.md describes the join. No shared declarations were changed.
No independent review ran under the lane restriction. The Astra 6.3,
Fable and Neon seats remain open for the coordinator.
