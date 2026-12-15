# Session clock results

This group owns two source files, 1,073 Rust lines. K computes the
timer state transitions, key comparisons, deadline order, live snapshot,
English text, width reservations, tick schedule and ordered core effects.
The K implementation has 776 lines in timers.lsrk, format.lsrk and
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

Both rows are complete at the group boundary. Their evidence stops at
rung 2. K now decides when to request evaluation or invoke an action,
restores the prior context and controls placement, sizing, pruning and
completion of clock effects.
Plan, session, core and evaluator calls use external request targets.
The Rust adapter supplies the physical loans and performs these calls.
The 539 adapter lines and 736 lines of Rust oracle and probe code earn
no coverage. The complete application still requires the other groups.

The lead renderer checked both clocks rows and pinned lengths. The shared
ledger differs on 15 paths after the merge of aa1a78cb3. The lead owns
that ledger. The unmodified parent check `python3 -B oracle/ledger.py` reports

```
coverage.csv differs from the pin or group ledgers
```

## Evidence

Exact3 fa6a2bcc, rustc 1.100.1, Laser 2f0700f0. The native library
verified 418 of 707 sites with Lean. Runtime checks remain at 289 sites.
Ten Rust harness tests passed, including five that reproduced all 380
vectors. The schema check passed 1/1,
private storage tests passed 2/2 and the larger sample's probes passed
4/4 including those same two tests.

All 4,500,000 generated comparisons passed. Text and key inputs included
186,628 and 285,988 malformed UTF-8 cases respectively. Arithmetic used
libm 0.2.16 as the oracle. The platform gave zero differences for floor,
ceil, round and Euclidean remainder. Each stream has 1,500,000 inputs.

I stopped a preliminary integration build after the dependent passed
to fix over-allocation on repeated writes. The rerun with the live
slot bound matched the original Rust traces and detected all 16
independent adapter bypasses. The main replay passed 48/48 in optimized
native, ASan/UBSan, Pilot and Wasm builds. All 17 targeted mutations
were rejected. The separate Wasm schema import probe also passed 1/1.

The seeded sample refused 40/40 timer faults, 39/40 format faults and
39/40 live faults. The two equivalent changes are documented in
mutation-survivors.tsv. The dependent exact-core-cost passed 25 tests
with six ignored by the original suite. The final exact-core-plan run
passed 457 tests and failed only the census. All 195 library tests
passed, including all four original clock cases. The unmodified
manifest, both inline test modules and all 63 files under tests/
matched the pinned Rust tree. I also checked that no bypass switches
were present in the integration build. Lean approved 1,164 of 1,466
sites in the Wasm replay and retained 302 runtime checks.

The merged repository passed `npm run check`, including 22/22 caps
tests, issue formatting and the reference and metadata scan with
zero errors and zero unchecked references.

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
pairs of 500,000 calls gave median times of 2.02 ms in Rust and 3.80 ms
through the K ABI. The combined process peaked at 1,536 KiB RSS. See
baseline.txt for raw samples and research.md for limitations.
