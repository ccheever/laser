# Lane i2-sema report — 2026-10-21

## Scope and inputs

[observed] Read `.lane/common.md`, then `.lane/brief.md`. The requested
`.lane/addendum-pass2.md` does not exist in this checkout (checked again at
handoff), so no pass-2 addendum instructions could be applied. All tracked
changes are in `crates/laser-sema/` and this authorized report. No agents,
other worktrees, other branches, pushes, or external dependencies were used.

[observed] Governing context: `llp/foundation/` is empty; the covering documents
remain Draft in `llp/current/`. Read LLP 0000, LLP 0001.018 §§2–3 and §6,
the requested language-spec amendment diff, `std/prelude.lsr`, and LLP 0007
P1–P15. The relevant constraints are LLP 0001.018#32-lexical-structure-and-grammar
(callbacks/update), #34-functions-generics-and-dispatch (bounded inference),
#36-resources-outcomes-and-obligations, and LLP 0001.002#44-refinements,
#5-expressions-and-statements, #12-tests-contracts-and-examples, and
#13-data-and-schemas. Existing behavior governs outside the assigned amendments.
No LLP or process apparatus was added. Orientation handoff: none; integration
must resolve the shared-interface stubs below.

## What works and validation

[observed] Commands on the final implementation:

- `cargo fmt -p laser-sema`: completed; only the owned crate was formatted.
- `cargo build --workspace`: passed, zero external crates.
- `cargo test -p laser-sema`: **134 passed**, plus passing doc tests.
- Both `builtin_intrinsics_mirror_contract_without_parser` and
  `parsed_prelude_agrees_in_names_arity_modes_effects` pass. The latter normalizes
  omitted unit callback returns (`fn(T)` versus `fn(T) -> ()`).
- `./target/debug/laser check examples/key_encoder`: zero errors/warnings.
- A deterministic local scan ran `laser check` separately on all **73** `.lsr`
  files in `examples/` and `tests/conformance/`: no `E_INFERENCE_BUDGET`.
  This checks budget headroom, not acceptance of intentional negative fixtures.
- `npm run check`: passed, including 22 caps regressions and LLP validation.
- `git diff --check`: passed.

[observed] The checker mirrors every new prelude intrinsic and type, including
six-field Caps, origin-bound HTTP, accountable outcomes, all collection and
numeric/string additions, filesystem capabilities, JSON signatures, and Schema
bounds. The old Net.fetch and Request.url are removed. Map/Set key bounds are
Ord; HashMap/HashSet require Hash + Eq. Hashed collections have the same move,
structural trait, iteration typing, and index-place policies as their ordered
counterparts. Runtime iteration ordering remains Pilot's responsibility.

[observed] Added regressions cover statement/tail/arm discards and applying their
rewrites; borrowed/owned callbacks through aliases, clones, branches, reassignment,
stores, and nested captures; the record-update checker hook; nominal construction,
extraction, traits and conversion rejection; refinement purity/termination and
immutable inputs; contracts, todo, snapshots and ownership; per-item inference
fuel; obligation payloads, tuple positions, discharges, propagation and lossy
helpers; Schema member eligibility; new capabilities; and divergence hints.
Existing tests affected by the new contract were migrated to `let _ = …` or
`own` rather than weakening their assertions.

## Shared interfaces for integration

[observed] Only `laser-sema/src/tables.rs` changed among the named shared interface
files. `laser-core`, `ast.rs`, and `types.rs` were not edited. Additions to Tables:

| Field | Shape | Consumer meaning |
|---|---|---|
| `record_updates` | `HashMap<NodeId, DefId>` | Update expression → nominal record definition |
| `refinements` | `HashMap<DefId, NodeId>` | Nominal refinement definition → predicate expression |
| `newtype_inners` | `HashMap<DefId, Ty>` | Wrapper definition → inner type template, substituted using its generics |
| `contracts` | `HashMap<DefId, Contract>` | Function definition → assertion/snapshot nodes |
| `must_discharge` | `HashSet<DefId>` | Contains builtin Unresolved; ordinary close/using cannot discharge it |

`Contract` is public in `tables` and has exactly:

```rust
pub struct Contract {
    pub requires: Vec<NodeId>,
    pub ensures: Vec<NodeId>,
    pub olds: Vec<NodeId>,
}
```

