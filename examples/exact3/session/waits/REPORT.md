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

K 3214567e and Rust 1.100.1 ran against Exact3 fa6a2bcc. The
[second audit](AUDIT-RESPONSE.md) found three gaps in the checks.
The new controls verify mutation inputs, the effect of successful K
answers and the exact match with an unmodified control.

The iOS wrapper in wait_conditions.rs remains partial. Four wasm32 ABI
checks verify the exact argument bytes and one-byte-short buffer for
each of open and wait. They cannot exercise a running simulator.
In condition.rs K retains a typed SesRequest, validates the matching
completion against its capacity, receives file bytes, reports invalid UTF-8,
stores the operand ranges in a typed SesWaitDraft, selects the insertion
line, produces a packed name table and resolves the derive kind. Rust
still supplies the Contract frontend. No coverage row changed rung.

* All 152 tests passed on native O3, ASan and UBSan, Pilot and wasm32.
  The version 2 report listed the expected file and all test names,
  with zero entry errors or fuel exhaustion. The library approved 1,565
  sites with 954 residual. The replay approved 3,871 sites with 971
  residual. The K-only build also passed without RUST_TREE.
* The 106 recorded cases and 18 presentation decisions agree. Eight
  additional filesystem refusals compare public errors and their order.
  Fourteen complete Plans matched byte for byte (79,515 bytes including
  length prefixes). The native differential compares one million cases
  per entry for operands, UTF-8, raw source, augmented source, typed
  values, Plan images, derive lookup, paths and observed. Bytecode adds
  six floating-point edge cases to its million inputs. A separate
  million private name-table checks use harness expectations. See the
  [audit response](AUDIT-RESPONSE.md).
* All nine early returns and all eleven Rust substitutions were caught.
  Replacing the compile entry reduced the completed K calls for reading,
  draft creation, augmentation, type resolution and publication. Replacing
  both path entries and observed left the same answer bytes but reduced
  the K path and binding counts from 40 and 27 to zero. A separate
  trial changes the returned path count or live slot bindings while
  preserving the K success code. Each public answer must change.
  Discarding the altered result and returning the Rust answer restores
  the reference bytes at the original call count.
* Nine paired samples of 20,000 presentation decisions gave medians
  of 7.193 ms for Rust and 8.062 ms through K. Per batch the measured
  allocation requests were 30,000 totaling 3,680,000 bytes for Rust
  and 24,948 totaling 3,826,688 bytes through K.
* On 3214567e the five samples rejected 198 of 200 changes without
  timeouts. Each used 40 faults, seed 41 and at most two jobs.
  The fast stage runs direct tests and the fallback runs the whole
  small replay. The audit replay has M01–M14, A01–A14 and two
  explicit repeats of equivalent edits. It rejected 27 changes and
  confirmed three equivalents. See the [explanations](mutation-survivors.tsv)
  and [input hashes](oracle/mutation-pins.json).

## Earlier joined session build

At 03cc742837 the lead's joined build passed for native64 and wasm32,
including 49 record round trips. I ran it in a scratch copy of session
with base snapshot 007 and Contract syntax. The first copy lacked these
siblings and stopped in dependency staging. The direct `k-only` command
then reported `transport has no joined vector renderer`. In scratch I
selected transport's existing replay function. The wasm32 test build
also required joining the archive pages provider as private helpers to
use the larger stack. The lead's wasm runner reported `status 0 value
undefined` after memory growth. The waits runner reacquires the result
view after each call. All 1,075 group cases and 41 separate shared cases
passed on native O3, sanitizers, Pilot and wasm32 in the scratch runs.
See NOTES.md. This supplementary replay does not
change any coverage row or the result of the lead's unmodified command.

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
simulator`. The unfiltered run returned Cargo status 101. The full check exited 0 on an exact stock
match. The evidence records `matches_stock=true` and `passed_gate=false`. Six negative
controls check that a changed failure set, incomplete run or missing
wait coverage still fails. The mutation, differential and integration
stages run in sequence.

The repository gate passed all four checks including 22 caps cases.
Before integration an earlier `git diff --check` reported
`new blank line at EOF` for
codec.lsrk and model.lsrk in the evaluator's vendored location files
and generated/typed.lsrk in the Plan copy. All three are byte-identical
to their source. I left them unchanged under
the vendor rule. The current audit changes pass `git diff --check`.

## Control and failed checks

The control passed 446, failed 11 and ignored 73. Both empty
documentation targets passed in this run. The two ignored web tests
are invoked separately. The failing output is excerpted in
oracle/stock.json. The two control and adapter workspaces use
separate targets to avoid the E0463 documentation build errors of an
earlier overlapping Cargo run.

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
