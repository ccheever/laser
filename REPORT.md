# i3-sema delivery

[observed] Implemented the available `.lane/common.md` and `.lane/brief.md` in
this worktree. `.lane/addendum-pass2.md` was absent at arrival and at handoff.
Changes are confined to `crates/laser-sema/`, this report, and ignored verification
artifacts under `.lane/`. No agents, other worktrees, branches, machines, pushes,
external crates, or process apparatus were used. Checkpoint: `ccc5e87`.

[observed] Orientation used `llp-orient` and `style`: LLP 0000, the empty foundation,
the current overlay, LLP 0001.019 including its panel disposition, LLP 0007
P26–P30, LLP 0001.018, the prelude, existing checker references/tests, and the
previous lane reports. The governing additions are LLP 0001.019 §§1–5 and
LLP 0007's third iteration. Covering documents remain Draft. The design lane
owns their amendments; no design documents were added. Orientation handoff: none.

## Validation and integration blocker

[observed] Final checker validation:

| Command/check | Result |
|---|---|
| `cargo fmt -p laser-sema` | Pass |
| `cargo build -p laser-sema` | Pass |
| `cargo test -p laser-sema` | **152 passed**, doc tests pass |
| Both prelude agreement tests | Pass, including nested callback modes/effects and view origins |
| `npm run check` | Pass: budgets, 22 caps regressions, issue formatting, LLP references/metadata |
| `git diff --check` | Pass |
| `cargo build --workspace` | **Blocked by four CLI compile errors below** |

[observed] The baseline workspace built, but its two prelude agreement tests
failed because the new intrinsics were missing. The current workspace build
reaches `laser-cli` and fails on the extended `Ty::Fn`:

- `crates/laser-cli/src/query.rs:575`: pattern must render `param_modes` and `uses`.
- `crates/laser-cli/src/session_types.rs:72`: pattern must account for both fields.
- `crates/laser-cli/src/session_compile.rs:257` and `:262`: bind and preserve
  both fields while canonicalizing a function type.

[observed] These files belong to another lane and were not edited. The single
remaining `LANE-STUB` is the integration comment in `types.rs` naming these
consumers. This is a shared-type integration obligation, not an executable
checker fallback. A fresh full CLI, its new query commands, and runtime behavior
are **not claimed as validated** on this base.

[observed] Before editing, ran the baseline `laser check` on every one of the
**116** example/conformance sources. Because the current CLI cannot build,
a temporary Rust probe linked the current checker and compared diagnostic
code, severity, span, and message against those baseline records. **115 match
exactly.** The sole difference is
`tests/conformance/items/unsupported_trait.lsr`: its eligible self-first user
trait now checks instead of emitting `E_UNSUPPORTED`. Its old expectation and
note must be updated by the corpus lane. The probe is not represented as a
successful current `laser check` run. Logs/data are in ignored
`.lane/corpus-before.json`, `.lane/corpus-diff.json`, and `.lane/*log`.

[observed] `stub_bodies_preserve_example_file_diagnostics` compares all diagnostic
records, including rewrites and notes, for **each of the six package files**:
subscription `client.lsr`/`tests.lsr`, key_encoder `codec.lsr`/`tests.lsr`, and
data_module `data.lsr`/`tests.lsr`. All comparisons pass. The subscription's
independent negative fixtures are covered by the separate corpus comparison.
This is evidence for these packages, not proof of arbitrary separate compilation.

## Implemented checker behavior

[observed] Read restrictions follow parameters, field/index paths, local aliases,
clones, record updates, patterns, matches, iteration, branches, reassignment, and
closure captures. A capture snapshots the read fact at creation. Writes/inout
and unrestricted receiver calls are rejected; retained read handles are rejected.
Handle-free named parameters normalize to default mode with `W_READ_REDUNDANT`
and a concrete deletion rewrite. Normalization waits for all type declarations,
so forward-declared object types cannot be misclassified. Private receiver
inference is recorded; public receiver proposals use `N_READ_SELF` with a rewrite.
Purity combines access, effects, captures, and authority.

[observed] View result annotations resolve one default/inout parameter or receiver.
Origin facts compose through fields, indexing/slicing, aliases, branches, and
other annotated calls. Locals, alternate parameters, cloned backing, and object
handle crossings fail `E_VIEW_ORIGIN`. Non-view annotated results reject scoped
aggregates explicitly. Caller loans name the actual argument expression and its
reservation mode. Existing storage/capture checks see the ordinary `Ty::View`;
borrowed results live across suspension get `E_VIEW_ACROSS_AWAIT`.

