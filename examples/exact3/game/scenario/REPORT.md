# Game scenario port

The branch is lane/game-scenario. The crate remains partial. K runs in
all 59 Rust integration cases. Five implementation files still require
Rust ownership or an upstream engine API. Whole-crate rung 3 remains open.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 3 | 20 | 4,446 | 11 complete including the example (2,285 lines), 9 replayed (2,161 lines) |
| 2 | 4 | 1,901 | report, run, run/types, start |
| 1 | 0 | 0 | None |
| 0 | 1 | 43 | lib.rs reexports |
| Total | 25 | 6,390 | Newline counts from wc -l |

The complete files are drive, feedback, program, run/observe, run/replay,
run/rollback, shrink, sweep, wasm, why and the Wasm counter example.
K controls the work named in coverage.csv. Rust lends storage, calls the
external codecs and game engine, hosts callbacks, threads and filesystem
operations, and supplies Wasm addresses. A K return in a test confirms
that the test exercised K. It does not transfer ownership of every method.

## Independent audit response

The previous audit refuted the submission. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
pairs F1 through F5 with the changes and regressions. The new checks ran
on macOS arm64. The coordinator's independent rerun remains pending.

* Laser 2f0700f0c59dbe568fb89bcc0548a577065dcede and rustc 1.100.1 (20ddd0171 2026-11-25) ran
  against Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. Both Lean targets approved
  1,361 sites and retained 545 runtime checks. The local snapshot at
  aa1a78cb3 matched all 255 vendored files.
* A fresh archive of 0a9b32d97 passed the source-only build with RUST_TREE
  and R unset, the default check and the benchmark in paths with spaces.
  The before and after SHA-256 manifests matched across 30,305 files.
  All outputs used separate build roots.
* The default check matched 713 vectors in 46 batches and ran 60 private
  cases. All 106 passed on optimized native, ASan/UBSan, Pilot and Wasm.
  It compared 4,105 float displays, one million drives through both
  decoder paths, one million history names and one million command lines.
* The native control reached all 141 bodies and rejected all 141 single
  early returns. The adapter rejected stock-only fallback, 92 native
  test bypasses, 17 CLI bypasses and a Wasm counter bypass. Playtest
  reached four bindings. All 40 manual controls passed. Each of the
  173 mutations failed a named test, including M1, M3 and M6.
* Across 17 files kmutate refused 612 of 627 faults with zero timeouts.
  [Survivor notes](mutation-survivors.tsv) explain the 15 equivalent changes.
  The complete rows account for 459 refusals in 467 changes. The
  118-test sweep control passed on all four paths. The kmutate counts
  include faults refused at build time. See research.md for the initial
  failures and the joins retested after adding controls.

## Integration checks

The unmodified Rust reference and the overlay each passed 68 checks.
All 59 integration cases and eight unit cases called K. The compile-fail
doctest has no runtime execution. The harvesting workspace passed 74
checks and supplied 93 report frames. Playtest passed 19 checks, including
two with direct calls to K. Twelve CLI cases agreed on output, diagnostics,
exit status and file content.

The original and K counter versions each ran 1,000 good and 1,000 refused
drives in one Wasm instance. Each held at 1,245,184 bytes and recovered
after refusing a 0xffffffff-byte reservation. Node ran the upstream
assertions and caught both seeded defects with an offline Cargo build
hook. The installed Bun was below the project pin.

## Remaining ownership

See the lane's BLOCKERS.md and repro/ for exact ranges, probes and
diagnostics. These estimates charge each mixed range in full.

| Source | Affected lines | Missing capability |
|---|---:|---|
| lib.rs | 43/43 (100%) | Reexport the public Rust module graph and conditional generic API. |
| report.rs | 118/447 (26.4%) | Own publicly mutable typed collections of line, pin and journal values. |
| run.rs | 184/760 (24.2%) | Own a registered game, Sim and renderer session. The upstream snapshots lack the live engine. |
| run/types.rs | 255/463 (55.1%) | Supply standalone cloneable constructors with arbitrary read-only predicates. |
| start.rs | 98/231 (42.4%) | Supply a publicly mutable Start graph with caller-defined Data schemas. |

## Performance and verification

Ten alternating history-600k pairs had equal checksums. K took
8.752–11.127 ms and Rust 0.611–1.126 ms. Combined peak RSS was 2,146,304
bytes. The K parser was slower. Its measurement includes ABI and UTF-8
checks. The benchmark covers history parsing alone.

The repository check passed all 22 budget tests, issue format and LLP
verification. The private Rust overlay emitted nine warnings. See [research.md](research.md)
for earlier failures and the audit reruns. The compiler was unchanged.
No push was made.
