# Contract CLI symbols

The experimental port stops at rung 2. Keep shipping Rust. All paths
below are relative to examples/exact3/contract/cli/symbols in Laser.

| Highest rung | Complete source | Partial source | Partial tests | Replayed tests |
| --- | ---: | ---: | ---: | ---: |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 1 | 4 | 2 | 0 |
| 3 | 0 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 | 0 |

The seven rows cover 4,335 physical Rust lines. The shared ledger counts
the final empty segment in each file, giving 4,342. Only elements.rs is
complete, at 78 physical lines. The six partial rows claim evidence for
the behaviors in coverage.csv. No whole-query or whole-test credit.

K selects authored elements, filters attributes, remaps references and
writes ordinary and editor JSON. It also chooses aliases, renders
signatures, searches action candidates, selects shadowing components,
checks hiding, selects a declaration for retry and filters file paths.
The adapter lends inputs, including the resolved graph. The Rust
reference and tests remain unchanged in the pinned tree.

## Evidence

* Native and Wasm release builds succeeded. Lean approved 827 of 1,387
  sites with 560 residual, including staged dependencies.
* The vectors command passed 509 checks on each of optimized native,
  ASan/UBSan with forced checks and Pilot. One is a private refusal
  check. All 508 fixed comparisons also passed in Wasm. They cover
  ten direct cases, 401 distinct captures from 1,053 calls and 97
  boundaries. All 16 field tests contributed reached inputs.
* Ten million generated native comparisons passed across ten exports.
  They compare typed inputs. The 20 omitted or replaced response controls
  failed as intended in the isolated harness. Of 240 seeded K changes,
  181 failed initially and 55 more failed with the added refusal checks.
  The four remaining changes have equivalence arguments in
  mutation-survivors.tsv.
* The live focused adapter passed 42 of 42 symbols and 14 of 16
  visible_fields tests. Both full Cargo runs passed 2,295 tests including
  all 19 exact-agent-mcp tests. Both failed 116 and ignored two. All
  2,413 named outcomes matched. Both returned 101. See evidence.json
  and oracle/{stock,focused,adapter,capture,unoptimized}.log.gz.
* The benchmark measured 15 rotated pairs of 100 projections on 32
  elements. Including packet construction, the median time change
  against optimized Rust was −31.79%, with fourth and twelfth ordered
  changes of −41.44% and −28.84%. Process peak RSS was 3,735,552 bytes
  for K with packing and 3,784,704 for Rust. This excludes the live
  adapter's attribute cloning, resolution and type checking. No full
  API parity claim. See bench.json, bench-first.json and research.md.

The run used the stages of ./check.sh separately, including ./check.sh
vectors and ./check.sh bench. The final failure check was verified
against the recorded Cargo logs. A default rerun regenerates the
integration evidence and returns failure while Cargo fails. The first
debug stock attempt overflowed the stack in stack_depth. Paired full
runs used test opt-level 1 for contract, contract-syntax,
contract-analyze and contract-lower, as in emit.

## Blockers

* Driver has no implementation in this checkout. The loader, overlays,
  type checking and diagnostic publication are still Rust operations.
* Syntax, expansion and checked-type producers lack the complete live
  document and matching inferred facts. Rust owns scope walks, binding,
  effects, member attachment, shape discovery, action ancestry and the
  declaration retry loop. See NOTES.md for producer requirements.
* The tests require CLI handling, compilation and a runtime. Extra
  editor comparisons on reached sources cannot verify these behaviors.
* On stock and adapter, visible_fields.rs line 626 got a successful
  plan for a placeholder case that expected rejection. Line 46 refused
  boot for an unrepresented style.background_image alternative.
  The other 114 failures are outside this assignment. BLOCKERS.md
  records the two test names and authoring friction.

## Repository validation

The first npm run check passed all seven budget categories, 22 of 22
caps tests and issue formatting. Its LLP step reported
`spawnSync python3 ETIMEDOUT` at the 60-second aggregate limit.
A standalone python3 ref-check passed with 337 documents, 2,373
references, zero errors and zero unchecked references. A second combined
run reached the same limit during caps tests. Neither combined run passed.
I stopped a third attempt after 100 seconds in the npm launcher with
no output. The original two runs and the separate reference check are
recorded in the lane's scratch directory as npm.log, npm2.log and ref.log.
