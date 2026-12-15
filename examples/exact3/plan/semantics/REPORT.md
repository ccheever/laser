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

## Standalone audit

1. The check used the compiler identified by K_PIN and rustc --version. No silent finding or f32 arithmetic applied. Pinned Rust regenerated the same Unicode debug table across 1,112,064 scalar values.
2. The archived checkout runs with externally supplied paths, fresh build caches and no lane variables. Cargo emits the rlib paths. The driver writes a fresh scratch report. The host here is macOS arm64. Linux x86-64 is unverified.
3. The archived build with RUST_TREE unset builds both native joins and the predicate Wasm module. Shared generated K supplies the row layouts and readers.
4. The scratch adapter calls K at runtime for the claimed bodies. The owner lookup now calls plan_owner_region. Rust still supplies codec images and publication.
5. The two source rows use wc -l. No test rows belong here. The parent table still duplicates both with an extra line apiece. NOTES.md requests deletion by the lead.
6. Checked lengths, u64 edit indices and explicit K refusals preserve the observed Rust panic and interning order. Both builds run 12 caught-panic cases.
7. All ten implementation files were sampled. The final 400 faults produced 395 refusals and five equivalent survivors, with no timeouts. See oracle/mutations and mutation-survivors.tsv.

## Checks

Run ./check.sh in examples/exact3/plan/semantics. The harness uses
unmodified Rust tests, a scratch adapter and offline locked Cargo.
See evidence.json for commands, exits and digests. The archive at
b15ea2da1 was extracted with git archive HEAD. The build ran with
RUST_TREE unset and the full check used a separate cold Cargo target.
SHA-256 manifests of all 20,640 regular files matched before and after.
Only documentation, recorded results and retirement of the superseded
component-only receipt followed this code revision.

- Stock and adapter each passed 164 exact-plan tests with 3 ignored
  and 28 exact-plan-analysis tests with none ignored. Another 78
  lines agreed. The extra runtime replays compare the complete output
  from the sources, validation and edit drivers. Native K matched
  Rust on a 20,000-definition chain.
- The K suites comprise 85 paths, 68 source and CSS cases, 47
  diagnostics, 18 edits and lookups, 225 validation and query tests,
  and 174 component cases. Of these 617 checks, 597 compare Rust
  answers and 20 exercise private guards. The Wasm predicate subset
  has 480 Node comparisons.
- All three arms passed the 617 checks. All 40 deliberate mutations
  were rejected. Lean approved 95 sites with 47 residuals for predicates
  and 2,384 with 657 residuals in the full native test library. These
  modules overlap. Residuals retain runtime checks. The record audit
  qualified 48 shared declarations and imported 38 in the test join.
- Of 400 sampled mutations, kmutate exited 1 for components, base
  and edits. The survivors are two redundant component traversals,
  two early checks backed by the generated zero-row behavior and
  one index guard backed by the checked replace. The other seven
  samples all exited 0. The full check verifies every receipt.
- The ten production K files total 1,271 lines. The 1,330 adapter
  lines include the Rust probes and K test entry points. The oracle
  also has 956 Rust lines, 417 Python lines, 28 Wasm runner lines,
  279 handwritten guard lines, 22 private state lines, 84 layout
  lines and 6 compressed test sources. The shell launcher has 11 lines.
- npm run check passed the budgets, all 22 regression cases,
  issue formatting and 1,497 references across 271 LLP documents.

## Standalone audit failure history

    [LSR1005] cannot consume outer moved value inside a loop body
    kmutate: the command does not pass on the unchanged copy (exit 1 after 0 s)
    range end index 4294967295 out of range for slice of length 16
    AssertionError in mutation_receipt

Moving arena construction back into a per-query helper fixed the
loop and allowed the unchanged copy to run. The malformed next
expression from format.rs panics if passed directly to Rust semantic
validation. That case now goes through the original decode rejection
and a separate K invalid-span probe. The first check running during
the receipt migration loaded the old one-file verifier and saw the
new multi-file survivor list. The archive uses one committed version
of the verifier, vectors and list. An exploratory scratch driver
also used the wrong current directory for ./sources. Rebinding it
to the existing scratch build passed all three replay comparisons.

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
inputs repeated 10,000 times per sample. K took a median 5.416 ms
in 15 rotating archive samples. The median paired ratio was 3.95 times
shipping Rust and 2.75 times Rust doing the same UTF-8 check. Neither
kernel allocates on the heap. See audit.csv and research.md for quartiles,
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
