# Session launch group

The launch group has 8 assigned files and 4,359 physical lines.
Coverage credits evidence for a file, without treating every line in
a partial file as implemented. No rung 3 claim is made.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 803 | origin_module.rs stops before its final assertion |
| 1 | 0 | 0 | |
| 2 | 7 | 3,556 | 2 partial sources (1,518 lines) and 5 replayed test files (2,038 lines) |
| 3 or 4 | 0 | 0 | |

The implementation and evidence are under examples/exact3/session/launch.
All six K files, the adapter and the group checks are on the lane branch.
The pinned Rust workspace is unchanged. The full check was run in
stages sharing a Cargo target. evidence.json contains command outputs
for failed integrations, hashes and the separate fixture results.

## Checks

* The standalone portable check passed 112 cases on native O3, ASan
  with UBSan, Pilot and wasm32. The 93 frozen observations matched.
  Lean approved 77 sites and left 43 residual on each target.
* The eight-group build approved 3,464 and left 2,317 residual per
  target. Both the native archive and Wasm module built.
* All 1,000,000 generated scene comparisons matched. All 100,000
  queue updates matched the vector model. All 32 ABI skip probes
  and 19 targeted faults were detected. Sweeps initially rejected
  217 of 223 faults. After the additional tests, 222 were rejected.
  mutation-survivors.tsv explains the equivalent formatter comparison.
* Stock and linked exact-session both passed 248, failed 195 and
  ignored 76. No failure names differed. All 6 close tests passed.
  Both exact-session-host-engine runs passed all 14 tests.
* With the shared temporary directory redirected inside the lane,
  both configurations passed 43, failed 1 and ignored 1. Repeating
  the affected target gave the same 17 passes and one failure.
* The first repository gate ran out of time. The separate checks
  passed and the full npm run check retry passed in 30.02 seconds.
* bench.json records 12 paired rounds of the 994-byte origin-notes
  digest and a combined peak of 1,654,784 bytes. The timing noise
  precludes a conclusion on speed.

## Blockers and next integration

1. The origin, resident and hosting groups lack joined implementations.
   The complete typed Contract, Plan, CoreEngine and carrier interfaces
   needed for native launch are unavailable. Rust retains the typed
   plans, suite cell, engine traits, native resources, payloads,
   decoding and some dispatch and traversal logic. The adapter is
   larger than a forwarding shim. The two source files remain partial.
2. The stock shared fixture writes a literal /tmp/exs- path outside
   the allowed lane. The guarded suite also has existing failures in
   other groups. The separate fixture run provides replay evidence
   only. The unchanged package suite still fails.
3. The origin_module test verifying_accepts_a_concrete_launcher_in_an_arc
   expects a refused process launcher. Its app.ts fixture selects the
   inline carrier at startup.rs line 170. Stock and linked time out at
   origin_module.rs line 68 before the Calls check. The test is intact.

The lead can add launch to the suite renderer as described in NOTES.md.
Full integration requires the missing provider operations and resolution
of the stock suite failures. BLOCKERS.md records compiler friction.
