# Forma watch blockers

## Integration

The K producer group forma_params and the consuming server each contain
only coverage.csv at this integration revision. The design generation
protocol in exact3/forma/shared/generation.lsrk stores completed design
and folding results. It cannot yet replace exact_forma::plan on arbitrary
gesture ops and a full synthetic context. The private Rust server
requires live AppParams, GraphBase, retained program, slot chains, row
checks and first-diagnostic compilation. See forma_watch/NOTES.md.
The scratch comparison uses the Rust producers for these facts.

## Friction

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
