# Environment group handoff

The assigned 1,173 Rust lines reached group rung 3. No files are
at rungs 0, 1, 2 or 4. The crate-wide result belongs to the lead.

| Rust source | Lines | Status | Rung |
|---|---:|---|---:|
| kernel/style/src/style/cells.rs | 237 | complete | 3 |
| kernel/style/src/style/env.rs | 936 | partial | 3 |

The cells row advanced from partial. K now projects the shared
StyleValue, Dimension and Env, evaluates comparisons and returns
the typed value or KsError. The environment row uses the published
grid, rectangle, property, row, comparison, term and diagnostic
types. K owns the runtime operations. Rust exposes mutable fields,
supplies storage, holds the lock and performs diagnostic actions.
The generated calls cannot be used in const fn. Rect::new and
Env::new therefore lose Rust constant evaluation in the disposable
adapter. The reduced example gives

```text
error[E0015]: cannot call non-const function `laser_ks_env_new` in constant functions
```

The lead must remove cells.rs from the shared waiting ledger and
use 936 lines for env.rs. The group checked the revised totals in
memory and left the lead's files unchanged. See NOTES.md for the
detached grid representation and borrowed repeat and breadth data.
BLOCKERS.md includes reproductions and authoring friction.

## Verification

The full command is ./check.sh in the environment group. See
evidence.json, dependent.json, baseline.json and research.md there.

- Both native and Wasm builds verified with Lean, each with 7,371
  approved sites and 3,142 residual checks. A build with no Rust
  source available had the same joined source hash.
- Stock and overlay matched 5,241 records and the generated comparison
  passed 1,000,000 cases. All 118 focused tests passed on native O3,
  ASan/UBSan, Pilot and Node Wasm.
- All 127 named faults and 40 binding skips were rejected. The five
  updated modules rejected 196 of 200 sampled mutations. The four
  equivalent survivors are documented. Across all eleven files
  the ledger contains 407 refusals and 16 equivalents.
- Stock and overlay each passed 153 style, 30 SVG and 279 Forma tests.
  SVG did not exercise the group. Forma exercised five bindings.
  Bypassing ks_env_new caused 207 Forma failures.
- Nine release pairs over 140,000 calls gave stock and adapter medians
  of 81.99 and 395.52 ms, a median paired change of +441.14% and
  maximum process RSS of 3 MiB for each. The benchmark includes
  Rust projections and allocations. The shared machine was noisy.

## Earlier failures

The first parallel Forma overlay passed 278 tests and failed one
wall-clock assertion. Both complete suites passed with one test
thread and the original assertion. The failing binary reported

```text
test export_dials::a_baseline_whose_references_multiply_is_refused_quickly ... FAILED
test result: FAILED. 224 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.59s
assertion failed: started.elapsed().as_secs() < 5
```

The earlier replay, mutation, parser and harness failures and
their fixes remain in research.md and BLOCKERS.md. One automatic
approval review rejected an attempt to delete the earlier failure
JSON with rm -f. That output was moved to scratch for retention.
