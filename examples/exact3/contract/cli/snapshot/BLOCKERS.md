# Snapshot blockers

## Missing K providers on 3214567e

Each row names one unavailable operation required on the path to a
complete replacement. The first number counts original lines retained
after the production substitutions in oracle/adapter/integrate.py,
excluding the test-only bypass injection. It is the original physical
line count less deletions in git diff --no-index --numstat against the
staged source. It includes comments and imports. The second number
is the size of the partial row held back from completion. Other Rust
work remaining within those rows is itemized in NOTES.md.

| Source | Retained / assigned | First unavailable operation and current owner |
|---|---:|---|
| [entry.rs](repro/entry.lsrk) | 1,172 / 1,191 | compile_entries needs Manifest::widgets before source loading. Rust validates and enumerates those rows. |
| [activities.rs](repro/activities.lsrk) | 272 / 428 | compile_file needs the validated Activity from Manifest::live_activities. Rust resolves its component, preview and state before compiling the wrapper. |
| [values.rs](repro/values.lsrk) | 309 / 361 | gradient needs BackgroundImage::check. Rust parses layer kinds, colors and stops before K checks their positions. |
| [snapshot.rs](repro/snapshot.lsrk) | 259 / 329 | check needs a File parsed from the input with helper bodies for expression. Rust supplies contract_syntax::parse and the tree walk. |
| [refresh.rs](repro/refresh.lsrk) | 225 / 265 | bake_app_with_warnings ends in crate::bake_with_warnings. Rust executes that independent app bake after releasing refresh data. |
| [paragraphs.rs](repro/paragraphs.lsrk) | 127 / 148 | check needs expand_checked_for_verification, including the surviving view after expansion errors. Rust performs expansion. |
| [inline.rs](repro/inline.lsrk) | 22 / 69 | check needs BakedSession::boot for each proposal. Rust boots the VM, supplies NoData and lends the mounted tree. |

Run `python3 repro/check.py` from the group with the lane environment.
It verifies the reserved names in the provider interface documents,
scans the merged K sources for definitions and invokes `laser check` on
each minimal caller. Arguments are schematic row IDs or byte loans until
the providers publish signatures. The absent definitions are integration
dependencies. No compiler change is requested for these seven diagnostics.
They are intentionally separate from the positive test totals.

