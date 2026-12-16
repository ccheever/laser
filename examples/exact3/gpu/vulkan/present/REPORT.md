# Vulkan presentation lane

All six assigned files reached differential evidence. Five remain partial.
The accounting support file contains five helpers and no standalone tests.
All five ran against K. No production file is complete.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 1 | 0 | 0 |
| 2 | 6 | 4,097 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The 4,034 partial lines include the 1,057-line production file and four
test files. The replayed helper file accounts for 63 lines. These counts
describe the scope of the files, not the number of translated lines.

## Results

The present directory contains coverage.csv, research.md, evidence.json
and the replay commands in README.md. The host was Darwin arm64 with
rustc 1.100.1. Exact3 was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The lane compiler reported 3214567e49a7c269f30b969994aa3e2fde1541a2.

- `./check.sh` passed 739 vectors in 95 K tests on each of optimized
  native, ASan/UBSan, Pilot and Wasm32. The joined group build including
  providers had 751 of 1,206 sites approved by Lean and 455 residual.
- The extended fixture passed 34 cases with 1,084 comparisons. The 40,440
  lifetime schedules exercised surface operations only. The full
  resource lifetime assertions still need a device.
- 11 mutation campaigns rejected 438 of 440 changes. The ledger
  in oracle/mutation-survivors.tsv explains both equivalent changes.
  One permits a read-only timing scan. The other leaves rejection of
  an equal-to-count image index to the shared holder.
- With surface-tests enabled, Cargo passed 59 cases on stock and the same
  59 on the overlay. They include 46 admission, one confinement and 12
  portable presentation cases. The separate portable runs added two Android
  tests and passed 14 cases on both builds. The adapter substitutes
  14 methods through 11 K entries. All 11 Rust restorations and
  all 11 corrupted K responses were detected. The loader comparison
  also passed 1,000,000 generated lists. Controls and unrelated cases
  earn no port credit.
- `./check.sh manifest` built 55 listed sources in 15 groups with 30
  shared modules on native64 and Wasm32. Lean approved 3,147 of 4,811
  sites on each. This check excludes unlisted sources.
- `npm run check` passed, including 22 budget tests and 2,475
  references in 337 LLP documents.
- `./check.sh bench` ran nine pairs of 500,000 acquisitions. Median
  time was 1,797,917 ns in Rust and 1,947,833 ns in K including the ABI.
  K took about 8.3% longer. Each used a 128-byte loan with zero heap
  allocation in the loop. The Rust fixture added a 96-byte inline chain.
  See oracle/bench.txt for raw results. This excludes GPU and frame costs.

## Blockers and next steps

1. The unmodified root `./check.sh build` exited 1 before reaching
   present. The lead needs to reconcile the standalone worker and
   admission owners with the root inventory, then rerun it.

       workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

2. K handles surface transitions and sorted rows, image and fence credit,
   effect ordering, picture assembly, fault publication and timing.
   The sample retains Rust maps, frame containers, native storage,
   dispatch, some diagnostic construction and generation teardown.
   The live host path needs the windows, clock and queue providers to
   connect those decisions to retained resources and callbacks.
3. The shipping library excludes macOS. The Android target check exited
   101. The installed targets are macOS arm64 and Wasm32. The Android
   tests need a native window, loader and synchronization validation.
   The fence, recreation and lifetime suites need real images, waits,
   destruction and resource bindings on a supported Vulkan host.

       error[E0463]: can't find crate for `core`
         = note: the `aarch64-linux-android` target may not be installed
       error: could not compile `cfg-if` (lib) due to 1 previous error

4. The Vulkan dependency of exact-gpu-census is Linux-only. The lead
   owns the combined adapter and must run the unmodified crate and
   dependent there with runtime K calls before claiming rung 3.
