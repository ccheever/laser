# Exact3 core-engine routes

Rung 2 covers all six assigned files and 4,692 Rust lines. Two production
files are complete, one is partial and all three original test files are
replayed. The engine-wide contract build still blocks rung 3.

| Highest verified rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 4,692 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Ownership changes

- covered.rs, 402 lines, now complete. K owns the sorted set of live
  slots, selected interval, change-indexed cache, ancestor match and
  lazy outlet scan. Rust lends the Cell buffer and calls the existing
  scene, projection and session services.
- dialogs.rs, 366 lines, now complete. K owns the generated state record,
  command counts and payloads, reader index, guard precedence, binding,
  clearing, stale response handling and delivery. The host supplies
  observations and performs the selected action.
- routing.rs, 883 lines, partial. K now owns sorted visits, inspector
  edits, payloads, command selection, fence mutations, error display
  and location spelling. The serde_json transport was removed.
  The publisher still takes Rows<Entry> and a pushed BTreeSet. The
  adapter must mirror those Rust containers. NOTES.md requests the
  shared row interface and BLOCKERS.md links repro/publication.lsrk.
- The unchanged Rust test files total 3,041 lines. The ledger keeps
  heading.rs as kind src per the assignment.

## Verification

The full pre-edit baseline on 335a4d4504 reproduced all counts. The
compiler advanced to 3214567e49 during the integrated run. The current
check records the exact pins and host in evidence.json. The reference
is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, built offline and locked
with rustc 1.100.1.

- The 119 group and five provider tests passed under optimized native,
  ASan/UBSan, Pilot and wasm32. The standalone run with RUST_TREE unset
  also passed. Lean approved 395 sites with 230 residual checks on each
  target for the group module.
- The pin reproduced 47,001 portable and 44,642 native observations.
  The suite includes 550 distinct observed pairs and 96 additional
  selector vectors. The two constructor-only cases use product probes.
- The generated comparisons covered one million each of fold geometries,
  transitions, URL spellings, error messages, selector inputs, cache
  operations, dialog lifecycle steps, reader key strings, navigation keys,
  text and command batches, and movement deltas. They also compared two
  million projections and 2,295 reader lookups. The corrected router
  campaign rejects an invalid table or empty launch. Its one million
  steps include 305,063 refusals. An earlier invalid fixture's figures
  are excluded.
- Seventeen targeted faults and nine integration bypasses failed their
  expected checks. The sweeps rejected 660 of 673 faults. The 13
  equivalent changes are listed in mutation-survivors.tsv. All recorded
  sweeps ran on 335a4d4504. The hashes and pins are in oracle/sweep-pins.tsv.
- All 34 assigned Rust cases passed across the two configurations,
  including 23 routing, two heading and nine declarative scene cases.
  The filters include two extra input-group cases. The native dialog
  order and development diagnostic passed. All 41 worker tests passed.
- The library and all integration targets except contract passed 248
  tests with six ignored. The 89 library passes and four library ignores
  are included. Do not sum overlapping filtered runs.
- The combined engine check passed with 190 inputs, 34,220 lines
  and zero diagnostics at integration revision e8e8008207. All six
  group rows matched the lead inventory in isolation. Its totals use
  one more line per file than the brief's newline counts.
- npm run check passed, including 22 caps cases. git diff --check
  against e8e8008207 is clean. The earlier comparison to 549c1a092f
  reported final blank lines in two vendored location files. Both are
  unchanged upstream copies and are now in the integration branch.
- The selector benchmark requested 5,120,000 bytes for the K path and
  3,200,000 for Rust on each workload. K median time was 13% slower
  on shuffled entries and 12% faster on sorted entries. These are
  small shared-machine samples. See research.md and oracle/bench.txt.

## Remaining failures

The stock contract target and the adapted full engine build fail with
the same upstream error. Neither the fixture nor the tests were edited.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The merged crate ledger also stops at the input group's local_drag.rs
kind mismatch. The exact error and ownership are in BLOCKERS.md. No
shared declaration, upstream fixture, shipping Rust file or other
group's ledger was changed by this lane.
