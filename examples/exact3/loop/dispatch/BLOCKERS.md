# loop-g-dispatch

## Integration

No dependent of exact-loop at the Rust pin. PLAN.md explicitly excludes
the package binary as dependent evidence. The lead owns the eight duplicate
placeholder rows in the shared ledger. Dispatch cannot remove them.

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

## What prevents replacement

- At 5ad34cbf8e the parent check fails in oracle/check.py line 114 with
  `AssertionError: ('inventory', 'rows in both ledgers')` in a scratch
  mirror. The lead must reconcile placeholder rows after integration.
  Shared definitions stay unchanged. No exact-loop dependent exists.
- hourly.rs needs the real replay layout, artifact and private-target
  builder, gate verdicts, trace coverage and refresh, and defects
  operations in one linked graph. The integration branch has schedule,
  storage and process, but lacks those producers. Until then the host
  supplies typed results and record_run, the worker threads and child
  handles remain Rust. This also stops the platform, regression, tier and
  followup fixtures from running entirely on K.
- deadlines.rs needs replay timings and the defects wrapper allowance.
  The K numeric path takes validated readings and an explicit time base.
  Rust retains Instant and phase serialization and emits the replay text.
- subset.rs uses the real K scheduler in the wider overlay. Replacing the
  remaining typed Selection and Subset publication needs the record,
  command and CLI consumers to agree on the backing name table, flag
  spans and serde representation. The Rust test file exercises all three
  cases against K. Serialization and the last Vec transfer stay Rust.
- The loans are u32-sized. Large tables, errors and Git snapshots need
  segmented transport before general replacement. The narrow adapter
  doubles the refusal buffer up to a power of two. The wider adapter
  clamps to the binding length. Neither is a streaming transport.
- No independent assessment was convened. The lane explicitly forbids
  agents and reviewers. Astra, Fable and Neon seats remain open.

## Verification output

The group case ledger and sanitized original libtest failure blocks are
in oracle/integration.json and oracle/failures.log. The first stock
invocation ran without the extra worker filter. The adapter added it.
The first two builds shared a Cargo target. A re-exec could have used a
later binary. The four differences and the processor test were rerun on
separate executables. Stock and adapter passed all five on retry.

Both initial runs failed the nested private guard at its 120-second
deadline. Both reported four unlisted fixed product lookups in the
contract, toolchain and web tests, and counted two extraction rows
where the assertion requires three. These tests and the workspace
inventory are outside dispatch's edit scope. The stock-only failures
were two budget errors and the daily missing-publisher negative control.
The adapter-only nested guard expected one group within three seconds
and observed zero. `bash check.sh collect` exits 1 with
`Differences recorded in oracle/failures.log`. No test was weakened.

The repository's first aggregate check printed
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` All four individual commands
passed. The first combined adapter staging attempt failed with
`error[E0432]: unresolved import super::schedule::EARLY_TARGET`
and 43 more errors. A fresh scratch overlay stages lo_schedule.rs
separately. All six focused tests then passed.
