# Lane 1b: syntax review fixes

[observed] All nine review items in `.lane/brief.md` reproduced and are fixed in
`crates/laser-syntax/`. The ten new regression tests initially failed against
the original implementation, then passed after the fixes. Implementation commit:
`f7bb2fc`. Starting revision: `94d44bc43f5ba40b32c48e851752fa249c7854ef`.

## Review disposition

[observed] Regression tests live in `src/parser/review_tests.rs`, under the
`parser::review_tests::` test prefix. Each round-trip assertion checks both
canonical spelling and the complete AST structure with spans/node IDs erased.

| Item | Result | Regression test and evidence |
|---|---|---|
| 1. Range precedence and non-associativity | Fixed | `range_precedence` checks both range operators below both boolean operators. `comparisons_and_ranges_are_non_associative` rejects every pair of comparison operators and every pair of range operators without grouping, while preserving explicitly grouped trees. Corrected the existing `precedence_and_await_propagation` expectation. |
| 2. Recovery after an unclosed brace | Fixed | `recovery_after_an_unclosed_brace` retains every requested item kind at column one, later independent diagnostics, and the final valid function. It checks one unclosed-brace diagnostic and rejects indented members as top-level recovery boundaries. |
| 3. `provide` with a record operand | Fixed | `provide_with_a_record_operand` checks direct records, binary expressions, field/method access, await, casts, call arguments, and return/break operands. The printer preserves the necessary grouping. |
| 4. Identity duplicates after a rename | Fixed | `identity_duplicates_after_a_rename` reproduces the supplied `19c278c97bb3` collision, then checks both item orders, identities inside impl/trait/resource members, an occupied first retry, deterministic assignment, preservation, and idempotence. |
| 5. Continuation after keyword operators | Fixed | `continuation_after_keyword_operators` checks newlines after `as` and `await`, await/try binding, and separate following statements after `return`, `break`, and `continue`. |
| 6. Effect-row binding on function return types | Fixed | `effect_row_binding_on_fn_typed_return_types` preserves the existing declaration-row default and checks independent inner/outer rows with grouping, function-type returns, a view of a function type, and the distinction between `(T)`, `(T,)`, and `()`. The binding rule is documented in `parser/types.rs`. |
| 7. Refinements inside type arguments | Fixed | `refinements_inside_type_arguments` checks unparenthesized `>`, `>=`, and `>>` predicates, nested generic closers, multiple type arguments, parameters, returns, assignments, and a following outer refinement. |
| 8. Parenthesized pattern grouping | Fixed | `parenthesized_pattern_is_grouping` checks `(Some(y))`, canonical `let a = 1` from `let (a) = 1`, and unchanged single-element/empty tuple patterns. |
| 9. Profile position | Fixed | `profile_position_before_item_attributes` diagnoses `derive` followed by `profile` with `E_PROFILE_NOT_FIRST`, retains the item, and accepts the correct order. |

[observed] No review item was classified as not reproducible. The uppercase
constructor/binding pattern heuristic was left unchanged.

## Verification

[observed] These commands pass:

- `cargo build`
- `cargo build --workspace`
- `cargo test -p laser-syntax`: 43 unit tests plus the fixture integration test.
- `cargo test -p laser-syntax --test fixtures`: all discovered conformance and
  example sources satisfy the fixture parser/formatter checks.
- `cargo fmt -p laser-syntax -- --check`
- `npm run check`: budget checks, all 22 caps regression tests, issue validation,
  and LLP references/metadata validation.
- `git diff --check`

[observed] `cargo test --workspace` fails in the existing sema test
`tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser`.
`cargo test --workspace --no-fail-fast` runs the remaining targets and confirms
112 tests pass, one fails, and one is ignored. The failure is that
`std/prelude.lsr` declares `trace.notify` and `trace.census`, while sema's builtin
table does not register them. This is the pass-2 integration work assigned to
the sema lane, not a parser failure.

[observed] The failing test calls `builtins::register` and extracts intrinsic
names directly from the prelude text; it does not call the syntax parser.
`crates/laser-sema/` and `std/prelude.lsr` have no changes from the starting
revision. Evidence is in `crates/laser-sema/src/tests_prelude.rs:3` and
`std/prelude.lsr:350`. The ignored sema test
`parsed_prelude_agrees_in_names_arity_modes_effects` still has its old
"parser is a todo stub" ignore reason; the integrator should revisit it after
the prelude/table integration is complete.

## Diagnostic codes

[observed] No new diagnostic codes were added. The changed paths use
`E_UNEXPECTED_TOKEN` for chained operators and unclosed-brace recovery, and
`E_PROFILE_NOT_FIRST` for misplaced profiles.

[observed] The complete lexer/parser code inventory remains:

- `E_UNEXPECTED_CHARACTER`
- `E_UNTERMINATED_STRING`
- `E_BAD_ESCAPE`
- `E_LONE_SURROGATE`
- `E_BAD_LITERAL`
- `E_UNEXPECTED_TOKEN`
- `E_UNEXPECTED_EOF`
- `E_PROFILE_NOT_FIRST`

[observed] `duplicate_ids` returns duplicate spans and values for its caller to
emit `E_IDENTITY_DUPLICATE`; `assign_ids` itself emits no diagnostics. Existing
duplicate identities are preserved, not silently reassigned.

## Implementation choices and integration

[inferred] The following local choices fill in details left open by the sketch
and the brief; they do not change the shared AST contract:

- Non-associative operator tracking belongs to each Pratt-parser invocation.
  Explicit parentheses start a new invocation, so no grouping AST variant is
  needed. Ranges use binding power 1, below logical OR at 2.
- Recovery emits one unclosed-brace diagnostic per abandoned item at its
  outermost unmatched opening brace, with the resumed item as a related span.
  The original syntax error remains visible. An open-brace recovery fence must
  be at column one; ordinary depth-zero recovery still allows indentation.
  `async fn` and doc comments retain their existing item-start support, while
  `value`/`object`/`frozen` require `type` and `#` requires `[`.
- Identity generation keeps the existing initial hash input. On a collision,
  it appends NUL plus a decimal retry count starting at 1 and rehashes. The
  reserved set includes all existing identities in the file and its members,
  plus identities generated during this assignment.
- Refinement parsing uses the brief's follower-token rule for `>` and applies
  the same distinction to `>>`, allowing both shifts and nested closers.
  `>=` is never a closer within a refinement predicate. Existing splitting of
  compact generic annotations such as `List<T>=...` outside predicates remains.
- `(T)` and `(pat)` reuse the inner kind and retain the outer source span;
  only a comma makes a single-element tuple. Return-type formatting protects
  effect rows inside function types, including array/view wrappers.

[observed] No AST shapes, public interfaces, dependencies, other crates, prelude
signatures, or LLP documents changed. No stubs were added, and no assigned
syntax fix remains missing. The pass-2 runtime, scheduler, retention, and sema
amendments remain with their owning lanes. The only unmet whole-workspace
acceptance condition is the sema/prelude test failure described above.

[observed] Governing context: foundation is empty; current Draft LLPs 0007
(`architecture`, `acceptance-list`), 0001.002 (§§2, 3.2, 4.5, 5, 16), and
0001.003 (§2.1) cover the changes. Existing references remain valid. No separate
design document or process apparatus is needed; the requested effect-row
clarification is kept beside its parser. LLP hand-off: none.
