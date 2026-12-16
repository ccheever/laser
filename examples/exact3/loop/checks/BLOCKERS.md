# Loop checks

The pin has no dependent. PLAN.md excludes the binary as a substitute for rung 3.
The Rust archive omits Git metadata. On the first exploratory stock run
(cargo test -p exact-loop --locked --offline --lib checks:: -- --test-threads=2)
139 passed, 18 failed and 2 were ignored. The filter also matched other groups.
The assigned discovery case reported
`git ls-files -z --cached --others --exclude-standard --deduplicate: fatal: not a git repository (or any of the parent directories): .git`.
Run a local indexed copy in scratch. Retain the full original output in scratch/stock.

## Friction

The first wasm32 build reported `clang: error: unable to execute command: posix_spawn failed: No such file or directory`.
Use rustc's bundled gcc-ld/wasm-ld and the clang-major alias as storage does.

## Combined inventory

After merging 31a620780c, bash check.sh at the loop root (disposable
scratch staging) stopped in oracle/check.py line 114 before building.

```
AssertionError: ('inventory', 'rows in both ledgers')
```

The group writer cannot change the lead ledger. The lead needs to remove
the duplicate paths when collecting the group rows. This is a separate
issue from zero dependent packages at the pin.

## Verification and harness friction

For declared.lsrk's capture progress, the former `while i<end` both counted
newlines and advanced the scanner. Removing the condition's body in a
mutation caused a timeout. The replacement `for j in i..<end` plus
`i=end` separates accounting from cursor progress. Lean reports one fewer
approved site (592 to 591) and unchanged residuals (286) in the joined
module. The removed site is the old checked cursor increment.

The Rust stock overlay initially reused the oracle test binary. Its list
contained checks::harvest and checks::harvest_extra. That invalid control
had 57 passes and two failures, discovery outside a Git tree and the
low-file-limit timeout. The latter passed by itself in 114.88 seconds.
Use a separate Cargo target for stock and verify the binary's case list.

The first adapter link reported `rust-lld: error: unable to find library -lchecks`.
The linker arguments had no path for the archive. The adapter now includes
that directory in LIBRARY_PATH as well as printing cargo:rustc-link-search.
The contract and the adapter binary both link the previously verified archive.

## Friction with loans

In the shared cache-key caller the shorthand I first wrote was
`edit scratch, hex: Slice[u8]`. Passing both as editable arguments to
lo_digest and lo_content_key failed during laser test.

```
replay.lsrk: K line 887: [LSR0105] argument `hex` of `lo_digest`: expected `MutSlice[u8]`, found `Slice[u8]`
replay.lsrk: K line 897: [LSR0105] argument `hex` of `lo_content_key`: expected `MutSlice[u8]`, found `Slice[u8]`
```

This was a declaration error. Repeating `edit scratch: Slice[u8], edit hex:
Slice[u8]` fixes it. A grouped annotation that makes both writable would
be convenient. No compiler change is required. No new compiler blocker.

## Open ownership and integration

* checks.rs and exemptions.rs still require the user-supplied Rust regex
  language, its Unicode and case-folding semantics, and failure reporting.
  Snapshot 007 has scalar helpers and no equivalent RegexSet. A partial
  matcher cannot silently accept an invalid external rule or reveal a
  private expression. The original parser and pattern evaluator still run.
* The pinned report has nested budgets, optional append operations and
  defaulted fields. There is no joined K codec for CheckReport or the
  persisted declaration findings. Unchanged pack names depend on the exact
  ordered JSON bytes. file_cache.rs still has Rust encoding and decoding,
  directory listing, compaction iteration and old-pack deletion. K owns
  sorted indexes, publication and cleanup of a temporary file.
* declared.rs and format.rs still use Rust's Units and Inputs. The
  published owner and catalog parts do not implement the full package
  projection or input visits. The declaration walk still needs the Cargo
  target kinds, membership and source path plus debug-formatted cache
  identity. Formatter execution still needs the scoped worker and stop
  protocol, process workspace and toolchain configuration. The original
  cases call both implementations.
* The revision driver still needs the inventory, units, process, trace and
  replay calls together. The integration branch lacks trace and replay
  directories here. Shared policy lookup and tree hashing now run in K.
  No frozen record change requested. The lead ledger and zero-dependent
  limits above apply independently. Missing local logic is unfinished work,
  not evidence of a compiler limitation.

## Repository gate

The aggregate npm run check at this checkpoint exhausted its 60-second
budget. All four spawnSync calls reported ETIMEDOUT, including the
remaining calls made after the budget was spent.

```
Gate exceeded its 60-second budget.
5 check(s) failed in 62.23s.
```

See scratch/npm-check and scratch/separate-gate for the two logs.

Run separately as COMPILER.md prescribes, the budgets passed, the cap
tests passed 22/22, issue format passed and ref-check reported
`337 LLP docs, 2475 refs in 74472 files, 0 errors, 0 unchecked`.

## Original test run

On Linux the indexed stock run passed 58/59 including ignored cases.
The failure was in the subprocess check at checks/tests/format.rs:462.
The final comparison preserves the complete failure text.

```
test checks::tests::format::a_thread_the_machine_refuses_leaves_its_files_to_the_calling_thread has been running for over 60 seconds
test result: FAILED. 58 passed; 1 failed; 0 ignored; 0 measured; 449 filtered out; finished in 2818.93s
```

The same stock executable run unchanged with --exact on that one case
and --test-threads=1 returned 1 passed in 36.78s. The earlier adapter
checkpoint before adding the K index and scope passed all 59 cases in
2853.51s, the contract and 27 independent contract bypasses.

On the expanded adapter the low descriptor case failed during the full
run. The same binary passed on its own in 95.47s. See evidence.json for
both outputs. The comparison still treats a failure unique to the
adapter as an error. No deadline was extended.

A second aggregate gate after adding the native capacity test passed the
budgets, ran out of time in the caps tests and reported four failures
in 60.79s including the gate deadline. Run separately all four parts
again passed, with 22/22 caps tests and 2,475 references checked. The
graph-only probe stages seven groups successfully. It does not resolve
the inventory assertion.

## Full repeats

The original stock executable ran the same --exact --include-ignored
--test-threads=1 list again and passed 58/59. Its sole failure this time
was the low file limit case at format.rs:462, also seen on the expanded
adapter. The outer assertion reported the isolated process was still
running after 60 seconds. A second full run was made with the corresponding
adapter executable. The initial comparison remains recorded even if
the failure sets agree on repeat.

On the adapter repeat both constrained-resource fixtures failed in the
full run. The adapter thread fixture passed alone in 65.50s. Stock's
isolated low-file-limit case failed in 123.51s at the same assertion.

```
test checks::tests::format::a_low_open_file_limit_is_met_with_one_formatter_at_a_time has been running for over 60 seconds
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 507 filtered out; finished in 123.51s
```

The pin uses a 120-second FIXTURE_WAIT in loop/src/tests.rs. Both failures
are at the outer subprocess assertion in checks/tests/format.rs. No
limits, inputs or checks were relaxed. The overlap in failures is not
a proof of equivalence. Neither full comparison is a clean pass.
