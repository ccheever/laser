# Lane 2d report

## Change

[observed] `ownership.rs` already preserves all closure origins through `if`,
`match`, block results, aliases, and `.clone()`. The missing step was checking
those origins at suspension. `check/expr.rs` now checks in-scope, unmoved closure
bindings after evaluating and consuming an await operand. The ownership helper
sorts and deduplicates their origins and uses the existing recursive escape
traversal, retaining every branch alternative and nested closure capture.
Aliases produce no duplicate diagnostics for the same closure at one await.

[observed] Three regression tests in `tests_review.rs` cover the reported case,
both view names across `if`/`match`/nested joins, aliases and nested captures,
return escapes, local nonescaping closures, owned captures, and ended scopes.
The original regression failed before the fix with only `E_UNSUPPORTED`.
The conformance fixture now matches its header, so its unverified marker and
obsolete defect note were removed.

## Validation

[observed] These commands passed in this worktree:

- `cargo build --workspace`
- `cargo test -p laser-sema --quiet`: 92 passed.
- `cargo test --workspace --quiet`: 259 passed; one existing manual performance
  measurement ignored.
- `cargo test -p laser-cli --test conformance`: 8 passed, including the branch
  closure diagnostic assertion and the conformance corpus.
- `./target/debug/laser test .lane/sub-pos --human`: 10 passed.
- `./target/debug/laser test examples/key_encoder --human`: 4 passed.
- `npm run check`: budgets, 22 caps regression tests, issue formatting, and LLP
  references/metadata passed.
- `git diff --check` and `rustfmt --edition 2024 --check` on the three changed
  sema files passed.

[observed] `./target/debug/laser check tests/conformance/views/unsupported_analysis.lsr --human`
returns the expected exit status 1, with exactly `E_CLOSURE_CAPTURES_VIEW`
naming `xs` and `E_UNSUPPORTED` naming `view-across-await`.

[observed] `cargo fmt` ran; its unrelated formatting changes to `laser-core`
were reverted to respect lane ownership. The changed sema files are formatted.

## Diagnostics and decisions

[observed] No new diagnostic codes or shared interface changes. The new await
check reuses `E_CLOSURE_CAPTURES_VIEW` and the existing escape traversal's
`E_REGION_ESCAPE` checks. The existing `E_UNSUPPORTED` view-across-await report
remains in place.

[inferred] Use the existing conservative lexical-scope and moved-binding model
at suspension, rather than introduce last-use liveness analysis. Sort origins
for deterministic diagnostic order and share one traversal visited set per await.
No language-design change or LLP update is needed: this implements
LLP 0001.002 §8.3 within LLP 0007's existing unsupported-analysis boundary.

## Integration and limitations

[observed] No stubs or added dependencies. General closure escape and
view-across-await analysis remain labelled unsupported; this patch does not
claim general liveness or control-flow assignment analysis. Changes are confined
to `laser-sema`, the explicitly assigned fixture, and this report.

[observed] `.lane/addendum-pass2.md` was absent from this worktree, and a search
found no alternate addendum. Work followed `.lane/common.md` and `.lane/brief.md`.
