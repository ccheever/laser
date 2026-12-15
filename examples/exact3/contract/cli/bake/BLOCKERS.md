# Bake

## Friction

In bake_lint.rs the zero-decimal writer multiplies a decimal significand
by two, appending a carry per round. Writing `for i in 0..<n:` before
a conditional increment of n led to `Lean certify gate failed on bake
(525 residual site(s)): cli_lint_digits (function 90) failed Lean cutpoint
check`. `laser verify --lean` identified four loops. Saving `let end=n`
and using `for i in 0..<end:` passed with no semantic change. I would
prefer the original counted loop and a diagnostic naming the modified
bound. No compiler modification requested.

## Provider and ownership gaps

* **bake/tree.rs** builds typed kernel StyleOp values after evaluating
  expressions, component frames and repeat arms. The CLI group has the
  ordered child and slot indexes. The declared kernel/style tree group
  has no ks_style_tree_apply implementation in the merged checkout.
  The plan/kernel-helpers bridge still places scoped patch handles and
  typed setters in Rust. These are needed for SetProp, SetStyle and
  publication with the same failure and journal semantics.
* **bake/mod.rs** owns the whole lifetime of evaluation, data replies
  and the projected style tree. The missing tree application above
  blocks boot and every projection refresh. Core-eval has its own K
  evaluator, but this group has not joined its callbacks and value
  leases to a K BakeEval. Rust still owns scope, host reply processing,
  the slot and resource stores, journal and refreshes. The K schedule,
  analysis, finite-argument check and preorder walk are independently
  exercised. They cannot publish a settled CliBakedSession.
* **bake/layout.rs** needs styled rows, Monospace and LayoutJob. The
  merged kernel/style plan reserves ks_monospace_measure and the style
  tree, without those providers in the checkout. The layout/api/jobs
  job.rs ledger still assigns live cache and receipt publication to
  Rust. The layout/grid ledger leaves src/lib.rs and src/oof.rs in Rust.
  Fixed and text leaf sizing uses K. Rust supplies shaping, style
  lowering, solver and fragment walk. A caller of the lint requests
  still needs that Rust layout implementation.
* **tests/it/midi.rs** also exercises command and event compilation,
  grant warnings, driver test-step parsing and JSON. These are separate
  driver, grants and projection responsibilities. The two sent-message
  bake inputs exercise the K validator. All five tests pass with the
  adapter, but the other entry points still run in Rust.
* **tests/it/baked_release.rs** and **tests/it/refreshes.rs** use
  tests/support/core_runner.rs, assigned to runtime_cases, including
  adoption, ownership, overlays and network replies. The shared input
  plans exercise K analyses. The live runner histories do not replay
  fully in K. The stock pin already fails one release and five refresh
  assertions. Changing test support, expectations or other groups
  would cross this lane's assignment.

## Integrated gate

The stock contract suite fails at the pinned revision. The check keeps
the nonzero return, test identities and scoped panic output. This
prevents an integrated pass even with identical adapter outcomes.
See evidence.json for the two executions and their difference.
