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
measure the scope of each file. A partial file includes untranslated code.

## Results

The present directory contains coverage.csv, research.md, evidence.json
and the replay commands in README.md. The host was Darwin arm64 with
rustc 1.100.1. Exact3 was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The lane compiler reported 3214567e49a7c269f30b969994aa3e2fde1541a2.

- `./check.sh` passed 1,161 vectors in 154 K tests on each of optimized
  native, ASan/UBSan, Pilot and Wasm32. The joined group build including
  providers had 907 of 1,474 sites approved by Lean and 567 residual.
- The extended fixture passed 44 cases with 1,858 comparisons. The 40,440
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
  Android tests and five supplemental cases. Both builds
  passed 19 cases. The adapter substitutes 19 methods through
  16 K entries. The crate suite hit 15 of them. All 16 Rust restorations and
  all 16 corrupted K responses were detected. The loader comparison
  passed 1,000,000 generated lists and the formatter matched
  1,000,000 generated diagnostics. A further 1,000,000 generated
  fault payloads matched the original reply bytes and command indices.
  Controls earn no port credit.
- Two cross-group tests passed on all four targets. One checks flight
  completion, staging return and ordered fault publication. The other
  checks stale callbacks, display updates, draw consumption and dispatch.
- `./check.sh manifest` built 116 sources in 15 groups with 32 shared
  modules on native64 and Wasm32. Lean approved 5,686 of 8,855 sites
  on each. The scratch checkout resolved the worker and access paths
  and the windows import alias as documented in NOTES.md.
- `npm run check` passed, including 22 budget tests and 2,549
  references in 337 LLP documents.
- `./check.sh bench` ran nine pairs of 500,000 acquisitions. Median
  time was 1,797,917 ns in Rust and 1,947,833 ns in K including the ABI.
  K took about 8.3% longer. Each used a 128-byte loan with zero heap
  allocation in the loop. The Rust fixture added a 96-byte inline chain.
  See oracle/bench.txt for raw results. This excludes GPU and frame costs.

## Shared types in present.rs

No row changed status or rung. The portable adapter calls K to decide
whether to dispatch a present, request timing, consume or restore
pending credit, observe device loss and publish a fault. K uses the
shared surface table for lookup and installation, the picture store
for sorted frame rows and the queued fault store for ordered delivery.
The five edited K files rejected 200 of 200 seeded changes. The other
eight campaigns reused matching evidence. The unchanged survivors
are documented above.

## Blockers and next steps

1. The unmodified root `./check.sh build` exited 1 before reaching
   present. Its worker paths still refer to the group root. The scratch
   build also exposed a missing access manifest and an import alias
   that the root builder does not recognize.

       workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']
       FileNotFoundError: [Errno 2] No such file or directory: 'access/owner/order.txt'
       unknown import surface_entry.lsrk in windows/live.lsrk

2. K handles surface transitions and sorted rows, image and fence credit,
   effect ordering, the sorted picture map, fault text and timing.
   The sample retains the Rust queue's surface and timing maps, native storage,
   dispatch, queued ReplyBody values and generation teardown.
   The live host path needs the windows, clock and queue providers to
   connect those decisions to retained resources and callbacks.
   NOTES.md specifies conversion state, full-width readback identities,
   native release acknowledgements, reason bytes and receipt queues.
   The flight, staging, update source and display records are exercised
   at their boundaries. Production ownership belongs to the queue,
   access and clock groups.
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
