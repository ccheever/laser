# Contract difftest lead

The frozen interface, design and 41-file split are in commit 4ed773e1c
on lane/semantics-difftest-lead. Four K modules now own SplitMix64,
canonical state lookup, refusal and coverage accounting, and the Core
delta mirror. The two tests from refusal_tests.rs remain in Rust and
supply replay inputs. The development dependent is exact-core-difftest.
The root coverage file follows rule R6. The aggregate snapshot includes
each open file. No dependency stand-in or compiler edit was needed.

| Highest rung | Rust files | Physical Rust lines |
|---|---:|---:|
| 0, open groups | 36 | 15,359 |
| 1 | 0 | 0 |
| 2, four complete sources and one replayed test file | 5 | 754 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Verification

The full command is `./check.sh`. The no-tree replay `./check.sh k`
and `./check.sh bench` both passed. The repository check passed all
22 budget regressions, issue formatting and LLP validation. See
evidence.json for the pins, commands, actual calls and suite results.

- Lean approved 414 of 839 sites in the combined library. The other
  425 are residual. Native and Wasm builds agree on the counts.
- 131 tests passed per arm on optimized native, ASan/UBSan, Pilot and
  Wasm. They replayed 2,004 RNG streams, 93 items, 41 paths, 104 refusal
  strings, 13 observation batches and 109 packets across 82 mirror traces.
- Five million native comparisons passed, one million at each parsing
  boundary. Four slice guard checks passed. All 46 selected faults and
  all 15 early adapter returns were refused.
- Additional kmutate samples refused 182 of 185 directly. A further
  mutation passed on Wasm but failed the three-arm maximum-count test.
  The other two have equivalent behavior. Explanations and raw rows are
  in mutation-survivors.tsv and oracle/mutations.tsv.
- The recorded gate passed for 17 programs and 24 cases without changing
  any source digest or recording. All 14 dependent tests passed.
- The bounded draw workload recorded nine alternating measured pairs of
  one million calls. Rust took 1.95 ms median, K 4.75 ms. Both reached
  1,536 KiB peak RSS. The comparison includes the per-draw ABI crossing.
  Keep shipping Rust.

## Integration blocker and next work

The adapter called all 18 K exports. Both stock and adapted default
runs passed 101 tests, failed one and ignored ten. They produced the
same error at suggest_tests.rs:211. Caltrain lacked the expected
"chooseScheme writes only none" suggestion. Full integration stays
below rung 3. The full command recorded both failures and exited 1.

An additional run of all ten opt-in tests passed five and failed five
on both implementations. Four lowering checks report 61 plan opcodes
against 54 in Lean. One timer test got two receipts and expected zero.
The state-path comparison on live Lean passed. See oracle/ignored.json.
The fixture helper copied the two declared local file packages into
scratch for tests, without installing anything.

The coordinator can assign generate, driver, scripts, properties and
semantics now. Compare, validation, verification and commands have
further prerequisites in GROUPS.tsv. Resolve the stock test discrepancy
before claiming an integrated port. No external review or push was made.
