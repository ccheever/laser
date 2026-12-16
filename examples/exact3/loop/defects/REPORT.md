# exact-loop defects group

All nine assigned paths have K differential evidence. The source remains
partial. No file reached integrated or independently reviewed status.

| Highest rung | Rust files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 9 | 3,770 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

One partial source file accounts for 821 lines. Eight replayed Rust test
files account for 2,949. The 850 implementation lines of K cover the
TOML table, validation, ordered findings, candidate selection, wrapper
allowance, execution and interruption decisions, witnesses, output
hashing, revision checks and record publication. The Rust census remains
the oracle. The Rust adapter, host services and test harness are excluded
from implementation counts.

## Verification

Run `bash check.sh` in `laser/examples/exact3/loop/defects`. The local
evidence.json contains the pins, inputs, commands and results.

- Lean verified the native and wasm32 release builds. Each had
  2,130 approved sites and 1,389 residual sites.
- All 396 tests passed on native O3, native ASan/UBSan and Pilot.
  The committed fixtures contain 180 row cases, 185 distinct captured
  calls and 12 extra option or record cases. The native generator
  matched 1,000,000 inputs each for row validation, witness extraction
  and TOML decoding. Wasm matched 390 cases.
- All 90 sampled K mutations across nine implementation files were
  refused. The data-only debug escape table matched rustc regeneration.
  All 22 adapter bypasses broke their designated tests.
- Stock and adapter each passed four library and 49 census cases.
  The remaining case, `defects_census`, failed in both with identical
  findings. The additional capture probes and adapter contract passed.
- The standalone joined graph test passed on all three arms. The
  separate Wasm record probe covered 89 records, 503 fields and seven
  groups. The lead's complete check was blocked before these probes.
- The paired benchmark ran nine samples of 168,000 row checks. Medians
  were 9.76 ms Rust and 100.59 ms K with 20,736 KiB peak RSS for the
  shared process. Raw samples are in oracle/bench.csv.

The repository check passed all four stages, including 22 budget
regression tests and 2,475 reference checks with no errors.

## Remaining work and blockers

The published K catalog can look up a declared unit. Full ownership
still requires the artifact guard, private target, process, timing and
measurement integrations. The Rust projection supplies scoped callbacks,
OS handles, backing buffers and generic serde traits. The current K ABI
cannot express those generic visitors or invoke a Rust closure directly.
The step interface moves the decisions into K while the host services
remain external. One text loan is limited to u32 length.

The pinned workspace has zero dependents of exact-loop. PLAN.md
requires a real dependent for rung 3. The binary fixtures alone cannot
satisfy that requirement. The export has no historical parent. Its
workspace census has 17 ignored tests without a scheduled unit, two
stale ledger entries and one missing path. See oracle/stock-failure.log
in the group for the exact output.

At 9103dc16d5 the lead check stops at oracle/check.py:114 with
`AssertionError: ('inventory', 'rows in both ledgers')`. Removing
placeholder rows is lead-owned. After the ledger and service updates,
rerun the combined overlay and the unmodified tests. Compiler reproducers
and further details are in the lane's BLOCKERS.md.
