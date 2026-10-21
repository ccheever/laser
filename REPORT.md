# i3-syntax delivery

[observed] Implemented `.lane/common.md` and `.lane/brief.md` from starting
revision `4ffcde4`. `.lane/addendum-pass2.md` was absent on arrival and at the
final check. Work stayed in this worktree, in `crates/laser-syntax/`,
`crates/laser-core/`, this report, and ignored verification files in `.lane/`.
No agents, other branches, other worktrees, or remote machines were used.

## Delivered

- [observed] `read x: T` and `read self` parse and print. Function types also
  preserve `read`, `inout`, and `own` parameter modes.
- [observed] `@name` and `@self` parse as unresolved origin annotations.
  `[]u8 @self` annotates the view, not its element. Any result type can be
  annotated syntactically; the checker owns validity and origin resolution.
- [observed] Function types carry effect rows and optional `uses` bounds in
  parameter, return, alias, field, tuple, and generic-argument positions.
  Omitted authority stays distinguishable from explicit empty authority.
- [observed] Projection and patch declarations retain source paths, generics,
  field selections, optional projection targets, and individual spans/IDs.
  Both value and frozen declarations print canonically. Computed projection
  expressions are rejected with the repair “a computed shape is a hand-written
  record.” Parsing recovers to report independent bad items.
- [observed] Generic traits and `#[derive(From)]` already worked; regression
  coverage now includes them, `Trait.of(x)`, and the exact planned
  `Instance.spawn` callback signatures from the brief. The actual prelude on
  this base has not yet received the orchestrator's additions; it remains
  untouched and parses/round-trips. A positive fixture includes those additions.
- [observed] All new identifiers, source types, selection entries, and bounds
  participate in the existing structural node-ID traversal and item identity
  assignment. No external dependencies were added.

## Exact AST interface

[observed] These changes are in `crates/laser-syntax/src/ast.rs`. Existing
variants and fields remain; new exhaustive-match arms and fields are still
required in downstream Rust consumers.

```rust
pub enum ParamMode {
    Default,
    Inout,
    Own,
    Read,
}

// Added TypeDef variants:
Projection { source: Path, fields: Vec<ShapeField> },
Patch { source: Path, fields: Vec<ShapeField> },

pub struct ShapeField {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    pub target: Option<Ident>,
}

// Extended TypeKind variant:
Fn {
    is_async: bool,
    params: Vec<Type>,
    param_modes: Vec<ParamMode>,
    ret: Option<Box<Type>>,
    effects: Option<EffectRow>,
    uses: Option<Vec<Ident>>,
},

// Added TypeKind variant:
At { inner: Box<Type>, name: Ident },
```

[observed] `param_modes.len() == params.len()` for parsed function types;
defaults have explicit `ParamMode::Default` entries. AST constructors must
preserve this invariant. Modes belong to the function type, not wrappers on
its parameter types. `uses: None` means unbounded; `Some(vec![])` means empty;
nonempty bounds keep identifiers and their spans/IDs in source order.

[observed] **Every parsed `@name`, including existing region `@r`, now uses
`TypeKind::At`.** The retained `TypeKind::Region { inner, region }` variant
supports existing AST constructors that already know they mean a region;
the parser does not select it by spelling or name lookup. Consumers must resolve
`At.name` before treating an annotation as a region or a borrowed-parameter
origin. The printer and traversal support both variants.

[observed] For `count: favorites`, `name` is `count` and `target` is
`Some(favorites)`. For `author: UserCard`, `name` is `author` and `target`
is `Some(UserCard)`. The checker chooses rename versus nested projection
under P28; syntax makes no casing-based decision. Patch entries have
`target: None`.

[observed] `FnDecl`, `TraitDecl`, `tables.rs`, semantic `types.rs`, and
`std/prelude.lsr` were not changed. `laser-core` changes only ledger contents;
its diagnostic and public data shapes are unchanged.

## Integration and remaining work

[observed] `cargo build --workspace` passed at the starting revision. It now
stops in the unmodified `laser-sema` crate:

1. `src/resolve.rs:400`: its `TypeKind::Fn` pattern lacks `param_modes` and
   `uses`; its type resolver also needs an `At` arm.
2. `src/items.rs:136`: its `TypeDef` match lacks `Projection` and `Patch`.

[observed] Further consumer work visible by inspection:

- `laser-sema/src/tests.rs:99` constructs function types and needs the new
  fields. Type resolution and call checking must actually consume modes and
  bounds, not just ignore fields to compile.
- `laser-cli/src/nodes.rs` needs shape/source/target traversal and `At`
  traversal; authority-bound identifiers should participate in query locations.
  `laser-cli/src/obligations.rs:248` needs `Read` in its mode rendering, and
  other mode-rendering matches with catch-all arms need review.
- `laser-pilot/src/eval/program.rs:504` currently unwraps `Region` types;
  consumers that examine annotations must handle `At` after origin resolution.
  Runtime read enforcement belongs to the Pilot lane.
- P26's removal of redundant `read` on handle-free values requires semantic
  information. This syntax printer preserves the declared mode; sema/CLI must
  supply the canonical rewrite. Origin checks, generated records/impls,
  `derive(From)` conversion, capture checking, and runtime behavior are outside
  this lane.

[observed] One comment-only `// LANE-STUB` in `ast.rs` marks the downstream
integration obligation. There are no executable stubs or edits to other lanes'
files. A fresh full CLI cannot be built until those consumers integrate the
new AST. No successful full-workspace build or current CLI check is claimed.

