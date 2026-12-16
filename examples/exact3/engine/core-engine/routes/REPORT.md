# Exact3 core-engine routes

All three assigned production files are complete at rung 2, covering
1,651 Rust lines. The three unchanged test files replay 3,041 lines.
The contract failure still blocks rung 3. The full check records
`passed=false` and `verified_rung=2` in evidence.json.

| Highest verified rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 4,692 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Ownership

- **routing.rs, 883 lines, partial to complete.** The shared CeRoutesVisit
  prefix now supplies publication, state and native pushed status.
  ce_visit_bind joins the row and inspector loans. ce_visit_read resolves
  URL spans in tab order. There is no retained Rust route map or pushed
  set. The host converts rows to exact_scene::Rows directly at the two
  scene construction sites. ce_fence_store and ce_fence_read transfer
  typed queue entries, preserving absent and zero-valued visits.
- **covered.rs, 402 lines, remains complete.** CeCoverStore now controls
  the cached prefix across calls. K saves and loads the words, retains
  the selected interval on revision changes and drops it on movement.
- **dialogs.rs, 366 lines, remains complete.** CeCommandFlight replaces
  the local revision fields. K freezes and acknowledges the command
  prefix. An active flag distinguishes an empty bound revision from
  no flight. A short destination leaves the flight available for retry.
- All three original test files remain replayed. heading.rs retains the
  assignment's src classification.

## Verification

The full run used compiler 3214567e49 and Rust 1.100.1 with the offline,
locked reference fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The check
preserves the full pins, host and command results in evidence.json.

- 122 group tests and five provider tests passed under optimized
  native, ASan/UBSan, Pilot and wasm32. The standalone run with
  RUST_TREE unset passed. Lean approved 426 sites with 237 residual
  checks on each architecture.
- The reference reproduced 47,001 portable and 44,642 native
  observations, with 550 distinct pairs and 96 additional selector
  vectors. The two constructor-only cases use product probes.
- Two million projections matched the Rust router, including visit
  lookup, placeholders and URL spans. One million transitions included
  305,063 refusals. The fence campaign compared a million queue edits
  and replies to the pinned Rust methods.
- One million cache operations and one million dialog steps matched
  Rust. The latter included 71,443 refusals, 125,278 stale responses
  and 17,140 consumptions. Geometry, spelling, display, selector,
  key, command and movement comparisons also passed. See research.md.
- All 17 targeted faults, eight shared-call bypasses and ten adapter
  controls failed as expected, including skipped publication.
  Five changed implementations rejected 191 of 200 seeded mutations.
  Twelve unchanged files retain the 335a4d4504 results. Together the
  sweeps rejected 661 of 673 faults with 12 equivalent changes explained
  in mutation-survivors.tsv and no timeouts.
- All 34 assigned Rust cases passed across the two configurations,
  comprising 23 routing, two heading and nine declarative scene cases.
  The filters include two extra input-group cases. The native dialog
  order and development diagnostic passed. All 41 worker tests passed.
- The separate engine run excluding contract passed 248 tests with
  six ignored. The 89 library passes and four library ignores are
  included. The filtered runs overlap with those results.
- The lead assembler joined routes, state and windows with 72 inputs,
  9,651 lines and zero diagnostics. The merged inventory passes,
  including local_drag.rs. Its fixed counts include one more line
  per file than the brief's newline totals.
- The existing selector baseline measured 60% more requested storage,
  13% slower median time on shuffled rows and 12% faster on sorted
  rows. It excludes the new cache arena and read buffer.

## Remaining failures and requests

Both the stock contract build and the full adapted engine report
the same failure at the pinned core-link fixture.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The all-group join at 03cc742837 stops before compilation.

```
ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk
```

NOTES.md requests that the lead wire route_consumers into the combined
Rust bridge after installing the other transforms. The isolated check
runs it on a disposable Rust copy. TurnLog.turns belongs to the engine
recording service, and Projection.native belongs to the publication
epoch. Routing receives no API turn handle and dialogs receive no
generation-matched projection loan. The exact interface requests are in
NOTES.md. No shipping Rust, test, shared declaration or other group's
source was edited.
