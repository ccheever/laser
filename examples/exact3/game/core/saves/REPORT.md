# Game core saves audit

The [seven assigned files](coverage.csv) total 3,250 Rust lines. All seven
reach rung 3 for the listed paths. Three source files are partial
(2,007 lines). Four test files are replayed (1,243 lines). No file has
a highest rung of 0, 1, 2 or 4. The earlier adapter preserved const
labels with a build-time table. The new adapter calls K on every
invocation, so it only covers the runtime interface.

## Seven audit steps

1. **Compiler and toolchain** — The [full run](evidence.json) passed with compiler 2f0700f0 and rustc 1.100.1 (20ddd0171 2026-11-25). No silent finding named saves and no local f32 arithmetic needed changes.
2. **Portable checkout** — The Linux x86-64 run used an archive of `74be6bf88` with fresh target and cache directories. All 30,207 archived file hashes matched afterward. macOS arm64 remains untested.
3. **Standalone build** — With RUST_TREE and EXACT3_BASE unset, `./check.sh build` passed on both targets. The joined K, bindings and Wasm matched the full run byte for byte.
4. **Runtime calls** — Labels now call K every time. All 40 [ABI entries](oracle/adapter/entries) passed their positive controls and failed when individually bypassed.
5. **Coverage** — The ledger matches the seven assigned paths and their newline counts. Test files are replayed. The receipt reads the compiler pin and rustc version from the run.
6. **Refusals and limits** — The formatter preserves 64-bit offsets. Checked counts, short buffers and competing errors have directed cases. All 25 [diagnostic strings](oracle/messages.tsv) matched stock Rust.
7. **Mutations** — Two sweeps agreed across all eleven implementation files. Of [440 faults](mutation-audit.tsv), 433 were refused and [seven were equivalent](mutation-survivors.tsv). None timed out. The declaration file had no mutation candidates.

## Checks

- The isolated library approved 1,381 of 2,365 Lean sites with 984 runtime
  checks on each target. The combined 171-source join approved
  6,024 of 10,893 on both.
- [Generated comparisons](oracle/generated.rs) matched 2,655,998 trials
  per entry for identity, parse, inspection, capsule inspection, pending
  input and digest. The writer matched 1,000,000 compact saves.
- 17 Rust fixtures, 7 tables, 213 three-arm replay tests,
  26 additional diagnostic tests and 2,090 Wasm comparisons passed.
  All 28 named faults were rejected.
- Core passed 887 cases with 19 ignored, including all 20 assigned
  tests among the passes. Drift passed 16. The 11 supplemental
  save-check files passed 45 cases. All 122 registration and adoption
  rows and 6 candidate results matched.
- The [archive benchmark](bench-audit.csv) measured medians of
  47.66 ms Rust, 18.56 ms K and 43.05 ms Rust control per 500,000 identity
  reads. The combined process peaked at 11,520 KiB. The benchmark ran
  alongside other jobs. The control ranged from 24.52 to 68.22 ms.
- The repository checks and the group ledger passed.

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
3. Adoption still takes a description encoded by Rust Data. The scratch
   adapter interns labels emitted by K. It cannot provide const as_str.
   The reduced call to the generated ABI produces Rust E0015. These
   affected regions span 12 of 137 lines (8.8%).
4. The optional full save-check suite still needs ALSA metadata via its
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
the Bun pin, allocation limit and corrected boundary fixtures. No original Rust test was edited.
