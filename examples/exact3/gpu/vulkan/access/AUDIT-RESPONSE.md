# Vulkan access audit response

The audit found three undetected mutations and a host-specific fixture
build failure. The original K agreed with Rust on the reported inputs.
The fixes leave the six source files and the hazard test at rung 2.
The two tests requiring live submissions remain at rung 0.

## F1 · Source scope after presentation

`hazards::swap_and_removal_boundaries` in [overlay.in](oracle/overlay.in)
records a COLOR write, a BOTTOM_OF_PIPE read with no access into
PRESENT_SRC_KHR and another COLOR write on surface 3, picture 4.
The Rust comparison records the full table and all twelve event words.
In [expanded-vectors](oracle/expanded-vectors), lines 355, 359 and 363
cover first use, reacquisition and an ordinary sampled predecessor.
Their source stage and access pairs are (4096, 0), (4096, 0) and
(1160, 0). Removing the PRESENT condition in M04 failed at word 153
with 9216 instead of 4096.

## F2 · Portable Rust fixtures and evidence

[The fixture runner](oracle/support.py) moves the original web fixture
dev dependency into the unconditional section of its scratch manifest.
It checks the path, target restriction and optional flag with Cargo
metadata. Both builds enable `surface-tests` through Cargo. The original
Rust tree, lockfile, fixtures and optional corpus build dependency stay
unchanged.

The Linux run matched all of the following. A separate Linux scratch
build with the target-specific Vulkan library and its target-specific
dependencies gated out reproduced the same results.

| Comparison | Result |
|---|---|
| Barrier recording | 7,168 inputs, 29,267 batches, 4,118 filtered inputs |
| Two timestamp entries | 1,000,000 inputs each, 354,558 values and 645,442 absent |
| Indirect and direct transfer fixtures | 17 pairs, 34 windows, 526,600 bytes |
| Read charges | 20 checked and 20 wrapping cases |
| Skipped K calls in fixtures | All four refused |

The pinned crate excludes macOS in `src/lib.rs`. On Darwin only the
eight integration attempts are marked unavailable. The check still runs
all differential comparisons, verifies the mutation results and writes
the evidence with `integration.passed` false. Strict qualification still
requires a pass. Linux keeps the symbol and case checks. I also ran
the full Python checker in a clean export on Linux with platform.system
mocked to Darwin. It wrote evidence after the differential stages,
reported all eight targets as skipped and gave no integration credit.
No native macOS environment was available here.

## F3 · Carry and removal boundaries

- **M10.** [The portable guard](oracle/charge_guard.lsrk) reads the empty
  interval [8, 8) at a charge of u64::MAX. The output must retain mode
  1, both endpoints and the exact charge. Adding eight to MAX minus
  eight reaches MAX. Adding eight to MAX minus seven wraps to zero and
  sets mode 3. Changing the carry comparison to `<=` failed
  `test_gv_access_charge_carry` independently of the fixture build.
- **M15.** The new Rust test populates image 7 with two levels and two
  layers. Removing the first level and layer must keep (0, 1), (1, 0)
  and (1, 1). Removing the full extent then empties the table. M15
  changed the first retained count at word 16 from three to one.
  Lines 374 and 375 pin both outcomes including row contents.

For the three explicit faults I built each modified kernel with the
same five other kernels, the recorded table inputs and the charge guard
under release Lean checks. The unchanged replay exited zero and each
modified replay exited one after a successful compile and link.

## Additional checks

The updated table lookup recognizes an ordered prefix and searches only
pre-existing rows for the other keys. New Rust cases cover dense and
out-of-order tables. Sorted read indices now insert from the back.
[Measurements](research.md) include the 24,576-row case. Scattered
lookups and reverse insertion can still be quadratic.

The first new hazard sweep exposed four more gaps. The spare-slot guard
now tests a dirty but unoccupied row, initializing an existing row,
one event slot for a normal transition and two required for a define.
The repeat refused all 40. The access and transfer sweeps refused 40
and 39 respectively. The other nine results retain their recorded pins.
The full ledger has 466 refusals in 480 trials and
[14 equivalent changes](mutation-survivors.tsv). Direct audit faults are
separate from that total.

There is no vendored base in access and no stale-base row for this group.
The parent radix implementation matches base snapshot 007 byte for byte.
See [BLOCKERS.md](BLOCKERS.md) for the real device checks and parent
manifest issue.
