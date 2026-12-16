# Forma edit audit response

The review of 31a620780c found gaps in the tests. All ten coverage
rows remain partial. The five source files have rung 2 checks and the
five Rust integration files remain at rung 0. The previous round is
preserved in [PRIOR-AUDIT-RESPONSE.md](PRIOR-AUDIT-RESPONSE.md).

## F1. Restores outside the snapshot

The previous missing operation stopped the planner before the test
could detect a missing restore. The new cases in oracle/plan_guards.lsrk
check the exact bytes for a snapshot containing a.contract and a restore
on b.contract, and for an edit on a.contract with a restore on
gone.contract. The first emits only (0,0). The second emits (0,0) and
(2,0). A restore that matches the snapshot still emits tag 3.
Two missing operations emit one tag 4. These tests reject B and A,
including the extra step that the Rust consumer previously ignored.

## F2. Removing the last parameter under a colon header

The new C.a projection in oracle/params.jsonl includes a params:
header and a view: block. Removing the parameter removes the header
and retains the view. The same operation under a plain params header
also succeeds. Mutation E fails the colon case. The expected bytes
come from the pinned remove body, via oracle/projection.py. The harness
supplies the declaration list where the source parser would return it.

## F3. Component boundaries

When C has a member but no view and D starts at the same indent, the
Rust answer says C has no view to put params before. Mutation C takes
D's view and fails the new case. The nonbreaking-space case checks
the distinction between trimming for code and counting ASCII spaces
for indentation. A view: within C accepts the edit. oracle/edit_sweep.rs
also compares one million projected adds and one million removals,
including every result byte and every refusal message.

The focused unchanged Wasm runs passed before applying the reviewer's
changes. A, B, C and E first failed at vectors 4, 3, 37 and 36 in
their respective plan or parameter groups. All four are in the
directed check. D, F and H retain the existing projection, retention
and payload checks. G removes a guard that is necessarily true after
the component header. See mutation-survivors.tsv.

## F4. Group rerun and adapter controls

The review machine exhausted its free space during compilation. Here
the offline, locked group run passed the nine boundary tests and
all 82 linked cases. It compared the generated operation, wire,
line and projected editor cases with pinned Rust. Both skip and
post-call replacement controls run for every binding. The harness
checks that each intended call is observed before altering its
result. An adapter that simply returns the Rust answer cannot satisfy
the required hit set.

## Input limits and ownership

* The planner uses bounded byte loans for oversized path tables. It
  compares all equal-length candidates in K, including fragments split
  within a Unicode scalar. The resulting keys preserve equality and the
  .contract suffix. Original paths remain available for diagnostics and
  output. The diff header uses two expansion slots for a long path.
  The stock probe checks matching and differing tails, the complete
  diff digest and embedded NULs.
* History continuation now returns a Result and propagates a trap
  or unexpected status through read. A nonpositive status cannot be
  interpreted as a valid line number. Adapter growth caps at the
  binding limit. This is not evidence for arbitrary 4 GiB syntax,
  string or history packets. Aggregate counts, backing allocation and
  other whole-buffer projections remain limits of this partial adapter.
* Rust reads package.json, decodes JSON and visits ancestors. The K
  field query tests whether name is a string. The probe covers empty and
  nonempty strings, a number, an absent key and malformed JSON.
* The published CLI lowerer now supplies style expansion, admission
  and lookup for selected sites, parameter resolution and fold-source
  selection. The provider replay checks control roles separately.
  Contract parsing, formatting, loading and checked compilation still
  need the providers listed in [BLOCKERS.md](BLOCKERS.md).

## Reproduction

Run `./check.sh` with the compiler, Lean checker, toolchain pins,
scratch directories and RUST_TREE provided by the environment.
`./check.sh --k-only` unsets the Rust tree and replays committed data.
The latest base snapshot is compared byte for byte. The default gate
uses exit 2 for stock failures reproduced by the adapters, and exit 1
for a discrepancy or an incomplete comparison.
