# Web active lane

The shipping publisher stays in Rust. The experiment moved both
outstanding files forward. Neither has enough evidence to change rungs.
The [ledger](coverage.csv) covers all nine paths and 2597 original lines.

| Rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 4 | 1019 | All assigned Rust tests replayed through the adapter |
| 1 | 0 | 0 | |
| 2 | 5 | 1578 | Three complete rows and two differential subsets |
| 3 | 0 | 0 | Full web and dependent suites remain red |
| 4 | 0 | 0 | No adoption |

## What changed

* **active.rs, 1029 lines, partial.** WebActiveStore owns the five
  ordered page collections, dependency ranges, reachable slots, control
  literals and ordered projections. K selects which handlers affect
  each binding and writes the control setup, statements, finite checks
  and diagnostic labels. Rust lends lowered objects, collects plan
  roots and invokes the lowering, hook and census providers.
* **live_replies.rs, 183 lines, partial.** WebReplyStore owns the
  reader sites and input keys, typed stream table and clone contents.
  K resolves optional callbacks, checks errors in source order and
  schedules rendering in resource order. Rust still lends Contract
  and plan facts and calls Census::action_expression in turn scope.
* **auth.rs, complete at rung 2.** Removed the Rust diagnostic cache.
  The runtime K decision maps to one of four immutable strings for
  the static Rust return type. The build and reader rows also remain
  complete at rung 2. No source row was promoted.

## Checks on 335a4d45

The unchanged check is preserved at commit 9f0c0277a. It passed 61
publication and 112 reader tests on each arm, 15 targeted and 72 sampled
faults, all 19 assigned cases and the million-input reader comparison.
Its web suite passed 1038 cases, failed 46 and ignored 250. The dependent
passed 85, failed 6 and ignored 21. All 52 failures matched stock by
name and panic location.

The [revised receipt](evidence.json) uses Rust fa6a2bcc and the same
compiler. Both full checks exited nonzero. The revised run used the
isolated build copy. Its implementation, adapters, generated vectors and
test inputs match the committed version. One trailing blank line in
the Python vector generator was removed from the checkout.

* Optimized native, sanitizer and Pilot each passed 70 publication and
  112 reader tests, with no fuel exhaustion. Node ran 42 publication
  vectors in 83 calls and 91 reader vectors. The seven-group join checked
  149 files. Native64 and wasm32 each had 1117 Lean approvals and 341
  residual checks for publication and 1349 approvals and 1897 residuals
  for the reader.
* The generated comparisons matched original Rust on 48 pages with two
  traversals each, 48 reply manifest variants (19 accepted, 29 refused)
  and three sets of one million inputs each. The reader accepted 550073
  and refused 449927. Bytecode decoding accepted 123336 and refused
  876664 with 2806109 decoded instructions. The third set compared
  reader selections, lookups, statuses and template bytes in replies.
* All four substitutions preserved the answer and changed the required
  call trace. The named tests rejected 21 targeted changes. All 104 sampled
  changes were rejected. The [sample receipts](sweep.json) carry the
  compiler pin and source, vector and result digests. The five changed
  or new implementation files contributed 40 fresh samples. The other
  64 were retained from the unchanged run.
* All 19 assigned Rust cases passed, including the opt-in publisher.
  Auth contributed 4, account admission 12, reply mount 2 and request
  retirement 1. The original Rust test sources were untouched.

| Revised Cargo suite | Passed | Failed | Ignored | Exit |
|---|---:|---:|---:|---:|
| exact-static-web | 1037 | 47 | 250 | 101 |
| exact-web-routes-check | 85 | 6 | 21 | 101 |

The [failure output](integration.json) and [stock comparison](controls.json)
show 46 web and all six dependent failures at matching panic sites.
Four additional tests failed only in the stock control. The extra web
failure in every_mechanism_and_pair_publishes reported BadColor on
head+design-mode. It accepted 2693 inputs, one short of the expected
2694 after the seven declared refusals. The isolated case passed on both adapters. With all ten tests,
the revised binary failed at head+design-mode and dynamic-property+design-mode
using either one or two threads. Stock Rust and the earlier adapter each
passed all ten. The [follow-up output](oracle/matrix-reruns.json) also
records 384 smaller publications passing on each of stock and revised.
A diagnostic build did not reproduce the refusal. Its cause is unresolved.
Treat it as a regression risk.

After the integration merge at 549c1a092f, the [151-file join](oracle/merged.json)
and all 182 tests per K arm passed again. The tested production units,
types and owner declarations matched the full-run bytes. The vendored
base files still match snapshot 007.

## Blockers

* Lowering still holds the typed expression graph and its helper
  accumulator. [The retained-operation probe](repro/lowering.lsrk)
  illustrates the host loan limit. Of the original binding, handler,
  keep and script region, 265 nonblank lines still match the Rust
  implementation. The numeric handles are instance-local.
* [The callback probe](repro/turn.lsrk) illustrates the missing mutable
  census call at seven lines in the stream writer. A private K operation
  requires a K target. The joined census provider cannot render this
  body today. The requested interfaces are in [NOTES.md](NOTES.md).
* The suite failures, remaining host work, limited guard coverage
  and performance gaps rule out adoption. The lane brief excludes
  review panels, so no independent reviews were run.

## Timings and memory

[Paired page index samples](store-baseline.json) favor equivalent
optimized Rust at 8, 256 and 1024 keys. At 256 keys, 40 pages took a
median 1.63 ms for Rust and 8.51 ms for K. At 2048 keys, peak process
RSS was 3653632 and 3719168 bytes respectively. The model excludes
lowering and script execution. The [account benchmark](publication-baseline.json)
favored K for plain scripts. For 1000 paginated calls the medians were
5.04 ms for Rust and 133.60 ms for K. The [resize](baseline.json)
and [Wasm reader](wasm-baseline.json) intervals span zero. K used
17170432 bytes of Wasm linear memory versus 1441792 in Rust. These
results leave integrated parity unresolved. See [research.md](research.md)
for assumptions, uncertainty and the next profiling pass.

## Repository checks

The combined npm gate exceeded its 60-second budget. All four components
passed separately. Seven budget categories passed, 22 of 22 budget tests
passed, issue format passed and the LLP check found zero errors or
unchecked references among 2233 references in 328 documents.
