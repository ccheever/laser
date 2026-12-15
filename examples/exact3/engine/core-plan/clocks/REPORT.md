# Session clock results

This group owns two source files, 1,073 Rust lines. K computes the
timer state transitions, key comparisons, deadline order, live snapshot,
English text, width reservations, tick schedule and ordered core effects.
The K implementation has 646 lines in timers.lsrk, format.lsrk and
live_time.lsrk, excluding dependencies. Both original modules are replaced
in a scratch copy for integration. The adapter carries the session's
storage, call dispatch and publication across the boundary. The combined
session owner belongs to the lead. See NOTES.md for that boundary.

## Coverage

| Highest rung | Rust files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 2 | 1,073 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Both rows remain partial because the scratch Rust session provides
storage and orchestrates external calls and publication. The 510 adapter
lines and 429 lines of added Rust oracle tests earn no coverage.
The lead renderer checked both clocks rows and pinned lengths. The shared
ledger differs on 23 paths at this checkout. Only the lead can regenerate
it. The unmodified parent check `python3 -B oracle/ledger.py` reports

```
coverage.csv differs from the pin or group ledgers
```

## Evidence

Exact3 fa6a2bcc, rustc 1.100.1, Laser 2f0700f0. The native library
verified 364 of 614 sites with Lean. Runtime checks remain at 250 sites.
Five Rust tests reproduced all 380 vectors. The schema check passed 1/1,
private storage tests passed 2/2, and replay passed 40/40 across optimized
native, ASan/UBSan and Pilot. The Wasm replay passed 40/40 under Node.
All twelve targeted mutations were rejected. The broader sample rejected
115 of 120 faults with seed 41. The five survivors match the equivalence
arguments in mutation-survivors.tsv. See mutations.json for counts by
file. The Wasm replay build approved 934 of 1,194 sites with Lean.
The repository gate `npm run check` passed, including 22/22 caps tests,
issue formatting and the reference and metadata scan.

The adapter passed all 195 library tests, including the four original
clock tests. Across exact-core-plan, 457 passed, one failed and none
were ignored. The direct dependent exact-core-cost passed 25 with six
ignored by the original suite. The two inline modules and all 63 files
under exact-core-plan/tests matched the reference byte for byte. The
dependent's notes test executable contained the K timer step, gate and
live staging symbols. Both Cargo runs used --offline --locked.

The compiler changed during an earlier run. I stopped that run and
rebuilt the comparison, both targets, the mutation sample, benchmark
and integrations on the pin above. The commands and aggregate
counts for the default check are in evidence.json.

## Integration blocker

The untouched reference and the final overlay each fail
`app_and_declared_fixture_plans` at engine/core-plan/tests/census.rs:344.

```
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
failed integration tests: stock exact-core-plan, overlay exact-core-plan
```

Both failing Cargo commands exit 101. The default `./check.sh` exits 1
after writing the evidence. The two candidate files match byte for byte. Their SHA-256 is
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The stored ledger has 81 apps and 101 plans. Both runs find 83 and 103.
The extra apps are frame and web-fixture/routes/appearance.
The frame entry adds command.copyText. The apple-appearance entry also
reports three scroll styles. The reference ledger is outside the clocks
assignment and remains unchanged. Rung 3 requires the unmodified suite
to pass after the fixture set and ledger agree.

## Timing

The virtual frame microbenchmark matched all checksums. Nine alternating
pairs of 500,000 calls gave median times of 5.47 ms in Rust and 8.90 ms
through the K ABI. The combined process peaked at 1,536 KiB RSS. See
baseline.txt for raw samples and research.md for limitations.
