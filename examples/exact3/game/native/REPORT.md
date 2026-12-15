# Native game host port

The port is partial. K owns the cursor protocol and ten example
entry points or helpers. The host still supplies OS operations and
typed calls. Nineteen implementation files remain partial. Keep the
Rust host for production.

The branch is lane/game-native. The crate is examples/exact3/game/native.
The 25 implementation modules contain 1,778 lines of local K. The
[interface and scaffolding counts](README.md) exclude test infrastructure
from implementation work. [Coverage](coverage.csv) accounts for all 69
Rust files and 21,873 physical lines. The line totals below include
the full length of each file, including the unported portions.

| Highest rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 0 | 29 | 9,913 | Platform aliases and 28 uncredited tests or fixtures |
| 1 | 7 | 1,291 | Three atlas files, shelf, both and two Vulkan files |
| 2 | 0 | 0 | No row stops at the isolated comparison |
| 3 | 33 | 10,669 | 11 complete, 12 partial and 10 replayed test files |
| 4 | 0 | 0 | No independent review |

Completed rows cover window/pointer, the three fixture launchers,
the two Drift platform entries, live-atlas startup and four support
files. The editor's three atlas modules are separate. A platform
entry includes selecting a refusal when its executor is unavailable.
The two Wharf platform files remain partial.

## Reproduction and findings

Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f ran with rustc 1.100.1
(20ddd0171 2026-11-25) on macOS 27.2.1 arm64 with Xcode 27.1.
See [evidence](evidence.json), [runtime requirements](oracle/scope.tsv)
and [observations](oracle/cases.tsv). Previous results at 83ada7e30
used an earlier compiler.

- Native and wasm32 release builds passed with Lean. The native
  report has 231 functions, 1,148 approvals and 631 residual checks.
  No wasm executor ran. All five base files match snapshot 006.
- All 2,458 checks passed under native optimization, ASan/UBSan and
  Pilot, including 2,421 regenerated Rust vectors. The linked stock
  library agreed on 417 cases. Generated comparisons passed on
  15 million inputs and ten PNGs. The [research notes](research.md)
  distinguish the extracted Rust oracles from linked comparisons.
- The check rejected 43 seeded faults. The early-return probe disabled
  all 85 wrappers and lost all 69 required traces as expected. The
  new kmutate campaigns sampled 222 faults, including 194 in the
  five implementation modules supporting completed rows. One cursor
  mutation survived the initial sample. The strengthened test now
  passes 120/120 on the original and fails the mutant at 119/120.
- The initial ./check.sh failed during compilation of the Wharf
  example. After fixing the single-use callback in the forwarding
  code, ./check.sh integrate verified the recorded source, compiler
  and proof, repeated the linked checks and ran all three unmodified
  Cargo suites offline and locked. The final inventory audit passed
  with exact agreement between source rows and runtime requirements.

| Package | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| exact-game-native | 241 | 0 | 22 |
| exact-game-native-sound | 37 | 0 | 1 |
| exact-game-guide | 22 | 0 | 0 |
| Total | 300 | 0 | 23 |

All 99 cases in the ten credited test files reached K. Guide called
gn_capture in its end-to-end test. The native tests reached 68 distinct
bindings. Including 11 runs of eight example binaries, 70 distinct
bindings ran. The two pairs of default and Metal launchers agreed on
one-tick hashes. The unavailable Vulkan and missing editor bundle paths
ran on macOS. The adapter library produced nine unused-item warnings.

All 11 [benchmark pairs](oracle/bench_update6.csv) agreed on the
metrics. Median time per 100 images was 150.1 ms for Rust and
1,005.4 ms for K, about 6.7 times slower. The second Rust control
took 112.7 ms. Histogram storage alone was 2,048 bytes in Rust and
1,024 bytes in K. The machine was shared.

## Remaining work

[BLOCKERS.md](BLOCKERS.md) gives one capability per unfinished source
or example, with affected ranges, fractions, diagnostics and links by
name to the small K programs in repro. The measured ranges include
some work already moved into K.

- Rust retains open-ended game and renderer types, captured callbacks,
  one-shot jobs and their thread lifetimes. The shared ABI does not
  yet transfer the owned log and report collections used here.
- Metal, Vulkan, winit and the editor require live platform objects,
  device registration and thread-bound teardown. The renderer still
  decodes the Wharf key table. The platform aliases remain in Rust.
- More work in K is possible on frame encoding, report and error
  assembly, reload transactions, scheduling and message storage.
  The current directory protocol still has a u32 entry limit.
- Linux Vulkan, interactive editor drawing, ignored and release-only
  cases lack runtime qualification. Uncredited tests include support
  files and cases without a native K call.

## Repository gate

The final npm run check timed out in reference checking after 60.02
seconds. Seven budget categories, 22/22 caps tests and issue format
passed. The separate reference check passed for 328 LLP documents
and 2,169 references in 49,129 files with zero errors or unchecked
references. The aggregate gate remains failed. The exact output is
in BLOCKERS.md.
