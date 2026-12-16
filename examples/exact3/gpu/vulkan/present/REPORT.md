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

- `./check.sh` passed 1,123 vectors in 147 K tests on each of optimized
  native, ASan/UBSan, Pilot and Wasm32. The joined group build including
  providers had 881 of 1,432 sites approved by Lean and 551 residual.
- The extended fixture passed 43 cases with 1,815 comparisons. The 40,440
  lifetime schedules checked 323,640 surface table transitions. The full
  resource lifetime assertions still need a device. The portable driver
  also exercised 64 resizes and paired fence closure after timeouts
  and memory errors. Five host boundary tests passed on three arms.
- 13 mutation campaigns rejected 518 of 520 changes. The ledger
  in oracle/mutation-survivors.tsv explains both equivalent changes.
  One permits a read-only timing scan. The other leaves rejection of
  an equal-to-count image index to the shared holder.
- With surface-tests enabled, Cargo passed 59 cases on stock and the same
  59 on the overlay. They include 46 admission, one confinement and 12
  portable presentation cases. The separate portable runs added two original
  Android tests, an offscreen projection and a readback case. Both builds
  passed 16 cases. The adapter substitutes 17 methods through 15 K
  entries. The crate suite hit 14 of them. The supplemental Android
  cases exercised the loader callback. All 15 Rust restorations and
  all 15 corrupted K responses were detected. The loader comparison
  passed 1,000,000 generated lists and the formatter matched
  1,000,000 generated diagnostics. A further 1,000,000 generated
  fault payloads matched the original reply bytes and command indices.
  Controls earn no port credit.
- `./check.sh manifest` built 57 listed sources in 15 groups with 30
  shared modules on native64 and Wasm32. Lean approved 3,293 of 5,054
  sites on each. This check excludes unlisted sources.
- `npm run check` passed, including 22 budget tests and 2,475
  references in 337 LLP documents.
- `./check.sh bench` ran nine pairs of 500,000 acquisitions. Median
  time was 1,797,917 ns in Rust and 1,947,833 ns in K including the ABI.
  K took about 8.3% longer. Each used a 128-byte loan with zero heap
  allocation in the loop. The Rust fixture added a 96-byte inline chain.
  See oracle/bench.txt for raw results. This excludes GPU and frame costs.

## What changed on Update 7

The initial rerun matched the stored evidence. K now sequences loader
callbacks, checks readiness before acquisition, orders typed picture
rows and preserves readback IDs. It formats extent, transform, native
result and refusal diagnostics. It owns the ordered skipped views,
receipt lookups and frame fault bytes. The adapter also calls K for
attachment validation and readback requests. The repros cover each of
the five unfinished files. None changed rung or status.

## Blockers and next steps

1. The unmodified root `./check.sh build` exited 1 before reaching
   present. The lead needs to reconcile the standalone worker and
   admission owners with the root inventory, then rerun it.

       workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

2. K handles surface transitions and sorted rows, image and fence credit,
   effect ordering, the sorted picture map, fault text and timing.
   The sample retains the Rust queue's surface and timing maps, native storage,
   dispatch, queued ReplyBody values and generation teardown.
   The live host path needs the windows, clock and queue providers to
   connect those decisions to retained resources and callbacks.
3. The shipping library excludes macOS. The Android target check exited
   101. The installed targets are macOS arm64 and Wasm32. The Android
   double needs a Vulkan loader, headless surface and synchronization
   validation. Phone qualification also needs a native window.
   The fence, recreation and lifetime suites need real images, waits,
   destruction and resource bindings on a supported Vulkan host.

       error[E0463]: can't find crate for `core`
         = note: the `aarch64-linux-android` target may not be installed
       error: could not compile `cfg-if` (lib) due to 1 previous error

4. The Vulkan dependency of exact-gpu-census is Linux-only. The lead
   owns the combined adapter and must run the unmodified crate and
   dependent there with runtime K calls before claiming rung 3.
