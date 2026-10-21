# Lane 2b report — 2026-10-21

[observed] This work implements `.lane/brief.md` and the sema portions of
`.lane/addendum-pass2.md` in this worktree. No dependencies or lane stubs were
added. The first implementation commit is `7b26422`; the final commit includes
this report, the follow-up fixes, and verified check fixtures.

## What works and evidence

[observed] The following commands pass:

- `cargo build --workspace`
- `cargo test -p laser-sema -- --include-ignored`: 64 tests pass, none ignored.
  The prelude agreement test is enabled and now compares parameter and result
  types as well as names, arity, modes, and effects.
- `cargo test --workspace`: all workspace tests pass, including syntax fixture
  round trips and CLI tests. Pilot still has no runtime implementation here.
- `cargo test -p laser-cli --test conformance -- --nocapture`: 25 verified
  check fixtures pass with exact diagnostic multisets; 34 run/test fixtures
  remain unverified as requested.
- `./target/debug/laser check examples/subscription/client.lsr examples/subscription/tests.lsr --human`:
  zero errors and zero warnings.
- `npm run check`: budgets, 22 caps regressions, issues, LLP references, and
  metadata pass.
- `cargo fmt -p laser-sema -p laser-cli -- --check` and `git diff --check`.

[observed] Parser-based regressions in
`crates/laser-sema/src/tests_integration.rs` exercise P1–P13, directory modules,
negative ownership and trait cases, effect subsumption, consumed versus
discarded block results, integer boundaries, parameter-only view borrowing,
resource fields on both branches, transient region results, test probes, and
permitted versus rejected await positions.

[observed] The CLI passes package-relative paths to
`check_package_with_paths`. Same-directory files share private declarations and
prelude scope. Subscription tests no longer import `client`; subscription
`close` signatures have their obsolete `async` effect removed. `main` retains
its unit result and original logic.

[observed] Check fixtures with `main()` now take `caps: Caps`, with P12 notes.
The positive `regions/resource_owned` fixture uses `async main` because Scope
cleanup suspends, with a pass-2 note. The illegal-character fixture's exact
source location was updated for the signature change. Expected codes were not
weakened, and run/test sources were not changed.

## Oracle defects deliberately left visible

[observed] This command returns exactly two errors:

```
./target/debug/laser check examples/key_encoder/codec.lsr examples/key_encoder/tests.lsr --human
```

1. `examples/key_encoder/codec.lsr:21:28`, `E_IMPLICIT_CONVERSION`:
   `n >> shift` combines `n: i64` and the already-bound `shift: i53`.
   P6 contextualizes literals, not a variable whose type is established.
   An explicit `shift as i64` would satisfy the current numeric rule.
2. `examples/key_encoder/tests.lsr:2:8`, `E_UNRESOLVED_NAME`:
   `import codec.{Value, encode, decode}` names a file as a module. Both files
   already share a directory module. The redundant import should be removed.

[inferred] These are oracle defects under the brief's directory and numeric
rules. Section 3 permits the subscription import edit but does not authorize
key-encoder source edits, so neither key-encoder file was changed. There are no
remaining subscription diagnostics. The orchestrator can authorize the two
small key-encoder corrections or explicitly choose a heterogeneous shift-count
rule; this lane did not silently introduce one.

## Choices and boundaries beyond the literal policy text

[inferred] The following are implementation choices, not claims of additional
human-ratified language rules:

- The pass-2 choice is statement-position await: a direct expression statement,
  a direct `let` initializer, or its direct `?` operand. Await inside an argument,
  return, assignment, operator, or another expression is `E_UNSUPPORTED`, naming
  `await-in-expression`. A nested block cannot bypass this restriction while an
  enclosing expression retains operands. New closure/async bodies start their
  own suspension context. This is the simpler option explicitly allowed by the
  addendum; no operand stack was implemented in this lane.
- `using` cleanup is checked after effect inference, including private inferred
  async closes, and reports `E_AWAIT_OUTSIDE_ASYNC` with a related note naming the
  resource. `Task.close` is synchronous; `Scope.close` remains asynchronous.
- Trace probes are legal in tests and private helpers/callbacks reachable only
  from tests. Reachability from `main` or a public function prevents that
  exemption; an unreferenced non-test helper also gets `E_UNSUPPORTED` naming the
  probe. `Caps.fake()` retains its existing test-body-only
  `E_FORGED_CAPABILITY` rule.
- Compatible callback branches join their effect rows by set union. Copying a
  function parameter and returning it is legal under P2. Known closure origins
  survive copies and branch joins; captured callbacks are inspected recursively
  when escaping. User function parameters with function type are conservatively
  treated as potentially storing that handle; trusted synchronous builtin
  callbacks retain their existing scoped behavior. Ordinary aggregate storage
  checks the closure environment at construction.
