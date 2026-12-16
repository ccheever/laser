# Environment group handoff

The assigned 1,173 Rust lines reached group rung 3. No files are
at rungs 0, 1, 2 or 4. The crate-wide result belongs to the lead.

| Rust source | Lines | Status | Rung |
|---|---:|---|---:|
| kernel/style/src/style/cells.rs | 237 | complete | 3 |
| kernel/style/src/style/env.rs | 936 | partial | 3 |

Both rows retain their prior rung and status. K now owns the
environment payload layout, optional offsets, font presence mask,
typed grid publication, term conversion and diagnostic rendering.
Rust converts the public fields, lends Vec and String backing and
performs synchronization and host I/O. The K adapter still costs
more than stock Rust in the release benchmark.

The only missing compiler capability is constant evaluation of a
generated binding. Rect::new and Env::new lose const fn in the
disposable bridge. These two constructors span 32 source lines and
hold back the 936-line env.rs row. The three-line repro/zero.lsrk
built on the pinned compiler. Compiling repro/zero.rs reported

```text
error[E0015]: cannot call non-const function `laser_ks_env_zero` in constant functions
```

The lead must remove cells.rs from the shared waiting ledger and
use 936 lines for env.rs. The group checked the revised totals in
memory and left the lead's files unchanged. See NOTES.md for the
detached grid representation and borrowed repeat and breadth data.
BLOCKERS.md includes reproductions and authoring friction.

## Verification

The full command is ./check.sh in the environment group. See
evidence.json, dependent.json, baseline.json and research.md there.

- On K 3214567e both native64 and wasm32 recorded 7,431 approved
  sites and 3,148 residual checks. Both also built with no Rust
  source available. The production source hashes matched.
- Stock and overlay matched 5,241 records and the generated comparison
  passed 1,000,000 cases. All 139 tests passed on native O3,
  ASan/UBSan, Pilot and Node Wasm.
- Each of 16,384 generated float cases matched the callable stock
  method by bits. Two optimized Rust call sites chose different NaN
  payloads in 13 results. K follows the callable method. The evidence
  records all 13 differences. Only Linux x86-64 had a Rust oracle.
- The check rejected 147 named faults, 38 binding skips and 57
  original-body substitutions. The two changed K files rejected
  77 of 80 sampled changes. The other three preserve the result.
  The combined ledger has 444 refusals and 19 equivalents.
- Stock and overlay passed 153 style and 30 SVG tests. SVG exercised
  no group binding. The additional Forma suite passed 279 tests
  on both builds and exercised three group bindings. Skipping
  ks_env_new caused 207 Forma failures.
- The standalone builds and repository check passed. The sample
  ledger verified 463 records and 183 input hashes.
- Nine release pairs over 140,000 calls gave stock and adapter
  medians of 37.56 and 147.65 ms, a median paired change of +294.09%
  and maximum process RSS of 3 MiB each.

The bridge chunks rectangle and font copies. Text parsers still
take a single u32-sized slice. Inputs of 4 GiB or more were not
tested. The historical ledger and crate-wide coverage belong to
the lead.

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
