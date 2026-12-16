# Session clocks audit results

**Both files remain partial at rung 2.** They cover 1,073 original Rust
lines. Rungs 0, 1, 3 and 4 have zero lines. No standalone Rust test
files are assigned to this group.

| Rust source | Lines | K responsibilities | Remaining dependencies |
| --- | ---: | --- | --- |
| src/live_time.rs | 558 | Immutable snapshot, sorted rows, text, deadlines, public context equality, paging decisions, overflow classification and ordered effects | Rust Clone and Debug, page handle list, overflow policy, Turn and Names |
| src/state/timers.rs | 515 | Timer tables, pending changes, scheduling, keys, Image reads, evaluator selection, timer boot messages | Linked Step callbacks, evaluator, Scope read set, session invocation, hook projections and other nested Trap diagnostics |

The [audit response](AUDIT-RESPONSE.md) covers F1 through F4.
[NOTES.md](NOTES.md) lists the missing interfaces. The shared numeric
step table has no link to the native evaluator's mutable Frame.

## Checks

The [main run](evidence.json) used Linux x86-64, rustc 1.100.1,
Exact3 fa6a2bcc and Laser 3214567e. Lean approved 675 of 1,264 sites
in the entry and 688 of 1,286 in the five-module static build. A
separate cold build with both Rust source environment variables unset
produced all three libraries and passed the 16 shared tests.

- The schema passed 1/1, shared modules 16/16 and private loan and
  guard tests 5/5. Twelve Rust harness tests reproduced 428 vectors.
  Native optimized, ASan/UBSan, Pilot and Wasm32 in Node each passed
  94/94 replay tests. Lean approved 2,073 of 3,010 Wasm build sites.
- The four generated comparisons covered 5,548,576 inputs. The text,
  key and arithmetic streams each used 1,500,000 inputs. Text included
  186,628 malformed inputs and keys included 285,988. Arithmetic
  matched libm 0.2.16 and the host. The 1,048,576 mixed slot updates
  included 246,667 removals.
- The optimized driver matched all 45 cases under each of four
  overflow-checks and debug-assertions combinations. Both checked
  builds matched 17 panics. Both wrapping builds matched all strings.
- All 17 adapter entries rejected early returns, calls discarding K
  and returning the Rust answer, and changed K replies. Eleven
  provider faults were rejected. Probes observed 19 distinct live
  and 27 timer returns. A stock live control matched the answers and
  failed the missing-call check.
- All [41 targeted mutations](seeds.json) failed named tests. The
  separate [seed 41 sample](mutations.json) rejected 119 of 120,
  including three invalid range tokens and three reproduced stalls.
  The one equivalent change toggled a presence flag ignored during
  removal. See [mutation-survivors.tsv](mutation-survivors.tsv).
- The [Unicode run](unicode.json) matched all 2,224,128 case mappings.
  The [benchmark](baseline.txt) checked frame checksums and slot order
  through 65,536 entries. For 500,000 frames median elapsed time was
  1.23 ms in Rust and 3.14 ms via K. Peak combined RSS was 29,852 KiB.
  Repository checks passed, including 22 budget tests and LLP references.

K refuses a non-progressing beat where the original Rust loops.
Generated owner bindings limit individual timer key loans to i32::MAX.
Multi-gigabyte inputs, allocation exhaustion and no-std were untested.
See [research.md](research.md) for storage, limits and synthetic
signed-zero ties.

## Integrated comparison

`./check.sh` passed the stock comparison. Both exact-core-cost runs
passed 25 tests with six ignored. In both exact-core-plan runs 457
passed and only `app_and_declared_fixture_plans` failed. Both Cargo
exits were 101. The failure at engine/core-plan/tests/census.rs:344
was identical.

```
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
```

The two census files are byte-identical with SHA-256
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
They report 83 apps and 103 plans. The pinned ledger lists 81 and 101.
The extra apps are frame and web-fixture/routes/appearance.
The ledger and test are outside the assigned clock files. The
upstream failure keeps rung 3 open.
