# Module group report

K owns the three assigned source files. The two test files remain
Rust fixtures. All five paths have been replayed or ported. The pinned
contract suite has 116 failures even with no adapter, blocking rung 3.

## Coverage by highest rung

| Rung | Files | Brief lines | Inventory lines | Scope |
|---|---:|---:|---:|---|
| 1 | 1 | 171 | 172 | shape_cycles.rs, native replay only |
| 2 | 4 | 1,590 | 1,594 | Three complete sources and the dotted keyword fixture |
| 3 | 0 | 0 | 0 | Full suite fails |
| Total | 5 | 1,761 | 1,766 | 1,568 source and 193 test lines in the brief |

The shared inventory counts newlines plus one per file. Coverage excludes
vendor code, bindings, the adapter and the oracle. The dotted call uses
constructed geolocation metadata. No formatter or type checker work is
claimed for either Rust fixture.

## Checks

* Release native Lean approved 1,942 of 2,472 sites with 530 residual.
  Wasm including tests approved 2,223 of 2,784 with 561 residual.
* 191 Rust vectors plus four private tests passed on optimized native,
  ASan/UBSan, Pilot and Wasm. Native adapter checks passed for the 118
  applicable vectors and all 40 shape-cycle inputs. All three runtime
  bypass probes failed as expected. One million seeded native JSON
  cases matched Rust, including 219,293 rejected inputs.
* All 15 targeted K mutations and one kmutate sample per implementation
  file were refused. One sample changed a range in api.lsrk and
  failed to compile with `expected exclusive upper bound '..<'`.
  The targeted dispatch, arity and UTF-8 faults all compiled and
  failed tests. The sample does not establish exhaustive coverage.
* The full run and supplemental harness reruns are in evidence.json.
  The supplemental runs rechecked the harvest, added native adapter
  assertions and four mutations, and repeated native, sanitized, Pilot
  and Wasm replay after adding a truncated UTF-8 test.
* The seven-pair written-type benchmark took a median 14.20 ms in Rust
  and 26.60 ms via the K adapter per 10,000 calls. The retained output
  sizes were 76 bytes of Rust string capacity and 2,176 bytes of K loans.
  This measures a small query and excludes peak allocation.

## Integration blocker

Both copies ran the full unfiltered, offline, locked contract and
exact-agent-mcp tests. Each contract run had 2,275 passes, 116 failures
and four ignored. All ten tests from assigned paths passed, as did
all 19 dependent tests. Failure names matched. This comparison alone
cannot establish that every failing execution behaved identically.

Both Cargo invocations exited 101. The complete failed names are in
evidence.json. The five failing targets reported the following counts
in the same order in both runs.

```
it             test result: FAILED. 1820 passed; 108 failed; 1 ignored
llp1248_wave1  test result: FAILED. 1 passed; 1 failed; 0 ignored
pages          test result: FAILED. 11 passed; 1 failed; 0 ignored
ported         test result: FAILED. 7 passed; 2 failed; 0 ignored
vnext          test result: FAILED. 17 passed; 4 failed; 0 ignored
```

For example, the stock and adapted runs both reported

```
---- alert_parts::a_shape_the_source_does_not_prove_stays_as_written stdout ----
called `Result::unwrap()` on an `Err` value: "Refusal { reason: Table, detail: \"regions.container\", fix: \"repair the plan or launch URL, or regenerate its evaluator links\" }"
```

The check keeps this failure visible and exits 1 with `Failed: integration`.
The original suite needs a green baseline outside the five assigned paths
before this group can demonstrate rung 3. Rerun ./check.sh at that point.

## Repository gate

The required npm run check passed the budgets, 22 cap tests, issue
format and LLP reference checks. During the first run npm's automatic
update notifier made a GET request to the npm registry for npm metadata.
That exceeded the brief's network allowance. No packages were installed.
The final gate uses npm offline with the update notifier disabled.
