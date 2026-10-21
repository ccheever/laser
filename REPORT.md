# Lane 1: syntax implementation

[observed] Implemented the lexer, recovering parser, canonical printer, preorder
node numbering, and stable item identity assignment in `crates/laser-syntax`.
No dependencies or other lanes' implementation files changed. No syntax stubs
remain.

## Verification

[observed] These commands pass:

- `cargo fmt -p laser-syntax -- --check`
- `cargo build --workspace` (the workspace's default build is the same set)
- `cargo test -p laser-syntax`: 33 unit tests and one fixture-discovery test.
- `npm --prefix target/lane1-check run check`: the normal repository gate on a
  staged snapshot of the delivery, including all new source files. The snapshot
  is inside this worktree; it is necessary because the original Git index is
  outside the sandbox's writable roots.

[observed] Coverage includes every literal and lexer diagnostic family, doc
comments, continuation and nested block rules, all AST grammar families, the
entire prelude, item recovery (three errors and two surviving items), profiles,
mechanical `::` rewrites, nested generic spans, template-hole spans and ids,
identity stability, and printer layout. Round-trip tests compare both canonical
text and AST structure after removing spans/ids. They exercise 400 binary
operator pairs, postfix/control-flow combinations, refinements inside generic
arguments and closure parameters, and 1,000 deterministic malformed token streams.

[observed] `parser/spec_tests.rs` copies the fenced examples from LLP 0001.002
§§4.2, 4.5, 4.6, 8.4, 8.8, 9.2, 11, 12, 17.1, 17.2, and 17.3 verbatim.
Loose statements are wrapped in a function; declarations are tested separately.
Two examples contain editorial `...`, which is not a grammar production:
§4.6's impl and §9.2's function body. Their verbatim tests assert one diagnostic
and preserve the other items; companion tests with empty bodies parse and
round-trip. Thus the brief's literal requirement that *every verbatim snippet*
parse with zero diagnostics is not met for those two editorial placeholders.
They are not silently interpreted as implemented bodies.

[observed] `tests/fixtures.rs` recursively discovers every `.lsr` under
`tests/conformance/` and `examples/`, reports all failures, and checks canonical
round trips. Both directories are absent in this lane's starting checkout, so
that test currently has no external fixtures to exercise. Run it again after
integration. There are no sema/Pilot behavior claims in this report.

## Interface changes for integration

[observed] Existing entry-point signatures are unchanged. `lib.rs` additionally
exports `ident`, `assign_ids`, and `duplicate_ids` so callers can use
`laser_syntax::assign_ids` directly.

[observed] Additions to shared enums:

- `Punct::Apostrophe`, with spelling `'`, for loop labels.
- `PatternKind::NegativeInt(u128)`, storing the exact magnitude of a negative
  integer pattern. Ranges retain the existing signed `i128` bounds.
- `TraitItem::Type(Item)` and `ImplItem::Type(Item)` for associated types with
  attributes, visibility, ids, and either an opaque or defined RHS. The parser
  emits these for associated types. The old metadata-free `AssocType` variants
  remain supported by printing and node traversal; identity assignment promotes
  them into the new variants.

[observed] Lanes with exhaustive matches must handle the new variants. Handle
`Type(Item)` through its `ItemKind::Type(TypeDecl)` and `TypeDef`, and lower/check
`NegativeInt(n)` as a negative literal. `ast.rs` also received rustfmt formatting
and its outdated `Self::Item` example now spells `Self.Item`.

## Diagnostics

[observed] Emitted codes (all already named in the brief):
`E_UNEXPECTED_CHARACTER`, `E_UNTERMINATED_STRING`, `E_BAD_ESCAPE`,
`E_LONE_SURROGATE`, `E_BAD_LITERAL`, `E_UNEXPECTED_TOKEN`,
`E_UNEXPECTED_EOF`, and `E_PROFILE_NOT_FIRST`.

[observed] `duplicate_ids` returns `(Span, String)` for each occurrence after
the first, including nested members and repeated id attributes. The caller
emits `E_IDENTITY_DUPLICATE`; neither this helper nor `parse_file` emits that
code automatically. No new diagnostic codes were invented.

## Choices where the brief leaves ambiguity

[inferred] These are implementation choices, not newly ratified design:

- `value` is accepted as a contextual identifier because the supplied prelude
  declares `Box<T> = { value: T }`. The lexer still emits it as a keyword.
- The paired `let a = ..., b = ...` in §12 becomes two ordinary AST statements
  and prints as two `let` lines.
- Unparenthesized records are disallowed in conditions/scrutinees regardless of
  casing, following the brief's explicit Rust rule. Parentheses enable them.
- Uppercase-root dotted expressions are paths (`Value.Int`, `Map.empty`);
  lowercase receivers use field/method nodes. Qualified record constructors
  are converted to paths. Standalone lowercase patterns bind; uppercase or
  qualified names are constructor/constant paths. Explicit `name @ pattern`
  binds either casing.
- Generic expression arguments use syntactic lookahead. Complete type arguments
  followed by a postfix/operator/boundary win over comparison; speculative
  diagnostics and split closers are rolled back on failure. The printer groups
  chained comparisons to prevent them becoming generic applications. Refinement
  predicates print parenthesized; inside generic arguments, comparisons using
  `>`/`>>` must be grouped to distinguish them from closing angle brackets.
- `await work()?` means `Try(Await(Call(...)))`; `await (work()?)` explicitly
  propagates inside the operand. This matches the worked async examples.
- An effect row after a function declaration's return type belongs to the
  declaration. Function-type rows belong to the outermost function type at
  that type position. An omitted function body remains `FnBody::None`.
- Integers print in decimal; float text is retained. Doc-comment trailing
  whitespace is trimmed. Bytes print non-ASCII bytes as `\xNN`; templates
  escape backticks and dollar signs to preserve literal `${...}` text.
- Identity ordinals start at zero and count equal kind/qualified-name pairs,
  including items already bearing ids. Nested names include the container;
  unnamed items use the canonical impl header, import module path, or test
  string. Resource signatures also receive identities. Existing ids and node
  ids are never changed; new attribute nodes receive ids above the file's
  maximum. Reparse formatted source before constructing sema tables, because
  `assign_ids` does not update a package-wide next-id counter.

## Commit delivery and governing context

[observed] The ordinary `git add`/`git commit` failed with `Operation not
permitted` on `/Users/ccheever/projects/laser/.git/worktrees/lane1/index.lock`.
That path is outside the permitted worktree. No write outside this worktree,
no push, and no shared branch update was performed.

[observed] Commits, including the final report commit, are instead on
`refs/heads/lane1-delivery` in `target/lane1-delivery.git`. They descend from
`650d882` and are packaged in `target/lane1.bundle`. Import them from an
integration checkout with:

```sh
git fetch /Users/ccheever/projects/laser-lanes/lane1/target/lane1.bundle lane1-delivery:lane1-delivery
git cherry-pick 650d882..lane1-delivery
```

[observed] The original worktree branch/index therefore still show the edits
as uncommitted; the bundle is the commit handoff. `target/lane1.mbox` is an
additional `git am` delivery of the same commits. Temporary verification and
Git artifacts live under ignored `target/` and are not part of the commits.

[observed] Orientation used LLP 0000, the empty foundation, current LLP 0007,
LLP 0001.002 §§2, 3.2, 16 and the cited grammar sections, and LLP 0001.003's
command/diagnostic/Pilot contracts. The task changes syntax only under the
v0 scope movement in `rules/NOT-DOING.md`; it adds no process apparatus or new
LLP. No further skill handoff is needed.
