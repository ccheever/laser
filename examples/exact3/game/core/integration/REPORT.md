# Core integration report

The group covers five assigned files and 2,387 Rust lines. All five
have differential evidence at rung 2. No files claim rung 0, 1, 3 or
4 as their highest rung. Three rows are partial (2,164 lines). Two test
rows are replayed (223 lines). The root remains a partial port.

## Evidence

See [coverage](coverage.csv), [the receipt](evidence.json) and
[research](research.md). Run `./check.sh` using the environment in the
README. Each invocation leaves its log inputs and receipt in the scratch
directory printed at startup. The aggregate ledger's individual group
mode recognizes all five rows.

* Native64 and Wasm32 each passed Lean verification with 344 approved
  and 197 residual sites in the standalone build. The 313-source
  combined library verified with 9,511 approved and 7,699 residual.
* All 100 K tests passed across the three laser test modes. The
  Wasm runner passed 99 of those cases. The separate cross-module
  field test ran in laser test and verified on both targets. Four
  invalid field substitutions failed to compile as expected.
* Rust and K agreed on 818 prefix vectors, two million generated
  native decodes, the full 3,536-byte shader and four large-list
  payloads. The 37 automatic K mutations and ten manual mutations
  were detected, as were ten omitted calls and ten altered returns.
* The stock and adapter development runs each passed 886 Core tests
  including all 34 slice cases and 11 root documentation examples.
  Drift passed 16 tests. Each run had 19 ignored tests and one failure.
  The 41 release library tests include the omission check for development
  exports. The separate ignored large-list measurement passed for
  both builds at both sizes.
* The Tick round-trip baseline measured a median of 5.35 ms through
  K and 2.45 ms through Rust for 500,000 iterations. Both median peak
  resident sizes were 1,671,168 bytes. Keep the reference.

## Release suite control

Both complete release suite binaries passed 324 cases, failed the
same one and ignored 14. Their case lists matched. The failing test
was cow_paging_020::column_copy_stats_and_audit in the Pages group.
Both processes exited with status 101. At core/tests/cow_paging_020.rs:101:5
both printed

    assertion `left == right` failed
      left: 0
     right: 16

## Blockers

Rung 3 remains open. In both builds the unmodified Rust test
every_test_file_is_registered invokes a missing Bun executable.
The required minimum in package.json is 1.4.5. Installing it is outside
this assignment. The failure from registered.rs:12:10 is

    run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }
    test result: FAILED. 558 passed; 1 failed; 17 ignored; 0 measured; 0 filtered out

The [provider handoff](NOTES.md) describes the missing game calls.
The shared registration and history code cannot drive the generic
Rust games end to end. Tools is absent at the joined revision.
The root's public traits, derive macros and gated exports still depend
on Rust. See the lane BLOCKERS.md for minimal compiler probes.

## Next steps

Extend the shared game registration and history dispatch as outlined
in NOTES.md, then replace the remaining Rust simulation paths in the
games and slice fixtures. Rerun the suites when the workspace Bun is
available and Pages has resolved its release assertion. Retain the
Rust interface until K supports the remaining public contracts.

## Execution note

The offline Cargo build needed one permitted cargo fetch for missing
registry entries, starting with serde_json. During the first repository
check npm automatically queried its own version at registry.npmjs.org/npm.
This was outside the Cargo-only network allowance. No package was
installed. Subsequent npm checks use offline mode and disable the notifier.

The final offline repository check passed all 22 budget tests, issue
format and the 2,475 references across 337 LLP documents. The group
ledger accepted 166 rows, including all five here. The branch diff
has one whitespace warning for the last blank line in the vendored
Math types file. All three Math files match their sources byte for byte.
