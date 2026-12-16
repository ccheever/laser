# Apple tool windows results

The full check passed stock parity on compiler 3214567e49 and
Exact3 fa6a2bcc0b. The library still fails its Swift source ratchet.
No live simulator was used. No rung 3 credit is claimed.

| Highest rung | Rust files | Lines | Verified scope |
| --- | ---: | ---: | --- |
| 3 | 0 | 0 | Blocked by the existing Swift ratchet |
| 2 | 5 | 2,473 | Two complete source files and three replayed Rust test files |
| 1 | 3 | 2,780 | Partial simulator tests with a verified K build and offline comparisons |
| Total | 8 | 5,253 | All assigned files |

## What changed

| Rust test | Result | K work |
| --- | --- | --- |
| motion_ios/probe.rs | Partial, rung 1 | Typed span table, 22 input documents, eight malformed encodings and the 78,839-byte Swift harness |
| motion_ios/probe_round3.rs | Replayed, rung 2 | All 16 animation documents and the exact 32,856-byte swift_checks return value |
| scroll_edge.rs | Partial, rung 1 | Runtime selection from simctl JSON, cleanup transitions, both Swift substitutions, symbols and paired spawn verdicts |
| motion_ios.rs | Partial, rung 1 | Hook order, pooled reset, object and linked symbol conditions, process status and output marker |

The round-three helper is a pure Swift source generator. The caller
owns runtime evaluation of those Swift assertions. Their execution is
still unverified. The route writer also now matches checked and wrapping
Rust addition at u32::MAX. Both optimized overflow comparisons passed
with debug assertions set independently.

## Verification

- The production graph has 660 Lean approvals and 472
  residual checks. The 212-source combined graph has 6,597
  approvals and 4,149 residuals. All seven vendored base files match
  snapshot 007. The check prints each verified file.
- Rust produced 681 observations. The 420 distinct calls
  and 6 private checks passed on optimized native, ASan/UBSan,
  Pilot and Wasm. All 11 additional fixture checks passed on those same arms.
- The two detent comparisons each ran one million inputs. Three more
  runs each compared one million generated animation, scroll or motion
  cases. Raw animation bits include both zeros, infinities, NaN and
  subnormals in all 19 float positions. Of the generated inventories,
  330,523 returned a supported phone and runtime.
- All 16 adapter entries were observed across 1,223 calls.
  The check rejected every bypass and every call that discarded K's
  answer. It also confirmed that changing each K result affects the
  oracle. All 8 recorded provider outcomes agreed.
- Production sweeps refused 352 of 354 changes, including
  39 of 40 on the changed route file. The eight unchanged production files
  retain their original results and compiler pin. Fixture sweeps refused
  117 of 128. The remaining changes are explained in mutation-survivors.tsv
  and the fixture mutation directories. No unexplained survivor remains.
- Both stock and linked runs passed all eight group units. Each library
  run passed 423, failed one, ignored 43 and filtered the lead-excluded
  PID 1 test. Each exact-macos run passed 128 in 14 suites with 77 ignored.
  Both sides passed four motion cases, two scroll cases and the separately
  selected scroll P9 gate. K checked six motion and four scroll product
  inputs on each side. Two extra compile-only cases built three Swift
  executables from K-prepared fixtures.
- The repository check passed all 22 budget tests and the reference scan.
  The earlier effect benchmark used a 4,096-byte destination on both
  sides and measured a median K/Rust time ratio of 2.40 across nine pairs.
  It is a baseline for the unchanged effect writer.

The first full rerun exhausted shared disk space during six stock tests.
Their diagnostics are in oracle/steer-baseline.json. After releasing
disposable artifacts and using one restored Cargo tree, all six passed.
The fresh command log and counts are in evidence.json.

## Remaining blockers

The unmodified library reports “Swift has 23066 lines, ceiling 23000”
in ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result.
The window group does not own the Swift ledger or its source budget.
The two motion files need a leased CoreSimulator device with UIKit and
QuartzCore. The scroll test needs an iOS 26+ lease to run the original
and broken hosts together. The lead authorizes no live simulator use.
See repro/motion.lsrk and repro/scroll.lsrk for the host boundary.
