# Contract syntax tree

This group owns the ten files below. The public index follows the lead's
names. See [coverage.csv](coverage.csv) for paths and evidence levels.
Each field and case maps by declaration order to [shared.lsrk](../shared.lsrk).
The parser owns the inputs. The document owns row and cell allocation,
ordered edges, UTF-8 bytes, spans and occurrence indexes. The caller loans
the arrays, holds the published lengths and releases them after the last
reader. There are no retained pointers. Queries borrow a single document.
An edit stages a new root and lengths. Refusal discards the suffix. A trap
invalidates the entire attempt and its accounting.

## Row interface

* `cs_tree_put` appends one typed row after its children. Each descriptor
  stores type, variant, cell start and exclusive end in four u32 words.
  The payload is a slice of u64 cells, including raw floating-point bits
  and usize values. Row IDs and slice lengths stay u32.
* `cs_tree_read` reads a descriptor by local ID. Lists and text have
  separate range pairs in a common range table. `cs_tree_list` appends
  an ordered edge range. `cs_tree_text` validates UTF-8 before allocation.
  A tree cursor holds the range count beside CsDocument. Reset both together.
  A missing reference uses CS_NONE. A present optional primitive uses a row.
* Positions compare by line, column, end column and source ID. Occurrences
  start at one. NameSpans checks source conflicts before merging. Only
  the left ID loan needs sorting. See [NOTES.md](NOTES.md). Sorted
  maps keep the later value, lists concatenate and the first app wins.
  Iterator results and caller-owned message buffers last through the loan.

The handoff in [NOTES.md](NOTES.md) describes row encodings, capacity
and publication. The storage and algorithms build from the frozen K
schema. The integration copy borrows existing Rust AST fields, serializes
the input requested by each query and reconstructs public Rust values
from K-selected indices, bytes and rows. Caller allocations, references,
the rename callback and the public map and vector containers remain Rust.
Walk and VisitSpans supply traversal order in this copy. Other groups own
the parser and those traversal implementations. There are no test rows
assigned to tree.

## Checks

Run `./check.sh` with the environment in PORTING.md, including RUST_TREE.
Set K_PIN (or LASER_PIN) and EXACT3_PIN to the build revisions. The default
run builds both targets, compares seeded inputs against the unmodified
Rust library, regenerates the fixed vectors and compares their bytes.
It runs native optimized, sanitized, Pilot and Wasm replays. Each retained
fault must fail a relevant test.

The adapter runs syntax, validate, types, analyze and lower plus selected
compiler driver tests. Three additional driver targets are compared
against stock Rust, including their failures and panic texts.
They are reported separately. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).
The harness records each successful return from K. It reports the original
suites separately from supplemental probes and replays an early return at
each export. Any undetected skip fails the check. Each run writes its own
evidence.json in the printed scratch directory. The committed
[evidence.json](evidence.json) is a snapshot of a successful run.

Use `./check.sh mutate --max 40`
for a separate kmutate sample. Set TREE_FILES to a space-separated subset
of sources.txt to choose implementation files. Equivalent survivors also
cause kmutate to exit nonzero. See [mutation-survivors.tsv](mutation-survivors.tsv).

The codec treats f64 cells as opaque bits. This preserves signed zeros
and NaN payloads during transfer. No tree operation computes a floating
result. There are no Unicode tables or platform math calls in this group.

Use `./check.sh build` without Rust and `./check.sh bench` for the
paired optimized baseline. The primary workload is splitting state
attributes, with alternating order, matching checksums and raw elapsed
times per batch. A shared-host sample does not establish parity.

## Public index

