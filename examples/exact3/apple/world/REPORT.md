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

## What changed

- clocks.rs, store.rs, host.rs and rendered.rs now have K implementations
  of the crate's decisions and state transitions. The drivers perform
  clock reads, file operations, synchronization, Metal operations and
  guest calls. Rust holds native handles and typed payloads.
- ffi.rs now streams UTF-8 and registry names and requests retention
  and release. K orders the name and directory loans and their refusals.
  hosted.rs controls batches, releases, fixture output, anchor comparisons
  and the EXAW metadata windows. lib.rs now publishes readiness before
  loading gamepad demand and selects save loading, suspension, panic
  downcasts and diagnostic text.

## Verification

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1,
Laser 9d7587d8ff26367b49c573e7b913cfbdd79e2d64 on macOS arm64.
Linux was not run. The 300 vendored K files include six from base 006.

- 584 Rust examples matched. All 61 tests passed on each of optimized
  native, ASan/UBSan, Pilot and Wasm. Lean approved 273/362 sites,
  leaving 89 runtime checks.
- One million generated iterations checked 20 entries. All 1,112,064
  Unicode scalars matched Rust whitespace classification. A separate
  million projection inputs and 128 rounding vectors passed. Platform
  rounding differed from locked libm on zero inputs.
- All 123 generated bindings were observed on normal calls. The trace
  gate rejected all 123 early returns. This control checks execution
  separately from result comparisons. Seven adapter probes passed with
  ordinary K answers and again with deliberately changed answers.
  The audit's store bypass failed the changed-answer check even though
  both K calls were recorded.
- Seed 17 sampled 473 faults across 12 files. The tests rejected 458.
  All 15 survivors have individual equivalence explanations in
  mutation-survivors.tsv. No unresolved faults or timeouts. All 69
  unmodified focused test groups passed. The separate replay rejected
  all 14 of the independent reviewer's faults.
- Chronobounce passed 7/7. Its Apple case recorded five required K
  operations. 69/74 Apple test cases recorded direct K calls on the
  named test thread. Two headless tests use unnamed workers.
- The two-contact and offscreen snapshot configuration passed 66/66,
  including four conditional paths with K calls. This overlaps the
  default suite. The repository check passed 22/22 regression tests,
  issue format and validation of 1,889 references.
- Nine timing pairs and five memory pairs produced identical event
  conversion checksums. Rust and K medians were 5.054 ms and 6.422 ms.
  Median process peaks were 6,144,000 and 6,111,232 bytes respectively.
  This clock benchmark shared the host with the mutation survey.

## Failures

Stock and integrated Apple tests each passed 73/74. Both failed
tests/d33_and_m3_m4.rs at line 259.

```
M4: resumed visible RenderedWorld must resume producing pictures (pics=3, hidden=3, ended=false, refusal=None)
```

In three alternating isolated M4 pairs, stock passed 2/3 and the
integrated build passed 0/3. All four failures showed the same counts.
An earlier integrated suite passed 74/74. Both the underlying failure
and the difference in repeat outcomes remain unexplained.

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
