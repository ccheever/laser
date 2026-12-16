# Forma watch blockers

## Remaining source rows

The counts are the assigned lines whose files cannot be promoted.
They include the parts already ported. All three are missing producer
capabilities. No failure of the new record ABI is implied.

| Assignment | Lines | One capability needed | Minimal case |
|---|---:|---|---|
| forma_walk.rs | 789 | Load the live graph and params generation from a retained Contract base after a design edit | [Two tails of one base](repro/forma_walk.lsrk) |
| forma_scrub.rs | 596 | Execute exact_forma::plan for a pinned snapshot and synthetic gesture context through verification | [Pinned params at verification](repro/forma_scrub.lsrk) |
| forma_check.rs | 548 | Complete contract::compile_path_all on the worker's job with an actual success or refusal | [Pending compile](repro/forma_check.lsrk) |

The minimal cases exercise the consumer contract. They run successfully
without implementing the missing providers. Stage ../shared/shared.lsrk
and ../shared/compile_call.lsrk as siblings of the three examples in
scratch and run laser test on all three. The checker example exercises
the same kind-3 entry as driver/compile.lsrk. See [NOTES.md](NOTES.md)
for payload and lease details.

The host still performs OS calls, including read_dir, read_link,
canonicalize, symlink_metadata, file reads, clock reads, thread creation
and channel operations. Some Rust work around these calls remains in
the original unported methods. The comparison does not cover inputs
spanning multiple u32 slices, resource exhaustion, or unwind recovery
across suspended calls. The 4 GiB boundary tests use counts.

## Friction

* A FixedArray of records accepts fields.as_slice(). Calling take(count)
  on that view was rejected with LSR0107. The test helper takes an
  explicit count with a requires bound. I would prefer the byte-slice
  prefix operation on record views too.
* Passing an editable record slice to a read-only helper produced
  LSR0105 (SlabView versus Slice). The reindex helper takes edit rows
  and reads them. A scoped immutable reborrow would express its use.
* A nested subscript assignment such as rows[s[4]].mark=1 was rejected
  as an invalid assignment target. cli_fw_mark takes the ID separately.
  I would prefer a checked subscript expression in that position.
* In the first writer sweep a seeded inclusive end let the scalar cursor
  stop advancing. That process was interrupted and its results discarded.
  A byte-count upper bound now guarantees termination even on that
  mutation. The new writer sweep refused all 40 faults without a timeout.

* Joining modules containing imports after declarations gives
  `K line 205: place native imports before all declarations`. Minimal
  shape with a sibling exporting f follows.

      fn local() -> u32:
          return 0
      from "fields.lsrk" import f
      pub fn called() -> u32:
          return f()

  I collect imports at the beginning before compiling. I would prefer
  independently importable files or a join that retains source locations.
  This is an assembly constraint. No compiler or Rust workaround was added.
* Checker methods take a closure to construct the current job only when
  needed. K uses a suspended request (2), a send request (3 or 6) and
  explicit resumption on owned IDs. The worker and callback boundaries
  are the existing K limits documented in WORKAROUNDS 15–17. No new
  compiler failure was needed to implement the transitions.

## Host execution

On the first broad debug run the integration binary stopped at
`thread '<unknown>' has overflowed its stack` and
`fatal runtime error: stack overflow, aborting`. Rustdoc for the dependent
also reported `error[E0463]: can't find crate for contract` during a
concurrent scratch build. Run the stock and adapter controls serially
in one staged workspace with CARGO_PROFILE_TEST_OPT_LEVEL=1. This keeps
the original assertions and stack sizes.

Around 20:09 Pacific new native processes including a dependent test,
two K test arms and clang all stopped advancing concurrently. A separate
`node --version` was also pending. No evidence of a K source failure
from that stall. The later native and Wasm runs resumed on the same compiler.

The subsequent replay exited 1 with test statuses `invalidated` after the
300-second native timeout. The optimized Rust suite reached the dependent
eval test and printed `test seeded_eval_harness_verifies_workflow_and_byte_budgets has been running for over 60 seconds`.
Its manifest subprocess, the second native test compile and npm still
showed no progress after several minutes. The lane stopped those runs by
PID. Fresh `laser --version` and `rustc --version` probes also timed out.
The interrupted scrub sweep has no valid result. The lane discarded
it before retrying. The revised walk refused all 40 seeded mutations.

## Friction with capacity proofs

Moving the key and line bounds to a shared scalar capacity check made
u32::MAX and the next byte testable without a 4 GiB fixture. Lean totals
went from 665/1052 to 662/1049. Both builds retained 387 runtime sites.
The three-site difference accompanied a source change. No proof bypass
was used. Preserve the checked conversion and runtime checks.


## Hand-off boundaries by file

* forma_check.rs still needs the Contract worker entry and the owning
  server. Job mailbox draining, thread creation, filesystem calls, paths,
  panic capture and the actual compile run in Rust. The K verdict state
  can drive them. CliJob stores handles, so payload lifetimes across a
  real worker need a shared owner before replacing the host interner.
* forma_walk.rs needs graph base and tail, design fact extraction,
  package ownership and app params loads. The caller still owns Rc
  identities and serializes parsed design structures including their
  debug strings. Exact byte-for-byte keys depend on these producers.
* forma_scrub.rs needs files and params pinned by the session, the
  planning API, role and parameter folds, slot and row checks and the
  compiler's original diagnostic coordinates. Forma edit supplies
  operation parsing and request packets. Reply assembly remains in Rust.
* forma_limits.rs and forma_retention_reuse.rs include builds outside
  the three private modules. The resolve, scrub and walk tests require
  the original server and compiler even when all their cases reach K.
  The selected dependent links the library only. It cannot establish
  integration of a private binary entry point by itself.


## Validation limits

The Cargo status parser initially missed a test whose name was followed
by `- should panic`. Matching that suffix gave 118 Contract failures.
The check now validates aggregate totals against each libtest summary.
The first expanded build stopped at `expected item after doc comment`
in staged forma_walk.rs. Removing the doc comment of the replaced
method fixed the splice. The individual integration trace first got
`Os { code: 32, kind: BrokenPipe, message: "Broken pipe" }` in
forma_serve.rs. Running outside Cargo required setting EXACT_ROOT to
the scratch checkout. All 47 cases then ran separately.

The retention mutation replacing the continuation condition at line
154 with false leaves the outer cursor unchanged on a word. The live
native process consumed CPU until the test timeout. kmutate recorded
`refused` in 304 seconds. Treat that separately from the checks below
the native limit. The unmodified copy passed the same command in
three seconds. The fingerprint survivor is explained in
[mutation-survivors.tsv](mutation-survivors.tsv).

The repository gate initially reported `caps tests: spawnSync ... ETIMEDOUT`,
`issues: spawnSync ... ETIMEDOUT`, `LLP references and metadata: spawnSync
python3 ETIMEDOUT` and `4 check(s) failed in 60.32s.` A retry included
the budgets stage in the timeout and reported `5 check(s) failed in
60.11s.` Running each stage separately succeeded. The scan covered
337 LLP documents and 2,371 references in 66,395 files.
The final combined retry reported `4 check(s) failed in 60.04s.`
The gate's 60-second budget is unchanged.