### `src/ast.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod ast` | `tree/` | tree |
| `NameSpans(extents, names, sources, margin_values)` | `CsNameSpans` | document |
| `NameSpans::expression(self, expr)` | `cs_name_spans_expression` | document |
| `NameSpans::extend(self, other)` | `cs_name_spans_extend` | document |
| `NameSpans::name(self, span)` | `cs_name_spans_name` | document |
| `AuthoredAttribute` | `CsAuthoredAttribute` | document |
| `AuthoredAttribute::attribute(self)` | `cs_authored_attribute_attribute` | document |
| `AuthoredAttribute::condition_range(self)` | `cs_authored_attribute_condition_range` | document |
| `File::authored_attributes(self)` | `cs_file_authored_attributes` | document |
| `Hidden(name, kind, component, lines)` | `CsHidden` | document |
| `File(names, routes, uses, fonts, sounds, shapes, enums, styles, decorations, decoration_scopes, atoms, atom_scopes, keyframes, timelines, color_profiles, theme, design, package_designs, library, library_packages, fns, sources, modules, tests, properties, launch, components, members, deferred)` | `CsFile` | document |
| `File::remap_source_id(self, source_id)` | `cs_file_remap_source_id` | document |
| `File::unknown_component_message(self, name)` | `cs_file_unknown_component_message` | document |
| `FontDecl(name, faces, span)` | `CsFontDecl` | document |
| `SoundDecl(source, span)` | `CsSoundDecl` | document |
| `FontFaceDecl(weight, italic, source, span)` | `CsFontFaceDecl` | document |
| `FnDecl(name, params, ret, body, span)` | `CsFnDecl` | document |
| `SourceDecl(name, params, profile, shape, lines, span)` | `CsSourceDecl` | document |
| `SourceLine(key, words, span)` | `CsSourceLine` | document |
| `UseDecl(names, path, span)` | `CsUseDecl` | document |
| `UseName(name, alias, span)` | `CsUseName` | document |
| `UseName::local(self)` | `cs_use_name_local` | document |
| `StyleDecl(name, base, params, attrs, reduced_motion, span)` | `CsStyleDecl` | document |
| `KeyframesDecl(name, frames, span)` | `CsKeyframesDecl` | document |
| `TimelineDecl(name, span)` | `CsTimelineDecl` | document |
| `KeyframeDecl(selectors, attrs, span)` | `CsKeyframeDecl` | document |
| `ShapeDecl(name, fields, span)` | `CsShapeDecl` | document |
| `EnumDecl(name, variants, span)` | `CsEnumDecl` | document |
| `VariantDecl(name, fields, span)` | `CsVariantDecl` | document |
| `IdCarrier { String, Number }` | `CsIdCarrier` | document |
| `IdCarrier::fmt(self, f)` | `cs_id_carrier_fmt` | document |
| `Field(name, ty, span)` | `CsField` | document |
| `TypeExpr { Enum(arg0, arg1), Id(arg0, arg1, arg2), Named(arg0, arg1), Option(arg0, arg1), List(arg0, arg1), BoundedList(arg0, arg1, arg2), Action(arg0, arg1), Infer(arg0) }` | `CsTypeExpr` | document |
| `TypeExpr::contains_enum(self)` | `cs_type_expr_contains_enum` | document |
| `TypeExpr::span(self)` | `cs_type_expr_span` | document |
| `Component(name, props, injects, provides, slot, states, persist, derives, resources, mutations, actions, tasks, sequences, tools, requires, properties, view, params, anatomy, members, span)` | `CsComponent` | document |
| `Component::missing_props_message(self, args)` | `cs_component_missing_props_message` | document |
| `Persist(name, span)` | `CsPersist` | document |
| `Component::persists(self, name)` | `cs_component_persists` | document |
| `Binding(name, expr, span)` | `CsBinding` | document |
| `ResourceDecl(name, source, args, identity, shape, placeholder, each, pages, transient, keep, gate, span)` | `CsResourceDecl` | document |
| `ResourcePages(cursor, cursor_ty, page, params, prev, next, max_pages, span)` | `CsResourcePages` | document |
| `ResourceEach(item, list, key, span)` | `CsResourceEach` | document |
| `Placeholder(source, args, span)` | `CsPlaceholder` | document |
| `MutationDecl(name, shape, mode, refreshes, then, span)` | `CsMutationDecl` | document |
| `MutationMode { Newest, Queue, Parallel }` | `CsMutationMode` | document |
| `Param(name, ty, span)` | `CsParam` | document |
| `Action(name, params, requires, body, span)` | `CsAction` | document |
| `Effect(target, span, send, call)` | `CsEffect` | document |
| `Action::effects(self)` | `cs_action_effects` | document |
| `Stmt { Let(name, expr, span), Assign(target, expr, span), Command(name, args, span), Send(target, source, args, span), Refresh(target, span), More(target, span), Retry(target, span), If(cond, then, otherwise, span), Match(subject, some, none, span), MatchArms(subject, outcome, arms, span), Call(action, args, body, authored, curried, binding, span) }` | `CsStmt` | document |
| `Stmt::span(self)` | `cs_stmt_span` | document |
| `Task(name, kind, gate, key, timer, options, span)` | `CsTask` | document |
| `TaskKind { Every, After, Frame, Change }` | `CsTaskKind` | document |
| `Node { Element(tag, positional, attrs, children, span, instance), Use(name, args, children, span), Children(span), When(tag, cond, then, otherwise, span), Each(tag, var, index, list, key, body, span), Match(tag, subject, some, none, span), MatchArms(tag, subject, outcome, arms, span), Empty(arg0), Hole(arg0), Let(name, value, body, span), WithStyle(attrs, body, span), Section(name, attrs, when, body, span), Slot(name, span) }` | `CsNode` | document |
| `Node::span(self)` | `cs_node_span` | document |
| `Attr(name, value, span, written)` | `CsAttr` | document |
| `BinOp { Add, Sub, Mul, Div, Rem, Eq, Ne, Lt, Le, Gt, Ge, And, Or }` | `CsBinOp` | document |
| `UnOp { Neg, Not }` | `CsUnOp` | document |
| `Expr { Number(arg0, arg1), Str(arg0, arg1), Template(arg0, arg1), Bool(arg0, arg1), None(arg0), List(arg0, arg1), Some(arg0, arg1), Ident(arg0, arg1), Member(arg0, arg1, arg2), RecordUpdate(base, fields, span), Call(arg0, arg1, arg2), NamedArg(arg0, arg1, arg2), Unary(arg0, arg1, arg2), Binary(arg0, arg1, arg2, arg3), Ternary(arg0, arg1, arg2, arg3), Match(subject, var, some, none, span), ParseId(entity, carrier, expr, span), EnumVariant(enum_name, variant, args, span), EnumMatch(subject, outcome, arms, span), Hole(arg0), OutcomeIs(subject, variant, span), Arrow(params, body, span), Let(name, value, body, span), Typed(arg0, arg1, arg2) }` | `CsExpr` | document |
| `TemplatePart { Text(arg0), Expr(arg0) }` | `CsTemplatePart` | document |
| `Expr::span(self)` | `cs_expr_span` | document |
| Re-exports of `crate::colours::ColorProfileDecl`, `crate::colours::DesignSource`, `crate::colours::ThemeDecl`, `crate::tap::TapForm`, `crate::test_steps::Step`, `crate::test_steps::LayoutOperand`, `crate::test_steps::TestDecl`, `crate::test_steps::StateComparison`, `vnext::*`, `controls::*`, `collections::CollectionDecl`, `collections::CollectionOp`, `collections::CollectionForm`, `collections::CollectionFieldPath`, `collections::CollectionPartition`, `collections::ServedFrom`, `collections::SourceWord`, `collections::CollectionWrite`, `collections::SourceProfile`, `collections::SourceForm`, `collections::COMPOSITE_KEY`, `spelling::suggestion`, `spelling::one_spelling_edit`, `crate::ast_routes::RouteDecl`, `crate::ast_routes::RoutePathParamDecl`, `crate::ast_routes::RouteGuardDecl`, `crate::ast_routes::RouteQueryParamDecl`, `crate::ast_routes::RouteParamKindAst`, `crate::ast_routes::RouteRedirectDecl`, `crate::ast_routes::RoutesDecl`, `crate::part::PLACEHOLDER_COLOR`, `crate::part::part_attr` | Same K names as definitions | same owner |

