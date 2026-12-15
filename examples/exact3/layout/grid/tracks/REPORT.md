# Grid tracks handoff

The assigned 680-line source is implemented in K. The rest of the grid
crate is outside this group's assignment. [NOTES.md](NOTES.md) describes
the join and proposal lifetimes. No shared type edits are needed.

| Evidence | Result |
|---|---|
| Lean release | Library 420 approved and 111 residual. Session 430 approved and 135 residual. |
| Differential | 7,480 vectors in 219 tests across optimized native, forced ASan/UBSan and Pilot. Three additional ABI checks. All 63 seeded changes rejected. |
| Wasm | 219 replay tests passed with fixed K arrays. The direct arena build fails with unknown type name LaserArena. |
| Timing and memory | Eleven pairs for 524,288 fractional expansions each. K median 15.18 ms, Rust 4.58 ms. Both median peak RSS values were 2,244 KiB. |

The local dependency in lengths.lsrk covers length resolution and
calculation evaluation. The authored percentage code and Wasm runtime
are vendored unchanged. Keep shipping Rust. See [research.md](research.md)
for the measurement limits and the additional ignored test failure.

## Coverage and integration

One source, 680 assigned lines, complete at native rung 3. Highest-rung
totals are 0 at rung 0, 0 at rung 1, 0 at rung 2, 1 at rung 3 and 0 at
rung 4. No Rust test files were assigned. The lead retains the root rows
for solver tests. The pinned Rust tree and shared Laser files are unchanged.

The consolidated check rebuilt both K libraries and replaced tracks.rs
in a scratch overlay. All 65 grid tests passed, including dense placement.
The block dependent passed 181 tests and ignored four by default. In an
additional run of two ignored cases the cancellation test passed. The
incremental-reuse test failed with `uncached seed 1` on both reference and
overlay. The two failure outputs have identical tree dumps, preserved in
[oracle/uncached-seed-1.txt](oracle/uncached-seed-1.txt). The other two
ignored cases were not run. Repository checks passed, including 22 caps
tests. No native implementation blocker remains. The lead can join
SOURCES as described in NOTES.md.
