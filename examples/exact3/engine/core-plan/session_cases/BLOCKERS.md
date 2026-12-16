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

## Missing providers

The closed route-font inspection calls the styles and admission groups.
The four original inputs and Rust answers are in oracle/font.tsv.
The group lacks cp_guard_calls, cp_names_text_style and a closed-style
admission provider. The published session style loan is for a different
operation. PLAN.md reserves production logic for the defining groups.

The other case only measures the Rust layout of MountedRegion and
Prepared on 64-bit targets. It has no call to a K body. Both Rust runs
pass the size assertions. No synthetic K layout is assumed.

## Repository checks

The first npm run check reported "caps tests: spawnSync ... ETIMEDOUT",
followed by issues and ref-check timeouts and "Gate exceeded its
60-second budget." Each subcheck passed separately. A second npm run
reported "All checks passed in 55.37s." Its enclosing zsh command then
reported "read-only variable: status" while collecting the exit code.
The two whitespace diagnostics in unchanged vendor files are detailed
in research.md.
