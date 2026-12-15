# Apple world port

Partial and blocked at rung 2. The combined check fails. Keep the Rust
implementation in place. All changes are on lane/apple-world under
examples/exact3/apple/world. REPORT.md and BLOCKERS.md are also in
the lane root.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 8 | 4,872 | Five replayed test files (3,571 lines) and three partial (1,301 lines) |
| 1 | 0 | 0 | All seven source files also have differential evidence |
| 2 | 7 | 4,629 | clocks.rs complete (91 lines), six partial (4,538 lines) |
| 3 and 4 | 0 | 0 | No complete integration or independent audit |

The 9,501 lines describe original files. A partial row counts only
the operations named in coverage.csv and README.md. Native Rust test
files keep rung 0 even when every case exercises K in the mixed build.
D33 exercises game core, the controller case runs Swift and a uniform
clear check exercises the image sentinel. Two headless waits use
unnamed workers. The trace gives direct credit to 69/74 named cases.

## Verification

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1,
Laser 9d7587d8ff26367b49c573e7b913cfbdd79e2d64 on macOS arm64.

- The default check reproduced 584 Rust examples. All 42 tests passed
  on optimized native, ASan/UBSan and Pilot. All 42 also passed on Wasm.
  Lean approved 210/297 sites, leaving 87 checks at runtime.
- One million generated native comparisons and one million projection
  comparisons passed. The 128-value round replay passed on three arms.
  Platform rounding differed from libm on zero inputs.
- Seed 17 sampled 433 mutations across 11 files. 419 were refused
  and 14 were equivalent with individual reasons. No unresolved
  mutation or harness timeout. All 47 unmodified focused groups passed.
- Chronobounce passed 7/7. The Apple-world case directly called K for
  renderer setup, wake decisions and record delivery.
- The two-contact configuration passed 65/65, including three
  changed or added paths with K calls. It overlaps the default suite.
- Nine clock timing pairs and five peak-memory pairs matched checksums.
  Median time was 7.841 ms in Rust and 7.817 ms in K. Median process
  peak was 6,094,848 bytes each. The timings were too noisy to rank.
- npm run check passed, including 22/22 regression cases, issue format
  and 1,731 validated references.

## Failed checks

Stock Rust passed 73/74. The integrated Apple suite passed 72/74.
Both failed tests/d33_and_m3_m4.rs at line 259.

```
M4: resumed visible RenderedWorld must resume producing pictures (pics=3, hidden=3, ended=false, refusal=None)
```

The latest three isolated pairs passed 0/3 stock and 1/3 integrated.
An earlier series passed 1/3 stock and 0/3 integrated. One previous
integrated suite passed 74/74. No repeatable recovery was established.

Only the integrated default run also failed the anchor case at
tests/world_host.rs line 348.

```
assertion failed: session.frame_count() >= 2
```

Two isolated series each passed 20/20 stock, 20/20 integrated and
20/20 traced integrated. Seeing the new anchor before the host publishes
its count may be timing sensitive. The cause remains unresolved.

## Remaining work and blockers

- ffi.rs needs the C ABI, retained pointers, dispatch and Objective-C,
  audio callbacks and physical layer lifetime.
- host.rs needs cross-thread atomic state and payload slots, Metal,
  layer binding, the native executor and host wakeups.
- hosted.rs needs generic Game and Sim ownership, identity registration,
  InputQueue, typed game batches, held strings and GPU payloads.
- lib.rs needs host macro expansion, panic and thread lifetimes, native
  registration, shared locks, callbacks, mounts and the detached reaper.
- rendered.rs needs WorldSurface and AudioPull dispatch, anchor comparison,
  game-hosted rendering and typed payload storage.
- store.rs uses native paths, lock and file handles, a synchronized
  inhibit bit and returned Vec storage. A single u32 loan cannot
  cover every Rust allocation.

See BLOCKERS.md for the compiler reproducers and research.md for the
observed limitations. Further integration needs a guest and shared
storage boundary that can transfer these lifetimes, plus investigation
of both native assertions. No shipping or compiler source changed.