[observed] `olds` identifies the **old(e) call expression**, not just `e`.
Evaluate its argument at entry, cache it by the call NodeId, then substitute the
cached value when evaluating ensures. `old` is handled specially by sema and
has no normal callable resolution. `requires`/`ensures` retain source order.
The synthetic `result` binding is a DefKind::Param with parent = the function,
name = `result`, node = None, and the function return type. Its references
resolve normally. Refinement `self` is similarly a synthetic parameter with
parent = the nominal type and type = Inner. These entries let Pilot bind the
same identities that expression resolutions use.

[observed] Nominal declarations now have DefKind::Newtype or Refinement, form
Value, and an Adt type distinct from Inner. Their associated FnSigs use builtin
names `newtype.new`, `newtype.try_new`, and `newtype.inner`; the declaring parent
identifies the wrapper. `new` contributes trap for refinements; `try_new` does
not. Copyability and Eq/Ord/Hash/Clone/Debug/Display follow the inner type.
See the ownership-mode decision below before implementing these intrinsics.

[observed] ClosureInfo.escaping now follows retention: passing to a borrowed
callback does not escape; own, stores, or returns do. Borrowed callback parameter
nodes also have a synthetic ClosureInfo containing a View capture of the
parameter, which lets existing alias/branch/capture provenance preserve the
restriction. These parameter entries are provenance facts, not executable
closure ASTs. Pilot should instantiate closures from expression nodes, not by
iterating every ClosureInfo entry.

## Missing shared changes / explicit stubs

[observed] Two shared changes are absent from this lane's base, as anticipated
by the brief:

1. **RecordUpdate AST.** `check/expr.rs` has the `LANE-STUB` integration point.
   Once the syntax variant lands, add its arm calling
   `self.record_update(e, base, fields, expected.as_ref())`. The implemented
   checker hook in `check/amendments.rs` is tested directly for value/object/
   frozen records, base borrowing, type/field errors, and
   Clone requirements only on omitted fields. It records `record_updates` and
   accounts for cloning/allocation. Source record updates cannot be parsed or
   checked end to end until this arm and the syntax lane land.
2. **Diagnostic.divergence / ledger.** Core has neither field nor ledger here.
   `divergence_hint` uses the requested literal IDs in related diagnostic notes,
   under `LANE-STUB`; replace that note with the structured core field on merge.
   Covered mappings: Vec D020; String/str D021; usize D022; Rc/Arc D024;
   println D008; Box-related E_NO_METHOD/E_NOT_CALLABLE D025; i32/i64 numeric
   mismatch D026; resource unclosed D028; discarded Result/Option D029.
   Rust `::` spelling itself must be diagnosed by syntax: the current AST
   paths do not retain separator spelling. D025 is ready for matching checker
   errors but is not claimed as an end-to-end `Box::new` parser diagnostic.

[observed] Pilot/runtime implementation is outside this lane. `E_CONTRACT` and
`E_REFINEMENT` are required runtime trap codes, **not checker-emitted codes**;
this lane records their conditions, effects, and expression identities. JSON
codec execution and runtime collection ordering are likewise other lanes' work.
No runtime behavior for newly registered intrinsics is claimed on this base.

## Decisions and limits

[inferred] Decisions taken in the gaps, for orchestrator review:

- **P16 hook:** update borrows the base and constructs an owned record of the
  same nominal definition; omitted noncopyable fields add alloc for cloning,
  and object/frozen construction adds alloc. Capabilities/resources cannot be
  used as ordinary record-update bases.
- **P17 noncopyable ownership:** the brief's default-mode constructor/extractor
  spelling cannot preserve a unique noncopyable owner while keeping the stated
  empty effect rows. For noncopyable inner representations, synthesized `new`
  and `try_new` take Own and `inner` has an Own receiver. Copyable inners retain
  the requested default modes. This is an explicit signature-mode departure:
  it avoids hidden cloning/allocation and prevents resource duplication. No
  `std/prelude.lsr` signature was changed. Pilot must honor these FnSig modes.
- Refinement totality is conservative: reject effects, capability requirements,
  reachable while/loop constructs, recursive call cycles, Never-returning
  callees, and mutable/object/capability-bearing inputs. There is no termination
  prover; even a terminating while loop is rejected in a refinement dependency.
  Arithmetic with trap effects fails the effect-free rule.
- Contracts contribute trap, and a noncopyable `old(e)` needs Clone and adds
  alloc. Snapshots reject views and nested old. Contract checks borrow parameters
  and result read-only; consuming/mutating them cannot invalidate the real body
  or return. This uses existing ownership diagnostics. A copyable old snapshot
  is a value/handle copy, not an implicit deep clone.
