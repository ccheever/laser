# Walk handoff

Both assigned paths reached rung 3. No path remains at rungs 0, 1 or 2.
The coordinator owns rung 4. The assignment covers 751 physical source
lines and 644 test lines. The shared inventory counts the trailing empty
field too. See [coverage.csv](coverage.csv) and [NOTES.md](NOTES.md).

K owns the complete walker, candidate scan, range decisions, retry,
delivery order, metrics and width search. The original tests stay in
Rust. The adapter holds borrowed inputs, calls the actual preparation,
paint and selection providers and invokes the Rust closure. It has no
fallback copy of the original walk body. The group check stages all
three producers' available K implementations. It leaves the producers'
remaining Rust work to their own groups.

## Evidence

- [check.sh](check.sh) on Laser 3214567e and Rust 1.100.1 passed
  1,225 focused vectors in 26 tests per arm, plus the arena test, on
  optimized native, forced checks with sanitizers, Pilot and Wasm.
  The 616 platform and libm round comparisons had zero differences.
- Lean approved 331 sites with 128 residual checks for both targets.
  The arena build had 362 approved and 139 residual. The full 1,544-symbol
  join verified with 1,784 approved and 1,103 residual on each target.
- All 31 targeted changes and all 10 missing-entry controls were refused.
  The four kmutate sweeps refused 158 of 160 faults with no timeouts.
  Both survivors are [equivalent comparisons](mutation-survivors.tsv).
- The unmodified stock and integrated suites each passed 81 exact-text
  tests and 3 exact-text-balance tests. Seven engine tests were ignored
  by default. Three of those passed separately in release. All five
  assigned cases also matched in a native capture of 33,025 ranges.
  [evidence.json](evidence.json) records the commands and counts.
- The repository check passed all 22 caps tests and the issue and LLP
  checks. The [benchmark](bench.json) took a median 3.32 ms for K and
  1.31 ms for Rust per batch. Both peaked at 16 additional requested heap
  bytes. Keep shipping Rust. See [research.md](research.md) for limits,
  initial failures and fixes.

## Open items for integration

There is no remaining walk implementation blocker. The full-crate
inventory stops at the bidi group's different line-count convention.
The lead's compact ABI join omits the shared visitor. Immediate
delivery is integrated and the optional retained visitor runs in the
arena join. The four ignored full Unicode conformance cases need the
pinned Unicode 18.0.0 files, which were unavailable. No other group
or shared source changed here.
