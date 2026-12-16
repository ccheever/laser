# Region case blockers

## Integration

The full check runs unmodified Cargo tests for exact-core-plan and
exact-core-cost. The debug assertions are essential for the sixth
nan_bits case. Both Cargo suites exit 101. The gate
compares outcomes by test name and checks that the census bytes
agree. Five extra allocation failures keep the gate red.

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
 right: (33, 45)
engine/core-cost/tests/phases.rs:158:5
155184 bytes at one row
```

All four plan diagnostics reproduced exactly in the same linked
binary with CP_CASE_TRACE and CP_CASE_SKIP unset. The component
case affected by the earlier tracing code now passes in the full
run. No budget or expected count changed.

## Portable coverage

The seven paths contain tests and fixtures only. Every case ran in
the native join. Full three-arm replay would need portable versions
of the complete admission, mount, rendering, publication, matching
and callback paths. The live tests still use Rust for parts of those
operations. The plan reserves those implementations for their
production owners. Keep the rows at rung 1. Only the division,
retention and lowering projections have portable differential evidence.

## Audit scope

The run used macOS arm64. Linux x86-64 was unavailable here.
Long bytecode and its linked text now use bounded K calls with
wide program counters and jump lookup across page boundaries.
The checks cover small pages, real 4096-step boundaries and wide
offsets. They do not allocate a multi-gigabyte wire. The separate
value, stack and schema scratch buffers still have an ABI ceiling.
This group claims no production panic or state recovery path.

The negative control substitutes the original Rust one_nan after
calling K. Other bindings are challenged with a default or an error
after a successful K return. This tests that each witness depends
on that result. It cannot prove use of every field of every result.
The all-group ledger issue reported at aa4e82d684 is resolved.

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
- The K refusal generator tried to bind its four-word workspace as
  `var out: FixedArray[u64,4]=fixed_new()`. LSR0002 rejected the
  reserved name. The same declaration with `lowered` works.
- Reading CP_CASE_TRACE allocated in an unrelated test before the
  probe checked the current thread. A static name filter in the
  generated modules fixes this. Defining that filter outside ffi
  failed with E0425 during the standalone build.
- LSR0105 in ce_dec_inverse came from the selector truncating the
  joined function at an internal blank line. Keeping the indented
  continuation preserves the original final return. No K change to
  ce_dec_inverse was necessary.
- The refreshed redirect graph initially failed with LSR0102 for
  loc_check_table, loc_reply and base_validate. Following the route
  order through declarations and joining the shared text fixed it.
