# Region case blockers

## Integration

The full check runs unmodified Cargo tests for exact-core-plan and
exact-core-cost. The debug assertions are essential for the sixth
nan_bits case. Both trees exit 101. These failures keep the gate red.

1. The original and linked census both fail in tests/census.rs:344.
   The stock and linked candidates have the same SHA-256 and count
   83 apps. The pinned ledger starts with 81. Do not regenerate it
   from the adapter.
2. The linked plan has three list allocation failures and one shape
   and lowering allocation failure. Re-running just those four original
   tests without CP_CASE_TRACE still fails all four. The evaluator
   bridge allocates fresh work vectors and serializes borrowed values.
   Reuse and value lifetime across calls belong with the providers.
3. The dependent's live first-revision limit is 155000 bytes. Stock
   holds 149552 bytes. The linked graph holds 155184. Both add 8153
   bytes per row. A persistent difference of 5632 bytes at both sizes
   needs tracing across the retained stores.

The stock diagnosis and selected linked diagnostics follow. See
evidence.json for command and case names. The complete linked log
remains in the build directory after failure.

```text
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
engine/core-plan/src/state/list/work_tests.rs:356:5
100 one-cell: [1, 1, 3, 131, 101724] exceeds [4, 1, 8, 512, 32768]
engine/core-plan/src/state/list/work_tests.rs:518:13
100 reverse: [1, 4, 108, 1496, 4218673] exceeds [96, 32, 356, 22784, 1150976]
engine/core-plan/src/state/list/work_tests.rs:1495:5
1251319 to 1267615 in 8 rows
engine/core-plan/src/tabs_tests.rs:128:9
assertion `left == right` failed:  content-visibility="auto": allocations of shape and lowering
  left: (36, 48)
 right: (41, 46)
engine/core-cost/tests/phases.rs:158:5
155184 bytes at one row
```

With logging disabled the tab allocation pairs were (36, 48) and
(33, 45). The other three diagnostics reproduced exactly. No budget
or expected count changed.

## Portable coverage

The seven paths contain tests and fixtures only. Every case ran in
the native join. Full three-arm replay would need portable versions
of the complete admission, mount, rendering, publication, matching
and callback paths. The live tests still use Rust for parts of those
operations. The plan reserves those implementations for their
production owners. Keep the rows at rung 1. Only the division,
retention and lowering projections have portable differential evidence.

## Friction

No missing language construct blocked this test group. No compiler
patch or change to the shared schema is requested.

- The native owner command with Lean did not print numeric site totals.
  Keep counts for the separately verified K functions. It would help
  if the owner build reported the same approved and residual split.
- Kept raw number bits as u64 in the input stream. A float round trip
  would hide the NaN distinction being tested. The desired interface
  here is exactly the current ce_held_bits(bits) call.
- The evaluator's Rust mirror of ValueError failed with E0308 when
  linked to plan. The scratch facade now re-exports the original type.
  An observer macro accidentally reached a const assertion and failed
  with E0015. Scoping it to the test bodies preserved the const check.
- A loan of scope.routes() in the standalone adapter was observable
  during row key evaluation. The K call branch now requests that loan
  on demand through the existing pure-interval retry. A provider API
  with explicit route requests would remove the local join edit.
