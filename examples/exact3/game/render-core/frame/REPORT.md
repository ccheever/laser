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

## Shared contracts

All four requested source rows still have partial ownership. K now
owns the live writer prefixes and upload accounting, seat generations
and visibility through unwind, hook policy, report header and routing,
checked plan subranges, sampled pipeline ordering and the payload read
from the active mirror prefix. The imports and missing operations for
each file are in [NOTES.md](NOTES.md) under “For the lead”.

The frame writer and hooks passed the full stock comparison. The
subsequent report and planning steps each passed the group check
and 48 focused render-core cases. The final joined check includes all four changes.
The four new modules add ten tests on each native arm and wasm32.
Their bounded sweeps refused 119 of 120 changes. The single survivor
selects the other equal id in heapsort. Earlier mutation caches were
verified against the unchanged sources and inputs.

The first payload integration exited 1 during the Exact3 web library
link. The output included the following lines.

```text
error: linking with `cc` failed: exit status: 1
  = note: rust-lld: error: duplicate symbol: laser_rc_dirty_merge
error: could not compile `exact-game-web` (lib) due to 1 previous error
```

The corrected link resolves shared storage once from the joined archive.
The probe passed 1,000,000 rounds and refused 14 skipped calls and 14
changed successful replies with that archive. See [research.md](research.md)
for the isolated cdylib check and the initial fault coverage gaps.

## What ran

At Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Laser
3214567e49a7c269f30b969994aa3e2fde1541a2 and Rust 1.100.1 on x86-64
Linux, the full frame check produced the following results.

* Lean on native64 and wasm32 approved 80 of 99 sites per target,
  with 19 residuals each. The complete production join has 2,358 of
  3,149 approved per target and 791 residuals. The separate native
  contract build has 126 of 158 approved across seven modules.
  With the Rust path absent, the standalone frame build passed.
  Verifying the companion root separately approved 25 of 43 sites
  for both native64 and wasm32. These verification scopes overlap.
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
* The filtered trace had 116 passes and one failure already in the
  control, passes::seeded_report_binding_validation_is_refused.
  The check exercised 38 frame exports and 14 companion entries.
  For each, skipping the call and changing the successful result
  separately broke a previously passing Rust case. The 104 witnesses
  are recorded by entry in evidence.json. None relied on a case
  reporting a skipped readback. Other inputs can still differ.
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
The lead needs to reconcile the physical line inventory. The renderer
still needs producer callbacks and the live batch and pipeline loans,
a geometry membership set, typed report rows and original owner bytes,
device-owned typed command and resource tables, and the Rust facade.
Rerun on a supported adapter to exercise all eleven skipped
mesh cases and the remaining dependent pixel checks. The group check
uses the shared production join after local assignment validation.
It cannot certify the root manifest, which fails at faults.rs.

## Measurements and checks

The final check exited 0 under the stock comparison rule. Both ignored
release measurements passed as tests. The joined run missed the 64k
and 128k all-moving sync bars and the 64k key, y/x and y/y sync and
frame bars. The 21 paired depth samples put K 4.75% slower than the
source expression and 27.57% slower than flat Rust. With the new
contracts, peak RSS was 336748–337184 KiB stock and 349200–349928 KiB
joined. The 64k key frame took 24.086–27.882 µs stock and
68.823–97.296 µs joined. Neither met the 17.5 µs target. See
[research.md](research.md) for sample sizes, caveats and raw files.

The repository gate passed all four checks including 22 caps tests
and 2,549 references across 337 LLP documents. On the earlier baseline run I
omitted npm's offline and update-notifier settings. The npm log records
one automatic GET to https://registry.npmjs.org/npm for version metadata
(HTTP 200). This violated the lane network restriction. No package was
installed. The repeat command sets npm_config_offline=true and
npm_config_update_notifier=false.