## Verification

[observed] Verification results on this lane:

| Command/check | Result |
|---|---|
| `cargo fmt --all -- --check` | Pass |
| `cargo build -p laser-syntax -p laser-core` | Pass |
| `cargo test -p laser-syntax -p laser-core --no-fail-fast` | Pass: 70 syntax unit tests, 3 integration tests, 7 core tests |
| `npm run check` | Pass: caps, 22 caps regressions, issue format, LLP references/metadata |
| `cargo build --workspace` | Blocked by the downstream AST integration errors above |
| Prelude and all conformance/example round-trips | Pass, covered by the syntax suite |
| Baseline/current canonical printer comparison | Identical across all 117 inputs: 114 canonical outputs and 3 intentional lexical-error fixtures |

[observed] The comparison separately compiled the syntax/core crates from
`4ffcde4` in ignored `.lane/baseline/`, then compared their canonical-output
hashes with this lane's printer over every example, every conformance source,
and `std/prelude.lsr`. Intentional negative fixtures had identical diagnostic
codes and spans. Comparison hashes and logs remain in ignored `.lane/`.

[observed] **The requested all-clean `laser fmt --check` condition was already
false on arrival.** The baseline CLI reported `changed: true` on these nine
files, which lack canonical layout and/or assigned IDs:

- `examples/data_module/data.lsr`, `examples/data_module/tests.lsr`
- `tests/conformance/json/enum.lsr`, `inexact.lsr`, `limits.lsr`,
  `parse_print.lsr`, `record.lsr`, `unknown_field.lsr`, `uses_net.lsr`

[observed] Those files belong to other lanes and were not rewritten. There is
no formatting regression: their canonical output, and every other corpus
file's output, matches the baseline exactly. Integration should format those
sources and rerun the full CLI checks once the downstream AST changes land.

## Divergence ledger and diagnostics

[observed] Ledger version 2 preserves D001–D029 and appends:

| ID | Rust spelling | Laser spelling |
|---|---|---|
| D030 | Hand-written `impl From<A> for B` selecting/renaming fields | `value type B = A.{ field, renamed: source }` |
| D031 | Lifetime-annotated result `-> &'a [u8]` | `-> []u8 @p`, including `@self` |
| D032 | `Box<dyn Trait>` | `Trait.of(x)` |
| D033 | `Rc<RefCell<T>>` for a read-only phase | `read x: T` / `read self` |

[observed] Existing D011–D014 descriptions now acknowledge eligible trait
adapters, single-origin view results, and derived `From`, rather than claiming
those facilities are absent. D004 and all numbering remain unchanged. New
entries are ledger guidance, not new parser rejection/emission sites; existing
Rust reference/lifetime/dyn diagnostics retain their established IDs.

[observed] **No new diagnostic codes.** New malformed forms reuse
`E_UNEXPECTED_TOKEN` and `E_UNEXPECTED_EOF`. The complete syntax emission set
remains `E_UNEXPECTED_CHARACTER`, `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`,
`E_UNTERMINATED_STRING`, `E_BAD_ESCAPE`, `E_LONE_SURROGATE`, `E_BAD_LITERAL`,
and `E_PROFILE_NOT_FIRST`. This lane does not emit the semantic P26–P30 codes.

## Decisions where spelling was open

- [inferred] `read` is contextual in parameter-mode position, preserving
  existing `Dir.read`, fields named `read`, and `fn f(read: T)`. `patch`
  also remains an ordinary identifier outside declaration selection syntax.
- [inferred] Origin annotations bind outside a view or fixed-array prefix:
  `[]T @p` means `(view of T) @p`; `[](T @r)` explicitly annotates the element.
  Unknown names are syntactically valid; a missing name after `@` is not.
- [inferred] `uses {}` spells an explicitly empty function-type bound, which
  the RFC leaves unspecified. Nonempty bounds use only `uses clock, net`;
  `uses {clock}` is rejected. Omission remains unbounded per the panel revision.
- [inferred] A comma followed by a named parameter/field (`name: T`) or a
  parameter mode ends a function-type bound. Within unnamed type lists, the
  bound consumes comma-separated identifiers; grouping ends it explicitly:
  `fn((fn() uses clock), Net)`. The printer supplies that grouping.
- [inferred] As with existing effect rows, ungrouped function-return `uses`
  belongs to the enclosing function: `fn f() -> fn() uses clock` bounds `f`.
  Write `fn f() -> (fn() uses clock)` for a bounded returned callback.
- [inferred] Shape selections permit empty lists, trailing commas, and
  comma/newline-separated entries. Projection targets are single identifiers;
  patch entries do not rename. Source paths may be qualified and generic.
  Form eligibility, duplicate/unknown fields, and nested projection validity
  are semantic decisions.
- [inferred] `A.patch { field }` in expression position retains its existing
  ordinary record-construction parse for a type literally named `A.patch`.
  It generates no patch and performs no shaping; resolving that type path is
  the checker's responsibility. `A.{ field }` is not an expression.

[observed] Governing context: LLP 0001.019 §§1–4 and its panel disposition,
LLP 0007 P26–P29 and architecture, LLP 0001.018 §§2–3/6, and the existing
language grammar/diagnostic references. Foundation is empty; covering documents
remain Draft in current. The design lane owns the covering-spec amendments;
no separate design document or process apparatus was added. Orientation handoff:
none; code integration goes to the named implementation lanes.

[observed] Initial AST/parser commit: `0a140d0`. The final commit includes the
expanded fixtures, ledger entries, and this report.
