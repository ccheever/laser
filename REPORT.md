# Lane 1c report — second syntax review

[observed] Completed the assigned parser, printer, and fixture fixes in
`crates/laser-syntax/`. Implementation commit: `a33737d`.
No shared AST shapes, public interfaces, dependencies, or other crates changed.

## Findings and evidence

[observed] Before the fixes, all seven initial regression groups in
`parser/pass2_tests.rs` failed. The fixture-position regression separately failed
because the old comparison accepted `E_UNEXPECTED_TOKEN@1:8` for an error at
line 2, column 8. Every assigned finding was reproduced; none was classified as
not reproducible.

| Finding | Result and regression coverage |
| --- | --- |
| S1 | The printer groups function, view, array, and refined types used as postfix operands or element types. `postfix_types_preserve_grouping` checks `@r`, `where`, and `as newtype`, including nested function effects, views, and arrays. The existing round-trip helper compares the complete AST representation with spans and node IDs erased. |
| S2 / G2 | Generic-refinement closers recognize type suffixes, declaration followers, record ends, and expression postfixes. Delimiter-aware lookahead distinguishes block/parenthesized operands from function bodies/calls. Covered by `refinement_type_followers`, `refinement_block_operands_and_function_bodies`, and `refinement_ambiguities_preserve_predicates_and_initializers`. |
| S3 / G3 | `>=` reaches `close_type` as a closer plus assignment after an existing comparison or when there is no later closer for the operator interpretation. Actual `>=` predicates still parse. `refinement_closer_splits_assignment` compares grouped, ungrouped, nested-generic, comparison, and shift cases with explicitly grouped types and spaced assignments. Initializer comparisons and grouped operands have additional AST-equivalence coverage. |
| S4 | Recovery checks brace balance before using a column-one fallback. Balanced impl, trait, and resource containers cannot promote their members. `balanced_containers_do_not_promote_column_one_members` checks both indentation styles, the colliding top-level name, and an independent later error. Existing missing-brace recovery tests still pass. |
| G1 | Classification skips newlines before inspecting the follower of `>` or `>>`; actual operators retain their operand continuation. Tests cover `>`, `>>`, and `>=`, nested generics, block operands, and consecutive record fields. |
| G4 | Cast detection follows `return` and `break` values. `provide_control_flow_casts_preserve_grouping` covers return, break, and labelled break, preserving the cast and provision binding through AST round trips. |
| G5 | Negative fixtures compare diagnostic codes and optional `@line:col` against the diagnostic start span through `SourceMap`. Tests reject incorrect lines and columns, preserve code-only expectations, and check Unicode scalar columns and multiple errors. The existing exact-position conformance fixture passes. |

[observed] The stronger equivalence tests also exposed generic stop tokens leaking
into grouped types and function-type parameter lists. Those delimiters now
suspend the enclosing expression stops, as expression parentheses already did.

## Validation

[observed] These commands succeeded on this worktree:

- `cargo fmt --package laser-syntax`
- `cargo build --workspace`
- `cargo test -p laser-syntax`: 51 unit tests and 3 integration tests passed.
- `cargo test --workspace`: 269 tests passed, zero failures; the existing
  `warm_check_and_session_evaluation` manual performance test remains ignored.
- `npm run check`: all checks passed, including 22 caps regression tests and
  LLP validation (117 documents, 230 references, zero errors or unchecked refs).
- `git diff --check`

[observed] Ten regression tests were added: eight syntax unit tests and two
fixture tests. The workspace run includes the conformance/example round-trip
runner and the tests in the other crates; there are no unrelated failures to
hand off. Every Rust source remains below the 1,500-line cap.

## Decisions and integration

[inferred] The grammar sketch leaves the following parsing/layout choices
implicit. This implementation makes them explicit without changing the AST:

- Complex type operands are consistently parenthesized. Formatting can add
  parentheses to existing files; repeated formatting is stable and preserves
  AST structure.
- Type-argument parsing records whether it serves a type path or an expression
  path. Expression postfixes/operators are followers in the latter context.
  Ambiguous block, parenthesis, and prefix-operator followers stay in the
  predicate when delimiter-aware lookahead finds a later generic closer.
- Generic `>=` splitting takes priority over a forbidden chained comparison.
  Otherwise a later closer favors the comparison interpretation. Parenthesized
  types and function-type parameters establish their own delimiter scope.
- Recovery keeps the existing per-top-level-item granularity: a malformed
  balanced container is discarded as a whole, while later top-level items are
  retained. The missing-brace fallback applies only when every enclosing brace
  at the candidate boundary is unmatched.
- Fixture `@line:col` denotes the start of the diagnostic span, using the core
  one-based Unicode-scalar position convention. Headers without positions keep
  their code-only comparison.

[observed] No requested fix is missing or stubbed. The pass-2 addendum's runtime,
sema, and prelude changes require no additional syntax interface change here.
Integrate the lane commits normally; no cross-lane stub replacement is needed.

## Diagnostic codes

[observed] No codes were introduced or renamed. The syntax crate emits:
`E_UNEXPECTED_CHARACTER`, `E_UNTERMINATED_STRING`, `E_BAD_ESCAPE`,
`E_LONE_SURROGATE`, `E_BAD_LITERAL`, `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`,
and `E_PROFILE_NOT_FIRST`. Recovery continues to use `E_UNEXPECTED_TOKEN`;
false duplicate definitions were a downstream consequence of promoted members,
not a syntax diagnostic added here.

## Governing context

[observed] Scope: `crates/laser-syntax/`, especially parser boundaries, canonical
printing, and fixture diagnostics. `llp/foundation/` is empty. The governing
documents remain Draft in `llp/current/`: LLP 0000 (repository vocabulary),
LLP 0007 (implemented architecture and acceptance list), LLP 0001.002
(language grammar), and LLP 0001.003 (tool and diagnostic contract).

[observed] Active constraints and rationale were read from
`LLP 0007#architecture` and `#acceptance-list` (recover independent items;
preserve parsed structure through formatting),
`LLP 0001.002#2-lexical-structure`, `#45-functions-closures-and-effects`, and
`#16-grammar-sketch` (continuations, effect-row ownership, and grouping), and
`LLP 0001.003#21-the-diagnostic-record` (stable codes and source positions).
Existing references resolve. The open risk is the grammar sketch's ambiguity
between predicate operators and generic delimiters; the decisions above and
regressions pin this lane's treatment. No LLP edit or additional process
artifact is needed for these implementation corrections. Orientation hand-off:
none.
