# CLI release group

All seven assigned paths reach differential testing. Four source
files still depend on Rust. The three Rust test files retain every
original case. See [coverage.csv](coverage.csv) for their K paths and
[evidence.json](evidence.json) for commands, pins and individual outcomes.

| Highest rung | Files | Original lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 7 | 1,773 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The 1,429 source lines are partial. The 344 test lines are replayed.
No source row is complete. This is the release group of exact-cli.

## Reproduction

Source the lane environment and run `./check.sh` here. Outside a lane
supply the compiler, Lean checker, pins, caches, Cargo target directory
and RUST_TREE as in PORTING.md. The comparison uses pinned Rust 1.100.1
with Cargo offline and locked. It links a new static library, keeps
the reference tree intact and installs runtime replacements only in
a private workspace. The K-only run is `./check.sh k`. The timing
run is `./check.sh bench`. The base files matched snapshot 007.

## Checks

* Lean approved 6,799 sites with 3,777 residuals on each of native and
  Wasm. All 3,115 tests passed on native O3, native ASan/UBSan and
  Pilot. The Wasm replay made 22,009 calls.
* Seven generated comparisons used a million inputs apiece for
  verification commands, offline updates, revision paths, build
  options, builder stderr, push and symbols. The verifier also
  checked 32,259 documents.
* Rust and K agreed on 48 iOS scenarios with 234 steps and 65 macOS
  scenarios with 116 steps. These use controlled provider responses.
  The Update writer matched 21 Rust results. The 104 update handler
  comparisons and four original local requests also passed.
* Changing K replies affected exactly 15 iOS, 20 macOS, six update
  success and 24 update selection cases. Returning the Rust answer
  after calling K suppressed every change. All four bypasses were
  detectable. Other inherited adapter controls cover selected paths.
* All 238 targeted K mutations were refused across eight groups.
  The harness verified the compiler, staged program and test hashes
  before reusing their results.
* The three new K files had 40 kmutate trials each. All 40 iOS,
  39 macOS and 38 update publication changes were refused. The
  [three survivors](mutation-survivors.tsv) have equivalent behavior
  on the documented inputs. Historical sweeps in inherited files
  describe earlier builds. Only the checks in evidence.json are
  claimed for this build.

The combined `./check.sh` finished with exit 0. `npm run check`
passed all four stages, including 22 budget tests and 2,475 references
with no errors or unchecked references. The separate Cargo exits
below are part of the stock comparison.

## Integration failures

Both runs passed all eight tests in scope, including the embedded
verify test. No Cargo package depends directly on exact-cli. The
CLI plan uses the real binary via EXACT_VERIFY_TEST_BINARY. The
comparison checks all 200 names and statuses. It retains Cargo exit
101 in each suite. Stock failures prevent rung 3.

| Suite in both runs | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-cli | 163 | 4 | 0 |
| exact-session-verify --test cli | 24 | 2 | 7 |

`every_cli_id_is_produced_by_its_fixture` disagrees on diagnostic text.

```text
The candidate failed the compatibility check: RequiresStagedRecovery { surface: "byte_store", recovery_max_reader: 1, candidate_written: 2 }
The candidate failed the persisted-state compatibility check: RequiresStagedRecovery { surface: "byte_store", recovery_max_reader: 1, candidate_written: 2 }
```

The same host admission failure occurs in three tests.

* macos_check_locates_refresh_and_active_motion_alongside_engine_refusals
* macos_reader_refuses_remote_frames_on_every_developer_host
* macos_source_refusals_are_findings

```text
build.host-unavailable
macOS builds require an Apple Silicon macOS host with Xcode
setup.macos-requires-xcode
left: Environment
right: Findings
```

`seeded_lost_clear_replays_each_edit_and_reports_the_missing_patch`
failed its verdict check.

```text
left: String("incomplete (hostless): 9 held, 0 false, 1 unknown")
right: "incomplete (hostless): 8 held, 0 false, 2 unknown"
```

