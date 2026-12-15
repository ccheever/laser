# Game core saves handoff

The [seven assigned paths](coverage.csv) reached rung 3 for the behavior
listed in each row. Adoption is complete (137 Rust lines). Save and
migration are partial (1,870 lines). Four test files are replayed
(1,243 lines). Other highest rungs have zero rows. The live game
providers still require Rust.

## Verification

- Compiler 2f0700f0 and Rust 1.100.1 produced the [receipt](evidence.json)
  through `./check.sh`. Native64 and wasm32 each approved 1,372 of 2,356
  Lean sites and kept 984 runtime checks. The combined 171-source join
  verified 6,015 of 10,884 sites per target.
- The [seeded generator](oracle/generated.rs) matched 2,655,998 trials
  per entry for identity, parse, inspection, capsule inspection, pending
  input and digest. One million accepted saves also matched Rust's full
  compact output. Errors include the payload, offset and public text.
- The 17 Rust fixtures, seven base tables, 198 main three-arm tests,
  21 additional diagnostic tests and 2,090 Wasm comparisons passed.
  All 28 named mutations and all [40 adoption mutations](mutation-adopt.tsv)
  were rejected. The [diagnostic sample](mutation-errors.tsv) rejected
  15 of 16. The remaining empty-buffer check is equivalent. See
  [survivors](mutation-survivors.tsv) and [research](research.md) for
  earlier samples and corrections.
- Core passed 887 cases with 19 ignored, including all 20 assigned
  tests. Drift passed all 16. Eleven supplemental save-check files
  passed 45 cases. All 122 registration and adoption rows, six candidate
  results and 20 diagnostic strings matched. Each of 39 selectable ABI
  bypasses caused the appropriate positive control to fail.
- The [identity benchmark](bench-current.csv) measured medians of
  27.79 ms Rust, 10.19 ms K and 27.64 ms Rust control per 500,000 calls.
  The combined process peaked at 12,288 KiB. These timings do not
  measure full game loads.
- Repository checks and the group ledger passed. The earlier stale
  Delivery receipt no longer stops the individual group check.

## Remaining work

1. Save needs live resource codecs and capability owners for each
   registered game. K sequences detached restore. History can accept a
   sealed capture. Rust still produces the typed payloads, reconstructs
   the World and runs the actual rebuild. Affected regions span 432 of
   956 lines (45.2%).
2. Migration needs the typed Old to New transforms and default providers
   for each game. K selects the prior shape indices and rewrites header
   steps. Rust retains shape evolution, conversion, recursive traversal,
   column callbacks, registration storage and sorting. Affected regions
   span 409 of 914 lines (44.7%). The lane blocker report includes both
   minimized K examples. Each span includes some already ported work.
3. The optional full save-check suite still needs ALSA metadata via its
   Guide dependency. The host reports `Package 'alsa', required by
   'virtual:world', not found`. The eleven standalone files exclude
   guide.rs. Drift is the complete dependent.

An intermediate run was stopped during the redundant Cargo build after
adding K error formatting. A restore adapter compile failed with E0308
before discarding an unused revision. A mixed-profile trace differed at
byte 307 because release omits the debug-only visited field. The final
probe compares both debug reports with the field intact. The generator
also exposed two early indexing errors in its own mutation phase.
[Research](research.md) records these and the prior failures, including
the Bun pin and allocation limit. No original Rust test was edited.
