# Native game host port

The clean macOS arm64 check passed. The port is partial. Eleven
implementation files are complete and 19 still share work with Rust.
No row was promoted. [Coverage](coverage.csv) lists each Rust file
once. [Blockers](BLOCKERS.md) lists the affected line ranges,
reproducers and failure logs. Linux x86-64 execution remains unverified.

The branch is lane/game-native under examples/exact3/game/native.
The 44 tested implementation modules and types.lsrk contain 2,290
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

## Pre-audit verification

1. The installed compiler was Laser 3214567e49a7c269f30b969994aa3e2fde1541a2
   (Update 7). Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f ran with
   rustc 1.100.1 (20ddd0171 2026-11-25). All 2,492 tests passed in native,
   ASan/UBSan and Pilot runs, including 2,421 regenerated Rust vectors.
   The linked Rust library matched 417 cases. Seeded comparisons
   covered 23.1 million inputs and ten PNGs. See [evidence](evidence.json).
2. I ran `./check.sh` in a git archive of c9ab88584dad246c8d6bb068242f92eac568e9ca
   with the runner and K sources used here. All 378 files under this
   directory retained their hashes and modification times. The runner
   writes fresh evidence and traces to `$CARGO_TARGET_DIR/game-native/`.
   [Instructions](README.md) list the environment. Linux Vulkan,
   interactive windows and ignored tests remain outside this result.
3. With RUST_TREE, EXACT3_BASE and lane variables unset, `./check.sh build`
   verified and built native and wasm32 release artifacts without rustc.
   Lean recorded 1,456 approvals and 852 residual checks across 318
   functions. No wasm executor ran. All six base imports match snapshot 007.
4. The [entry table](oracle/entry-rungs.tsv) credits only the 86
   [required entries](oracle/scope.tsv) observed at runtime. The other 33
   exports are conservatively listed at rung 1. The [case log](oracle/cases.tsv)
   has 225 rows. Eleven launcher probes include missing bundles,
   directories, an untrusted pin and platform refusals. Early returns
   removed all required calls. Result substitution was detected at
   each of the 119 generated bindings in isolated trials.
5. The inventory above counts newline bytes. Test files receive only
   replay or untouched status. The check verifies compiler identity
   against the ABI and records the Rust version from the executed tool.
6. The Atlas counter matched Rust under all four combinations of overflow
   checking and debug assertions. Tests cover refusal priority and
   boundaries. See [research](research.md) for length limits, remaining
   Rust ownership and the scope of these comparisons.
7. All 69 built-in faults were rejected. The five changed modules rejected
   31 of 31 new kmutate faults. The [ledger](oracle/mutation-pins.tsv)
   retains older samples for unchanged modules, including uncertain pin
   windows. Across the 44 current samples there were 367 rejections, two
   survivors and one timeout. A regression covers PNG, the key shift is
   [equivalent](mutation-survivors.tsv) and pacing has separate coverage.

| Unmodified Cargo suite | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| exact-game-native | 241 | 0 | 22 |
| exact-game-native-sound | 37 | 0 | 1 |
| exact-game-guide | 22 | 0 | 0 |
| Total | 300 | 0 | 23 |

Four sound tests hit the watchdog in the pre-edit and first archive
runs. The stock suite passed all 37 active tests. Side by side, the
two quiet binaries each passed all four tests in about 157 seconds.
In the refreshed archive those four tests passed in 81.98 seconds
with the original watchdog and test bodies. See [logs](BLOCKERS.md).

## Timing and memory

All 11 [final measurements](oracle/bench_refresh.csv) agreed on
the frame metrics. Median time per 100 images of 256 by 128 pixels
was 87.5 ms in Rust, 505.4 ms in K and 71.9 ms in the Rust control.
The median of the paired K/Rust ratios was 5.00. Shared-machine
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
standalone reference check covered 337 LLP documents and 2,371
references in 66,338 files with no errors or unchecked references.
The command output is in [BLOCKERS.md](BLOCKERS.md).