[observed] Projections resolve forward declarations, renames, nested projections,
projection chains, duplicate/unknown fields, and cycles. Field names win over
projection type names as P28 requires. Patches have `Patch<F>` fields, a generated
`apply`, and Schema eligibility. Enum From derives reject ambiguous payloads;
`?` uses only identity or derived conversion, with generic substitution supported.
Ordinary argument passing does not introduce implicit conversions. Generated
operations account for required clones, allocation, and omitted resource owners.

[observed] Function types retain modes and optional authority bounds through
substitution, inference, joins, aliases, generic returns, and callback calls.
Capture errors name available capture identities and both repairs. Footprints
come from declarations, with unknown retained for unbounded function fields.
Eligible trait adapters retain method identities and receiver authority. Seven
facet strings and a canonical serialization are available for public declarations.
The checker does not implement a summary hash or a cache.

[observed] Instance signatures mirror the prelude. Spawn rejects closures and
function-valued bindings, checks both message types recursively, names the
forbidden field path, and records the v0 recoverable restriction. Views,
functions, objects, resources, capabilities, Handle/Future, and unresolved generic
message shapes cannot cross this boundary.

## Exact shared interfaces

[observed] `laser-core`, syntax `ast.rs`, and `std/prelude.lsr` were unchanged.
`FnSig`, `MethodRes`, and `ClosureInfo` retain their existing public shapes.
The shared semantic function type is now:

```rust
Ty::Fn {
    is_async: bool,
    params: Vec<Ty>,
    param_modes: Vec<laser_syntax::ast::ParamMode>,
    ret: Box<Ty>,
    effects: EffectSet,
    uses: Option<Vec<String>>,
}
```

[observed] `uses: None` is unbounded; `Some(vec![])` is explicitly empty.
Capabilities are normalized names such as `net` and `clock`. Missing entries in
legacy internally constructed `param_modes` mean Default; parsed types retain
one entry per parameter. Every recursive type transformation must preserve both
fields. `@p` deliberately keeps the result as `Ty::View`; it is **not** a region
wrapper. The annotation is in `Tables.view_origins`.

[observed] New public structures in `tables.rs`:

```rust
pub struct ViewOrigin {
    pub parameter: Option<usize>, // None = receiver; Some(i) = params[i]
    pub mode: ParamMode,          // Default = shared; Inout = exclusive
}
pub struct ViewLoan {
    pub backing: NodeId,          // actual argument/receiver expression
    pub mode: ParamMode,
}
pub struct Footprint {
    pub capabilities: Vec<String>,
    pub unknown: bool,
}
pub struct ProjectionField {
    pub name: String,
    pub source: String,
    pub conversion: Option<DefId>,
    pub clone: bool,
}
pub enum GeneratedBody {
    Projection { source: Ty, fields: Vec<ProjectionField> },
    Patch { target: Ty, fields: Vec<String> },
    Variant { variant: DefId },
    TraitAdapter { receiver: Ty, methods: Vec<(String, DefId)> },
}
pub struct InterfaceSummary {
    pub types_and_bounds: String,
    pub effects: String,
    pub requirements: String,
    pub ownership_and_access: String,
    pub callback_retention: String,
    pub authority: String,
    pub obligations: String,
}
```

[observed] Added Tables fields and meanings:

| Field | Exact shape | Meaning |
|---|---|---|
| `purity` | `HashMap<DefId, bool>` | Derived function purity |
| `inferred_read_self` | `HashSet<DefId>` | Private methods whose receiver mode was inferred |
| `read_bindings` | `HashSet<DefId>` | Bindings with a read fact somewhere in their flow; not a replacement for flow checking |
| `read_paths` | `HashSet<NodeId>` | Checked read-path expression occurrences |
| `view_origins` | `HashMap<DefId, ViewOrigin>` | Function result origin contract, including builtins |
| `view_loans` | `HashMap<NodeId, ViewLoan>` | Call expression to actual backing expression/mode |
| `view_binding_last_uses` | `HashMap<DefId, NodeId>` | View binding to final enclosing use statement |
| `view_temporary_last_uses` | `HashMap<NodeId, NodeId>` | View-result call to enclosing final use statement |
| `expansions` | `HashMap<DefId, Vec<String>>` | Declaring type/trait to inspectable source renderings |
| `generated_bodies` | `HashMap<DefId, GeneratedBody>` | Generated function DefId to checked lowering operations |
| `projections` | `HashMap<DefId, Ty>` | Projection type to source type template |
| `patches` | `HashMap<DefId, Ty>` | Patch type to target type template; also marks special JSON mapping |
| `from_impls` | `HashMap<(Ty, Ty), DefId>` | (source template, result template) to generated conversion function |
| `try_conversions` | `HashMap<NodeId, DefId>` | `?` expression to derived error conversion |
| `try_conversion_args` | `HashMap<NodeId, Vec<Ty>>` | Instantiated target-enum arguments for that conversion |
| `trait_adapters` | `HashMap<(DefId, Ty), DefId>` | (trait, receiver type) to generated constructor |
| `footprints` | `HashMap<DefId, Footprint>` | Declaration authority, conservatively transitive |
| `summaries` | `HashMap<DefId, InterfaceSummary>` | Public interface presentation |
| `recoverable` | `HashSet<NodeId>` | Spawn sites whose v0 code restriction is recorded |

