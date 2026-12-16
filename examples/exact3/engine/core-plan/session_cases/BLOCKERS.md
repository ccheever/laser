# Session cases

The pin fails tests/census.rs in app_and_declared_fixture_plans on stock
Rust. The output is "census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger".
The ledger and tests belong to other groups. No local corrections.

## Friction

An owner build prints "built timer owner CpTimerStore in timer_abi" without
a Lean count. The portable verification prints the counts. Collect the
latter and require successful --lean builds for every owner. No change
to the K source was needed.

Two Cargo trees using the same target replaced rlibs between Cargo and
rustc. The attempts reported "crate `exact_svg_parse` required to be
available in rlib format" and E0460. A stale overlay build script also
reported NotPresent at build.rs:119. Cleaning those scratch packages
during a test run removed three not-yet-executed test binaries (os error 2).
Discard those runs. Separate the overlay target and serialize the harness.

The first benchmark build got E0308 at bench.rs:33 using delta directly.
The generated ABI accepts a u64. Use delta.to_bits(). An exploratory
clock command used the wrong workspace and reported "clock.lsrk: No such
file or directory (os error 2)". The clock rerun uses one work directory.

The first forged router test verified and passed on native. With
`var data: FixedArray[u32,4096]=fixed_new()` and
`var heap: FixedArray[u32,16384]=fixed_new()` in the same test, the
Wasm build reported "stack frame size (82496) exceeds limit (65536) in
'laser_test_cp_session_cases_forged' [-Werror,-Wframe-larger-than]".
The fixture only needs 8,192 heap words. With that smaller bound the
same assertions and both mutations pass. A frame-size estimate during
verification would have saved a build. No compiler change is required.

## Remaining test limitation

The route-font providers landed at the latest integration. All four
variants now run through K. See AUDIT-RESPONSE.md for the Rust inputs.

The remaining test measures the Rust layout of MountedRegion and
Prepared on 64-bit targets. The Rust types in state.rs at lines 64 and
1000 contain the live instances, trees, boxed programs and candidate
payloads. The K counterparts in types.lsrk at lines 349 and 570 carry
provider handles. Their storage cannot establish the two size_of results
for the Rust types. The unmodified Rust tests check 344 and 328 bytes
in debug builds, or 328 and 312 in release. This lane runs the debug
assertions in both package comparisons. The test has no K call.

## Repository checks

The first npm run check reported "caps tests: spawnSync ... ETIMEDOUT",
followed by issues and ref-check timeouts and "Gate exceeded its
60-second budget." Each subcheck passed separately. A second npm run
reported "All checks passed in 55.37s." Its enclosing zsh command then
reported "read-only variable: status" while collecting the exit code.
The two whitespace diagnostics in unchanged vendor files are detailed
in research.md.

## Audit friction

The K constructor rejected reordered fields with
`[LSR0109] expected constructor field 'valid'`. The router probe now
initializes its fields in declaration order. Named arguments in any
order would simplify this projection. The generated helper also hit
`K line 249: mixed indentation`. It now uses tabs throughout the joined
body. Accepting indentation per source fragment would avoid that rewrite.

The first generated-value trial looked up a boolean destination in an
event plan without one. The extension adds a boolean slot before
compilation. The original fixture remains intact. The initial escaped
delimiter caused `ValueError: not enough values to unpack`. The writer
now emits tabs. The first regions pilot from the wrong directory gave
`regions.lsrk: No such file or directory`. The driver resolves the
provider in the parent directory and builds in its temporary directory.

## Dependent heap failure

At 2c4869ad50 the clean comparison rejected a new failure in
`the_first_revision_holds_what_its_rows_use`. Stock passed 35 and ignored
17. The session overlay passed 34, failed 1 and ignored 17.

```
HELD first revision: one row 155024 bytes, 10,000 rows 81683108, 8153 a row
engine/core-cost/tests/phases.rs:158:5
155024 bytes at one row
```

Two test threads could hide 92 bytes and make the test pass. See
heap-regression.json for all twelve follow-up measurements. With one
thread the same binaries always measured 149,552 and 155,024 bytes.
The lead's published K regions table brought the mounted run to 154,936
bytes at 52143123f2. Keep both runs serial and preserve the 155,000
limit. The fixture and its accounting are unchanged.

## Parent ledger

At aa4e82d684, running `python3 -B oracle/ledger.py --all` from
core-plan stops at line 50 with
`AssertionError: (PosixPath('clocks/coverage.csv'), PosixPath('clocks/session/live_store.lsrk'))`.
The named source is under session/. The parent resolved sibling paths
in the merge through 31a620780c. All 115 rows now validate.


## Audit rerun

The external reviewer reported `No space left on device` during
Cargo builds and the first portable run. The second portable attempt
passed. No K answer discrepancy was reported. The initial probe after
our integration merge hit `IndexError: list index out of range` at
the old preflight marker. The session adapter now calls invoke and
uses a numeric write verdict. The observer follows those calls directly.
The first isolated regions pilot used the old working directory and
reported `regions.lsrk: No such file or directory`. Passing the current
build directory to the pilot fixed it.
