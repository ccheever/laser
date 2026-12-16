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
from that stall. Any timed out sweep needs a fresh run.
