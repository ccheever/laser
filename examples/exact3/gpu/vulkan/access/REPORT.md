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

## Flight loans

Both assigned rows entered this change at complete, rung 2. Transfer
now binds full readback IDs and actual command pool identities to a
GvFlightLoan in K. The shared resolver checks the slot interval and
serial before the adapter can publish replies. The shared retirement
function checks one front against the retained encoder and pool.
Timestamp K binds the query lease at submission and consumes that same
retirement once. A failed claim keeps the flight for teardown. No row
changed rung.

## Earlier audit qualification

The three mutations reported by the auditor now fail the portable
comparison. The charge guard covers zero-length mapped reads on every
test build. The scratch fixture harness runs with Cargo's surface-tests
feature and checks the dependency that was missing on macOS. No coverage
row advanced. Coordinator confirmation of src/ffi/buffer.rs is pending.
See AUDIT-RESPONSE.md for the inputs, controls and host limits.

## Earlier shared owner changes

| Rust row | Decision | Group implementation |
|---|---|---|
| src/hazards.rs | Raised from partial | K merges per-key visibility, applies generation and acceptance, plans growth, and orders barriers and clears |
| src/transfer.rs | Raised from partial | K records read descriptors, releases the confirmed prefix, retains recycled staging rows and handles abort |
| src/timestamps.rs | Raised from partial | K takes query leases, assigns paired edges, handles wrap and overflow, and returns or releases the pool |
| src/ffi/legacy_barriers.rs | Already complete, updated | K binds batches to the encoder, determines local slots, and returns dispatch boundaries |

All nine published sibling modules are imported in the production
access library. The six kernels and eight owner files use
join.txt followed by owner/order.txt. The native object container, actual device
calls and result representation remain with the host.

## Checks

From the access directory run `./check.sh` with the lane environment.
Its exit status covers the differential checks. See `integration.passed`
in evidence.json for the strict result. `./check.sh integrated` runs the
Cargo qualification alone and fails on a failed target.

- Lean approved 758 of 1,351 sites with 593 residual in the group library.
- Of 27 passing comparison cases, 26 reached K and one was a Rust control.
  All 36 skipped calls, 36 changed statuses and 36 Rust answer
  substitutions produced differential failures. The 1,610 rows replayed
  alongside guards in 188 tests. Four shared-record tests and two
  device request cases passed. Both suites ran on native O3, ASan/UBSan,
  Pilot and wasm32.
- The trace comparison matched 7,168 inputs and 29,267 batches across
  seven seed settings. Both timestamp paths matched Rust on one million
  generated periods and counter pairs each.
- The 17 draw pairs supplied 34 readback windows. Staging matched on
  526,600 known bytes. Twenty counter cases passed with overflow checks
  on and debug assertions off, and again with the two settings reversed.
- The transfer loan sweep refused 39 of 40 changes. The remaining
  boundary check is repeated by gv_loan_slot. The timestamp loan sweep
  refused all 40. With twelve unchanged campaigns, 545 of 560 changes
  were refused and 15 equivalent changes
  are explained in mutation-survivors.tsv.
- The unmodified parent inventory stops at the workers paths.
  With two in-memory path fixes (BLOCKERS.md) the joint library
  compiled for native64 and wasm32. All 27 expanded cases, 1,610
  captured rows and 188 wasm32 tests passed against the joined sources.
- Stock and adapted Vulkan suites each passed 166, failed one and
  ignored 11. All six original access tests passed through the adapter.
  The adapted surface-tests library passed 118 and ignored 153.
  The Linux dependent exact-gpu-census passed 34 and ignored 13.
- Ten alternating pairs of 500,000 convert_ticks calls produced equal
  checksums. Peak process memory was 2,244 kB for Rust, 2,264 kB for K
  and 2,184 kB idle. A 24,576-row ordered revisit took 1.45 ms after
  the prefix change and 1,411 ms before it in single shared-host samples.
  See research.md for the inputs, times and remaining worst cases.

## Remaining work

The required ASTC validation test fails with ERROR_LAYER_NOT_PRESENT
on both versions. The dependent frame comparison finds no GPU adapter.
Both barrier traces stop because the loader lacks VK_KHR_surface.
The indirect draw corpus requires the pinned EXACT_SPIRV_VAL before it
can build. The driver needs indirect first instance, robustness2 and
maintenance5. Neither of the two remaining support rows earned replay
credit. BLOCKERS.md retains the diagnostics.

This Linux host cannot confirm native macOS behavior. The shipping
library excludes macOS. The differential check there still exercises
the portable fixtures and records the skipped integration commands.
The group overlay obtains the native pool identity from the encoder.
The shared queue must retain that binding across uncertain submission. Full-snapshot transport,
arena reconstruction and scattered table lookups remain costs to
measure under real workloads.
