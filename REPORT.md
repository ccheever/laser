# i2-syntax delivery

[observed] Implemented the available `.lane/common.md` and `.lane/brief.md` in
this worktree, starting from `cda97df`. `.lane/addendum-pass2.md` was absent on
arrival and remained absent at handoff; no pass-two requirements were available.
No other worktrees, branches, machines, or agents were used.

## Delivered

- [observed] Record updates parse as `ExprKind::RecordUpdate { base, fields }`.
  Canonical output is `{ ..base, a: 1, b: 2 }`, with shorthand fields preserved.
  Tests cover nested bases, updates of record fields, literal record fields,
  templates, calls, lists, postfix operations, conditions, and node-ID traversal.
  Unparenthesized updates in conditions produce `E_UNEXPECTED_TOKEN` and parsing
  recovers at the next item.
- [observed] `laser_syntax::assign_forms(&mut File) -> usize` fills only omitted
  forms on `TypeDef::Record`: object in portable, value in systems. It visits
  nested declarations, preserves explicit forms and non-record declarations,
  and is idempotent. Parsing still leaves omitted forms as `None`.
- [observed] `std/prelude.lsr` parses without diagnostics, round-trips, and has
  **zero unmarked records**. Its `#[must_discharge]` attributes and `T: Schema`
  bounds need no additional AST changes. The prelude and fixtures are unchanged.
- [observed] `laser_core::divergence::LEDGER` contains all 29 stable entries,
  including D020–D029 for the checker. The source identifies this as version 1.
  `Diagnostic` carries an optional divergence ID in JSON and human output.
  Tests cover ledger uniqueness, every emitted ID, Laser-form messages, spans,
  recovery, and collection of independent failures.

## Verification

[observed] Commands run on the delivered implementation:

| Command | Result |
|---|---|
| `cargo build --workspace` | Pass |
| `cargo test -p laser-syntax` | Pass: 61 unit tests and 3 integration tests |
| `cargo test -p laser-core` | Pass: 7 unit tests |
| `cargo test -p laser-syntax --test fixtures` | Covered by the crate test above; conformance/example round-trips pass |
| `npm run check` | Pass: caps, 22 caps regressions, issue format, LLP references/metadata |
| `cargo test --workspace` | Fails at the existing Pilot prelude-dispatch test |
| `cargo test --workspace --no-fail-fast` | 328 passed, 3 failed, 1 existing manual performance test ignored |

[observed] All three workspace failures also occur on the untouched starting
revision `cda97df`, verified by archiving its sources into a temporary directory
inside this worktree and running
`cargo test --manifest-path .lane/baseline/Cargo.toml -p laser-pilot -p laser-sema --lib --no-fail-fast prelude`:

1. `laser-pilot`: `eval::call::tests::every_prelude_intrinsic_has_a_dispatch_path`
   encounters `E_UNSUPPORTED` for `clock.timer`.
2. `laser-sema`: `tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser`
   finds the builtin table inconsistent with the rewritten prelude.
3. `laser-sema`: `tests::prelude_cases::parsed_prelude_agrees_in_names_arity_modes_effects`
   unwraps a missing builtin at `tests_prelude.rs:69`.

[observed] The temporary baseline sources were removed. Local verification logs
remain under ignored `.lane/`: `baseline-prelude-tests.log`,
`workspace-tests.log`, `syntax-core-tests.log`, `syntax-tests.log`, and `check.log`.
The workspace suite cannot become fully green until the other lanes implement
the rewritten library contract. No tests were skipped or weakened to hide this.

## Shared interfaces and integration

- [observed] `crates/laser-syntax/src/ast.rs` adds exactly one variant:
  `ExprKind::RecordUpdate { base: Box<Expr>, fields: Vec<FieldInit> }`.
  Its base precedes fields in structural node-ID traversal. There are no changes
  to `TypeDecl`, `FieldInit`, `tables.rs`, or semantic `types.rs`.
- [observed] `forms.rs` and the crate root export `assign_forms`. The CLI lane
  must call it before `print_file`, alongside `assign_ids`; ordinary
  `print_file` preserves the AST supplied to it.