- `view.to_list`, like `view.get`, requires `T: Clone` because it copies elements.
  Mutable views share the read-only intrinsic implementations. Borrowing a List
  as a mutable view additionally requires a mutable place; bytes only borrow as
  read-only views. No view-to-owned coercion or coercion at own/inout parameters
  was added. Function-value calls use the same default-parameter view coercion.
- A negated literal is range-checked as a signed magnitude, so the i64 minimum
  is valid without accepting its positive magnitude as an i64. Existing typed
  operands, including shift counts, still require matching numeric types.
- Partial moves are tracked by field path through owned local/own-parameter
  value aggregates, including tuples and resource self. Other fields remain
  usable; the whole aggregate and overlapping moved fields do not. Moving from
  collection indices or through object/frozen handles remains forbidden.
  Resource cleanup obligations are tracked separately from possible moves and
  are joined across branches, so closing a field on only one path cannot pass.
- The nearest ancestor `package.json` of the input files' common directory is
  the CLI package root; without a manifest, the common directory is the root.
  This preserves module directories for explicit file lists and directory loads.
- `Future` does not acquire collection-like derived trait implementations: it
  remains an accountable, non-copyable operation.

[observed] The existing v0 limits on user traits, general escape analyses, and
views across suspension remain outside the supported slice. No runtime result,
retention census, or executable key-encoder success is claimed by this report.

## Integration notes

[observed] Public AST, `Ty`, `FnSig`, `Tables`, and `MethodRes` shapes are unchanged.
New bookkeeping is checker-private. Builtin definition IDs change when signatures
are inserted; consumers must continue identifying intrinsics by their builtin
names, not hard-coded numeric IDs.

[observed] The runtime lane needs these now-checked behaviors:

- Intrinsics `view.len`, `view.is_empty`, `view.get`, `view.to_list`, and
  `view.to_bytes`, including mutable-view receivers.
- `clock.sleep` and `yield_now` return `Future<Result<(), Cancelled>>`;
  `Task.close` has an empty effect row. Trace probe signatures are registered.
- A function-valued field call is typed as a callable field, not an inherent
  method. Its field name node has the resolved function type; there is no
  synthetic method definition in `Tables.methods` for that call.
- Default view parameters borrow List/bytes expressions; their source expression
  types remain owned in `Tables.types`. The callee parameter type supplies the
  borrow contract, so no shared coercion-table format was introduced.
- Partial field moves are recorded on the existing `Tables.moves` expression
  nodes. Resource close consumes self logically at body end; its resource fields
  must have been closed or moved along every path.
- Copyable aggregates and function handles must copy at runtime; unit contexts
  discard values without changing the order of observable effects.

[observed] Files changed outside `crates/laser-sema/` are only the authorized CLI
call site, `std/prelude.lsr`, the two subscription files, check-mode conformance
fixtures, and this report. No pushes, other worktrees, subagents, or other
machines were used.

## Diagnostic codes

[observed] No new diagnostic code was introduced. The sema crate can emit these
31 existing codes (including unchanged checker paths):

```
E_AMBIENT_AUTHORITY
E_ARITY
E_ASSIGN_IMMUTABLE
E_AWAIT_OUTSIDE_ASYNC
E_BREAK_OUTSIDE_LOOP
E_CANNOT_INFER
E_CAPABILITY_NOT_PROVIDED
E_CLOSURE_CAPTURES_VIEW
E_DUPLICATE_DEFINITION
E_EFFECT_NOT_DECLARED
E_FORGED_CAPABILITY
E_IMPLICIT_CONVERSION
E_INVALID_TRY
E_MISSING_BOUND
E_MISSING_FIELD
E_MOVE_OUT_OF_PLACE
E_NONEXHAUSTIVE_MATCH
E_NOT_CALLABLE
E_NO_METHOD
E_OBJECT_IN_FROZEN
E_PRIVATE_ITEM
E_REGION_ESCAPE
E_RESOURCE_IN_REGION
E_RESOURCE_UNCLOSED
E_SHADOW_SAME_BLOCK
E_TYPE_MISMATCH
E_UNKNOWN_FIELD
E_UNRESOLVED_NAME
E_UNSUPPORTED
E_USE_AFTER_MOVE
E_VIEW_STORED
```

[observed] The CLI also forwards parser diagnostics unchanged. The verified
lexical check fixtures specifically exercise `E_UNEXPECTED_CHARACTER`,
`E_UNTERMINATED_STRING`, and `E_LONE_SURROGATE`.
