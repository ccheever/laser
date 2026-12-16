# loop-g-dispatch

## Integration

No dependent of exact-loop at the Rust pin. PLAN.md explicitly excludes
the package binary as dependent evidence. At integration 31a620780c the parent check
stops at oracle/check.py line 114 with
`AssertionError: ('inventory', 'rows in both ledgers')`. The lead owns
the parent ledger. No other group was edited.

## Friction

- The original lo_dispatch_select had a counted argument loop and nested
  while loops for splitting, lookup and insertion. The release check said
  `Lean certify gate failed on \`dispatch\` (135 residual site(s)): lo_dispatch_select (function 25) failed Lean cutpoint check`.
  WORKAROUNDS 49 applies. Splitting lookup and insertion into
  lo_dispatch_lookup and lo_dispatch_choose kept the contract and passed.
  Desired form is the same loops with a diagnostic at the failed back edge.
- Joining snapshot 007 digest (spaces) to the group (tabs) said
  `K line 333: mixed indentation. Use one tab or two spaces per level throughout the file`.
  Keep digest unchanged in its own module. Desired form is an ordinary
  sibling import in the lead graph. The process archive already provides it.
- Adding the worker admission loop produced
  "Lean certify gate failed on `dispatch` (292 residual site(s)): lo_dispatch_next (function 42) failed Lean cutpoint check".
  The failed form scanned dependencies and built both active and eligible
  lists inside the next-worker loop before invoking lo_schedule_next.
  Extracting the list scan into its own function preserved the same loans.
  Prefer the direct loop and a diagnostic naming the unsupported edge.

- `FixedArray[LoDispatchWork,1]` with an imported record now works, as
  does `Arena[LoDispatchPublisher]` with a nested LoSpan. No local copies
  of the shared definitions are necessary. A shared ABI that carries
  LoSubset list IDs needs the lead's backing tables.
- A raw multiply and cap on NaN selected the floor where Rust selected
  86,400 seconds before scaling. The K spells out the numeric-operand
  rule before multiplying. A direct Rust-compatible min/max would
  shorten this code. The current result is covered by native and Wasm
  tests and does not require a compiler fix.
- Running the old large-log control after connecting the K failure
  handler left record_error unreached. The new control calls record_error
  directly and verifies the successful ABI return. The original large-log
  case stays in the broad suite.

## First missing capability by file

Counts give the physical size barred from a higher whole-file claim.
They are not estimates of unported statements. Test inputs still run
in the original Rust harness. Paths are relative to loop/src.

| File | Lines held | First missing capability | Minimal K case |
|---|---:|---|---|
| hourly.rs | 1,444 | Replay operation 2 must supply a layout and timing tables the K worker loop can retain. | [replay](repro/replay_call.lsrk) |
| hourly/regressions_tests.rs | 1,425 | Artifact execution and private-target ownership during the unmodified fixtures. | [artifacts](repro/artifacts_call.lsrk) |
| hourly/tier_tests.rs | 452 | All nine cases replay. End-to-end coverage still needs the trace producer. | [trace](repro/trace_call.lsrk) |
| tests/followup.rs | 391 | Gate evaluation for the end-to-end followup cases. | [gate](repro/gate_call.lsrk) |
| hourly/platform_tests.rs | 312 | All seven cases replay. End-to-end layout still needs the recorded readings. | [replay](repro/replay_call.lsrk) |
| hourly/subset.rs | 238 | The shared catalog must accept or page a valid 65,536th structural row. | [catalog](repro/catalog.lsrk) |
| hourly/deadlines.rs | 230 | Defects must expose the wrapper allowance for platform and timing rows. | [defects](repro/defects_call.lsrk) |
| tests/subset.rs | 216 | All three cases replay. A real dependent is absent for rung 3. | No K construct can supply a dependent crate. |

Run `python3 -B repro/check.py` with the lane environment and private
TMPDIR. [Output](repro/run.log) records five missing module imports
and a runnable Wasm boundary. The driver checks that the sibling groups
are actually absent before interpreting the import failure. The
defects call uses the existing run operation to establish module
availability. No wrapper query number has been published.

The catalog accepts 1 and 65,535 rows and returns 1 for 65,536 with
ABI status 0. The line in shared/unit_catalog.lsrk checks 0xffff
directly. This is a shared data model limit. It is below the binding
limit and prevents an all-input equivalence claim. The other examples
are missing group integrations. None demonstrates a compiler crash.

## Remaining ownership

Rust still supplies worker execution, callbacks on typed payloads,
trace observations, the Record and Subset serialization tables and
the handoff to logs::publish. It still prints the cold replay estimate.
Clock reads, filesystem access, thread and process handles and the
environment query are host operations. The shared catalog and record
handoffs needed for a joined owner are in [NOTES](NOTES.md).
Messages past the u32 binding length require segmented transport.
No independent review was convened under the lane prohibition.

## Verification history

The pre-edit Update 7 [run](oracle/pre-steer/evidence.json) reported 59
stock passes, two failures and three ignored. The adapter passed 57,
failed four and ignored three. Both saw unlisted fixed-target lookups
and an extraction count of two instead of three. Only the adapter
failed the nested private guard completion wait and the declared
native cache case. The [original diagnostics](oracle/pre-steer/failures.log)
are preserved. That check exited 1 on the differing test names.

Earlier split runs shared a Cargo target during overlapping builds.
Those comparisons are historical only. The current driver runs the
stock suite to completion before installing the adapter in a fresh
indexed copy. It compares failure names and retains raw failure blocks.

## Post-edit comparison

The full dispatch check exited 0 on 2026-12-16 UTC. The stock and
adapter suites each passed 59, failed two and ignored three. The same
two failure names occurred on each side. The fixed-target audit reports
four unlisted lookups in contract/cli/tests/llp1245_wave2.rs,
toolchain/tests/pack_test.py and web/game/build.mjs. The extraction
assertion expected three rows and found two. Both reported blocks are
in [failures.log](oracle/failures.log). Neither failure has been fixed.
The two additional failures seen only in the pre-edit adapter did not
recur. No cause is assigned to that change.

Both final repository checks passed the budgets, 22 caps tests and
issue format, then printed the following and exited 1.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

The same reference checker on its own exited 0.

```
ref-check: ok — 337 LLP docs, 2475 refs in 74541 files, 0 errors, 0 unchecked
```