- [observed] `laser-core` exports `pub mod divergence`, containing `Divergence`
  with the requested four public static-string fields and `pub const LEDGER`.
  `Diagnostic` adds `pub divergence: Option<&'static str>`, initialized to
  `None`, and `.with_divergence(id)`. JSON omits the field when unset. Human
  rendering includes `(divergence Dnnn: <Laser form>; <reason>)` when set.
  Any external struct-literal constructors must initialize the new field.
- [observed] `Punct::Semicolon` is a new recovery-only token. Lexing it always
  emits an error; it does not introduce a legal statement separator.
- [observed] Four compile stubs have the exact requested `LANE-STUB` marker:
  `laser-sema/src/check/expr.rs` reports unsupported and returns `Ty::Error`;
  `laser-pilot/src/eval/expr.rs` returns an unsupported trap;
  `laser-cli/src/nodes.rs` and `laser-cli/src/session_names.rs` temporarily omit
  the update's children from their respective traversals.
- [observed] Replace those stubs during integration. Audit downstream walkers
  with existing wildcard arms as well: updates must visit their base, explicit
  field expressions, and shorthand field names for captures/resolution/flow.
  Checker and runtime semantics, CLI `query divergences`, and CLI form-assignment
  wiring remain with their owning lanes. No additional downstream behavior was
  implemented here.

## Diagnostic inventory

[observed] **No new `E_` codes.** Newly targeted syntax diagnostics reuse:

| Code | Divergence IDs |
|---|---|
| `E_UNEXPECTED_CHARACTER` | D001 statement semicolon; D007 trailing-expression semicolon; D018 bare-return semicolon |
| `E_UNEXPECTED_TOKEN` | D002 paths; D003 struct; D004 reference types; D005 if-let; D006 use; D008 macros; D009 restricted visibility; D010 mut parameter; D011 dyn; D012 lifetimes; D019 where bounds |

[observed] The complete syntax diagnostic set remains
`E_UNEXPECTED_CHARACTER`, `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`,
`E_UNTERMINATED_STRING`, `E_BAD_ESCAPE`, `E_LONE_SURROGATE`, `E_BAD_LITERAL`,
and `E_PROFILE_NOT_FIRST`. The two executable record-update stubs emit the
existing `E_UNSUPPORTED`. Ledger-only entries D013–D017 and D020–D029 do not
add parser emissions. Duplicate-ID reporting remains the caller's existing
`E_IDENTITY_DUPLICATE` responsibility.

## Decisions where the brief left details open

- [inferred] An update may have no replacements (`{ ..base }`), may have a
  trailing comma, and uses record-literal comma/newline separators between
  replacement fields. A comma is required between the base and any replacements.
  Newlines/comments after the opening brace do not change update recognition.
- [inferred] The existing parser's restricted expression contexts govern updates
  as they govern record literals, including for-loop iterators, match guards,
  contracts, and provide operands. The printer restores needed parentheses.
- [inferred] D018 takes precedence for `return;`. D007 identifies an expression
  statement immediately before a block's closing brace, ignoring ordinary
  comments/newlines; all other semicolons retain D001. The original character
  diagnostic code is preserved.
- [inferred] Recovery retains a usable item where straightforward: struct fields,
  qualified imports, visibility, reference-type prefixes, parameter modes,
  lifetimes, parenthesized macro arguments, and inline equivalents of where
  bounds. Every such spelling still emits an error. `if let` and unqualified
  `use name` discard the containing item and recover at the next one. Recovered
  ASTs are for diagnostics, not permission to execute invalid source.
- [inferred] `where T: Bound` is distinguished from a valid refinement
  `where predicate` by the following name/colon pair. No new keywords were added;
  Rust-only words are recognized at their relevant syntactic positions.

[observed] Governing context: LLP 0001.018 §3.2 (updates and canonical forms),
LLP 0001.002 §§2, 8.1, 16 (divergences, defaults, grammar), and LLP 0007's
architecture and P1–P15. Foundation is empty; these remain Draft except for
their implemented subsets. No design changes or new process apparatus were
needed beyond the requested ledger and this report.

[observed] Implementation commits: `02f7ef0` (record updates/forms), `22f4f61`
(divergence ledger/diagnostics). This report is delivered by the final commit.
