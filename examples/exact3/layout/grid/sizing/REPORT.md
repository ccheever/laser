# Grid sizing handoff

The two assigned files reached native rung 3. Only sizing.rs is replaced
in the scratch integration tree. The shipping tree is unchanged.

| Highest rung | Source | Test |
|---|---|---|
| 3 | sizing.rs complete, 1,016 lines | fractional_tracks.rs replayed, 58 lines |
| 0, 1, 2 or 4 | 0 | 0 |

[Evidence](evidence.json) records the pins and commands. The native
owner build has 308 Lean-approved sites and 152 runtime checks remaining.
The layout join has 377 approved and 167 remaining. A build with a
nonexistent Rust tree also passed.

* The optimized, forced sanitizer and Pilot arms passed 76 tests.
  These cover eight width sequences from both original tests, 64 axes
  with 3,885 recorded steps and four private tests. All 48 mutations
  failed their designated test. Native lifecycle checks passed 96 cycles.
* Grid passed 65 tests with none ignored. The dependent block suite
  passed 181 with four ignored. Two ignored cases also ran separately.
  Cancellation and restart passed. Reuse failed on both the untouched
  tree and the K overlay with identical dumps. The million-line clamp
  and release link-map cases were left at their default ignored status.
* The bounded Wasm build passed 64 traces in Node. The native arena
  implementation fails on wasm32 with `unknown type name 'LaserArena'`.
  Record calls require the documented join. See NOTES.md for the
  provider boundary and the group's local K track helpers.
* The eleven-pair job baseline showed a median +9.33% time change for
  K with a noisy Rust control. Both processes peaked at 2,359,296 bytes
  RSS. Keep shipping Rust. See [research](research.md) for the workload,
  limitations and failure output.
* The repository check passed 22 cap tests, issue formatting and LLP
  validation. The first run let npm's update notifier make a metadata
  GET for npm despite the offline restriction. No package was installed.
  The check passed again offline with update notifications disabled.

## Supplemental failure

```text
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
test bounded_runs_and_cancelled_restart ... ok
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

The stock and overlay outputs first differ internally at the key for
node 5. Both have SpaceId(11) on the left and SpaceId(0) on the right.
Their matching output digest is in evidence.json. This is separate
from the enabled dependent suite. No independent review ran.