[observed] `InterfaceSummary::facets()` returns seven `(name, value)` pairs in RFC
order. `canonical()` returns UTF-8 `name:byte_length:value\n` records in that order.
CLI may SHA-256 those bytes for presentation. Types in summaries use qualified
names, effects use stable names, and body-only edits have a regression asserting
identical canonical summaries. Restriction and foreign sets are empty in v0.

[observed] CLI's stubbing entry is:

```rust
pub fn check_package_with_stubs(
    files: &[laser_syntax::ast::File],
    keep: laser_core::FileId,
    paths: &[(laser_core::FileId, String)],
    diags: &mut laser_core::diag::Diagnostics,
) -> Tables;
```

It clones the AST and replaces external function bodies, including impl/resource/
trait methods, with `FnBody::Todo`; declarations remain. Compare diagnostics for
`keep`. Item completeness intentionally changes. No body facts are copied from
an unstubbed check to manufacture agreement.

## Pilot, codec, and CLI handoff

[observed] Generated records/functions have ordinary DefInfo, field, signature,
generic, method, and resolution entries. Their executable bodies are typed
`GeneratedBody` descriptors, not added source AST nodes. Pilot must locate these
before looking for a source function body. Renderings are inspection output;
qualified generated trait names are not promised to reparse as standalone files.

- [inferred] Projection lowering moves selected owned fields, clones when the
  descriptor requires it, and applies nested conversion DefIds. Variant lowering
  constructs the named variant. `?` converts only the error payload, retaining
  its obligations and instantiated generic arguments.
- [inferred] Patch lowering copies/clones only Set payloads and leaves Unchanged
  fields intact. Frozen targets require reconstruction/rebinding, not mutation of
  frozen storage. The target type's form and field types provide this distinction.
- [inferred] Trait adapter lowering retains the receiver once and forwards each
  field through its recorded method and mode. Constructor `FnSig.uses` includes
  lexical method requirements; capture those provided capabilities as well as the
  receiver. Do not erase authority because a method's lexical clause is empty.
- [inferred] Honor normalized/inferred receiver modes in Tables rather than only
  the original AST. Runtime first-touch reservations and both directions of
  `E_ACCESS_CONFLICT` remain Pilot's work. Acquire a returned-view reservation on
  the recorded backing owner before exposure and return-queue delivery.
- [inferred] Last-use entries identify enclosing statements conservatively. Release
  each binding/temporary's guard after that statement; an aliased or returned view
  must retain its own guard reference. Intra-statement early release and exact
  path-sensitive last-use placement remain integration refinements.
- [inferred] JSON's walker must branch on `Tables.patches`: omission decodes to
  Unchanged; explicit null for `Patch<Option<T>>` decodes to Set(None); non-null
  fields decode to Set; unknown fields return Shape. Encoding omits Unchanged
  and emits null for Set(None). Lists are replaced whole. Ordinary enum encoding
  of Patch is insufficient. No codec execution was changed in this lane.
- [inferred] CLI must consume the expansion/summary/purity/footprint tables, expose
  the stubbing entry, apply the read rewrites, and add why-page/inventory entries
  for the new checker diagnostics. Runtime instance execution, broker retirement,
  slice/cursor storage, and traces belong to Pilot.

## Decisions, conservative limits, and remaining work

[inferred] These are implementation choices in gaps, not ratified language rules:

- Read taint is conservative over whole aggregates and branch unions. Rebinding
  a mutable local replaces its flow fact; mutating through it does not. Private
  receiver inference rejects uncertain retention/calls and handle-bearing returns;
  it can miss a valid read proposal. Explicit `read self` remains available.
