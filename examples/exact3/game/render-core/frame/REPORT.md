# Render-core frame lane

**Blocked, partial integration.** All 18 assigned paths have a row.
The complete renderer and GPU readback suite have not passed.
No source file is claimed complete. Keep shipping Rust.

| Highest row evidence | Files | Physical Rust lines |
|---|---:|---:|
| 0 | 3 | 506 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 15 | 5,146 |
| 4 | 0 | 0 |
| Total | 18 | 5,652 |

Rung 3 here covers only the slices exercised by the integrated tests
under the stock-control rule in WORKAROUNDS.md item 7. The five source
rows are partial (1,824 lines). Ten test and fixture rows are replayed
(3,322 lines). Two hardware test files and the Bun registration helper
remain untouched. The previous host's evidence is in oracle/prior.json.
The ledger uses BRIEF.md counts. The lead inventory adds one line per file.

## What ran

At Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Laser
3214567e49a7c269f30b969994aa3e2fde1541a2 and Rust 1.100.1 on x86-64
Linux, the frame group check produced the following results.

* Lean on native64 and wasm32 approved 80 of 99 sites per target,
  with 19 residuals each. The complete production join has 2,292 of
  3,072 approved per target and 780 residuals. The separate native
  contract build has 5 of 18 approved. The standalone verification
  also ran with a nonexistent Rust path.
* 3,649 vectors across nine families. All 49 tests passed on each
  native configuration and wasm32. The 54 named wasm faults failed.
  The bounded sweep refused 291 of 294 changes. Three equivalent
  survivors are explained in mutation-survivors.tsv. The first
  sweep exposed a missing maximum-pass case. The new test refused it.
* The stock and joined Cargo commands each exited 101. Their failed
  names, final panic messages and package counts matched. Both emitted
  185 NOT RUN notices. Counts include early returns recorded as ok by
  the Rust harness. The 59 names and diagnostics are in oracle/failures.tsv.
* exact-game-scenario passed all 68 tests, with 12 traced entries to
  rc_report_next and no skip notices. I compared the three test trees
  in scratch with the pin byte for byte.
* The filtered trace had 83 passes and one failure already in the
  control, passes::seeded_report_binding_validation_is_refused.
  Suppressing each of 38 frame exports individually failed a previously
  passing case. This demonstrates execution. Other inputs can still differ.
* In the assigned files, 3 arena, 21 defects, 13 hostless, 16 steady
  allocation and 2 combined allocation cases passed. The two builder
  examples and Bun registration passed. The helper has no renderer input.

| Cargo package, same results for both builds | Harness passes | Failures | Ignored |
|---|---:|---:|---:|
| exact-game-render-core | 483 | 17 | 8 |
| exact-game-2d | 194 | 42 | 2 |

Selected output from the two offline, locked test runs follows.

```text
NOT RUN: seeded_report_binding: this machine has no usable adapter: no adapter; fix: install a GPU driver: No suitable graphics adapter found; noop support not compiled in, vulkan drivers/libraries could not be loaded, metal support not compiled in, dx12 support not compiled in, gl support not compiled in, webgpu support not compiled in
report accepted the binding-validation seed: Ok(())
the check passed a seeded failure: ()
error: 13 targets failed:
```

## Remaining work

BLOCKERS.md gives the per-file boundaries, diagnostics and reproducers.
The lead needs to reconcile the physical line inventory and publish
real seat generations and the shared hook and batch loans. The renderer
still needs producer callbacks, dynamic report rows and canonical owner
bytes, device-owned typed command and resource tables, and the Rust
facade. Rerun on a supported adapter to exercise all eleven skipped
mesh cases and the remaining dependent pixel checks. The group check
uses the shared production join after local assignment validation.
It cannot certify the root manifest, which fails at faults.rs.

## Measurements and checks

The frame check exited 0 under the stock comparison rule. Both ignored
release measurements passed as tests. The joined run missed the 64k
and 128k all-moving sync bars and the 64k key, y/x and y/y sync and
frame bars. The 21 paired depth samples put K 4.75% slower than the
source expression and 27.57% slower than flat Rust. Whole-process
peak RSS was 338296–339188 KiB stock and 348184–348576 KiB joined.
The 64k key frame took 24.908–26.840 µs stock and 66.290–79.119 µs
joined. See research.md for sample sizes, caveats and raw files.

The repository gate passed all four checks including 22 caps tests
and 2,475 references across 337 LLP documents. On the first run I
omitted npm's offline and update-notifier settings. The npm log records
one automatic GET to https://registry.npmjs.org/npm for version metadata
(HTTP 200). This violated the lane network restriction. No package was
installed. The repeat command sets npm_config_offline=true and
npm_config_update_notifier=false.
