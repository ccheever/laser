# Plan semantics lane

The independent audit covered two assigned sources at Exact3 fa6a2bcc.
The rerun used K 2f0700f0 on macOS-27.2.1-arm64-arm-64bit and rustc 1.100.1 (20ddd0171 2026-11-25).
The port stays experimental and shipping Rust remains in place.

| Highest rung | Files | Assigned Rust lines | Status |
|---|---:|---:|---|
| 3 | 1 | 244 | components.rs complete |
| 3 | 1 | 1,499 | lib.rs partial |
| 1, 2 or 4 | 0 | 0 | No other rows |

Both files reached native rung 3. No test files are assigned to this
group. The coordinator alone confirms rung 4. K owns component lookups,
region indices, traversal, graph storage, validation order and errors.
The shared K codec now supplies all five calls previously excluded from
lib.rs. The host still stages the ABI calls, publishes the Rust Plan,
Cow and iterator carriers and supplies Rust declarations and trait glue.
The lead resolved the duplicate coverage rows. See NOTES.md for the
remaining aggregate line-count difference.

## Checks

The clean run used git archive f745f2195 with fresh caches.
Both the Rust-free build and full check exited zero. All
30,204 regular file hashes matched before and after.
The later singleton slot assertion also ran separately against stock
Rust, the failing old adapter and the corrected adapter. Its result
does not change the archived probe output. The release measurements
are separate. The Linux rerun belongs to the coordinator.

- Stock and K-backed exact-plan each passed 164 with 3 ignored.
  The dependent exact-plan-analysis passed 28 with 0 ignored on both.
  101 extra output lines matched. Both builds also agreed on
  12 caught panics and the full-width ID cases.
- All 686 tests passed on each of the three K arms. The replay
  sources include 90 paths, 74 source cases, 45 diagnostic cases,
  6 redecode cases, 8 edits, 264 validation cases and
  178 component cases including 2 private checks.
  Native K matched the 20,000-definition chain. Node verified
  534 Wasm predicate answers. The pinned Unicode debug table matched.
- The native generator compared 4,000,000 cases across paths,
  CSS, route guard resources and static pages, plus
  62,500 invalid UTF-8 cases per text predicate.
- The fixed fault checks rejected 49 edits. Live kmutate on
  11 files rejected 396 of 402 sampled edits. Every survivor
  is explained in mutation-survivors.tsv. The adapter controls caught
  26 bypasses including both public substitutions. These
  samples do not establish exhaustive branch coverage.
- Lean approved 95 sites with 47 residuals for the predicate module
  and 2,867 with 892 residuals for the full test library. Residuals
  retain checks. The production join also passed laser check. The
  record experiment imported 39 of the 48 eligible declarations.
- The repository check passed all budgets, 22 regression cases, issue
  formatting and LLP checks. README.md counts scaffolding separately.

See AUDIT-RESPONSE.md for the mapping of each finding to its checks.
The commands, digests, counts, bypasses and tool identities are in
evidence.json. A new run prints its own receipt in scratch.

## Update 3 failure history

    owner 4294967294 Err(Any { .. })
    owner 4294967295 Ok(None)
    hold 4294967295 Some(SlotsId(9))
    assert s.count(page)==1
    [LSR0105] expected MutSlice[u8], found Slice[u8]
    KeyError: 'PLAN_RUSTC'
    canonical Ok(None)
    assertion failed: n > 0
    error: use of undeclared identifier 'LaserArena'

The ID probes reproduced all three mismatches before the projection
fix. Adding values/page repaired the updated import check. Indexed
copies replaced mutable tail loans. Scoping the sibling codec import
prevented Python from invoking the sibling overlay. A maximum router
must give BadReference. Preserving presence fixed that input. The
header patcher initially treated an empty optional label as present.
Reading the host's length-prefixed strings as ordinary spans fixed it.
I stopped an intermediate archive run at c8137acc2 after its build to
restart from the production redecode revision. The isolated arena Wasm
probe still fails. The predicate build passes. BLOCKERS.md records
the target limitation and the Rust publication boundary.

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

In the release path benchmark K took 5.414 ms per sample. Median
paired cost was 3.97 times shipping Rust and 2.75 times Rust with a
UTF-8 check. Neither kernel allocates on the heap. The public adapters
were 8.93 times slower for validation, 5.61 for redecode and 7.13 for
design. Median whole-process peak RSS ranged from 3.03 to 3.22 MiB
for K-backed calls and 2.84 to 3.06 MiB for Rust. See update3.csv,
integrated.csv and research.md for paired results and uncertainty.
No parity claim. Keep Rust. Profile the projections and ownership
costs separately before considering adoption.

Two quadratic paths remain in deduplication and package ordering.
Whole-plan Wasm is blocked by the arena runtime. Nested records
require joining on native. The final publication and trait boundary
keeps lib.rs partial. No shared declarations were changed. The lane
brief disallows convening reviewers, so the Astra 6.3, Fable and
Neon design seats remain open. The supplied independent audit is
addressed in AUDIT-RESPONSE.md.
