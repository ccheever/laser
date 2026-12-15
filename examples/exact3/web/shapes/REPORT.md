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

## Checks on 9d7587d8 and Rust 1.100.1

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
* The fresh full Cargo and mutation runs are in progress. No integrated
  pass is claimed. See evidence.json for completed stages only.
* The aggregate npm gate timed out at 60 seconds during reference
  checking. Its four checks passed separately, including seven budget
  categories, 22 cap tests, issue formatting and 299 LLP documents
  with 1,980 references, zero errors and zero unchecked.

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

Median paired K/Rust times over nine alternating pairs were 1.83
[0.31, 4.41] for declarations, 0.89 [0.76, 0.92] for view arms and 1.85
[1.04, 3.06] for factories. Median peak RSS in bytes for K and Rust was
3,031,040 / 2,883,584, 3,538,944 / 3,637,248 and 3,096,576 / 2,949,120
respectively. The last two fixtures supply controlled plan and callback
facts. Shared-host variation and missing integrated timings preclude an
adoption claim. See research.md and the raw JSON pairs. The brief
excluded reviewers, installs, pushes and changes to the Rust reference.
