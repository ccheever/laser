# Game core saves handoff

The seven assigned paths reached rung 3 for the behavior in the
[ledger](coverage.csv). Three source files covering 2,007 Rust lines
are partial. All four test files covering 1,243 lines are replayed.
No complete source file or rung 4 claim. Each other highest rung has
zero rows. Keep shipping Rust.

## Verification

- Both target builds and Lean checks passed on 2f0700f0. Each approved
  1,212 of 2,122 sites and retained 910 runtime checks. The combined
  150-source join separately verified 5,171 of 9,465 sites per target.
- 17 fixture cases passed. All seven Rust tables matched, 191 three-arm
  tests passed, 2,090 Wasm calls matched and 28 named mutations failed
  as expected. Of 106 sampled faults, 94 were initially refused, nine
  survivors now have rejecting tests and three are equivalent. See
  [mutation-survivors.tsv](mutation-survivors.tsv).
- Core passed 887 tests with 19 ignored, including all 20 assigned
  cases. Drift passed all 16. The integrated path matched 122 adoption
  and registration rows. Eleven additional save-check files passed
  45 cases. See [evidence](evidence.json) and [research](research.md).
- I ran the differential and integrated stages separately. The
  evidence collector compared the joined K, static library and generated
  bindings byte for byte. The full command is `./check.sh`.
- The [identity benchmark](bench-current.csv) measured medians of
  50.00 ms Rust and 18.63 ms K per 500,000 calls. The mixed process
  peaked at 10,752 KiB. Control noise prevents a shipping conclusion.
- Repository checks passed, including 22 caps regressions. Independent
  validation matched all seven paths and counts to the Rust pin.

## Blockers and failures

1. History and World still need a detached typed constructor, rebuild,
   candidate publication and discard. Rust owns those and the resulting
   Sim. The adapter also retains typed Shape and error projections.
2. Game-specific migration steps and capability hooks need closed K
   dispatch. A reduced function parameter gives LSR0005, expected type,
   found fn. K selects the steps and accumulates the report. Rust still
   runs transforms, shape evolution, recursive traversal and sorting.
3. The aggregate ledger stops before saves at
   `AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')`.
   [Notes for the lead](NOTES.md) request updated group receipts.
4. An additional full save-check build was stopped before tests because
   the Guide dependency needs native audio development files. The probe
   reported `Package 'alsa', required by 'virtual:world', not found`.
   The supplemental run excludes guide.rs. Drift is the complete
   dependent run.

Earlier failures included `E0463: can't find crate for exact_game_core`,
a fixture tap count mismatch, a grouped edit loan LSR0105, and a compact
frame mutation that survived a cut one byte early. The initial Rust suite
reported `558 passed; 1 failed; 17 ignored` with `Bun 1.3.14 is older
than the pinned Bun 1.4.5`. The expanded adapter hit `header mutation 26
allocated 129 times, past the fixed bound of 128`. With pinned Bun and
inline scratch, the original suites passed and the 10,000 mutations
peaked at 124 allocations. Research records the corrections and limits.