- The budget is **100,000** deterministic expression/relation work units per
  item, with a test-only override. Exhaustion reports E_INFERENCE_BUDGET and
  leaves unknown nodes unchecked; it does not widen types. It resets between
  items; signature/effect fixpoint analysis is not charged as body inference.
- Ordinary bound Option/Result values still may be dropped, per the brief's
  limited discard rule. Accountable payloads remain obligations through bindings
  and aggregates, and `let _` cannot discharge them. Lossy result projections,
  clear operations, collision constructors, and unused fallback values are
  rejected when they can erase Unresolved. Collection iteration borrows elements
  and cannot duplicate/discharge the original element owner.
- `?` preserves the exact Result error type; it does not synthesize conversion
  into a different enclosing enum. Propagating OpError to an incompatible error
  family reports E_INVALID_TRY.
- Schema requires the stated structural member set, an eligible value/frozen
  form or enum, and a derive on nested user types. Integer-keyed Map, HashMap,
  capabilities, views/functions/resources/Handle/Frozen wrappers fail Schema.
  Generic declarations require their corresponding explicit bounds.

## Subscription migration and integration order

[observed] The precise oracle command is:

```sh
./target/debug/laser check examples/subscription/client.lsr examples/subscription/tests.lsr
```

It currently reports 25 errors: 18 E_RESULT_DISCARDED, one E_CANNOT_INFER, two
E_MISSING_FIELD, three E_UNKNOWN_FIELD, and one E_NO_METHOD. The removed fetch
method is E_NO_METHOD on this AST path,
not the E_UNRESOLVED_NAME predicted in the brief. Request.url must become
origin/path. The other unknown-field/inference messages cascade from the old
network call. Explicitly handle or discard the previously unused fallible
results. Checking the entire directory also collects intentional negative
fixtures and duplicate entry points; it is not the oracle-only check.

[inferred] Integrate the syntax/core changes and wire the two stubs, then the
Pilot/JSON implementations using these tables, then the corpus migration.
Add the checker warning/error why pages in the CLI/corpus lane and update
its diagnostic inventory. Re-run workspace tests and the conformance corpus
only after those coordinated changes; this report's passing suite is the
owned crate's suite, not an unclaimed workspace runtime acceptance result.

## Diagnostic vocabulary

[observed] Newly emitted here: **E_RESULT_DISCARDED**, **E_INFERENCE_BUDGET**,
**W_CONTRACT_ASSERTED_NOT_PROVED**. Refinement validation uses E_TYPE_MISMATCH;
record updates use existing field/type/bound codes; obligation violations use
E_RESOURCE_UNCLOSED. E_CONTRACT/E_REFINEMENT belong to Pilot as above.

[observed] Complete checker diagnostic vocabulary in the resulting source:

E_AMBIENT_AUTHORITY, E_ARITY, E_ASSIGN_IMMUTABLE, E_AWAIT_OUTSIDE_ASYNC,
E_BREAK_OUTSIDE_LOOP, E_CANNOT_INFER, E_CAPABILITY_NOT_PROVIDED,
E_CLOSURE_CAPTURES_VIEW, E_DUPLICATE_DEFINITION, E_EFFECT_NOT_DECLARED,
E_FORGED_CAPABILITY, E_IMPLICIT_CONVERSION, E_INFERENCE_BUDGET, E_INVALID_TRY,
E_MISSING_BOUND, E_MISSING_FIELD, E_MOVE_OUT_OF_PLACE, E_NONEXHAUSTIVE_MATCH,
E_NOT_CALLABLE, E_NO_METHOD, E_OBJECT_IN_FROZEN, E_PRIVATE_ITEM, E_REGION_ESCAPE,
E_RESOURCE_IN_OBJECT, E_RESOURCE_IN_REGION, E_RESOURCE_UNCLOSED,
E_RESULT_DISCARDED, E_SHADOW_SAME_BLOCK, E_TYPE_MISMATCH, E_UNKNOWN_FIELD,
E_UNRESOLVED_NAME, E_UNSUPPORTED, E_USE_AFTER_MOVE, E_VIEW_STORED,
W_CONTRACT_ASSERTED_NOT_PROVED.

[observed] Checkpoint commit: `69c5079` (prelude and primary checker amendments).
The final commit contains the ownership review fixes, extra regressions, and
this report.
