# Apple world port

**The port remains at rung 2.** The combined check fails at the Metal
resume assertion on both the pinned Rust reference and the integrated
build. Three source files still need application-specific Rust interfaces.
The shipping crate and the compiler remain unchanged.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 8 | 4,872 | Five replayed test files (3,571 lines) and three partial test files (1,301 lines) |
| 1 | 0 | 0 | All source rows also have differential evidence |
| 2 | 7 | 4,629 | Four complete source files (1,234 lines) and three partial files (3,395 lines) |
| 3 | 0 | 0 | The full integrated test gate failed |
| 4 | 0 | 0 | Independent audit belongs to the coordinator |

These are the 9,501 original file lines. For partial rows only the
operations listed in coverage.csv and README.md have K credit. Rust
tests stay at rung 0. The implementation and its verification material
are on lane/apple-world in examples/exact3/apple/world.

The [audit response](AUDIT-RESPONSE.md) gives the reproduction steps,
negative controls and remaining limits. The full check runs in a clean
clone without the game or GPU sibling trees. It writes current results
under the external target directory. The checked-in reports are snapshots.

## What moved in Update 7

No row changed status. Each remaining source file has a K reproducer
for its open interface and a separate implementation commit.

- **ffi.rs** now asks K which signal or release slot to invoke and
  which context to pass. K sequences drawable resizing before session
  delivery. Rust calls the foreign target and Apple platform APIs.
- **hosted.rs** now keeps the previous anchor list in K rows. K tracks
  focus and contact position, and controls held-key comparison,
  compaction, repeated presses and ordered cancellation. Rust lends
  buffers, instantiates the guest and delivers the requested events.
- **lib.rs** replaced its retry Option<String> with K-owned inbox state
  and editable bytes. K decides when to store, replace or take the
  record and copies windows without imposing a new record-size limit.
  Rust synchronizes and allocates the backing, converts the result to
  String and still formats the opaque refusal Fragment.

## Verification

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1,
Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 on macOS arm64.
Linux was not run. All 300 vendored files matched their digests.
All six base files matched the latest snapshot, 007.

- The unchanged port matched 584 vectors and passed 61 tests on
  each arm. Lean approved 274/362 sites. Stock passed 74/74,
  integrated 73/74. The integrated failure was M4. Before changes
  the isolated M4 counts were 2/3 stock and 1/3 integrated.
- After the edits the same 584 vectors matched. All 67 tests passed
  on optimized native, ASan/UBSan, Pilot and Wasm. All four imported
  test modules completed, covering six of those tests. Lean approved
  285/380 sites with 95 runtime checks remaining.
- One million generated iterations covered 23 entries. Separate runs
  matched 4,096 key actions, 4,096 floating-point cases, 1,112,064
  Unicode scalars, a million projection inputs and 128 rounding vectors.
  The platform and locked libm rounding results always agreed.
- All 132 generated bindings rejected early and stale returns.
  In the latter case a control replaces a changed return with the
  ordinary answer after a native call. This tests the generated
  boundary. All eleven handwritten adapter probes passed with ordinary
  answers and again with changed K answers. The probes cover selected
  outputs. Other handwritten paths can still discard a result undetected.
- Four new groups at 3214567e rejected 134 of 138 sampled mutations.
  Twelve unchanged groups retain 458 of 473 rejected at 9d7587d8.
  All 19 survivors across the two pins have individual equivalence
  explanations in mutation-survivors.tsv. None timed out. The old
  audit's separate 14-fault replay is historical.
- Nine timing pairs and five memory pairs had identical event-time
  checksums. The final median times were 4.282 ms Rust and 3.810 ms
  K. Median peak RSS was 6,111,232 bytes for both. The before run
  favored Rust, so the shared-host measurements are inconclusive.
- Chronobounce passed 7/7 with all five required K calls in its Apple
  case. Of 74 Apple tests, 69 recorded named-thread calls. The other
  five use two unnamed workers and three paths outside Apple world.
  No required calls were missing. The overlapping two-contact and
  offscreen snapshot configuration passed 66/66.
- The first repository check timed out at 60 seconds. All four commands
  passed separately. The staged rerun of npm run check passed in 36.12
  seconds, including 22/22 regression tests, issue format and 2,305
  references in 337 LLP documents.

## Failures

Stock and integrated Apple tests each passed 73/74. Both failed
tests/d33_and_m3_m4.rs at line 259.

```
M4: resumed visible RenderedWorld must resume producing pictures (pics=3, hidden=3, ended=false, refusal=None)
```

In three alternating isolated M4 pairs stock passed 0/3 and integrated
passed 2/3. All four failures had the same picture counts. Stock passed
the default suite before the changes and integrated passed it on an
earlier revision. The cause is unresolved. The check compares failures
by name and keeps a separate strict result for the combined command.

A separate Rust-only trace in oracle/diagnose.json shows the mount
became visible and active again. It requested a frame with free ledger
space and no device loss. The executor returned Wait::Rest and the
mount stopped requesting updates with no pending deadline. The trace
does not explain why Metal delivered no update. This logging run
is excluded from the pass counts.

An earlier integrated build alone also failed tests/world_host.rs at
line 348.

```
assertion failed: session.frame_count() >= 2
```

It passed in the current default suites and all 60 isolated runs,
20 each on stock, integrated and traced integrated binaries. The
cause of the earlier failure remains unresolved.

## Remaining boundaries

| File | Affected functions and declarations | Missing capability |
|---|---:|---|
| ffi.rs | 369/1,303 lines (28.3%) | Retain arbitrary foreign callbacks and their contexts across threads |
| hosted.rs | 163/1,053 lines (15.5%) | Instantiate the caller's typed Game registration and ECS data |
| lib.rs | 90/1,039 lines (8.7%) | Expand a downstream Rust world table into the application's mount symbol |

These are affected regions, including portions already driven by K.
See BLOCKERS.md for exact spans, diagnostics and repro/ examples. Three
test files remain partial because the D33 benchmark, Swift controller
executable and uniform image sentinel bypass Apple world entirely.
The lifecycle failure independently prevents promotion to rung 3.
The next investigation needs to trace why the Metal executor returned
Rest after resume. The remaining source work needs interfaces for
retained callbacks, typed guest registration and application exports.
See research.md for historical failures and measurement details.
