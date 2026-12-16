# Apple world port

**Apple world remains at rung 2.** The stock and integrated macOS
suites both failed the Metal resume assertion. Three source files
still depend on application-specific Rust interfaces. The shipping
crate and compiler are unchanged.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 8 | 4,872 | Five replayed test files (3,571 lines) and three partial test files (1,301 lines) |
| 1 | 0 | 0 | All source rows also have differential evidence |
| 2 | 7 | 4,629 | Four complete source files (1,234 lines) and three partial files (3,395 lines) |
| 3 | 0 | 0 | The strict integration gate failed |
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

No row changed status. After the audit repairs K also took over byte
assembly for the three partial modules. It interleaves the metadata
and payloads of EXAW saves and assembles dynamic mount, thread and
panic messages. Rust lends the buffers and formats opaque errors.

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

- All 584 vectors matched fresh Rust answers. All 69 K tests passed
  on optimized native, ASan/UBSan, Pilot and Wasm. The four imported
  test modules completed six tests. Lean approved 285/380 sites with
  95 runtime checks remaining. Standalone Wasm passed without Rust.
- One million generated iterations exercised 24 entries. Separate runs
  matched 4,096 key actions, 4,096 floating-point cases, 1,112,064
  Unicode scalars, a million projection inputs and 128 rounding vectors.
  The platform and locked libm rounding results agreed. A separate
  test matched all 12 multi-window save comparisons and preserved a
  UTF-8 character across the 16 MiB window boundary.
- All 133 generated bindings rejected early and stale returns. All
  166 Apple call sites retained a dependency on a changed result or
  edited record. Two non-Apple sites were excluded. The 18 runtime
  probes passed with ordinary and changed archives. The seeded Rust
  cue-count bypass failed both the compiler and runtime controls.
- The 17 mutation groups on 3214567e refused 632/651. All 19 survivors
  have individual equivalence explanations in mutation-survivors.tsv.
  The [audit response](AUDIT-RESPONSE.md) distinguishes the eight audit
  reruns, four reviewer confirmations and four retained runs. The new
  assembly module refused all 40 faults.
- Nine timing pairs and five memory pairs had identical event-time
  checksums. The median for 1,048,576 conversions was 4.290 ms Rust
  and 4.172 ms K. Median process peak RSS was 6,111,232 bytes for
  both. The measurements vary on this shared host.
- Stock and integrated Chronobounce each passed 7/7. The integrated
  Apple case called all five required K entries. Of 74 Apple tests,
  69 recorded named-thread calls. Two use unnamed workers and three
  exercise code outside Apple world. No required calls were missing.
- The combined parity check passed in a clean checkout through a
  symlinked Cargo target. All 60 isolated anchor trials passed and
  the two-contact and snapshot configuration passed 66/66. The strict
  result is false because of M4.
- The staged repository check passed in 33.22 seconds, including
  22/22 regression cases, issue format and 2,475 references across
  337 LLP documents.

## Failures

Stock and integrated Apple tests each passed 73/74 and failed at
tests/d33_and_m3_m4.rs line 259.

```
M4: resumed visible RenderedWorld must resume producing pictures (pics=3, hidden=3, ended=false, refusal=None)
```

In three alternating isolated M4 pairs stock passed 1/3 and integrated
passed 1/3. All four failures had the same picture counts. The
check compares failures by name and records strict_pass separately.

A separate Rust-only trace in oracle/diagnose.json shows the mount
became visible and active again. It requested a frame with free ledger
space and no device loss. The executor returned Wait::Rest and the
mount stopped requesting updates with no pending deadline. The trace
does not explain why Metal delivered no update. This logging run
is excluded from the pass counts.

The reviewer saw an intermittent frame-count assertion at
tests/world_host.rs line 348. The anchor update can precede the
executor's picture count. The default suites keep the test unchanged.
The isolated copies wait for both publications and keep the assertion.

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
