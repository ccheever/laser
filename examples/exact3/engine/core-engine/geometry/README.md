# Geometry replay

These six files contain 72 source tests in layout_env_1245. Four sibling
modules belong to viewport. Their eleven tests appear in the full
integration target and do not enter this ledger. Two assigned cases
require exact_native and two require exact_canvas_images.

Run `./check.sh` from this directory with the parent environment.
The pinned original target runs in both configurations, followed by
the same tests with the viewport group's K adapter. The test target
is unchanged. The default configuration here enables the development
feature for layout counters. The native configuration adds exact_native,
exact_typography and exact_canvas_images.

The separate capture borrows viewport's observer and transport. Each
row records the test, operation, input, old state, verdict, new state,
layout counters and two results of the pinned sample function. Owner
calls carry the owner report and sample the old window for the first
dimensions. The second sample always uses the committed state. The
test driver compares dimension results under laser test and on Wasm.
The adapted capture must reproduce every byte of both traces, including
the refusal, ordering and publication fields.

Six cases never invoke CoreEngine. The owners case has a separate
attribute replay using contract/lower's existing K. The two root
cases use the local scalar expression and handler placement providers
in join.list. See [research.md](research.md) for their limits.
The inspector cases compare the selected routes and the plan decoder's
handling of invalid references. The grouped case checks class origins
and the exact shorthand refusal with the lowerer's K modules. Each
direct replay also requires an intentionally incorrect change to fail.
The roster removes one case only after its complete direct replay.

For changes to the local providers or their tests, run
`./mutations.sh env_ops root` with only the changed names. Review
the TSV files in CARGO_TARGET_DIR/core-engine/geometry/mutations.
Document equivalents in mutation-survivors.tsv, then copy the
reviewed tables to oracle/mutations and record their hashes with
`python3 -B oracle/audit.py oracle/mutations > oracle/mutations.json`.
The regular check audits the recorded inputs and results.
