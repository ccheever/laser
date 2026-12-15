# Game scenario port

The branch is lane/game-scenario. The crate is partial. Eleven of the
sixteen implementation files reached integrated K execution. All nine
Rust integration files exercise K. Four source files still contain
substantial Rust ownership, and the Rust reexport facade is untouched.
Whole-crate rung 3 remains open.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 3 | 20 | 4,466 | 11 complete including the example, 9 replayed |
| 2 | 4 | 1,905 | report, run, run/types, start |
| 1 | 0 | 0 | None |
| 0 | 1 | 44 | lib.rs facade |
| Total | 25 | 6,415 | See coverage.csv for each row |

The completed files are drive, feedback, program, run/observe, run/replay,
run/rollback, shrink, sweep, wasm, why and the Wasm counter example.
K issues requests for typed external operations. Rust still supplies
backing allocations, the event and game-argument codecs, the live engines,
game callbacks, scoped threads, filesystem operations and Wasm addresses.
The first-return census records which tests ran K. It does not make
every method called by those tests a K implementation.

K now retains the 19 line variants as indexed words and bytes, schedules
read-only predicate effects, freezes the origin and content directory,
and builds the report display store directly. The runner requests startup,
preflight, line dispatch, event admission and final publication. These
changes reduced the affected ranges. Standalone Rust values and live
engine resources keep the four mixed files at rung 2.

## Checks

The source-only build passed on native64 and wasm32. Both Lean runs
approved 1,245 sites and left 528 runtime checks. The full suite used
687 stock vectors in 44 batches and 48 private tests. All 92 passed per
build on optimized native, ASan/UBSan, Pilot and standalone Wasm. Source
and suite joins passed the silent-result audit. All 160 vendor files
matched the integration checkout byte for byte.

The reference and overlay each passed 68 scenario checks. The overlay
reached K in all 59 integration cases and all eight unit tests. The
compile-fail doctest has no runtime result. The harvesting workspace
passed 74 tests, including extra fixtures, and supplied 93 report frames.
The playtest dependent passed 19 checks. Two called K directly. The
runtime census observed 91 distinct native scenario bindings and four
playtest bindings. Twelve CLI comparisons agreed on files, output streams
and exit status.

The original and K counter examples each ran 1,000 valid and 1,000
refused drives in one Wasm instance. Memory stayed at 1,245,184 bytes.
Both refused a 0xffffffff-byte reservation and recovered. Both upstream
JS seeds were detected. The installed Bun 1.4.2 is below the 1.4.5 pin.
Node executed the upstream assertions and seed loop with the offline
Cargo build hook. The link used the generated C and freestanding clang.

All 37 control groups passed. All 159 manual substitutions failed
their intended test family. The separate kmutate sweep ran on all 17
K files, including the four partial files. It refused 613 of 627
changes with no timeouts. The remaining 14 equivalent changes are
explained in mutation-survivors.tsv. The full sweep control passed
97 tests on each of the three compiler paths and standalone Wasm.
The automated sweep includes compile refusals. The manual suite requires
a named failing test for each change. Of the 467 changes to the files
behind complete rows, 460 were refused and seven were equivalent.

The repository check passed all 22 budget regression cases, the issue
check and LLP validation with zero errors and zero unchecked references.
See evidence.json and mutation-evidence.json for the two suites.

## Remaining ownership

The lane's BLOCKERS.md and repro/ contain exact source ranges, minimal
K files and compiler output. The percentages charge mixed source ranges
in full. They measure affected lines, not the fraction of tests passing.

| Source | Affected lines | Missing capability |
|---|---:|---|
| lib.rs | 44/44 (100%) | Reexport the public Rust module graph and conditional generic API. |
| report.rs | 118/448 (26.3%) | Own publicly mutable typed collections of line, pin and journal values. |
| run.rs | 184/761 (24.2%) | Own a registered game, Sim and renderer session. The dependency snapshots lack the live engine. |
| run/types.rs | 255/464 (55.0%) | Expose standalone cloneable constructors with arbitrary read-only predicates. |
| start.rs | 98/232 (42.2%) | Expose a publicly mutable typed Start graph with caller-defined Data schemas. |

The next integration work is replacing these specific backing types and
live engine operations as their K interfaces become available. The K
tag tables, request sequences and checked byte windows are in use now.

## Timing and reproducibility

Ten alternating history-600k pairs gave equal checksums. K took
8.063–8.982 ms and Rust 0.580–0.715 ms. Combined peak RSS was 2,129,920
bytes. This parser workload regressed in K. The K measurement includes
its ABI and UTF-8 checks. Neither result measures a complete scenario.

The Laser integration base was ff3c572c6. The compiler pin was
378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe. Exact3 was
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f with Rust 1.100.1. See
laser/examples/exact3/game/scenario for check.sh, evidence.json, the
paired timings and research.md. Earlier failed checks, including the
lost allocation reason and Lean readback cutpoint, are recorded with
their corrections in research.md and BLOCKERS.md. The one whitespace warning
against the integration base is an inherited trailing blank line in
vendor/core/tree/index_types.lsrk. The private Rust overlay also emits
unused import and mutability warnings. No compiler changes or push were made.
