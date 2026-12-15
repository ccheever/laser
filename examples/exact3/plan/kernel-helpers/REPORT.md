# plan-kernel-helpers

## Coverage

All seven source files have integrated rung 3 evidence. Five complete
files account for 1,717 lines. Two partial files account for 1,366.
The total is 3,083 lines. No files are exclusive to rung 1 or 2, none
are rung 4 and there are no separate Rust test files.

## Verification

The full check passed on Linux x86-64 using K 2f0700f0 and
rustc 1.100.1 (20ddd0171 2026-11-25). Lean approved 3,759 of 6,454 sites,
leaving 2,695 runtime checks. The 874 Rust comparisons and 8 private
checks passed on optimized native, ASan/UBSan, Pilot and Wasm, for
882 cases on each. All 160 targeted mutations were refused. The
automatic sample rejected all 42 seeded faults after adding two
regressions. Layout constants had no candidates. The two samples overlap.

The unchanged helper and apple-stamp suites passed 9 and 21 tests
respectively. The linked adapter matched all 874 Rust comparisons.
All 64 skipped K calls caused differences or assertion failures.
The seeded native comparison matched on 26,000,000 cases across
26 entry points. The pinned Rust Debug table matched the committed
escape transitions. The repository checks passed 22/22 budget tests,
issue format and 1,637 references with no errors or unchecked items.

## Scope of the two partial files

K now controls the ordering of decoration setter requests and errors,
map diagnostics and the paint cursor across scoped color requests.
The shared kernel-style port lacks the runtime that writes a typed
StyleProps patch and owns its scoped color handles. Rust still supplies
the setter and diagnostics, scoped bindings, extended color interning
and handle storage. The affected function spans cover at most 41/328
lines of decorations.rs and 365/1,038 of bridge.rs. Both reduced K
cases under repro/ passed. See BLOCKERS.md for ranges and retained
friction notes. Nondefault Motion color links remain unverified.

An early generated comparison found the wrong map diagnostic and a
later one found profiled whitespace handling. Both have regressions.
The raw-byte generator was corrected to insert its byte inside a JSON
string. The external wide table reached its 4,096-entry limit. Both
paths agreed on refusal and share that table. The other architecture
was not tested in this lane.

## Baseline

Nine paired trials of 10,000 mixed grant calls produced medians of
21.948 ms for Rust and 83.232 ms for K. The Rust allocator recorded
1,860,000 bytes for Rust and zero for K. These figures exclude stack
and native storage. The host was loaded.
