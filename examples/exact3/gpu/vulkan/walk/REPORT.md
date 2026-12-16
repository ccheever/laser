# Vulkan walk handoff

The six assigned test rows total 3,064 Rust lines. Two portable rows
are replayed at rung 2 (1,061 lines). Four support rows have partial
rung 2 evidence (2,003 lines). Rungs 0, 1 only, 3 and 4 have zero
rows. Partial lines describe file sizes. This group owns no production
code under PLAN.md. See coverage.csv and evidence.json.

* Stock and adapted portable presentation each passed 12 tests. The
  original blocking sample rejected all five corrupted K returns.
  All seven direct tests reached the present comparisons. The separate
  idle-only driver check passed its original case and probe.
* The present harness passed 12 tests per arm over 85 vectors. This
  overlaps the present group's evidence. Its 40 historical mutation
  refusals retain the earlier compiler pin.
* The walk exercised 197,378 prefixes, 1,413 compound calls and 20 model
  witness paths. The selected K operations matched 883,076 comparisons.
  A separate Rust simulated-signal test and the seven-step withheld
  worker comparison passed. All six model bypasses and the worker bypass
  were detected.
* The 437 distinct walk vectors and additional guards passed 41 tests
  on each of optimized native, forced-check sanitizers, Pilot and Wasm.
  All 14 Wasm boundary checks passed. The adapter sweep refused 34 of
  40 mutations. The six unused-field equivalents are documented. The
  nine targeted owner mutations all failed a named assertion.
* Lean approved 38 of 44 present sites, 170 of 234 joined native sites
  and 314 of 392 Wasm test sites. The residual counts are 6, 64 and 78.
  The programs overlap and the counts are separate.
* Two seven-pair classification benchmarks matched checksums. K was
  slower at the median in both. See research.md for timings and RSS.

## Blockers

The production library is gated off on Darwin. Listing surface-tests
gave zero tests. The physical driver probes, native releases, worker
teardown, settle failure and physical seed outcomes need supported WSI.
The planned gv_surface_step and gv_queue_recover are still absent. The
lead owns the combined integration and gpu-census selects Vulkan only
on Linux. No physical or dependent pass is counted. The next integration
step is to feed those owners the same prefixes on a supported host,
checking the observed handle, fence, reply and release traces per call.
