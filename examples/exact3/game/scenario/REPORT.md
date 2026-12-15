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

## Seven audit steps

1. **Pins.** The full check used Laser 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe and rustc 1.100.1 (20ddd0171 2026-11-25). Both Lean targets approved 1,251 sites and retained 528 checks. The two historical silent findings were false alarms. The unused stale Data copy was refreshed. The typed float audit passed.
2. **Clean checkout.** The check reads Cargo artifact messages and writes under supplied build roots. A git archive of c4c4d7709 passed on macOS arm64, including whitespace in the paths. The before and after manifests matched across 22,122 files. Linux x86-64 remains untested here.
3. **Source-only build.** With RUST_TREE and R unset, the archive built both native64 and wasm32 from the committed K join. All 173 vendor files matched the upstream copies at d45a2a5d3.
4. **Runtime.** A separate instrumented control entered all 133 scenario bodies. The integrated suites returned through 91 distinct scenario bindings and four playtest bindings. CLI processes returned through 17 bindings. Both counter versions ran on Wasm.
5. **Coverage.** All 25 paths have a single coverage row. The nine test files are replayed. The evidence records the actual tool versions, source and vector hashes, commands and per-test returns.
6. **Refusals.** All 713 Rust records in 46 batches and 51 private tests passed on optimized native, ASan/UBSan, Pilot and standalone Wasm. They cover competing drive errors, capacity and tick limits, cleanup and signed zero. NaNs compare by class. All 38 manual controls passed and all 162 substitutions failed a named test.
7. **Faults.** Across 17 files kmutate refused 614 of 627 changes with zero timeouts. The 13 equivalent changes have individual reasons in mutation-survivors.tsv. The complete rows account for 461 refusals in 467 changes. The full sweep control passed 104 tests on each of four paths.

The first sweep stopped at the survivor check with six unexpected
results and one stale explanation. After the new tests, all six
affected joins were reseeded. The full control and all 17 result
tables passed validation. See research.md for the exact diagnostic.
The separate manual mutation suite requires a named failing test.
The kmutate total also includes builds refused by the compiler.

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

Ten alternating history-600k pairs produced equal checksums. K took
6.374–7.591 ms and Rust 0.531–0.649 ms. Combined peak RSS was 2,146,304
bytes. K was slower in this parser workload, which includes the ABI
and UTF-8 checks. This is not a whole-scenario measurement.

The Exact3 reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. See README.md for
commands and research.md for failures and fixes. The private overlay
emitted 14 unused import and mutability warnings. The repository check
passed its 22 budget regression tests, issue check and LLP verification.
No compiler changes or push were made.
