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

The full run uses compiler update 7. The third audit confirmed all
five rows. The new Rust vectors cover unsigned limits on either side
of two rounding midpoints and shape paths with an empty option name.
The private order test checks both an exact fit and a short workspace.
All [41 targeted mutations](oracle/faults.tsv) failed named tests,
including the three changes that survived the reviewer's initial run.

* Release native Lean approved 1,953 of 2,523 sites and kept 570
  runtime checks. Wasm including tests approved 2,439 of 3,115
  sites and kept 676 checks. The roundtrip build approved 1,970 of
  2,545 sites and kept 575 runtime checks.
* All 276 Rust vectors plus thirteen private tests passed on optimized
  native, ASan/UBSan, Pilot and Wasm. Native adapter checks passed
  for 197 applicable vectors and all 40 shape-cycle inputs. All
  three skipped calls failed as expected. Substituting Rust's written
  answer before or after K reproduced all 276 rows but failed both
  probes in each case.
* Each native generator compared a million inputs with Rust. JSON
  rejected 219,293, UTF-8 rejected 76,943 and color parsing rejected
  282,128. JSON and UTF-8 share the same inputs. Unicode debug
  formatting matched Rust for all 1,112,064 scalar values.
* All 18 new samples across bounds, rewrite and JSON were rejected.
  Sixteen failed Wasm replays and two failed compilation. The other
  72 samples retain their original compiler pin from update 6. Of these,
  63 failed Wasm replays, six failed compilation and
  [three were equivalent](mutation-survivors.tsv). A separate update 6
  sweep compared the declaration storage guard across 5,354 calls per
  build. Every reply and all successful outputs matched.
* Descending substitute objects with 10,000, 20,000 and 40,000 keys
  matched Rust after sorting and duplicate replacement. In the full
  run the K adapter took 67.23, 112.50 and 299.93 ms respectively.
* The audit checked for duplicate names, compiled the joined K with
  zero diagnostics and verified all vendored base files against
  snapshot 007. The full run is recorded in evidence.json.
* The seven-pair written-type benchmark took a median 8.18 ms in Rust
  and 25.67 ms via the K adapter per 10,000 calls. The retained output
  sizes were 76 bytes of Rust string capacity and 2,176 bytes of K loans.
  This measures a small query and excludes peak allocation.

## Integration blocker

Both copies ran the full unfiltered, offline, locked contract and
exact-agent-mcp tests. All ten tests from assigned paths passed, as
did all 19 dependent tests. Both Rustdoc targets completed. The
unmodified suite reached operations 0, 2, 3 and 6 through the installed
adapter. A separate probe compared generated records against Rust
and recorded a completed K call for operation 4. A changed output
byte also reached the caller of the installed written function.

| Run | Contract passed | Failed | Ignored | Cargo exit |
|---|---:|---:|---:|---:|
| Stock | 2,275 | 116 | 4 | 101 |
| Adapter | 2,275 | 116 | 4 | 101 |

Both runs on this Linux host failed the same 116 test names. There
were no additions or removals. The five failing targets reported the
following counts.

| Target | Stock passed / failed / ignored | Adapter passed / failed / ignored |
|---|---|---|
| it | 1,820 / 108 / 1 | 1,820 / 108 / 1 |
| llp1248_wave1 | 1 / 1 / 0 | 1 / 1 / 0 |
| pages | 11 / 1 / 0 | 11 / 1 / 0 |
| ported | 7 / 2 / 0 | 7 / 2 / 0 |
| vnext | 17 / 4 / 0 | 17 / 4 / 0 |

An earlier run had one additional adapted failure. Preview
verification took 208 ms against a 200 ms limit. It passed three
isolated reruns and both full runs on the current compiler. The
reviewer's Darwin runs both aborted on a Rust stack overflow in the
integration suite. Those totals cannot be compared directly to Linux.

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
format and LLP reference checks. In an earlier round npm's automatic
update notifier made a GET request to the npm registry for npm metadata.
That exceeded the brief's network allowance. No packages were installed.
This round uses npm offline with the update notifier disabled.
