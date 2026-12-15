# Core engine fields report

The four assigned paths total 1,777 lines. All reached rung 2. No row
claims rung 3. The full check exits 1 and records the failures.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 1,777 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Development sites is complete (191 lines). The video test is replayed
(21 lines). Carried and publication helpers remain partial (1,565 lines).
See coverage.csv, README.md and NOTES.md for entry points and owners.

## Checks

* The standalone native64 and wasm32 builds passed Lean verification
  with 2,584 approved and 4,707 residual sites per target. The isolated
  build using a nonexistent RUST_TREE produced identical K and Wasm.
* All 343 Rust vectors matched. All 184 tests passed per K arm and in
  Wasm. The replay refused 29 explicit source edits. The archived
  kmutate samples refused 105 of 105 edits across nine files.
* The 62-file lead join with paint, fields and engine passed 187 tests
  per arm and in Wasm. Lean approved 2,978 sites with 4,979 residual
  per target. See lead.json.
* The thin adapter passed 41 exact-engine-worker tests and 89 engine
  library tests. The library has four ignored probes. Across all 19
  additional engine integration targets, 155 passed, 4 failed and 2
  were ignored. The full contract command could not compile.
* The repository check passed, including 22 cap tests and LLP checks.
  Three TSV rows require trailing empty fields and a vendored file has
  an upstream blank line at EOF. These whitespace findings are preserved.
* Eight paired samples of 128,000 video calls had identical checksums.
  Medians were 70.54 ms Rust and 91.99 ms K. Neither body allocates
  per call. The Rust driver is optimized with shared dev dependencies.
  See bench.tsv and research.md for method and limitations.

## Blockers and handoff

The reference and adapted contract commands both fail with E0063 at
engine/core-link/tests/fixtures/body.expr:1 because Links lacks clipboard.
Four Rust oracle tests cannot launch lake. No fixture was changed and no
tool was installed. The evidence includes command output and counts,
including the nine targets attempted after the failed oracle binary.

The production assembly of all merged writers reported 130 diagnostics
in state, windows and native at integration 95645d51d. See
oracle/combined.log. Projection must expose its real declaration lookup,
site classification, generation directory, typed tuple pool and retained
reader lifetimes. The plan owner must expose section membership and
native bindings. Other Rust owners still access Keyed directly. Native
and AppKit presentation, session writes and end-to-end scene publication
remain unverified. See BLOCKERS.md. After these dependencies land,
connect the production interfaces and rerun the full unmodified suites.
