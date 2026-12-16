# Session waits

## Friction

In observed.rs the direct K transcription of the root loop
`while todo.len!=0:` with a nested instruction reader
`while r.pos<data.len:` and three arenas failed verification with
`suite.function 161 failed Lean cutpoint check` (ses_wait_paths).
I wanted to keep both loops in the traversal. Split the single-body
walk from the work list so each proof covers one loop.
Splitting off the instruction loop alone still gave
`suite.function 162 failed Lean cutpoint check`. Binding the output
length alone also failed. Moving the root initialization and publication
into their own helpers passed. All loops remain checked.

### App read

The operation in condition.rs is
`std::fs::read_to_string(&path).map_err(|e| e.to_string())?`.
I wanted to express a fallible read of a borrowed snapshot at the start
of compilation. Running `laser verify wait_host.lsrk --lean` on

```text
extern fn read_app(edit dst: Slice[u8]) -> u64
pub fn ses_wait_source(edit dst: Slice[u8]) -> u64:
	return read_app(edit dst:)
```

reports `wait_host.lsrk: K line 1: expected fn or pub fn`.
Workarounds item 17 gives a working split. ses_wait_read now emits
a request and ses_wait_receive checks each completion. The host owns the
actual read. This compiler restriction no longer prevents a wait.

### Loans, linking and mutation tests

A rebindable local for a slice in the test produced
`LSR1013 ... derived slice/view p must be a non-rebindable let`.
I used separate immutable loans. A call-local loan whose last use
precedes the next assignment would also work if permitted.
Separate K archives exported duplicate names for five shared helpers,
including `rust-lld: error: duplicate symbol: laser_base_compare`.
I prefixed the overlapping imports in the private Plan join. Module-local
linkage for helpers outside the exported ABI would remove this step.

## Remaining capabilities

* **condition.rs needs the complete Contract frontend in K.** The
  direct AST and compiler dependencies are lines 16, 17, 31 and 53
  (4 of 182 lines, 2.2%). Both parse calls need native diagnostics.
  The second tree supplies the line of the next component. The
  augmented text must compile with the app path and produce a Plan.
  The published syntax and CLI interfaces reserve `cs_parse` and
  `cli_compile_path_source`. Neither entry has a K definition in
  the merged Contract directory. The syntax coverage still marks
  parser.rs partial and contract/cli/driver/coverage.csv lists
  contract/cli/src/lib.rs as untouched. See `repro/contract.lsrk` for the
  minimal proposed byte interface. Running
  `laser verify repro/contract.lsrk --lean` gives
  `[LSR0102] Error line 4:2 (219..277): unknown K function`
  for `cli_compile_path_source`. This is a missing dependency.
  A stub returning a precompiled fixture would skip admission errors.
* **wait_conditions.rs needs a dedicated iOS simulator.** The iOS
  wrapper is lines 161–165 (5 of 238 lines, 2.1%, one of six cases).
  The remaining schema test code runs with engine and browser hosts.
  `repro/ios.lsrk` emits the first two argument lists. The test
  must open a real app, preserve its running schema across an edit
  and check the checkpoint after the original source is restored.
  On 3214567e the probe passes native and wasm32 builds and Lean
  approves all four sites. The wasm32 check in oracle/ios.js verifies
  exact argv bytes and short buffers for both operations. These four
  checks exercise the ABI only.
  This Linux machine has no xcrun. Cargo reports
  `hourly_ios_wait_refuses_a_running_plan_with_reordered_fields ... ignored, requires a dedicated iOS simulator`.

The rung 3 gate applies to every row. The original, unfiltered Rust
suite fails eleven tests across six targets. See REPORT.md and
oracle/stock.json for the failed assertions. No changes to those tests,
unrelated session implementations or reference fixtures are in scope.
