# Module group report

K owns the three assigned source files. The two test files remain
Rust fixtures. All five paths have been replayed or ported. A stock
contract suite failure outside the group blocks rung 3. See the
[audit response](AUDIT-RESPONSE.md) for the fixes and regression cases.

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

* Release native Lean approved 1,948 of 2,515 sites and kept 567
  runtime checks. Wasm including tests approved 2,376 of 3,016
  sites and kept 640 checks.
* All 241 Rust vectors plus twelve private tests passed on optimized
  native, ASan/UBSan, Pilot and Wasm. Native adapter checks passed
  for 166 applicable vectors and all 40 shape-cycle inputs. All
  three skipped calls failed as expected. Substituting Rust's written
  answer reproduced the 241 rows exactly and failed both call probes.
* Each native generator compared a million inputs with Rust. JSON
  rejected 219,293, UTF-8 rejected 76,943 and color parsing rejected
  282,128. JSON and UTF-8 share the same inputs. Unicode debug
  formatting matched Rust for all 1,112,064 scalar values.
* All 30 targeted faults caused named test failures. Of 90 samples
  from kmutate, 81 failed a replay, seven were rejected at compile
  time and two were equivalent. The reasons are in
  [mutation-survivors.tsv](mutation-survivors.tsv).
* Descending substitute objects with 10,000, 20,000 and 40,000 keys
  matched Rust after sorting and duplicate replacement. In the full
  run the K adapter took 25.93, 49.77 and 92.60 ms respectively.
* The audit checked for duplicate names, compiled the joined K with
  zero diagnostics and verified all vendored base files against
  snapshot 006. The full run is recorded in evidence.json.
* The seven-pair written-type benchmark took a median 8.53 ms in Rust
  and 25.40 ms via the K adapter per 10,000 calls. The retained output
  sizes were 76 bytes of Rust string capacity and 2,176 bytes of K loans.
  This measures a small query and excludes peak allocation.

## Integration blocker

Both copies ran the full unfiltered, offline, locked contract and
exact-agent-mcp tests. All ten tests from assigned paths passed, as
did all 19 dependent tests. Both Rustdoc targets completed. The
unmodified suite reached operations 0, 2, 3 and 6 through the installed
adapter. A separate probe compared generated records against Rust
and recorded a completed K call for operation 4.

| Run | Contract passed | Failed | Ignored | Cargo exit |
|---|---:|---:|---:|---:|
| Stock | 2,275 | 116 | 4 | 101 |
| Adapter | 2,274 | 117 | 4 | 101 |

All 116 stock failures recurred. The adapter run additionally failed
`llp1223_003::llp1223_multifile_why_and_verified_previews`. Its result
check passed, followed by this timing assertion.

```
hostless preview verification should take < 200 ms, took 208 ms
```

Three isolated reruns of the same adapter test binary passed. This
does not establish the cause of the timing difference. The check
preserves both exits and the full failure sets. The timing classifier
was rerun on the retained logs after adding the preview assertion.
It checked the original suite summaries before classifying the difference. The five
failing targets reported the following counts.

| Target | Stock passed / failed / ignored | Adapter passed / failed / ignored |
|---|---|---|
| it | 1,820 / 108 / 1 | 1,820 / 108 / 1 |
| llp1248_wave1 | 1 / 1 / 0 | 1 / 1 / 0 |
| pages | 11 / 1 / 0 | 11 / 1 / 0 |
| ported | 7 / 2 / 0 | 7 / 2 / 0 |
| vnext | 17 / 4 / 0 | 16 / 5 / 0 |

An earlier adapter run failed a different extra test. At
`forma_check.rs:470` it printed `broken again: the newest build fails`.
That test passed three isolated reruns and the final full run.
The earlier dependent Rustdoc command also reported
`error[E0463]: can't find crate for contract`. Giving Rustdoc the
same dependency search path as rustc resolved that failure.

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
