# Vulkan lead handoff

The lead's core group has reached **rung 2**. The crate remains incomplete.
K owns the wire conversions, feature and extension selection, capability
grants, per-pass slot storage and per-chain receipt queue. [PLAN.md](PLAN.md)
defines how the other groups use them. There is no shipping Rust change.

## Coverage at Exact3 fa6a2bcc

| Highest rung in this checkout | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 115 | 47,205 | Reserved to the 14 open groups |
| 1 only | 0 | 0 | All lead rows passed differential checks |
| 2 | 5 | 816 | Four complete sources (732) and one replayed test (84) |
| 3 or 4 | 0 | 0 | Native dependent execution and independent review outstanding |
| All | 120 | 48,021 | Each path assigned once |

[GROUPS.tsv](GROUPS.tsv) is the complete ownership ledger. The single-writer
rule and WORKAROUNDS R6 give [coverage.csv](coverage.csv) only the five lead
rows. A done group marks completion of that allocation. The other groups'
coverage belongs in their own subdirectories. Their remaining work totals
49 sources (16,592 lines), 61 tests (29,818), four examples (784) and the
build script (11). Those counts describe this checkout only.

## Checks on Darwin arm64

* The pinned compiler 2f0700f0 approved 193 of 270 Lean sites, with 118
  checks elided and 77 retained. The separate K slot owner built with Lean.
* [Evidence](evidence.json) records 185 tests passing on all three K builds.
  The 7,301 Rust vectors cover 6,362 conversions, 228 timing operations,
  218 slot operations and 493 profiles.
* The 59 original host tests passed on both workspaces. Four timing tests
  actually called K. The overlapping 20-test supplement passed on both
  workspaces, reached all 13 instrumented entries and matched the reference
  byte stream. These suites must not be added together.
* All 15 explicit mutations caused failed assertions. Of 160 kmutate
  changes, 159 were refused, one [equivalent](mutation-survivors.tsv)
  survived and none timed out.
* The production Android interface and two dependent interfaces passed
  cargo check with stock and adapter sources. These are metadata checks.
* Seven paired samples per [run](research.md) produced matching checksums.
  At the updated pin, median time for 6,291,456 conversions was 34.96 ms
  in K and 19.07 ms in Rust. Peak RSS was at most 2,310,144 and 2,293,760
  bytes respectively. Timing was variable on the shared machine.

## Outstanding work and failed checks

* **Group integration.** The coordinator can staff workers, access,
  admission, adapter, objects, commands, windows, clock, present, queue and
  processor from the frozen schema. Walk and corpus need the live queue.
  Readings needs corpus and processor. None of those groups has landed
  here. The lead cannot integrate absent providers or write for those groups.
* **Native qualification.** The shipping library is gated off on macOS.
  The Linux gpu-census test path needs a Vulkan driver and validator. No
  real Vulkan-dependent test executed on this machine. No wasm32 backend
  exists in the Rust reference.
* **Android test builds.** Stock and overlay fail with the same output
  below. The complete Android game test suite and the Vulkan surface-tests
  feature have no passing cross-target claim.

      error[E0599]: no variant, associated function, or constant named `Window` found for enum `present::Attachment` in the current scope
         --> vulkan/src/../tests/support/host_window.rs:59:25
      error[E0433]: cannot find module or crate `exact_game_render_core` in this scope
         --> android/tests/mobile_audio.rs:64:19
         --> android/tests/support/mobile_soak.rs:83:19

* **Compiler and linker.** The standalone owner build joins the frozen
  schema. The main ABI and replay use a sibling import. macOS SDK 27.2
  produced an unknown arm64e.x1 target, so the check uses installed SDK
  26.5. Reproducers are in the lane blocker file.
* **Repository gate.** The first combined check reported the timeout below.
  A retry of npm run check passed in 55.64 seconds. The separate runs passed all seven budget categories, 22/22
  cap tests, issue format and reference validation (271 LLP documents,
  1,637 references, zero errors and zero unchecked).

      LLP references and metadata: spawnSync python3 ETIMEDOUT
      Gate exceeded its 60-second budget.
