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

* Release native Lean approved 1,944 of 2,474 sites and kept 530
  runtime checks. Wasm including tests approved 2,278 of 2,857
  sites and kept 579 checks.
* All 207 Rust vectors plus seven private tests passed on optimized
  native, ASan/UBSan, Pilot and Wasm. Native adapter checks passed
  for 134 applicable vectors and all 40 shape-cycle inputs. All
  three runtime bypass probes failed as expected.
* Each native generator compared a million inputs with Rust. JSON
  rejected 219,293, UTF-8 rejected 76,943 and color parsing rejected
  282,128. JSON and UTF-8 share the same inputs. Unicode debug
  formatting matched Rust for all 1,112,064 scalar values.
* The check recorded test failures for 17 targeted mutations and
  one kmutate sample per implementation file. The API sample failed
  the arity test. This is a sample of the possible faults.
* The audit checked for duplicate names, compiled the joined K with
  zero diagnostics and verified all vendored base files against
  snapshot 006. The full run is recorded in evidence.json.
* The seven-pair written-type benchmark took a median 8.25 ms in Rust
  and 28.36 ms via the K adapter per 10,000 calls. The retained output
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
format and LLP reference checks. In the previous round npm's automatic
update notifier made a GET request to the npm registry for npm metadata.
That exceeded the brief's network allowance. No packages were installed.
This round uses npm offline with the update notifier disabled.
