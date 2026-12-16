# Clocks after shared provider adoption

Both assigned files remain **partial at rung 2**. The two rows cover
1,073 Rust source lines. No rows were raised. Rungs 0, 1, 3 and 4
contain zero assigned lines. The group has no Rust test file rows.

| Rust source | Lines | Moved into K | Still provided by Rust |
| --- | ---: | --- | --- |
| src/live_time.rs | 558 | Immutable snapshot, sorted rows, text, deadline and chunk comparison for long names | Public context traits, page handle list, Turn and Names calls |
| src/state/timers.rs | 515 | Timer table, staged changes, publish and discard, Image selection and read ordering, RunLink site 4 selection and boot message assembly | Typed evaluator steps, Scope read loan, action invocation, hook projections and ActionError Debug detail |

The exact missing interfaces and the integration step for long names
are in [NOTES.md](NOTES.md). See the [audit response](AUDIT-RESPONSE.md)
for each finding and the regressions added.

## Checks

The [main run](evidence.json) used Linux x86-64, rustc 1.100.1,
Exact3 fa6a2bcc and Laser 3214567e. Lean approved 670 of 1,250
entry sites and 683 of 1,272 across the five-module static build.
The two owner builds succeeded. The schema passed 1/1, the shared
modules passed 14/14 and the private loan and guard tests passed 5/5.

- The 12 Rust harness tests reproduced all 411 committed vectors.
  Native optimized, ASan/UBSan, Pilot and Wasm32 in Node passed all
  80 replay tests. An optimized Rust driver matched 45 extreme cases.
- Generated comparisons covered 1,500,000 inputs each for text,
  keys and arithmetic plus 1,048,576 mixed slot updates. Text included
  186,628 malformed inputs and keys included 285,988. The same text
  stream tests split byte loans, suffixes, re-evaluation effects and
  diagnostic bytes. Arithmetic matched both libm 0.2.16 and the host.
- The check rejected 16 early returns and 11 injected provider faults,
  covering skipped calls and altered results. A Rust-only live control
  matched the answers and failed the K call check. The probes observed
  17 distinct live returns and 27 distinct timer returns.
- The [seed 41 sweep](mutations.json) rejected 40/40 changes in each
  edited K file, with zero timeouts. The unchanged formatter retains
  its prior 40/40 result on 91ed8193. The main run separately rejected
  33 targeted changes.
- The [Unicode run](unicode.json) matched all 2,224,128 case mappings.
  The [benchmark](baseline.txt) checked frame checksums and slot order
  through 65,536 entries. The repository check passed, including 22
  budget tests and the LLP reference check.

K refuses a non-progressing beat where the original Rust loops.
Multi-gigabyte inputs, allocator exhaustion and no-std were not tested.
The owner bridge limits each timer string loan to i32::MAX. See
[research.md](research.md) for storage, limits and timing.

## Integration blocker

`./check.sh` exited 1. The isolated stock control and the overlay
both failed `app_and_declared_fixture_plans` at
`engine/core-plan/tests/census.rs:344` with the following output.

```
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
```

The overlay ran 457 passing tests and this one failure. The dependent
exact-core-cost passed 25, with six ignored. The stock and adapted
census outputs are byte-identical with SHA-256
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
They report 83 apps and 103 plans against 81 and 101 in the pinned
ledger. The extra apps are frame and web-fixture/routes/appearance.
The test, ledger and app fixtures are outside the assigned clock files.
The upstream test and ledger are unchanged. Rung 3 requires the upstream census to
pass. Independent confirmation is reserved for the coordinator.