### `src/ast/collections.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `COMPOSITE_KEY` | `CS_COMPOSITE_KEY` | ROM |
| `CollectionForm { CompositeKey, ServedOrder, MappedField, AccountPartition }` | `CsCollectionForm` | document |
| `CollectionForm::tail(self)` | `cs_collection_form_tail` | document |
| `CollectionForm::word(self)` | `cs_collection_form_word` | document |
| `CollectionForm::ALL` | `CS_COLLECTION_FORM_ALL` | ROM |
| `CollectionForm::example(self)` | `cs_collection_form_example` | document |
| `SourceProfile { Shape, RemoteX3rs }` | `CsSourceProfile` | document |
| `SourceWord { Bare(arg0), Quoted(arg0), Number(arg0) }` | `CsSourceWord` | document |
| `SourceForm { Paged }` | `CsSourceForm` | document |
| `SourceWord::visit_spans` | `cs_source_word_visit_spans` | document |
| `SourceForm::word(self)` | `cs_source_form_word` | document |
| `SourceForm::example(self)` | `cs_source_form_example` | document |
| `ServedFrom(source, span, arguments)` | `CsServedFrom` | document |
| `CollectionFieldPath(field, field_span, pointer, pointer_span)` | `CsCollectionFieldPath` | document |
| `CollectionPartition(span)` | `CsCollectionPartition` | document |
| `CollectionDecl(name, shape, shape_span, key, key_kw_span, second_key, order, descending, order_served, order_span, span, origin_span, served, partition, key_span, field_paths)` | `CsCollectionDecl` | document |
| `CollectionDecl::forms(self)` | `cs_collection_decl_forms` | document |
| `CollectionOp { Add, Put, Set, Remove }` | `CsCollectionOp` | document |
| `CollectionWrite(action, target, target_span, op, op_span, result)` | `CsCollectionWrite` | document |
| `NameSpans::collection_writes(self)` | `cs_name_spans_collection_writes` | document |
| `NameSpans::collection_reads(self)` | `cs_name_spans_collection_reads` | document |
| `File::collections(self)` | `cs_file_collections` | document |