~~~text
check activities.lsrk: FAILED (0.15 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (135..180): unknown K function `cli_manifest_live_activities`
    hint: Declare the function or import it from its defining module.
check entry.lsrk: FAILED (0.12 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (133..170): unknown K function `cli_manifest_widgets`
    hint: Declare the function or import it from its defining module.
check inline.lsrk: FAILED (0.14 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (131..167): unknown K function `cli_boot`
    hint: Declare the function or import it from its defining module.
check paragraphs.lsrk: FAILED (0.13 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (127..174): unknown K function `cs_expand_checked_for_verification`
    hint: Declare the function or import it from its defining module.
check refresh.lsrk: FAILED (0.13 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (130..171): unknown K function `cli_bake_with_warnings`
    hint: Declare the function or import it from its defining module.
check snapshot.lsrk: FAILED (0.15 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (127..150): unknown K function `cs_parse`
    hint: Declare the function or import it from its defining module.
check values.lsrk: FAILED (0.14 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (130..169): unknown K function `ks_background_image_check`
    hint: Declare the function or import it from its defining module.
~~~

## Full stock suite

The initial isolated stock run of cargo test --offline --locked
--no-fail-fast -p contract -p exact-agent-mcp -- --test-threads=2
failed in compile_cost, it, llp1248_wave1, pages, ported and vnext.
The it binary aborted with "fatal runtime error: stack overflow, aborting".
The unmodified snapshot unit tests all passed. See scratch/control.log.
Keep both baselines and compare individual case names.

## Friction

K requires a non-recursive traversal for Lean certification. For the
recursive count and links walks I used a private arena with explicit
branch and end events. I would prefer a verified structural fold over
the syntax document with a decreasing child measure.

## Missing producer joins

The needed driver and manifest groups each contain only coverage.csv
at the current integration head. The shared record declarations and
the plan builder exist. They do not produce loaded source, mapped sites
or a checked entry. The source compiler still needs complete syntax,
type checking, style lowering and the phase-13 plan result. Bake's
partial K implementation still takes VM results and typed data from
Rust. See laser/examples/exact3/contract/cli/snapshot/NOTES.md for
each file and the exact requests for the CLI lead.

## Friction continued

* The original component closure used an open-ended loop that exited
  on an unchanged pass. A seeded edit removing termination hung the
  sample. The current K is `for pass in 0..<reached.len` with a checked
  exit after each pass. A bounded fixed-point primitive with monotone
  set growth would avoid hand-writing this guard. No compiler change
  blocks that loop now.
* For a malformed cycle, a short traversal stack can exhaust before the
  cycle guard. Use `if stack.len-depth<2: return -1` before pushing and
  `if depth/2>types: return -2` after entry. The negative test supplies a
  spare frame so it actually reaches cycle detection. A checked frame
  stack with a typed capacity result would make those cases more direct.
* K needs both the edit marker and formal parameter name on dissimilar
  arguments. For a mutable call the compiler reported
  “K line 17: cli_snapshot_trial mutates turn. Use `edit turn:` at the call”.
  The test uses `cli_snapshot_trial(edit turn: t, edit entries:, edit errors:, …)`.
  I wanted to pass `edit t` positionally. This is a syntax restriction,
  with a working K form and no Rust fallback.

* The loop `for i in a.start..<a.end` in the diagnostic ID comparison
  produced `LEAN_CUTPOINT_FAIL` for cli_snapshot_compare and its caller
  on the first attempt. A separate unknown conversion on that build was
  also fixed. The verified code uses `var i=a.start`, `while i<a.end`
  and `as_i64(n)`. I would like the direct field bounds to verify.
* The generated paragraph replay initially used the reserved name
  `out` and failed with `[LSR0002] expected binding name; found \`out\``.
  The tests now use `result`. This was a test generator error.

## Suite output and repeat

Stock and adapted Cargo both reported exit 101 in the optimized comparison.
The default stock experiment also printed `fatal runtime error: stack overflow, aborting`.
The 116 common failures are distributed across six targets. See the complete
test names in evidence.json. Representative output for each target follows.

~~~text
tests/compile_cost.rs
test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.45s
compile_cost
repeated compilation survived the cost check: () note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

tests/it/main.rs
test result: FAILED. 1820 passed; 107 failed; 1 ignored; 0 measured; 0 filtered out; finished in 23.76s
alert_parts::a_shape_the_source_does_not_prove_stays_as_written
called `Result::unwrap()` on an `Err` value: "Refusal { reason: Table, detail: \"regions.container\", fix: \"repair the plan or launch URL, or regenerate its evaluator links\" }" note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

tests/llp1248_wave1.rs
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
llp1248_wave1_bit_identical_plans_across_flagship_apps
format_slate failed on $WORK/tree/contract/cli/../../apps/shop/modules/item-entry/module.contract: 1:1 [syntax-expected-declaration] expected `routes`, `font`, `sound`, `type`, `enum`, `data`, `style`, `decoration`, `atom`, `keyframes`, `timeline`, `color-profile`, `theme`, `fn`, `source`, `use`, `component`, or `members`, found `module` note: r...

tests/pages.rs
test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
plain_plans_keep_their_wire_image
assertion `left == right` failed   left: "5e1cbc29f87ab0cefd8283880693dd19e3799f82d0cadb65c254878f30d8933a"  right: "394a5da3ced8988c47a835b84e062d59d0cdefe2f4a2f880011d09f95bb31d8b" note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

tests/ported.rs
test result: FAILED. 7 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.67s
a_ported_entry_that_keeps_no_omissions_is_refused
[     "$WORK/tree/contract/cli/../../apps/forma-starter/app.contract: the omission records differ",     "$WORK/tree/contract/cli/../../apps/frame/app.contract: the plan bytes differ", ] note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

tests/vnext/main.rs
test result: FAILED. 17 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
llp1223_001::llp1223_first_class_typed_ast
runner boot: "Refusal { reason: Table, detail: \"unrepresented style alternative for style.transition\", fix: \"repair the plan or launch URL, or regenerate its evaluator links\" }" note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
~~~

The next stock comparison had one additional failure in tests/growth.rs.
The strict check rejected this difference. The failed case reported
`clock advice: 300 declarations 55.5µs, 1200 420.333µs: 7.6x` and
`clock advice grew 7.6x for 4x the declarations`. Direct repeats with
the saved test executables passed at 4.6x stock and 4.8x adapted.
The full check still requires identical outcomes by test name.

The fresh stock repeat passed the previous clock case but failed
`four_times_the_uses_compile_in_about_four_times_as_long` in growth.rs.
The original output was `250 uses took 80.09675ms and 1000 took 370.485833ms: 4.6x for 4x the uses`.
The test displays one decimal place and compares the unrounded ratio
against 4.6. The same saved stock binary reran all of growth.rs with
`test result: ok. 9 passed; 0 failed; 0 ignored`. No test thresholds changed.

The earlier 14-export adapted run failed the same growth case as stock with
`250 uses took 81.2635ms and 1000 took 384.1805ms: 4.7x for 4x the uses`.
Both Cargo invocations exited 101. Each had 117 failures across the
same seven targets. The check's comparison passed. On a separate rerun
of all nine adapted growth tests, the result was `8 passed; 1 failed`
with `250 uses took 80.85475ms and 1000 took 381.308416ms: 4.7x for 4x the uses`.
See oracle/growth-repeats.txt for additional paired observations with
the exact executables from the final run.

## First 23-export full comparison

The baseline on the current compiler had 116 failures in both Cargo
runs. On the first full comparison after the ownership changes, the
stock run again had 116 failures. Adapted had one extra failure in
tests/growth.rs. All 38 snapshot cases and 19 MCP cases passed on each
side. The equality assertion failed as required. The evidence at
69874a3e91 retains this run. The failing output was

~~~text
resource_clock_advice_grows_with_derives
clock advice: 300 declarations 56.792µs, 1200 405.583µs: 7.1x
clock advice grew 7.1x for 4x the declarations
AssertionError: {'only_stock': ['resource_clock_advice_grows_with_derives'], 'only_adapted': ['resource_clock_advice_grows_with_derives']}
~~~

Three direct executions of that test on the same adapted binary,
each using --exact --nocapture --test-threads=2, reported

~~~text
clock advice: 300 declarations 46.5µs, 1200 216.917µs: 4.7x
clock advice: 300 declarations 47.167µs, 1200 222.833µs: 4.7x
clock advice: 300 declarations 47µs, 1200 220.25µs: 4.7x
~~~

These diagnostic passes do not replace any suite outcome. The full
comparison still includes the case with its original limit of 6.

## Second 23-export full comparison

The same checks on the same source passed the derive timing case and
failed the other clock advice ratio on the adapted side. Stock had 116
failures and adapted had 117. The evidence at 852b93fbc8 retains this
comparison. The test runs contract_analyze::resource_clock_warnings on
two parsed files. No snapshot operation occurs in its measured section.

~~~text
resource_clock_advice_grows_with_functions
clock advice: 50 declarations 11.834µs, 200 75.833µs: 6.4x
clock advice grew 6.4x for 4x the declarations
AssertionError: {'only_stock': ['resource_clock_advice_grows_with_functions'], 'only_adapted': ['resource_clock_advice_grows_with_functions']}
~~~

The adapted growth executable reran all nine tests with --nocapture.
One test thread gave 4.7x for derives and 4.3x for functions but failed
the separate uses case, with `250 uses took 84.015584ms and 1000 took
392.28375ms: 4.7x for 4x the uses`. Two test threads gave 4.9x and
4.3x for the two clock cases and passed all nine. The full comparisons
keep two test threads and every original assertion.

## Final 23-export full comparison

The unchanged comparison passed with the same 116 failures in both
runs. Both growth executables passed all nine cases in the full suites
and on three additional paired runs. See oracle/growth-23-exports.txt.
The earlier timing failures above remain part of the record.
