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
All 17 requested interfaces have release consumers. The Contract
session constructor sets up the migration walk, but the provider
still compiles and rewrites each file. The remaining requests are
listed [for the lead](NOTES.md#for-the-lead).

## Reproduction

Source the lane environment and run `./check.sh` here. Outside a lane
supply the compiler, Lean checker, pins, caches, Cargo target directory
and RUST_TREE as in PORTING.md. The comparison uses pinned Rust 1.100.1
with Cargo offline and locked. It links a new static library, keeps
the reference tree intact and installs runtime replacements only in
a private workspace. The K-only run is `./check.sh k`. The timing
run is `./check.sh bench`. The base files matched snapshot 007.

## Checks

* Lean approved 8,520 sites with 4,615 residuals on each of native and
  Wasm. All 3,370 tests passed on native O3, native ASan/UBSan and
  Pilot. The Wasm replay made 23,689 calls.
* Nine generated comparisons used a million inputs apiece for
  verification commands, offline updates, revision paths, build
  options, builder stderr, push, symbols, verified catalogs and build
  records. The verifier also checked 32,259 documents. There were
  34 typed build records, 62,500 additional generated records with
  varying nested collections and 152 build-why comparisons.
* Rust and K agreed on 48 iOS scenarios with 234 steps and 65 macOS
  scenarios with 116 steps. These use controlled provider responses.
  The Update writer matched 21 Rust results. The 104 update handler
  comparisons and four original local requests also passed.
* Changing K replies affected exactly 15 iOS, 20 macOS, six update
  success, ten catalog, 16 publication and 24 update selection cases.
  Returning the Rust answer after calling K suppressed every change.
* The controls discovered 46 distinct adapter bindings. All 46 skips
  and all 46 wrong returns caused a comparison failure or changed
  output. Separate tests detected Rust-answer substitution for all
  46 entries, including the six above. For each of the other 40,
  the same altered operand or result was visible through the public
  operation until the driver substituted its stock Rust answer.
  These tests select one entry per process using private probe
  binaries. See [research.md](research.md) for the boundaries.
* All 238 targeted K mutations were refused across eight groups.
  The harness verified the compiler, reachable declarations, scripts,
  imported files and test hashes before reusing their results.
* The transfer sweeps refused 300 of 305 kmutate variants using
  the fast stage. The other three sweeps refused 40 of 40 iOS,
  39 of 40 macOS and 38 of 40 update publication changes. The
  [8 survivors](mutation-survivors.tsv) have equivalent behavior
  on the documented inputs. Historical sweeps in inherited files
  describe earlier builds. Only the checks in evidence.json are
  claimed for this build.

The combined `./check.sh` finished with exit 0. `npm run check`
passed all four stages, including 22 budget tests and 2,549 references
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
| build_why.rs | Unix revision choice and hashing, routing, lookup state, nested field traversal, BuildRecord JSON, display and failure | Session why, build_record::why, OS paths and a streaming executable digest |
| ops/verify.rs | Collection and field selection, positional validation, rollback and command publication for verify and wait | Session calls and pages for a single large group or collection. Rust borrows Value fields and constructs Next in the destination. |
| ops/update.rs | Flags, anchor, provider choice, errors, age warnings and both Update and VerifiedCatalog publication | Toolchain calls and a paged result transfer for very large responses |
| ops/release.rs | Setup, host and profile decisions, iOS and macOS workflows, signing requests, Android staging, web measurement, receipt choice, admission checks, fault and archive phases, key and location columns, symbolication, macOS admission ranges, migration ordering and session setup | SDK and build services, Apple classification and stamping, macOS packaging, typed Delivery and module-schema decoders and the Contract migration provider |

The inherited xcli_release_step selects update actions. The group still
uses synchronous continuation interfaces. Completing the shared
history protocol needs handles for the services above and integration
with the CLI owner. The four shared records now have runtime
consumers. XcliProviderSuccess covers steps 5 through 12.
No status or rung was raised. The file-level limits and compiler
diagnostics are in [BLOCKERS.md](BLOCKERS.md). Large transfers beyond
a u32 slice, non-Unix paths and live signing, notarization and remote
updates remain unverified.

## Shared records follow-up

The integration merge supplied the admission group’s full context
consumer. The release overlay now uses it for macOS presentation
failures. Five compiled plans gave 261 refusals and 234 primary
ranges. The original Rust and K-backed handlers returned identical
findings and text. Migration uses the shared CliCompileSession schema
and moves the policy into the provider without cloning it. All 48
migration cases matched. The 25 available session mutations failed
in the fast stage. The lead’s diagnostic assembly now works directly.

An older file selection control stopped on a removed Rust local.

```text
oracle/migrations.py:30
end=s.index('                let p = policy',start)
ValueError: substring not found
```

The control now locates the session borrow. Skipping or replacing
selection still affected exactly six of the 48 results.

The provider publication comparison detected all 16 affected cases.
The focused adapter build initially reported Rust E0308 at update.rs:178.
The generated binding accepts XcliProviderSuccess by value. Removing
the extra borrow fixed the call. All 104 cases and 5,000 generated
catalogs then matched. Both boundary survivors in provider_commit
return false before publishing either field.

The full check after ops/release.rs recorded 3,275 tests,
23,070 Wasm calls and 43 adapter controls. Both targets reported
8,449 approvals and 4,611 residual sites.

The full check after ops/update.rs recorded 3,283 tests,
23,214 Wasm calls and 44 adapter controls. Both targets reported
8,466 approvals and 4,611 residual sites.

The verifier now reuses the buffer after each committed claim.
The Rust caller borrows the explanation and argument spans selected
by xcli_session_next. Ten malformed inputs added to the tests raised
the fast sweep from 31 to 37 refusals out of 40. All three remaining
boundary changes reject the same packets before any publication.

The full check after ops/verify.rs recorded 3,335 tests,
23,355 Wasm calls and 45 adapter controls. Both targets reported
8,489 approvals and 4,612 residual sites.

A completed XcliReceiptLookup now drives the traversal of a typed
build record in K. Rust provides the requested field on each call.
The sweep refused all 40 seeded changes. The provider still owns
the underlying web receipt and session call.

The full check after build_why.rs recorded 3,370 tests,
23,689 Wasm calls and 46 adapter controls. Both targets reported
8,520 approvals and 4,615 residual sites.

## Joint build

The release check excludes the dev runner. The first all-group
build found a collision in the shared export namespace.

```text
joined.lsrk: K line 20164: [LSR0102] duplicate function `xcli_ios`
joined.lsrk: K line 13814: [LSR0102] first declaration of function `xcli_ios`
```

The release adapter and replay drivers now use xcli_ios_build.
The dev runner retains xcli_ios. I ran the unmodified CLI join
driver in a private copy to keep the lead's output files intact.
It compiled 266 input files with no pending groups, 12,759 Lean
approvals and 6,441 residual sites on each target. The 13 shared
record checks and 55 shared module cases passed on all three arms.
All 266 source files matched the checkout byte for byte. The full
release check after the rename retained the build_why.rs counts.
All 16 targeted iOS faults and all 40 iOS sweep variants failed.
The stock and adapted suites again matched on all 200 statuses.

## Timing and memory

The initial 18 rotating triples measured the full conversion boundary.
For 11,648 argv inputs the median was 1.181 ms in Rust and 1.429 ms
through K. Peak RSS was 5,079,040 and 5,111,808 bytes. The paired
interval included zero. For 1,680 claims the medians were 0.674 and
2.883 ms, with 5,242,880 and 5,406,720 bytes peak RSS. The claim path
regressed. These samples predate the new Apple and update writers.
See [research.md](research.md) for the method and limitations.

A second run of the same timing harness on the typed session adapter
measured 0.645 ms for Rust and 0.875 ms for K per 1,680 claims. Peak
RSS was 5,226,496 and 5,242,880 bytes. K was still slower. The new
argv medians were 1.199 and 1.472 ms. See the [new samples](oracle/typed-verify-timing.json).
The two runs were on a shared machine at different times.

The [per-claim run](oracle/seam-verify-timing.json) measured 0.704 ms
in Rust and 0.952 ms through K per 1,680 claims. Peak RSS was
5,226,496 bytes for both. The argv medians were 1.087 and 1.413 ms,
with 5,095,424 and 5,128,192 bytes peak RSS. These comparisons
include conversion. Both K paths were slower in this run.

The [receipt run](oracle/seam-why-timing.json) measured 4,352 answers
in 8.447 ms for Rust and 46.408 ms through K. Peak RSS was 5,439,488
and 5,799,936 bytes respectively. This includes record conversion,
display and returning the result to Rust. The cost is substantial.

## Earlier failures and fixes

The original joined build failed on the imported base validator.

```text
Lean certify gate failed on `position` (7 residual site(s)): base_toml_position failed certify no_alloc
[LSR0202] unused import `base_Decimal` from module `fields` (Go/Roc hygiene rule)
[LSR0202] unused import `base_Width` from module `fields` (Go/Roc hygiene rule)
```

Staging the certified definitions together and trimming the unused
imports fixed both. The root driver now provides this staging. The lane BLOCKERS.md contains the reproducer.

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
expected. Cases 4, 20 and 36 have tag 8 and receive the admission
mapper's text. The mapper now uses the shared K query. The check now compares the exact selected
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
9,419 approvals and 5,014 residuals each. The lead has since integrated
that change.

## Update 7 rerun history

Each source change had a full check. Counts are cumulative. Each
Lean column gives the count on one target, identical on the other.

| Last source changed | K tests | Wasm calls | Lean approvals | Residual sites |
|---|---:|---:|---:|---:|
| Clean baseline | 3,115 | 22,009 | 6,799 | 3,777 |
| ops/release.rs | 3,124 | 22,013 | 6,816 | 3,781 |
| ops/update.rs | 3,132 | 22,037 | 6,954 | 3,787 |
| ops/verify.rs | 3,238 | 22,728 | 6,992 | 3,793 |
| build_why.rs | 3,274 | 23,064 | 7,072 | 3,797 |

The results below retain earlier failed attempts.

* Both mutable slice arguments needed separate edit labels.
  The first archive test reported LSR0105, expected MutSlice[u8]
  and found Slice[u8], and LSR0107 for places. A scratch fingerprint
  comparison also failed after one trailing newline was lost.
  Restoring the original byte sequence reproduced the earlier hashes.
* The archive sweep initially refused 39 of 40. The catalog sweep
  refused 34 of 40. The first session sweep repeated a phase without
  advancing. I stopped it and bounded the test transcript. The next
  session run refused 38 of 40. Additional input and exact-capacity
  tests caught all remaining changes. See research.md.
* One verifier comparison failed with `AssertionError: exact-session-verify`.
  In that run stock passed 23, failed 3 and ignored 7. The adapter
  passed 24, failed 2 and ignored 7. The extra stock failure was
  `a_handle_answers_at_once_and_wait_takes_the_receipt`.

```text
session/verify/tests/cli.rs:134:66
called `Option::unwrap()` on a `None` value
```

  The unmodified rerun matched on all 200 names. No fixture or check
  was changed to remove the discrepancy. Its cause remains unknown.
* A scratch signing control used the wrong relative parser location
  and failed with `FileNotFoundError(2, 'No such file or directory')`.
  Running from the original CLI layout resolved it.
* The earlier lead driver failed the imported position contract. In
  fresh scratch the release staging joined all 198 inputs on both
  targets with 9,692 approvals and 5,034 residuals each.

## Control development failures

The initial 37 skip and 37 replacement trials passed the full check
but only five exercised an original Rust return. I expanded the Rust
substitution test to cover the other 32. The first focused build
reported E0753 for inner documentation included inside a module.
Loading the stock verifier by module path preserved those comments.
An early attempt to intercept deliberately invalid replies stopped
at the revision probe.

```text
why.rs:29:57
called `Result::unwrap()` on an `Err` value: TryFromIntError(NegOverflow)
error: the crate `exact_session_host` requires panic strategy `abort` which is incompatible with this crate's strategy of `unwind`
```

The binding generator also produced `error: aborting due to 32 previous
errors` from invalid conditional expressions. A misplaced expression
in the symbol driver produced `error: unexpected closing delimiter`.
I fixed both generators. The final probe keeps the pinned panic
strategy and compares a second, valid change per entry. The invalid
return trials remain separate.

Additional focused failures and changes follow.

* Web publication reused a destination and failed at tests.rs:14:53
  with `called Option::unwrap() on a None value`. The control uses
  independent output directories.
* Assigning the initial Android phase to 1 made no change and produced
  `AssertionError: xcli_android_begin`. Flipping direct admission
  changes a public outcome.
* A setup fixture for push called push_read during initialization.
  The original input at stock_control_push_cases.rs:74:9 failed with
  `0 {"byte_store":{"min_reader_version":1,"written_version":1},"collections":{}}`.
  The valid change now operates only during a public call. An oversized
  replacement receipt failed `assertion left != right` with both sides
  zero. A larger raw profile exhausted the input-sized word store
  and failed `assertion failed: size > bytes.len()`. Both replacements
  now respect the supplied capacity.
* Starting a migration prefix in an empty store produced
  `migrate.rs:100:107: ContractViolation`. Both arms of the control now
  lend one byte of initial storage. Production and unmodified Rust
  tests retain their original allocation behavior.