### `src/ast/controls.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `PropertyDecl(span, kind, name, lines)` | `CsPropertyDecl` | document |
| `PropertyKind { Always, After(arg0), Clock, NeverRefuses }` | `CsPropertyKind` | document |
| `PropertyLine(span, form)` | `CsPropertyLine` | document |
| `PropertyForm { Hold(name, test), Expr(arg0), OnlyWrites(arg0), Command(name, args) }` | `CsPropertyForm` | document |
| `RequiresClause(expr, span)` | `CsRequiresClause` | document |
| `PropertyValue { Number(arg0), String(arg0), Bool(arg0), None, Some, EmptyList }` | `CsPropertyValue` | document |
| `PropertyTest { Equal(arg0), Old, Add(arg0), Subtract(arg0), NotOld, In(arg0), AtLeast(arg0), AtMost(arg0), Whole, Stays(arg0) }` | `CsPropertyTest` | document |
| `is_scroll_document(tag, positional)` | `cs_is_scroll_document` | document |
| `is_input_switch(tag, positional)` | `cs_is_input_switch` | document |
| `is_input_multiple(tag, positional)` | `cs_is_input_multiple` | document |
| `input_control(tag, attrs)` | `cs_input_control` | document |
| `payload_control(tag, attrs)` | `cs_payload_control` | document |
| `edits_text(control)` | `cs_edits_text` | document |
| `unsupported_input_type(value)` | `cs_unsupported_input_type` | document |
| `text_input_type(value)` | `cs_text_input_type` | document |

### `src/ast/spelling.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `suggestion(name, candidates)` | `cs_suggestion_step` for iterators and `cs_suggestion` for packed words | document |
| `one_spelling_edit(a, b)` | `cs_one_spelling_edit` | document |

### `src/ast/vnext.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod vnext` | `tree/` | tree |
| `STYLE_LIST_ATTR` | `CS_STYLE_LIST_ATTR` | ROM |
| `OutcomeVariant { Ok, Pending, Failed, Idle }` | `CsOutcomeVariant` | document |
| `OutcomeVariant::as_str(self)` | `cs_outcome_variant_as_str` | document |
| `OutcomeVariant::from_name(name)` | `cs_outcome_variant_from_name` | document |
| `OutcomeSubject(name, is_mutation, gate)` | `CsOutcomeSubject` | document |
| `MatchPattern { Variant(qualifier, variant, bindings), StrLits(arg0), Wildcard }` | `CsMatchPattern` | document |
| `MatchPattern::bindings(self)` | `cs_match_pattern_bindings` | document |
| `MatchPattern::variant_name(self)` | `cs_match_pattern_variant_name` | document |
| `EnumMatchArm(pattern, body, span)` | `CsEnumMatchArm` | document |
| `ViewMatchArm(pattern, body, span)` | `CsViewMatchArm` | document |
| `StmtMatchArm(pattern, body, span)` | `CsStmtMatchArm` | document |
| `VNextSyntax(prop_defaults, enum_vocabs, refinements, fragments, named_slots, chrome, asserts, assert_scenarios, previews, app, holes, api_aliases, source_shapes, data_decls, route_static_pages)` | `CsVNextSyntax` | document |
| `VNextSyntax::extend(self, other)` | `cs_v_next_syntax_extend` | document |
| `StaticDataFormat { Json, Text }` | `CsStaticDataFormat` | document |
| `LoadedDataFile(format, display_path, text)` | `CsLoadedDataFile` | document |
| `DataDecl(name, ty, path, inline_expr, span, path_span, loaded)` | `CsDataDecl` | document |
| `EnumVocab(values, default, span)` | `CsEnumVocab` | document |
| `RefinementTarget { ShapeField(shape, field), Prop(component, prop), State(component, state), FnParam(func, param), FnRet(func), ActionParam(component, action, param), Data(name) }` | `CsRefinementTarget` | document |
| `RefinementTarget::describe(self)` | `cs_refinement_target_describe` | document |
| `ScalarRefinement(target, kind, span)` | `CsScalarRefinement` | document |
| `RefinementKind { Range(min, max), NonEmpty }` | `CsRefinementKind` | document |
| `FragmentDecl(name, params, body, span)` | `CsFragmentDecl` | document |
| `ChromeDecl(title, tab_bar, bar, scroll_edge_primary, span)` | `CsChromeDecl` | document |
| `AssertDecl(lhs, rhs, span)` | `CsAssertDecl` | document |
| `AssertStep { Do(action, args, span), Expect(lhs, rhs, span) }` | `CsAssertStep` | document |
| `AssertScenarioDecl(component, args, steps, span)` | `CsAssertScenarioDecl` | document |
| `PreviewDecl(name, options, provides, body, span)` | `CsPreviewDecl` | document |
| `AppDecl(root, capabilities, span)` | `CsAppDecl` | document |
| `AppCapability { Http(arg0, arg1), Routes(arg0), Timers(arg0), Storage(arg0), Named(arg0, arg1) }` | `CsAppCapability` | document |
| `NameSpans::vnext(self)` | `cs_name_spans_vnext` | document |
| `NameSpans::vnext_mut(self)` | `cs_name_spans_vnext_mut` | document |
| `File::vnext(self)` | `cs_file_vnext` | document |
| `File::asserts(self)` | `cs_file_asserts` | document |
| `File::assert_scenarios(self)` | `cs_file_assert_scenarios` | document |
| `File::previews(self)` | `cs_file_previews` | document |
| `File::app_decl(self)` | `cs_file_app_decl` | document |
| `File::typed_holes(self)` | `cs_file_typed_holes` | document |
| `File::prop_default(self, component, prop)` | `cs_file_prop_default` | document |
| `File::data_decls(self)` | `cs_file_data_decls` | document |
| `File::route_static_pages(self, route_name)` | `cs_file_route_static_pages` | document |

