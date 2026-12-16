# Native game host port

The port remains partial. The full crate check passed on Update 7.
K now owns more state, collection operations and failure handling
in all 19 partial files. No row was promoted. The current build still
requires the Rust host. [Coverage](coverage.csv) lists each Rust file
once and [blockers](BLOCKERS.md) give the affected line ranges and
reproducer for each open implementation interface.

The branch is lane/game-native under examples/exact3/game/native.
The 44 tested implementation modules and types.lsrk contain 2,288
lines of local K. See the [interface and scaffolding counts](README.md).
The inventory covers 69 files and 21,873 physical Rust lines. The
line totals include the unported portions of partial files.

| Highest rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 0 | 29 | 9,913 | Platform aliases and 28 uncredited tests or fixtures |
| 1 | 7 | 1,291 | Atlas editor files, shelf, both and the Vulkan implementation |
| 2 | 0 | 0 | No row stops at the isolated comparison |
| 3 | 33 | 10,669 | 11 complete, 12 partial and 10 replayed test files |
| 4 | 0 | 0 | No independent review |

The completed rows are window/pointer, the three game launchers,
the two Drift platform entries, live-atlas startup and four support
files. The ten replayed files account for 99 Rust tests.

## Ownership changes

| Rust files | Work moved to K |
| --- | --- |
| world, window | Persistent turn and sample counters, pointer demand, event batch decisions, pressed key storage, replay and reset |
| held, lib | Palette counts, part ranks, rejection groups and IEEE total ordering for duration percentiles |
| metal, display, chosen | Admission remedies, archive naming, stale submission handling, GPU diagnostics and fallback messages |
| durable, reload, start, shelf | Replacement attempts, temporary names, held action parsing and formatting, stored-data and asset diagnostics |
| vulkan, vulkan/screen, window/both | Driver remedy normalization, pending replies, device-loss priority, surface faults and shutdown result priority |
| atlas/window, atlas/scene, atlas/preview | Draw and resize decisions, animation advancement, sheet selection, texture extent and handle index |
| wharf-metal, wharf-vulkan | Shader-key prefix and pin verification, exact Metal refusals and the validated Vulkan digest |
| window/pointer | Bit-preserving wheel conversion for NaN scales, including signaling payloads |

## Verification

Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f ran with rustc 1.100.1
(20ddd0171 2026-11-25) on arm64 macOS with Xcode 27.1. Run
`./check.sh` from the crate with the lane environment. See the
[evidence](evidence.json), [required calls](oracle/scope.tsv),
[observed calls](oracle/cases.tsv) and [research notes](research.md).

- Native and wasm32 release builds passed with Lean. The native
  report contains 318 functions, 1,456 approvals and 850 residual
  checks. No wasm executor ran. All six base files match snapshot 007.
- All 2,490 tests passed under native optimization, ASan/UBSan
  and Pilot. These include 2,421 regenerated Rust vectors. The
  linked stock library matched 417 cases. Generated runs covered
  23.1 million inputs and ten PNGs across the extracted Rust
  routines and collection models. The audit verified inventory,
  vendor identity, test counts and runtime requirements.
- All 69 main seeded faults were rejected. The cursor retry passed
  121/121 on the original and 120/121 with the fault. The separate
  [sample ledger](oracle/mutation-pins.tsv) covers all 44 modules.
  The 21 changed modules rejected 130 of 131 sampled faults. The
  remaining shift over an empty range is equivalent. The ledger
  identifies older samples that span compiler rollouts.
- Disabling all 119 wrappers removed all 84 required traces.
  The native tests reached 84 distinct K entries. The audit also
  requires both held-action conversions in the same reload test and
  gn_capture in the guide's end-to-end test. Eleven launcher probes
  covered missing bundles, directories, an untrusted pin and platform
  refusals. The native adapter library emitted ten compiler warnings.

| Unmodified Cargo suite | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| exact-game-native | 241 | 0 | 22 |
| exact-game-native-sound | 37 | 0 | 1 |
| exact-game-guide | 22 | 0 | 0 |
| Total | 300 | 0 | 23 |

The pre-edit run on 335a4d45 failed the final vendor audit after
GDReader changed. The file was refreshed verbatim. The first strict
Update 7 wheel comparison found 528 NaN scale mismatches. The K fix
preserves payloads in integer form. All two million wheel cases now
match by bits. Failure logs and regression probes remain available.

## Timing and memory

All 11 [final measurements](oracle/bench_update7.csv) agreed on
the frame metrics. Median time per 100 images of 256 by 128 pixels
was 109.0 ms in Rust, 790.6 ms in K and 143.2 ms in the Rust control.
The median of the paired K/Rust ratios was 8.71. Shared-machine
load varied considerably. The histogram alone occupies 2,048 bytes
in Rust and 1,024 in K. This does not measure process memory.

## Remaining work

Rust retains captured jobs, game registration and open-ended callbacks,
typed Session and renderer objects, GPU and winit handles, threads and
owned report and log buffers. The single-slice shader decoder cannot
address bundles beyond the u32 limit. Directory counts have the same
width. Outer JSON, frame encoding, some reload and scheduling work
and parts of message assembly remain implementation gaps. The
archive filename, timing ranks and editor protocols have isolated
coverage. Linux Vulkan, interactive rendering and ignored or
release-only cases still need runtime qualification.

## Repository gate

The aggregate `npm run check` timed out. All four checks passed
individually. The repository budgets passed in seven categories,
the caps tests passed 22/22 and issue format passed. The final
standalone reference check covered 337 LLP documents and 2,305
references in 60,882 files with no errors or unchecked references.
The command output is in [BLOCKERS.md](BLOCKERS.md).
