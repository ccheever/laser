# Session waits report

## Coverage

This lane covers five files and 809 Rust lines. observed.rs is complete
at rung 2. condition.rs still needs the K Contract frontend. README.md and
research.md describe ownership, projections, dependencies and commands.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 238 | wait_conditions.rs has an unrun simulator case |
| 1 | 0 | 0 | |
| 2 | 4 | 571 | one complete source (167), one partial source (182), two replayed test files (222) |
| 3 | 0 | 0 | integrated gate failed |
| 4 | 0 | 0 | coordinator only |

## Checks

The full `./check.sh` run used K 91ed8193 and Rust 1.100.1 at
Exact3 fa6a2bcc. It returned 1 and wrote evidence.json, including
the eleven failure excerpts. No test target changed its set of
failures relative to the stock control.

* 143 of 143 tests on each of native O3, ASan and UBSan, Pilot and wasm32.
  The library approved 1,543 sites with 933 residual. The replay approved
  3,762 sites with 935 residual. The K-only build also passed without
  RUST_TREE.
* 106 recorded cases plus 18 presentation decisions agree. Fourteen
  complete Plans matched byte for byte (79,515 bytes including length
  prefixes). The native differential compares one million cases per
  entry for operands, UTF-8, typed values, bytecode, Plan images,
  derive lookup, paths and observed. One million additional private
  name-table checks use harness expectations. They do not count as a
  Rust comparison. See the [audit response](AUDIT-RESPONSE.md).
* All eight early returns and all nine Rust substitutions were caught.
  The latter kept stdout byte-identical and reduced the matching K
  counters. The two observation APIs were tested together and separately.
* Nine paired samples of 20,000 presentation decisions gave medians
  of 10.872 ms for Rust and 16.585 ms through K. Per batch the measured
  allocation requests were 30,000 totaling 3,680,000 bytes for Rust
  and 24,948 totaling 3,826,688 bytes through K.
* The unchanged join passed. All 14 reviewer mutations failed, including
  M12 and M13, which the original checks accepted. The larger kmutate
  sample rejected 291 of 293 changes with zero timeouts. The two
  equivalent changes affect an ordering check after equality has returned
  and the unused region flag in an indexed access. See
  [mutation-survivors.tsv](mutation-survivors.tsv).

## Integrated result

The adapter run passed 446 tests, failed 11 and ignored 73. The 32
test targets have identical counts and individual failing names to
the unmodified control. Both zero-test documentation targets finished
successfully through the adapter. The test sources assigned to this
group compare byte for byte with the pin. The harness redirects five
temporary path literals to the lane's scratch area. It changes no
assertions or expectations. The adapter uses private session modules,
the observation bridge, the projected K Plan codec and K core-route.
The test workspace keeps the original Rust route fields private.

All four condition and six observed tests passed. Three engine CLI
cases and both separately selected hourly browser cases passed. The
dependent exact-session-host-engine passed all 14 cases. The sixth
CLI case was ignored with the message `requires a dedicated iOS
simulator`. The unfiltered run returned Cargo status 101. The evidence
writer returns failure for this result even though the same failures
occur in the control. The full check runs the generator and
integration serially, alongside the mutation samples.

The repository gate passed all four checks including 22 caps cases.
Before integration an earlier `git diff --check` reported
`new blank line at EOF` for
codec.lsrk and model.lsrk in the evaluator's vendored location files
and generated/typed.lsrk in the Plan copy. All three are byte-identical
to their source. I left them unchanged under
the vendor rule. The current audit changes pass `git diff --check`.

## Control and failed checks

The reference run had 446 passing tests, 11 failures and 73 ignored
across session and its engine host. The failing output is excerpted in
oracle/stock.json. In that run the separate zero-test documentation
targets also failed with E0463 for exact_core_engine and exact_session
when an overlapping cargo build for the oracle replaced artifacts.
The isolated offline Cargo retry built both targets successfully.
Neither contains doctests. The normal check serializes Cargo invocations. The two ignored web
tests are invoked separately, so they still appear in the ignored
count of the main run.

| Target | Failures | Output excerpt |
|---|---:|---|
| session unit tests | 3 | `the first badge must be selectable`, `Absent { reason: Ambiguous }`, `4 tests, 0 failed` vs `3 tests, 0 failed` |
| fixtures | 1 | `verify.incomplete` produced a termination finding for carried state `items` in timer `poll` |
| hosts_cli and notes_cli | 2 | `Err(("lookup what is not mounted", ...))` vs `Ok(())` |
| origin_module | 1 | `not within the bound; last seen: no node has test id module-failed` |
| record_cli | 4 | `the record, whole` differed before the three seeded why assertions |

Earlier problems remain relevant for reproduction. The initial Rust
fixture extractor stopped at an embedded string with
`syntax-unterminated-string`. Matching whole compile invocations
fixed it. A first mutation baseline failed to compile because a shift
needed parentheses. The tool reported `the command does not pass on
the unchanged copy (exit 2 after 0 s); nothing was seeded`. The first
integration attempt reported `path must be shorter than SUN_LEN`.
Moving TMPDIR to the short private parent of CARGO_TARGET_DIR fixed
socket creation. A later run passed 441 with 16 failures and 73 ignored.
Five web unit failures reported `ResolveMessage: Cannot find module`
for playwright-core. Linking the already cached pinned version in the
disposable checkout let the web tests start. No packages were installed.

The initial link of the separate codec failed with
`rust-lld: error: duplicate symbol: laser_plan_unsettled_body` and
the next with `duplicate symbol: laser_base_compare`. Prefixing
the five overlapping helper names in scratch resolved both. Running
the extended generator against cached flags from an earlier build
reported `E0460: found possibly newer version of crate exact_plan`.
The full run takes fresh Cargo artifact paths for each projection.
I interrupted a preliminary CLI build after adding the dense scope
tables and restarted the full check with those changes.

## Remaining work

See BLOCKERS.md and repro/. The Contract frontend holds back four
direct call or AST lines in condition.rs. The dedicated iOS simulator
holds back five wrapper lines in wait_conditions.rs. The unfiltered
Rust suite must pass before any integrated rung can be awarded. The
lead can use the current shared declarations without changes.