`seeded_notes_save_reports_the_wire_body_and_replays_the_two_inputs`
failed in session/verify/tests/cli.rs.

```text
called `Option::unwrap()` on a `None` value
```

## Remaining work by source

| Rust source | K owns | Next dependency |
|---|---|---|
| build_why.rs | Unix revision choice and hashing, routing and build answer rendering | Session why, typed receipt lookup and platform file operations |
| ops/verify.rs | Positional validation and atomic replay groups for verify and wait | Session calls and typed Outcome and Next loans. Rust still converts JSON and appends the list. |
| ops/update.rs | Flags, anchor, provider choice, errors, age warnings and Update JSON and display | Typed VerifiedCatalog with nested releases and pins. Rust still executes the toolchain operations. |
| ops/release.rs | Setup, host and profile decisions, iOS and macOS workflows, signing requests, Android staging, web measurement, receipt choice, admission checks, symbolication and migration ordering | SDK and build services, Apple classification and stamping, macOS packaging and admission diagnostics, typed Delivery and module-schema decoders and Contract session and policy |

The inherited xcli_release_step selects update actions. The group still
uses synchronous continuation interfaces. Completing the shared
history protocol needs handles for the services above and integration
with the CLI owner. XcliProviderSuccess is used for steps 5 and 6.
XcliSessionReplays, XcliReceiptLookup and XcliFaultAndArchive still
need integration. Large transfers beyond a u32 slice, non-Unix paths
and live signing, notarization and remote updates remain unverified.

## Timing and memory

The initial 18 rotating triples measured the full conversion boundary.
For 11,648 argv inputs the median was 1.181 ms in Rust and 1.429 ms
through K. Peak RSS was 5,079,040 and 5,111,808 bytes. The paired
interval included zero. For 1,680 claims the medians were 0.674 and
2.883 ms, with 5,242,880 and 5,406,720 bytes peak RSS. The claim path
regressed. These samples predate the new Apple and update writers.
See [research.md](research.md) for the method and limitations.

## Earlier failures and fixes

The original joined build failed on the imported base validator.

```text
Lean certify gate failed on `position` (7 residual site(s)): base_toml_position failed certify no_alloc
[LSR0202] unused import `base_Decimal` from module `fields` (Go/Roc hygiene rule)
[LSR0202] unused import `base_Width` from module `fields` (Go/Roc hygiene rule)
```

Staging the certified definitions together and trimming the unused
imports fixed both. The root driver needs the same staging if it
encounters this error. The lane BLOCKERS.md contains the reproducer.

An intermediate adapter build picked up a source edit after binding
generation. Rebuilding both together resolved the errors.

```text
error[E0433]: cannot find XcliProviderSuccess in k
error[E0425]: cannot find function xcli_update_success in module k
```

An isolated smoke build reported `failed to load argument file: IO
error: flags: No such file or directory`. All helpers now use the
same scratch directory. The focused macOS test needed XcliSignBundle
in its import after LSR0203. A first control assumed all nonempty
macOS text came from K. It observed 20 changes where 23 were
expected. Cases 4, 20 and 36 have tag 8 and receive the Rust
admission mapper's text. The check now compares the exact selected
success rows and verifies that the other rows stay unchanged.
A redundant full run was stopped during a duplicate macOS mutation
sweep after its Cargo comparisons. The final run includes the new
controls. No original fixture or host prerequisite was changed.

The first focused macOS mutation run reported `the command does not
pass on the unchanged copy` and seeded nothing. After the import fix
it refused 37 of 40. The first iOS run refused 36 of 40. The initial
update writer run refused 38 of 40. The study describes the follow-up
tests and three equivalent changes.

The unmodified lead join of all landed groups also failed on the
position contract. A first retry in the same directory failed the
`dg_reader.lsrk` byte comparison. Retrying in fresh scratch with the
release diagnostic staging joined 194 inputs on both targets with
9,419 approvals and 5,014 residuals each. The lead driver still needs
that change. The group did not edit it.
