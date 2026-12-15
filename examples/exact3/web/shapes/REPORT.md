# Web shapes lane report

The experimental port has two complete source rows at rung 2, three
partial source rows at rung 2 and three replayed Rust test files. Keep
shipping Rust. The assigned eight rows cover 3,160 Rust lines.

| Highest rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 0–1 | None | 0 | 0 |
| 2 | Complete source | 2 | 949 |
| 2 | Partial source | 3 | 1,520 |
| 2 | Replayed Rust tests | 3 | 691 |
| 3–4 | None | 0 | 0 |

## Checks on 91ed8193 and Rust 1.100.1

* The stock overlay ran 21 library and eight integration tests, including
  all 17 assigned cases. It recorded 23,339 calls and 3,272 distinct
  vectors. Additional standalone Rust probes brought this to 4,044.
* All 4,179 checks passed on native O3, ASan/UBSan and Pilot with zero
  fuel exhaustion. Wasm passed 4,044 vectors plus 130 boundary checks.
  Lean approved 1,192/1,823 sites on both targets. The other 631
  retain runtime checks.
* The seeded reference comparison ran 1,000,000 inputs per entry for
  Markdown, HTML, keyed HTML, links, rows, data, hook replacement,
  UTF-8, row projection, scheme admission and activation. It matched
  743,092 invalid byte slices. The three dependency probes passed
  all K modes and the pinned Rust URL control distinguished the hosts.
* Both K early returns and native bridge bypasses lost expected bytes
  for every one of the 47 operations. The joined build passed 4,044
  Wasm vectors, 90 chunk checks and 906 style results over 302 IDs.
  Bypassing either the style or URL dependency failed the comparison.
* All 17 assigned cases passed in the full linked suite. Web
  had 1,041 passes, 43 failures and 250 ignored. The routes dependent
  had 86 passes, five failures and 21 ignored. Both exited 101.
  Stock Rust reproduced all 48 failures with the same names, panic
  sites and normalized first messages. Rung 3 remains blocked by
  browser dependencies, tracked input lists, publication drift, syntax,
  byte limits and route fixtures. See oracle/failures for the logs.
* The 14 implementation files had 560 sampled edits. The initial check
  rejected 537 and six additional K tests rejected seven. The remaining
  16 edits preserve the result. See mutation-survivors.tsv and audit.json.
* The aggregate npm gate timed out at 60 seconds during the caps tests.
  Its four checks passed separately, including seven budget
  categories, 22 cap tests, issue formatting and 310 LLP documents
  with 2,089 references, zero errors and zero unchecked.

## Which build ran

The full suites and page timing used the 0b618a2e6 integration base.
The merge of 513a16a27 added streamed Markdown and a binding selection
helper. After fixing Cargo reuse of a stock build script, the new join
passed `./check.sh dependencies`, including the million-input checks,
fresh vectors and all 17 linked cases. See dependencies.json. I did
not repeat the unfiltered suites or page timings on this later join.
The full command exited nonzero. Its initial audit still accepted one
writer edit. The audit totals above include a separate successful
recheck of the same samples after adding the missing prefix test.
The two failing Cargo suites independently prevent a rung 3 claim.

## Remaining ownership

K now drives the callback order, guarded expressions, slot and style
decisions and output of component_factories.rs and view-arms.rs.
External scopes and callbacks are forwarded by the host, which applies
the requested census changes. The Rust tests embedded in the factories
file stay Rust.

* shapes.rs still needs a plan-owned site projection including binding
  IDs and update indices. Mixed ranges cover 181/634 lines. Rust owns
  serde_json::Value conversion, plan traversal and publication maps.
* markup-row.rs needs the source-mapped authored reader. Mixed ranges
  cover 250/589 lines. Rust retains the parsed syntax, answer values,
  key serialization and caches.
* markup.rs needs URL resolution at lines 232–233. Including binding
  and lowering requests, 57/297 lines are affected. K owns scheme
  admission. The pinned URL join still runs in Rust.

See BLOCKERS.md for line ranges and runnable probes, README.md for the
ABI and scaffolding, NOTES.md for lead requests and coverage.csv for
individual statuses.

## Performance

Median paired K/Rust times over nine alternating pairs were 1.41
[0.57, 4.40] for declarations, 1.11 [1.00, 1.27] for view arms and 2.50
[1.41, 3.40] for factories. Median peak RSS in bytes for K and Rust was
3,031,040 / 2,932,736, 3,620,864 / 3,751,936 and 3,145,728 / 2,998,272
respectively. The last two fixtures supply controlled plan and callback
facts. For the nine library cases in one process, the paired time ratio
was 1.03 [0.89, 1.58]. Median peak RSS was 109,608,960 / 108,691,456
bytes. This includes startup, page builds and the test runtime on the
Cargo test profile. The spread and section regressions preclude adoption.
See research.md and the raw JSON pairs. The brief excluded reviewers,
installs, pushes and changes to the Rust reference.

## Next work

Connect the plan and source-map owners requested in NOTES.md. Resolve
relative URLs in K against the pinned Rust behavior. The web lead needs
a passing stock fixture environment before a new integration decision.
Keep Rust in production until the integrated comparison is resolved.
