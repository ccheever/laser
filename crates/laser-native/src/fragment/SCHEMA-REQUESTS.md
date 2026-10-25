# Producer schema integration

[observed] Integrated on sc-fragint, 2026-10-24: the final local A schema,
`Config`, `entryStart`, `run`, and `observeResult` elaborate and execute the
regenerated lexer. `checkAccess` is now unconditional; the initial-schema
fallback is removed. Static calls accumulate buffer parameters once while
retaining constant descriptors; semantic tests pass 117/117. The scalar gate
passes 28/28 ports and 32/32 projected goldens, zero unknown/divergent.
Sources: `FragmentV1Check.lean`, `FragmentV1Tests.lean`,
`showcase/lexer/fragment/NOTES.md` (S2 integration record).
The initial integration findings below remain as history; the annotation
preparation restriction and unpinned lanes remain current limitations.

[observed] Initial schema snapshot: lane A's interface change log
2026-10-24T23:09:41Z. The three supplied schema/example/interface files are
unchanged by lane B. Governing source: `showcase/FRAGMENT.md` §§2–4, 6.

- [observed] A's read-only sibling interface added `Stmt.checkAccess` at
  2026-10-24T23:13:44Z (timestamp corrected in A's log). B's initial snapshot lacks it. The printer detects the
  constructor in the local schema and emits the full target-field access
  check before RHS preparation when available. With the initial schema it
  prints the target index/range check before the RHS and per-field access
  checks on stores. [inferred] The entry's disjoint, writable, nonwrapping
  regions make these sufficient on contract-valid entries, but full failure
  ordering on malformed entry descriptors requires A's updated constructor.
  Integration: replace the snapshot from A, rebuild and regenerate; B does
  not edit the supplied schema.
- [observed] The initial interface names `run program fuel config` and
  outcomes, but omits concrete `Config`/initialization/observation helpers.
  B read A's in-progress `FragmentV1Exec.lean`, `FragmentV1Check.lean` and
  `FragmentV1Relation.lean` read-only to target `entryStart`, `EntryInput`,
  `run`, `observeResult` and `Observation.visible`. These modules must be merged
  from A before execution here. No opaque host lexing callback is needed.
- [inferred] `frameBytes = 0` is the explicit uninstantiated S3 frame-area
  parameter. No stack or machine allocation claim follows from S2 printing.
- [observed] No lane bridge constant or equivalence lemma has been supplied
  to B. Output records `lanes unpinned`; no name-only primitive fold occurs.
- [observed] At 2026-10-24T23:28Z, a temporary, read-only-source integration
  copy of A's evaluator/checker rejected the full generated program with
  `repeated buffer parameter` before execution. `FragmentV1Check.checkStmt`
  constructs a callee using `staticFrame` (already containing parameter
  descriptors), then `staticArgs` dispatches buffer arguments through
  `prepareArg`, which rejects those same parameter names as repeats.
  [inferred] Clear parameter descriptors before accumulating checked buffer
  arguments (retain global constants), or implement the static buffer check
  separately. This is an A integration fix, not a reason to bypass validation
  in the delivered runner. B exercises further integration with a corrected
  temporary copy; the local supplied files remain unchanged.
- [observed] The schema's `Clause` and loop rank contain pure expressions
  without statement preparation. [inferred] General pure calls, memory reads,
  and expression blocks in annotations need an additional preparation interface
  to preserve eager evaluation and source checks. B accepts scalar literals,
  locals/fields, operators, casts and buffer len in clauses, checking their
  arithmetic safety as annotation clauses. It rejects other annotation forms
  with `E_FRAGMENT_BOUND` and a rewrite to explicit scalar loop state. The
  complete lexer uses the supported forms. No unproved bound is assumed.
