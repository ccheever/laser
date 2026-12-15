# Clocks audit repair

Both assigned files are **partial at rung 2**, covering 1,073 Rust
source lines. No files are at rung 0, 1, 3 or 4. The group has no
assigned Rust test files. See [the audit response](AUDIT-RESPONSE.md)
for each finding, the failing inputs and the checks added.

| Source | Lines | Remaining Rust work |
| --- | ---: | --- |
| src/live_time.rs | 558 | Public context carrier traits, backing storage, Turn and Names callbacks. A combined context must fit a u32 byte loan. |
| src/state/timers.rs | 515 | Boot diagnostic formatting from ActionError, storage and evaluator and session calls. A stalled beat is refused where the Rust loop never returns. |

## Checks

The [main run](evidence.json) used Linux x86-64, rustc 1.100.1,
Exact3 fa6a2bcc and Laser 91ed8193. The library verified with Lean,
645 sites approved and 575 runtime checks retained. The standalone
schema test passed 1/1 and the loan tests passed 2/2.

- All 12 Rust harness tests passed. The 409 committed vectors matched
  the harvest. Native optimized, ASan/UBSan, Pilot and Wasm32 in Node
  passed all 70 replay tests. An optimized Rust driver also matched
  45 extreme formatting cases.
- Generated comparisons passed on 1,500,000 each of text, keys and
  arithmetic and 1,048,576 mixed slot updates. The text and key streams
  included 186,628 and 285,988 malformed inputs. The arithmetic
  comparison found no differences for floor, ceil, round or Euclidean
  remainder against libm 0.2.16 or the host library.
- All 27 targeted mutations and 16 adapter skips were refused.
  The probe recorded 12 live and 14 timer binding returns by distinct
  name. A pure Rust live implementation gave identical answers and
  failed the K call check as required.
- The [Unicode run](unicode.json) matched all 2,224,128 scalar case
  mappings. The [benchmark](baseline.txt) passed checksum and order
  checks through 65,536 slots. See [research](research.md) for timings
  and memory limits.

The [seed-41 rerun](mutations.json) passed 5/5 private tests and
refused all 120 sampled mutations, 40 per implementation file with
no timeout or survivor. I also built the same K library from a clean
archive of just the group and shared schema with RUST_TREE and
EXACT3_BASE unset. The joined K matched the integrated build byte
for byte. The repository gate `npm run check` passed, including
22/22 budget tests and the LLP reference check.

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
No test or ledger was changed. Rung 3 requires the upstream census to
pass. Independent confirmation is reserved for the coordinator.