- Owned storage provenance rejects a cloned buffer even when the clone is a
  cheap immutable handle copy. It never treats a fresh clone as the named owner's
  storage. The origin checker is conservative through control-flow/pattern paths.
- Read-result liveness uses lexical last-use information and enclosing statements.
  It is not a complete path-sensitive borrow solver. Existing ordinary borrowed
  parameters retain the v0 unsupported-across-await policy; annotated results get
  the new specific error. Dynamic alias conflict enforcement was not implemented
  in sema.
- Projection fields copied from frozen storage, or selected multiple times, require
  Clone when noncopyable. A projection cannot silently discard an accountable
  omitted field. Patch application to frozen targets reconstructs them.
- One nominal `Trait.Fns` type conservatively joins bounds across declared receiver
  implementations. This can be broader than one constructor's precise receiver.
  Omitted private impl effects/uses inherit the trait contract so body inference
  cannot silently widen the generated public field type. Generic impls, associated
  types, supertraits, retained resource owners, and adapter methods returning views
  are explicitly unsupported. Other user-trait generic bound machinery remains
  outside the existing v0 subset.
- Generic derived `?` conversion is supported and checks substitution ambiguity.
  Generic projections use ordinary call inference. Generic overloaded enum `.from`
  selection is strongest with an explicit/contextual result type; no general
  trait-search engine was added.
- `creates_managed_storage` is a conservative presentation fact from declared
  allocation effects/forms. Passing the six-file stubbing probe does not establish
  summary completeness for every private cross-file inference case, target
  restriction, or foreign assumption. The hash must remain presentation.

[observed] No syntax stubs remain in the checker. Full integration is still needed
for the four CLI compilation errors, generated runtime operations, reservation
lifetimes, JSON patch mapping, and the obsolete negative trait fixture. Therefore
this report does not claim the brief's full-workspace/current-CLI/runtime done
condition. The owned checker suite and repository gate pass.

## Diagnostic vocabulary

[observed] Newly emitted by this lane: `E_READ_WRITE`, `E_READ_ESCAPE`,
`W_READ_REDUNDANT`, `N_READ_SELF`, `E_VIEW_ORIGIN`, `E_VIEW_ACROSS_AWAIT`,
`E_AMBIGUOUS_FROM`, `E_CAPTURE_AUTHORITY`, `E_OBJECT_ACROSS_INSTANCE`.
`N_READ_SELF` is the added proposal-note code; all other new codes were named by
the brief. Scoped aggregates and unsupported adapter shapes use `E_UNSUPPORTED`.
`E_ACCESS_CONFLICT` remains a runtime code, not a new checker emission.

[observed] Complete checker emission vocabulary after this change:

E_AMBIENT_AUTHORITY, E_AMBIGUOUS_FROM, E_ARITY, E_ASSIGN_IMMUTABLE,
E_AWAIT_OUTSIDE_ASYNC, E_BREAK_OUTSIDE_LOOP, E_CANNOT_INFER,
E_CAPABILITY_NOT_PROVIDED, E_CAPTURE_AUTHORITY, E_CLOSURE_CAPTURES_VIEW,
E_DUPLICATE_DEFINITION, E_EFFECT_NOT_DECLARED, E_FORGED_CAPABILITY,
E_IMPLICIT_CONVERSION, E_INFERENCE_BUDGET, E_INVALID_TRY, E_MISSING_BOUND,
E_MISSING_FIELD, E_MOVE_OUT_OF_PLACE, E_NONEXHAUSTIVE_MATCH, E_NOT_CALLABLE,
E_NO_METHOD, E_OBJECT_ACROSS_INSTANCE, E_OBJECT_IN_FROZEN, E_PRIVATE_ITEM,
E_READ_ESCAPE, E_READ_WRITE, E_REGION_ESCAPE, E_RESOURCE_IN_OBJECT,
E_RESOURCE_IN_REGION, E_RESOURCE_UNCLOSED, E_RESULT_DISCARDED,
E_SHADOW_SAME_BLOCK, E_TYPE_MISMATCH, E_UNKNOWN_FIELD, E_UNRESOLVED_NAME,
E_UNSUPPORTED, E_USE_AFTER_MOVE, E_VIEW_ACROSS_AWAIT, E_VIEW_ORIGIN,
E_VIEW_STORED, N_READ_SELF, W_CONTRACT_ASSERTED_NOT_PROVED, W_READ_REDUNDANT.