### `src/ast_routes.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod ast_routes` | `tree/` | tree |
| `RouteParamKindAst { Text, SafeUint, SafeInt, Bool, Enum(arg0) }` | `CsRouteParamKindAst` | document |
| `RoutePathParamDecl(name, kind, span)` | `CsRoutePathParamDecl` | document |
| `RouteQueryParamDecl(name, kind, default_value, identity, span)` | `CsRouteQueryParamDecl` | document |
| `RouteRedirectDecl(from_pattern, typed_params, to_route, status, span)` | `CsRouteRedirectDecl` | document |
| `RouteGuardDecl(condition, redirect_to, span)` | `CsRouteGuardDecl` | document |
| `RoutesDecl(slot, fields, rows, redirects, span)` | `CsRoutesDecl` | document |
| `RouteDecl(name, pattern, parent, tab, notfound, split, presentation, component, path_params, query_params, guard, fields, span)` | `CsRouteDecl` | document |

### `src/colours.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `ColorProfileDecl(name, attrs, span)` | `CsColorProfileDecl` | document |
| `ThemeDecl(entries, span)` | `CsThemeDecl` | document |
| `DesignSource(path, home, text, source_id, bindable, package, root)` | `CsDesignSource` | document |

### `src/module_decl.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `ModuleKind { Source, Send, Event }` | `CsModuleKind` | document |
| `ModuleDecl(name, declared, package, extension, kind, options, words, answers, args, raised, hold, budget, handler, live, request, sync, data_only, imported, view_only, substitute, span)` | `CsModuleDecl` | document |
| `PlatformWords(platform, package, words)` | `CsPlatformWords` | document |

### `src/part.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `part_attr(part, property)` | `cs_part_attr` | document |
| `PLACEHOLDER_COLOR` | `CS_PLACEHOLDER_COLOR` | ROM |

### `src/state.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod state` | `tree/` | tree |
| `STATES` | `CS_STATES` | ROM |
| `state_attr(state, property)` | `cs_state_attr` | document |
| `state_of(attr)` | `cs_state_of` | document |


## Scaffolding

The harness under oracle/ has 2,291 lines of Rust, Python, JS and shell
outside the adapter. The adapter and its generators have another 1,467.
The launcher has 54 lines. There are 789 lines of committed K vectors
and 1,120 lines of K tests. None count toward coverage.

The adapter uses u32 lengths for individual loans. It clones the spelling
iterator on demand and passes one candidate at a time. K decides when to
stop, which reference to keep and whether to request another pass.
It replaces the six Rust const methods for vocabulary with runtime K
queries. The parser's TUPLE constant and Rust static tables come from K
ROM. Additional Rust callers in const contexts would need a constant
projection too. The overlay changes only the scratch workspace and uses
the original test bodies. Record-only modules keep the Rust public type
declarations for callers. At parser publication the adapter loans routes,
profiles, theme, design sources and modules to the K builder and decodes
the resulting K storage. The fixtures also exercise fields that the
syntax tests leave empty. See [research.md](research.md) for limitations.
