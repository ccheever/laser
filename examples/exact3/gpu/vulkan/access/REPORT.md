# Vulkan access group report

The lane covers nine assigned Rust files and 1,877 physical lines. The
group reached rung 2. Live Vulkan qualification remains blocked.

| Rung | Files | Rust lines | Breakdown |
|---|---:|---:|---|
| 0 | 2 | 724 | trace and indirect readback support |
| 1 | 0 | 0 | |
| 2 | 7 | 1,153 | 6 complete source rows (977), 1 replayed test (176) |
| 3 | 0 | 0 | blocked |
| 4 | 0 | 0 | coordinator only |

## Latest qualification

No coverage row advanced in this follow-up. Both remaining rows are
test support. PLAN.md keeps their fixtures in Rust. The new comparisons
run the original trace filters and draw pairs through the access adapter.
K now computes both the wrapped readback charge and the carry needed by
the host's overflow setting. The two K files under repro/ show the
requests at the live device boundary.

## Earlier shared owner changes

| Rust row | Decision | Group implementation |
|---|---|---|
| src/hazards.rs | Raised from partial | K merges per-key visibility, applies generation and acceptance, plans growth, and orders barriers and clears |
| src/transfer.rs | Raised from partial | K records read descriptors, releases the confirmed prefix, retains recycled staging rows and handles abort |
| src/timestamps.rs | Raised from partial | K takes query leases, assigns paired edges, handles wrap and overflow, and returns or releases the pool |
| src/ffi/legacy_barriers.rs | Already complete, updated | K binds batches to the encoder, determines local slots, and returns dispatch boundaries |

All eight published sibling modules are imported in the production
access library. Only the original six kernel files currently join the
lead's aggregate. NOTES.md specifies the additional owner list and
import handling needed there. The native object container, actual
device calls and result representation remain with the host. This
group evidence covers its K owners and the conversion boundary.

## Checks

From the access directory run `./check.sh` with the lane environment.
Its exit status covers the differential checks. See `integration.passed`
in evidence.json for the strict result. `./check.sh integrated` runs the
Cargo qualification alone and fails on a failed target.

- Lean approved 652 of 1,151 sites with 499 residual in the group library.
- Of 25 passing comparison cases, 24 reached K and one was a Rust control.
  All 32 skipped calls, 32 changed statuses and 32 Rust answer
  substitutions produced differential failures. The 1,254 rows replayed
  alongside guards in 150 tests. Four shared-record tests and two
  device request cases passed. Both suites ran on native O3, ASan/UBSan,
  Pilot and wasm32.
- The trace comparison matched 7,168 inputs and 29,267 batches across
  seven seed settings. Both timestamp paths matched Rust on one million
  generated periods and counter pairs each.
- The 17 draw pairs supplied 34 readback windows. Staging matched on
  526,600 known bytes. Twenty counter cases passed with overflow checks
  on and debug assertions off, and again with the two settings reversed.
- The transfer sweep rejected 39 of 40 faults. Eleven unchanged campaigns
  were retained. In total 466 of 480 changes were refused. The 14
  equivalent changes are explained in mutation-survivors.tsv.
- The joined native and wasm32 kernel build passed. Its linked access
  comparison reproduced 494 rows in ten cases, a subset of the 1,254.
  A separate scratch build added the six owners to the combined library.
  All 25 native cases, 1,254 captured rows and 150 wasm32 tests passed.
- Stock and adapted Vulkan suites each passed 166, failed one and
  ignored 11. All six original access tests passed through the adapter.
  The adapted surface-tests library passed 118 and ignored 153.
  The Linux dependent exact-gpu-census passed 34 and ignored 13.
- Ten alternating pairs of 500,000 convert_ticks calls produced equal
  checksums. Peak process memory was 2,256 kB for Rust, 2,264 kB for K
  and 2,204 kB idle. See research.md for samples and experimental costs.

## Remaining work

The required ASTC validation test fails with ERROR_LAYER_NOT_PRESENT
on both versions. The dependent frame comparison finds no GPU adapter.
The explicit barrier trace fails because the loader lacks VK_KHR_surface.
The indirect draw corpus requires the pinned EXACT_SPIRV_VAL before it
can build. The driver needs indirect first instance, robustness2 and
maintenance5. Neither of the two remaining support rows earned replay
credit. BLOCKERS.md retains the diagnostics.

Rerun the strict group check on a qualified host and integrate the shared
owners into the lead's aggregate. A real queue must supply the actual
generation, encoder pool identity and lifetime across uncertain submission.
Full-snapshot transport, arena reconstruction and linear table lookups
remain unmeasured costs. The original workspace and all shared declarations
are unchanged by the implementation.
