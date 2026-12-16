# Contract syntax in Laser K

This is the experimental interface at Exact3 fa6a2bcc. The [lead
table](coverage.csv) covers lex and cursor. See each other group's
coverage.csv for its implementation and tests.
The [plan](PLAN.md) assigns one writer per group. Entries below reserve
names for the entire crate. An interface entry alone confers no coverage.
## Lead implementation

The lead owns the frozen schema, lex and cursor groups. K
recognizes the grammar, computes every raw and logical token, decodes
strings, rounds decimal literals, recovers from malformed lines and
decides which rows to publish. It owns span operations, typed event
selection, host command vocabulary and type display on borrowed rows.
K also owns event intervals, lossless tree construction, raw delimiter
grouping, child order and node addresses. The parser cursor handles
top-level dispatch, recovery, disabled declarations, timelines,
ungrouped imports, function and action signatures, view and statement dispatch and depth,
conditional chains, match arms, literal attributes,
call delimiters, name binding and diagnostics, platform and dotted keys,
argument names, timer repairs, duplicate attribute checks, pending method
resolution and stable file diagnostic ordering. The [cursor notes](cursor/README.md)
describe the representation. Grammar entry and exit, most parsing,
expansion, rewriting and source formatting still use Rust.
The shared base helpers in vendor/base come from snapshot 007. The
production graph imports the 18 records it uses from a sibling
module that defines all 123 shared records on native64 and Wasm. PLAN.md describes the remaining local
declarations and the single-file build used for focused tests.
The [K parser package](EXPORTS.md#parser-calls-for-independent-k-modules) publishes child frames, pending calls, attribute values and source line lookups. The [expansion row and collection write interfaces](EXPORTS.md#expansion-rows-and-collection-writes) use the document lease.
Shipping Rust is unchanged. The ownership table describes the finished
design, including groups that have only declarations today.

For a direct call, loan the source, raw words, token words, diagnostic
words, decoded bytes and stack words to `cs_lex`. Use mode 0 for all
diagnostics, 1 for the first and 2 for the parser's recovering stream.
Read only the returned prefixes. The [plan](PLAN.md) gives field order
and lengths. Raw byte ranges refer to the original source. Logical text
ranges refer to the decoded buffer. Decimal payloads preserve binary64
bits. Error IDs are one-based indexes into CS_LEX_IDS, in encounter
order. Synthetic tokens have raw index CS_NONE. A zero status may
include lexical diagnostics. Other statuses refuse the entire attempt.

| Status | Meaning |
|---|---|
| 1 | Invalid UTF-8 at progress |
| 2 | Raw row space exhausted |
| 3 | Insufficient temporary stack |
| 4 | Logical token space exhausted |
| 5 | Insufficient diagnostic rows |
| 6 | Insufficient decoded bytes |
| 7 | Coordinate overflow |

Empty documents require space for one EOF and one stack word. For
ordinary inputs of length n the integration adapter loans n raw rows,
4n+3 logical rows, 20 diagnostics, n+8192 decoded bytes and n+1 stack
words. These are conservative choices for the oracle. A smaller loan can
be retried on refusal. K retains no allocations across calls. The type
printer separately takes a postorder tree and returns its byte length
or CS_NONE. See the [research notes](research.md) for limits.

## Calling and owning the interface

The flat replay joins production K into one module. The linked graph uses sibling modules for shared records, storage and document access. The Rust modules in the table map to
source groups. Re-exports share their definition. Read public fields
in declaration order with the same spelling, adding a trailing underscore
for K and C keywords. Tuple positions become `arg0`, `arg1` and so on. In an
enum row the alternatives name the corresponding K sum cases. Each
case lists its ordered CsRow payload cells in `shared.lsrk`. Raw and cooked tokens
and errors have dedicated packed representations in the [plan](PLAN.md).
Derived copying and comparison operate on values, with structural reads
for handles. Iterator methods advance an explicit cursor. Trait rows
cover implementations on the indicated values. No shared mutable globals.

| Owner | Rights and lifetime |
|---|---|
| ROM | Immutable K bytes and scalars. A table returns its zero-based entry index or CS_NONE. |
| scanner | Validates borrowed UTF-8. Allocates ordered raw rows, synthetic and decoded tokens and refusal messages within disjoint loans. Publishes counts on ordinary success. Caller retains the backing arrays and source until the final reader returns. |
| document | K builder owns tree rows, lists, UTF-8, spans and occurrence indexes. It releases a file generation together. Referenced values borrow that generation. |
| parser | Owns cursors, mark stack, refusals and unpublished AST. Commits full or permitted partial documents. |
| cursor | Borrows a document exclusively for edits or immutably for queries. Releases navigation scratch on return. |
| concrete tree | Owns interval order, children and trivia. Releases its ranges together after the last text query. |
| scope pass, normalizer, expansion | Each borrows the prior root and owns its staging rows, maps, counters and errors. Only the producing pass commits its result. |
| printer, migration | Each owns its output cursor and edits until validation. Caller gets the published prefix and can release it after use. |
| test fixture | Owns all backing data for one independent comparison. |

The default for resource refusal is no published root. Discard scratch
and retry from the original source with fresh cursors. Credits describe
logical work or available slots. Unexpected traps invalidate the attempt
and its accounting. Source character offsets are byte offsets.

## Rust to K index

Names and argument lists include public declarations inside private
modules, macro expansions, explicit trait methods and the public fields
and alternatives. Associated methods are qualified by receiver.

### `src/anatomy.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod anatomy` | `members/` | members |
| `Anatomy(parts, marks)` | `CsAnatomy` | document |
| `PartDecl(name, groups, span)` | `CsPartDecl` | document |
| `Mark(part, span, node, own)` | `CsMark` | document |
| `Anatomy::is_empty(self)` | `cs_anatomy_is_empty` | document |
| `PART` | `CS_PART` | ROM |
| `SECTION` | `CS_SECTION` | ROM |
| `declared(name, groups)` | `cs_anatomy_declared` | document |
| `written(name)` | `cs_written` | document |
| `take_marks(view)` | `cs_take_marks` | document |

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
| `suggestion(name, candidates)` | `cs_suggestion` | document |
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

### `src/clock.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `resolve_clock_timelines(file)` | `cs_resolve_clock_timelines` | scope pass |
| `resolve_clock_timelines_in(file, names)` | `cs_resolve_clock_timelines_in` | scope pass |

### `src/colours.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `ColorProfileDecl(name, attrs, span)` | `CsColorProfileDecl` | document |
| `ThemeDecl(entries, span)` | `CsThemeDecl` | document |
| `DesignSource(path, home, text, source_id, bindable, package, root)` | `CsDesignSource` | document |

### `src/cst.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod cst` | `cursor/cst.lsrk` | cst |
| `SyntaxKind { Root, Block, BraceBlock, IndentBlock, ParenGroup, BracketGroup, BraceGroup, Line, SlashdashItem, ComponentDecl, StyleDecl, ApiDecl, AssertDecl, AssertScenario, PreviewDecl, AppDecl, DataDecl, FragmentDecl, QueryDecl, ChromeBlock, ElementNode, ParenArgs, Attr, StyleRow, StateBlock, PartBlock, MediaBlock, OptionalType, GenericArgs, UnitLiteral, TernaryExpr, HoleExpr, Whitespace, Newline, Comment, Slashdash, Ident, Number, Str, Template, HexColor, AtIdent, Punct, Error }` | `CsSyntaxKind` | concrete tree |
| `CstToken(kind, text, start, end, line, col)` | `CsCstToken` | concrete tree |
| `CstChild { Token(arg0), Node(arg0) }` | `CsCstChild` | concrete tree |
| `CstNode(kind, address, children, start, end)` | `CsCstNode` | concrete tree |
| `CstNode::text(self)` | `cs_cst_node_text` and `cs_cst_query` | concrete tree |
| `CstNode::token_count(self)` | `cs_cst_node_token_count` and `cs_cst_query` | concrete tree |
| `CstNode::node_count(self)` | `cs_cst_node_count` and `cs_cst_query` | concrete tree |
| `CstNode::is_balanced(self)` | `cs_cst_node_is_balanced` and `cs_cst_query` | concrete tree |
| `CstNode::node_at(self, offset)` | `cs_cst_node_node_at` and `cs_cst_query` | concrete tree |
| `lex_cst(src)` | `cs_lex_cst` | concrete tree |
| `is_known_unit(unit)` | `cs_cst_is_known_unit` | concrete tree |
| `parse_cst(src)` | `cs_parse_cst` | concrete tree |
| `EditGeometryReport(wrap_diff_lines, silent_reparent_on_slip, cst_roundtrip_exact)` | `CsEditGeometryReport` | concrete tree |
| `measure_edit_geometry(src, wrapped, slipped)` | `cs_measure_edit_geometry` | concrete tree |

### `src/fmt.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod fmt` | `format/` | format |
| `WIDTH` | `CS_WIDTH` | ROM |
| `format(src)` | `cs_format` | printer |
| `format_canonical(src)` | `cs_format_canonical` | printer |
| `format_checked(src, check)` | `cs_format_checked` | printer |
| `format_scoped(src, canonical, check)` | `cs_format_scoped` | printer |
| `semantic_eq(a, b)` | `cs_semantic_eq` | printer |

### `src/fmt_slate.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod fmt_slate` | `format/` | format |
| `format_slate(src)` | `cs_format_slate` | printer |

### `src/grammar_table.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod grammar_table` | `lex/` | lex |
| `KEYWORDS` | `CS_KEYWORDS` | ROM |
| `TOP_LEVEL_KEYWORDS` | `CS_TOP_LEVEL_KEYWORDS` | ROM |
| `KNOWN_UNITS` | `CS_KNOWN_UNITS` | ROM |
| `OPERATORS` | `CS_OPERATORS` | ROM |
| `CONTINUATION_OPERATORS` | `CS_CONTINUATION_OPERATORS` | ROM |
| `STATE_PSEUDOS` | `CS_STATE_PSEUDOS` | ROM |
| `PART_PSEUDOS` | `CS_PART_PSEUDOS` | ROM |
| `is_known_unit(word)` | `cs_is_known_unit` | scanner |
| `known_unit_static(word)` | `cs_known_unit_static` | scanner |
| `is_top_level_keyword(word)` | `cs_is_top_level_keyword` | scanner |

### `src/idioms.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod idioms` | `members/` | members |
| `NOW_REFUSED` | `CS_NOW_REFUSED` | ROM |
| `METHODS` | `CS_METHODS` | ROM |
| `is_method(name)` | `cs_is_method` | document |
| `method_form(name, args)` | `cs_method_form` | document |
| `argument(name, i)` | `cs_argument` | document |
| `method_fix(name)` | `cs_method_fix` | document |
| `refusal(name)` | `cs_refusal` | document |

### `src/inline.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod inline` | `inline/` | inline |
| `lifted(name, n)` | `cs_lifted` | expansion |
| `DEVICE_FACTS` | `CS_DEVICE_FACTS` | ROM |
| `device_fact(r)` | `cs_device_fact` | expansion |
| `reads_device(r)` | `cs_reads_device` | expansion |
| `hoisted(component, name)` | `cs_hoisted` | expansion |
| `inline(file)` | `cs_inline` | expansion |
| `Expanded(root, thunks, owners, instances, body_instances, state_instances, action_instances, curried_args, region_instances, owned, requests, early, unexpanded)` | `CsExpanded` | expansion |
| `OwnedRow(name, component, span, shown)` | `CsOwnedRow` | expansion |
| `Thunk(name, expr, owner, instance, span)` | `CsThunk` | expansion |
| `Owner { Root, Instance, Arm(tag, arm) }` | `CsOwner` | expansion |
| `Instance(component, parent, span)` | `CsInstance` | expansion |
| `Expanded::component_actions(self)` | `cs_expanded_component_actions` | expansion |
| `expand(file)` | `cs_expand` | expansion |
| `expand_mapped(file)` | `cs_expand_mapped` | expansion |
| `expand_for_verification(file)` | `cs_expand_for_verification` | expansion |
| `expand_all(file, _mapped)` | `cs_expand_all` | expansion |
| `expand_checked(file, _mapped)` | `cs_expand_checked` | expansion |
| `expand_checked_selective(file, capture_callers, unexpanded)` | `cs_expand_checked_selective` | expansion |
| `expand_checked_for_verification(file)` | `cs_expand_checked_for_verification` | expansion |
| `expand_typed(file)` | `cs_expand_typed` | expansion |
| `expand_selective(file, compiled, capture_callers)` | `cs_expand_selective` | expansion |
| `expand_selective_sites(file, compiled, sites, capture_callers)` | `cs_expand_selective_sites` | expansion |
| `hygiene(expanded, file)` | `cs_hygiene` | expansion |
| `attribute_values(a)` | `cs_attribute_values` | expansion |
| `commands(body, name)` | `cs_commands` | expansion |
| Re-exports of `derives::resolved_derives`, `subst::subst_values` | Same K names as definitions | same owner |

### `src/inline/calls.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod calls` | `substitute/` | substitute |
| `MARK` | `CS_MARK` | ROM |
| `LIMIT` | `CS_LIMIT` | ROM |
| `size(body)` | `cs_size` | expansion |
| `Ambiguous(span, name, what, owner, declared)` | `CsAmbiguous` | expansion |
| `Ambiguous::ID` | `CS_AMBIGUOUS_ID` | ROM |
| `Ambiguous::message(self)` | `cs_ambiguous_message` | expansion |
| `ambiguous(file)` | `cs_ambiguous` | expansion |
| `expand_file(file)` | `cs_expand_file` | expansion |
| `hygiene(actions, records)` | `cs_calls_hygiene` | expansion |
| `shown(name)` | `cs_shown` | expansion |

### `src/inline/derives.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `resolved_derives(c)` | `cs_resolved_derives` | expansion |

### `src/inline/owned.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `ResourceDecl::request_reads(self)` | `cs_resource_decl_request_reads` | expansion |

### `src/inline/routes.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod routes` | `inline/` | inline |
| `ROUTE_ENTRY_VAR` | `CS_ROUTE_ENTRY_VAR` | ROM |
| `ROUTE_TAB_VAR` | `CS_ROUTE_TAB_VAR` | ROM |
| `ROUTE_HOLD_SLOT` | `CS_ROUTE_HOLD_SLOT` | ROM |
| `collect_expr_idents(expr, bound, out)` | `cs_collect_expr_idents` | expansion |
| `guard_root_resources(file, cond)` | `cs_guard_root_resources` | expansion |
| `has_settled_route_guards(file)` | `cs_has_settled_route_guards` | expansion |
| `expand_outlets(file, view)` | `cs_expand_outlets` | expansion |

### `src/inline/subst.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `subst_values(e, map)` | `cs_subst_values` | expansion |

### `src/lex_raw.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod lex_raw` | `lex/` | lex |
| `RawKind { Bom, Whitespace, Newline, Comment, Slashdash, Ident, Number, UnitNumber, Str, Template, HexColor, Punct, Error }` | `CsRawKind` | scanner |
| `RawToken(kind, start, end, line, col)` | `CsRawToken` | scanner |
| `RawToken::is_trivia(self)` | `cs_raw_token_is_trivia` | scanner |
| `RawToken::text(self, src)` | `cs_raw_token_text` | scanner |
| `scan_raw(src)` | `cs_scan_raw` | scanner |
| `split_unit_number(slice)` | `cs_split_unit_number` | scanner |

### `src/lexer.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod lexer` | `lex/` | lex |
| `TokenKind { Ident(arg0), Number(arg0), Unit(arg0, arg1), Str(arg0), Template(arg0), Punct(arg0), Newline, Indent, Dedent, Eof }` | `CsTokenKind` | scanner |
| `Token(kind, span)` | `CsToken` | scanner |
| `LexError(id, message, span)` | `CsLexError` | scanner |
| `Lexer` | `CsLexer` | scanner |
| `Lexer::tokenize(src, first_line)` | `cs_tokenize` | scanner |
| `Lexer::tokenize_at(src, origin)` | `cs_tokenize_at` | scanner |
| `Lexer::tokenize_all(src, origin)` | `cs_tokenize_all` | scanner |

### `src/lib.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod contract_syntax` | `lex/` | lex |
| `Span(line, col, end_col, source_id)` | `CsSpan` | scanner |
| `Span::at(line, col, end_col, source_id)` | `cs_span_at` | scanner |
| `Span::point(line, col)` | `cs_span_point` | scanner |
| `Span::Debug::fmt(self, f)` | `cs_span_debug_fmt` | scanner |
| `Span::eq(self, other)` | `cs_span_eq` | scanner |
| `Span::partial_cmp(self, other)` | `cs_span_partial_cmp` | scanner |
| `Span::cmp(self, other)` | `cs_span_cmp` | scanner |
| `Span::hash(self, state)` | `cs_span_hash` | scanner |
| `Span::Display::fmt(self, f)` | `cs_span_fmt` | scanner |
| `HOST_COMMANDS` | `CS_HOST_COMMANDS` | ROM |
| `TypeExpr::fmt(self, f)` | `cs_type_expr_fmt` | printer |
| `typed_event(event, control)` | `cs_typed_event` | scanner |
| Re-exports of `ast::*`, `clock::resolve_clock_timelines_in`, `clock::resolve_clock_timelines`, `cst::lex_cst`, `cst::CstChild`, `cst::EditGeometryReport`, `cst::parse_cst`, `cst::CstToken`, `cst::measure_edit_geometry`, `cst::CstNode`, `cst::SyntaxKind`, `inline::expand_all`, `inline::expand_typed`, `inline::Expanded`, `inline::expand`, `inline::expand_mapped`, `inline::inline`, `inline::expand_checked`, `inline::hygiene`, `inline::Instance`, `inline::Owner`, `inline::OwnedRow`, `lexer::Lexer`, `lexer::TokenKind`, `lexer::Token`, `midi::MidiStep`, `module_decl::PlatformWords`, `module_decl::ModuleKind`, `module_decl::ModuleDecl`, `normalize_vnext::EXACT_RM_SHAPE`, `normalize_vnext::EXACT_RM_RESOURCE`, `normalize_vnext::normalize_merged`, `notfound::implicit_notfound`, `parser::parse`, `parser::parse_source_partial`, `parser::is_reserved`, `parser::parse_source_all`, `parser::is_launch`, `parser::parse_source`, `parser::Partial`, `parser::same_launch`, `parser::parse_source_partial_raw`, `parser::SyntaxError`, `sequence::Sequence`, `share::share_calls`, `spans::VisitSpans`, `test_steps::FetchFailure`, `test_steps::CallFailure`, `walk::ChildListsMut`, `walk::Walk`, `walk::ChildLists`, `walk::ScopedChildListsMut`, `walk::Binds`, `walk::ScopedChildLists` | Same K names as definitions | same owner |

### `src/members.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod members` | `members/` | members |
| `MembersLine(path, at, span)` | `CsMembersLine` | document |
| `Splice(states, persist, derives, resources, mutations, actions, tasks, sequences)` | `CsSplice` | document |
| `Splice::after(c)` | `cs_splice_after` | document |
| `Members(lines, props, outer)` | `CsMembers` | document |
| `Deferred(name, if_action, in_block, error)` | `CsDeferred` | document |
| `declared(c)` | `cs_members_declared` | document |
| `splice(host, at, block)` | `cs_splice` | document |

### `src/midi.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `MidiStep { Prefer(state, inputs, outputs), Tap(input, data), TapClock(input, bpm, ms), Expect(output, data, at, present) }` | `CsMidiStep` | document |

### `src/migrate.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod migrate` | `migrate/` | migrate |
| `migrate(src)` | `cs_migrate` | migration |
| `is_slate_legacy(id)` | `cs_is_slate_legacy` | migration |
| `retired_edits(src)` | `cs_retired_edits` | migration |
| `is_retired(id)` | `cs_is_retired` | migration |

### `src/module_decl.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `ModuleKind { Source, Send, Event }` | `CsModuleKind` | document |
| `ModuleDecl(name, declared, package, extension, kind, options, words, answers, args, raised, hold, budget, handler, live, request, sync, data_only, imported, view_only, substitute, span)` | `CsModuleDecl` | document |
| `PlatformWords(platform, package, words)` | `CsPlatformWords` | document |

### `src/normalize_vnext.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `EXACT_RM_RESOURCE` | `CS_EXACT_RM_RESOURCE` | ROM |
| `EXACT_RM_SHAPE` | `CS_EXACT_RM_SHAPE` | ROM |
| `normalize_merged(file)` | `cs_normalize_merged` | normalizer |

### `src/normalize_vnext/view.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `WITH_STYLE_ALLOWED` | `CS_WITH_STYLE_ALLOWED` | ROM |

### `src/notfound.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `implicit_notfound(file)` | `cs_implicit_notfound` | scope pass |

### `src/params.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod params` | `members/` | members |
| `Params(identity, package, root, list)` | `CsParams` | document |
| `ComponentParam(name, kind, default, default_span, attrs, span)` | `CsComponentParam` | document |
| `ParamAttr(name, value, span)` | `CsParamAttr` | document |
| `ParamValue { Str(arg0), Number(arg0) }` | `CsParamValue` | document |
| `ATTRIBUTES` | `CS_ATTRIBUTES` | ROM |
| `ComponentParam::attr(self, name)` | `cs_component_param_attr` | document |
| `ParamValue::text(self)` | `cs_param_value_text` | document |

### `src/parser.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod parser` | `cursor/` | cursor |
| `SyntaxError(id, message, span)` | `CsSyntaxError` | parser |
| `SyntaxError::from(e)` | `cs_syntax_error_from` | parser |
| `SyntaxError::fmt(self, f)` | `cs_syntax_error_fmt` | parser |
| `MAX_REFUSALS` | `CS_MAX_REFUSALS` | ROM |
| `parse(src)` | `cs_parse` | parser |
| `parse_source(src, source_id)` | `cs_parse_source` | parser |
| `parse_source_all(src, source_id)` | `cs_parse_source_all` | parser |
| `Partial(file, errors, hidden)` | `CsPartial` | parser |
| `parse_source_partial(src, source_id)` | `cs_parse_source_partial` | parser |
| `parse_source_partial_raw(src, source_id)` | `cs_parse_source_partial_raw` | parser |
| Re-exports of `names::is_reserved`, `steps::same_launch`, `steps::is_launch` | Same K names as definitions | same owner |

### `src/parser/names.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `is_reserved(w)` | `cs_is_reserved` | parser |

### `src/parser/steps.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `is_launch(step)` | `cs_is_launch` | parser |
| `same_launch(a, b)` | `cs_same_launch` | parser |

### `src/part.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `part_attr(part, property)` | `cs_part_attr` | document |
| `PLACEHOLDER_COLOR` | `CS_PLACEHOLDER_COLOR` | ROM |

### `src/scope.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod scope` | `scope/` | scope |
| `STATUS_CALLS` | `CS_STATUS_CALLS` | ROM |
| `Kind { Component, Call, Style, Decoration, Atom, Keyframes, Timeline }` | `CsKind` | scope pass |
| `Kind::what(self)` | `cs_kind_what` | scope pass |
| `Elsewhere(file, unit, declared, declaring)` | `CsElsewhere` | scope pass |
| `Missing(kind, name, span)` | `CsMissing` | scope pass |
| `Scope(names, unit, elsewhere, missing, refused, roster, builtin_types, shapes, foreign_shapes, modules, data_bindings)` | `CsScope` | scope pass |
| `Scope::elsewhere(self, kind, name)` | `cs_scope_elsewhere` | scope pass |
| `Scope::foreign_shape(self, name)` | `cs_scope_foreign_shape` | scope pass |
| `rescope(file, scope)` | `cs_rescope` | scope pass |
| `bindings(file)` | `cs_bindings` | scope pass |
| `calls(file)` | `cs_calls` | scope pass |
| `sources(file)` | `cs_sources` | scope pass |
| `component_sources(component)` | `cs_component_sources` | scope pass |
| `component_sources_with_commands(component, command)` | `cs_component_sources_with_commands` | scope pass |
| `type_names(file)` | `cs_type_names` | scope pass |
| Re-exports of `summary::FileRefSummary`, `summary::summary` | Same K names as definitions | same owner |

### `src/scope/summary.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `FileRefSummary(bound, members_bound, called, sources)` | `CsFileRefSummary` | scope pass |
| `summary(file)` | `cs_summary` | scope pass |

### `src/sequence.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod sequence` | `members/` | members |
| `Sequence(name, gate, key, tracks, options, ended, span)` | `CsSequence` | document |
| `Sequence::option(self, name)` | `cs_sequence_option` | document |

### `src/share.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `share_calls(body, is_fn)` | `cs_share_calls` | expansion |

### `src/spans.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `VisitSpans` | `cs_visit_spans` | cursor |
| `VisitSpans::visit_spans(self, visit)` | `cs_visit_spans` | cursor |
| `Step::span(self)` | `cs_step_span` | cursor |

### `src/state.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod state` | `tree/` | tree |
| `STATES` | `CS_STATES` | ROM |
| `state_attr(state, property)` | `cs_state_attr` | document |
| `state_of(attr)` | `cs_state_of` | document |

### `src/tap.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `TapForm { Press, Hover, Dblclick, Contextmenu, Into(arg0), History(arg0), Pinch(scale, at), Wheel(dx, dy), MediaSession(action, seconds) }` | `CsTapForm` | document |

### `src/test_steps.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `StateComparison { Equal, AtLeast, AtMost, In }` | `CsStateComparison` | document |
| `FetchFailure::WORDS` | `CS_FETCH_FAILURE_WORDS` | ROM |
| `FetchFailure::named(word)` | `cs_fetch_failure_named` | document |
| `FetchFailure { Timeout, Refused, Status, Decode }` | `CsFetchFailure` | document |
| `FetchFailure::word(self)` | `cs_fetch_failure_word` | document |
| `CallFailure::WORDS` | `CS_CALL_FAILURE_WORDS` | ROM |
| `CallFailure::named(word)` | `cs_call_failure_named` | document |
| `CallFailure { UnknownSource, BadArguments, Unavailable }` | `CsCallFailure` | document |
| `CallFailure::word(self)` | `cs_call_failure_word` | document |
| `TestDecl(name, hosts, steps, span)` | `CsTestDecl` | document |
| `LayoutOperand { Points(arg0), BoxMeasure(target, dimension, offset) }` | `CsLayoutOperand` | document |
| `Step { Tap(target, form, modifiers, span), Drag(target, dx, dy, to, from, mouse, into, press, over, hold, during, span), Size(width, height, span), Epoch(value, span), TimeZone(zone, span), At(location, span), Locale(tag, span), Prefer(name, value, span), BeforeData(span), AnswerFetch(prefix, method, status, headers, body, span), FailFetch(prefix, kind, times, span), FailCall(source, kind, times, span), PassFetch(prefix, span), Request(method, path, body, persona, status, span), Fresh(seed, span), Seed(seed, span), Type(target, text, append, span), Key(target, key, phase, duration, span), Pick(target, paths, span), Authorize(cancel, span), Clipboard(target, edit, text, span), Clock(arg, span), Rotate(orientation, span), Fold(degrees, span), AwaitKeyboard(overlap, span), Resize(width, height, span), Screenshot(path, span), ExpectRefusal(target, span), ExpectTree(target, present, span), ExpectDisabled(target, disabled, span), ExpectFocused(target, span), ExpectLayout(target, dimension, comparison, value, tolerance, span), ExpectText(target, value, span), Reload(span), Close(span), Back(span), ExpectState(name, comparison, value, span), ExpectMediaSession(field, value, span), ExpectMediaSessionAction(action, present, span), ExpectSound(src, present, at, gain, ends, playback_rate, pan, by, span), ExpectWakelock(held, span), Midi(step, span), Perf(steps, span), ExpectPerf(subject, target, at_most, value, span), ExpectRequest(method, url, body, span), ExpectNoRequests(span), ExpectNoFailures(span) }` | `CsStep` | document |
| `Step::kind(self)` | `cs_step_kind` | document |
| `Step::KINDS` | `CS_STEP_KINDS` | ROM |
| `Step::failure_line(self)` | `cs_step_failure_line` | document |

### `src/tool.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `mod tool` | `members/` | members |
| `Consequence { Reads, Writes, Destroys }` | `CsConsequence` | document |
| `Consequence::word(self)` | `cs_consequence_word` | document |
| `Tool(name, consequence, additive, idempotent, closed, description, action, returns, fails, available, span)` | `CsTool` | document |
| `Tool::derive(tool, clause)` | `cs_tool_derive` | document |

### `src/walk.rs`

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| `Binds` | `CsBinds` | cursor |
| `Binds::iter(self)` | `cs_binds_iter` | cursor |
| `Binds::contains(self, name)` | `cs_binds_contains` | cursor |
| `Binds::is_empty(self)` | `cs_binds_is_empty` | cursor |
| `ScopedChildLists { Fixed(items, front, back), Arms(arg0) }` | `CsScopedChildLists` | cursor |
| `ScopedChildLists::next(self)` | `cs_scoped_child_lists_next` | cursor |
| `ScopedChildLists::next_back(self)` | `cs_scoped_child_lists_next_back` | cursor |
| `ScopedChildListsMut { Fixed(first, second), Arms(arg0) }` | `CsScopedChildListsMut` | cursor |
| `ScopedChildListsMut::next(self)` | `cs_scoped_child_lists_mut_next` | cursor |
| `ScopedChildListsMut::next_back(self)` | `cs_scoped_child_lists_mut_next_back` | cursor |
| `ChildLists` | `CsChildLists` | cursor |
| `ChildLists::next(self)` | `cs_child_lists_next` | cursor |
| `ChildLists::next_back(self)` | `cs_child_lists_next_back` | cursor |
| `ChildListsMut` | `CsChildListsMut` | cursor |
| `ChildListsMut::next(self)` | `cs_child_lists_mut_next` | cursor |
| `ChildListsMut::next_back(self)` | `cs_child_lists_mut_next_back` | cursor |
| `Node::child_lists(self)` | `cs_node_child_lists` | cursor |
| `Node::child_lists_mut(self)` | `cs_node_child_lists_mut` | cursor |
| `Node::scoped_child_lists(self)` | `cs_node_scoped_child_lists` | cursor |
| `Node::scoped_child_lists_mut(self)` | `cs_node_scoped_child_lists_mut` | cursor |
| `Node::children(self)` | `cs_node_children` | cursor |
| `Node::exprs(self)` | `cs_node_exprs` | cursor |
| `Node::walk(nodes)` | `cs_node_walk` | cursor |
| `Walk` | `CsWalk` | cursor |
| `Walk::next(self)` | `cs_walk_next` | cursor |
| `Expr::operands(self)` | `cs_expr_operands` | cursor |
| `Expr::scoped_operands(self)` | `cs_expr_scoped_operands` | cursor |
| `Expr::operands_mut(self)` | `cs_expr_operands_mut` | cursor |
| `Expr::scoped_operands_mut(self)` | `cs_expr_scoped_operands_mut` | cursor |
| `Expr::walk(self)` | `cs_expr_walk` | cursor |

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR
to the compiler, checker and writable cache and build directories.
Use K_PIN and EXACT3_PIN for the corresponding commits or use the pin
files in KPORT. Set RUST_TREE to the pinned Exact3 root. From this
directory run './check.sh'. For a standalone K build use './check.sh build'
without RUST_TREE. Both commands assemble the production sources from
GROUPS.tsv in [plan](PLAN.md) order, verify the module with Lean and
build native64 and wasm32. The full command tests conditional publication
and match arms against the checked tree builder, then runs each landed group's
check, then the original lex suite. See LEAD-NOTES.md for join details.

The check prints a fresh scratch directory first. The pinned compiler,
Lean checker, Rust workspace, offline Cargo cache, Node and Python 3
come from the lane. The test binary in the scratch workspace records
inputs only. A separate release program links the original crate to
record answers. All UTF-8 .contract files in the reference, boundary
cases and fixed seeds join the harvested inputs. Cases include origins,
ordered raw words, successful tokens or errors, binary64 bits and text.
The public Rust result hides raw_idx, so the K publication tests inspect
that field directly. The harness regenerates binary and K vector files
in scratch. They can be large.

The focused suite and each corpus shard run with `laser test`.
The shards run up to three at a time and may take a while. The
mutation runner accepts only a failing test in the expected family.
The check then verifies with Lean, links the K library, compares the
native ABI and runs the unmodified syntax and contract-validate suites
in the scratch workspace. The adapter replaces the grammar, raw and
logical lexer bodies. Rust still provides ABI conversion, lifetime
bridging, downstream logic, constant span constructors, the caller’s
hasher and the formatter for Rust Debug flags. K renders type and span
displays and selects typed events. The lexical_replay_by_file counts record which
cases reached K for lexical work independently of their owner’s test status. Read their other assertions as checks
of the mixed pipeline. The final Wasm run checks the lexer vectors
again in Node. Only a successful run writes [evidence.json](evidence.json).

Scaffolding measured with wc -l comprises 4,707 lines in check.sh
and the top level of oracle/, plus 554 lines in oracle/adapter/.
The cursor check and oracle add 9,252 lines, including its adapter
and omission checks. The shared scripts, generators and test files
add 1,573 lines. Compiler bindings live in scratch. These figures
are excluded from the ported totals.

Leave CS_SHARD_CACHE unset for a clean audit. During overlapping merge
cycles the lead can point it at private scratch to reuse passing lex
parity logs keyed by all generated program bytes, shard, host platform
and compiler pin. The evidence records the number of reused shards.
CS_SHARD_JOBS limits concurrent lexer replays to 1, 2 or 3 workers.
The default is 3. Set CS_SHARD_REVERSE=1 to start with the small
shards while another cycle covers the largest. A cache lock prevents
concurrent checks of the same generated program. The optional cache
uses fcntl on Linux and macOS. All settings run the same corpus.

Run `./check.sh bench` separately for the sole workload, tokenizing
apps/forma-starter/app.contract. Each timed sample covers 2,000 calls
with fresh loans. The trace build prints peak requested heap bytes
and allocation calls. The benchmark has no effect on coverage.

## Focused mutation audit

The compressed vector fragments in oracle/vectors/ come from the same
Rust producers as the full check. The check regenerates each fragment
and compares it byte for byte. Run the focused replays without Rust
using the compiler and cache environment from Reproduction.

```bash
python3 -B oracle/audit.py lex
python3 -B oracle/audit.py cursor
```

Run kmutate from the syntax directory, passing one production file
at a time. Use the lex command for shared.lsrk and the lexer files.
Select cursor for the cursor production files. For example, the
bounded sample uses the following command.

```bash
kmutate cursor/blocks.lsrk --root . --seed 1 --max 5 --jobs 1 \
  --run 'python3 -B oracle/audit.py cursor'
```

The graph exports cs_p_action_line and cs_p_action. The latter
owns nested control statements. The [ABI guide](cursor/README.md)
describes the fresh statement generation and fallback on collection
writes. The combined check replays 115 Rust statement samples and
178 conditional and match samples against Wasm. Native K then checks
every published field, cell, byte, event and log entry from that run.
The two control families also run under laser test. A separate
million-input native comparison checks statement kind, root span,
cursor progress, restored depth and refusal details. It uses the
original parser with the cursor group's scratch accessors. See
[the generator](oracle/nested.rs) for its seed and supported grammar.
For a mutation of cursor/assembly.lsrk, use the joined tests in the
disposable copy.

```bash
kmutate cursor/assembly.lsrk --root . --seed 1 --max 5 --jobs 1 \
  --run 'python3 -B oracle/join.py . && python3 -B oracle/assembly.py --prepare && "$LASER" test assembled.lsrk'
```

The full lex corpus remains in the normal check. This audit uses the
focused cases to keep repeated mutations practical.

## Joined group checks

The [tree](tree/README.md), [members](members/README.md) and
[walk](walk/README.md) implementations join before cursor. The first
includes checked row construction, control queries, spelling and state
attributes. The second contributes member payloads and queries. The
third handles bindings, traversal in both directions and staged
location edits. After cursor, [expressions](expr/README.md) supply
pattern parsing, expression rows and child requests. The
[declaration](decl/README.md) and [view](view/README.md) parsers
keep separate construction frames. Only document row IDs are shared.
The root check reconciles each owner's rows with GROUPS.tsv.
One writer owns each of the 93 paths. A missing group table contributes
only untouched entries. Coverage in the printed scratch directory uses
the original lead line counts, including the final empty split. A
standalone build needs no Rust files. To reproduce just the inventory
with RUST_TREE set, use the following commands from this directory.

```bash
src=$PWD
work=$(mktemp -d "$CARGO_TARGET_DIR/ledger.XXXXXXXX")
python3 -B oracle/join.py "$work"
(cd "$work" && python3 -B "$src/oracle/evidence.py" --ledger)
```

Group scripts inherit distinct Cargo target directories below
CARGO_TARGET_DIR/contract-syntax/groups. Keep them separate because
the same package and test names capture different input formats.
The join warns when a group's ledger mentions an implementation
missing from its manifest and appends that file in assignment order.
Only direct production files in that group's own directory qualify.

The [lead check results](lead-evidence.json) cover the standalone
and imported builds, joint statement checks and independent group
checks at the revisions listed there. The eighth combined check
crossed a compiler change and its members fixture failed to compile.
The isolated cursor check began after the switch. The corrected
members fixture passed the ninth check. The root evidence file
records the latest combined run with each group's own report.

The seventeenth merge at d3b9ae7f4 used compiler 9d7587d8. Both
build forms on both targets approved 6,734 of 10,636 sites. All
115 statement traces, 11 parity tests and 29 assembly mutations
matched expectations. The eleventh run finished seven group checks
and all lexical replays, then failed the final compiler pin check.
Its results remain scoped to that snapshot. The tree group now
compares the CLI plan digest failure to untouched Rust and records
the failing case separately.

At 39a698bc3 the three audited expression rows are partial. The
93-path ledger has 43 complete files at rung 3, three complete at
rung 2, seven partial and 40 untouched. The full cursor rerun at
981427d1f used base 004 and rejected 345 mutations. Snapshot 006
built on both targets and passed the joint tests. These results
have separate entries in lead-evidence.json. The root check needs
the checkout's examples/exact3/base/refresh.py and base/snapshot/
beside the contract directory, including when testing an archive.

The nineteenth join at e03ed7bd3 used compiler 9d7587d8 and base
006. Both forms on both targets approved 6,873 of 10,825 sites
with 3,952 residual. The cursor later
passed a full run at a8f5b5be5. The four focused
changes through 0fc117ad6 are separate entries in lead-evidence.json.
The lexer regenerated matching input bytes and reused 52 passing
parity shards from the independent base 006 run.

At 5ac49c619 the expression group's audit response restored its
three parser files to complete at rung 3. The combined ledger has
46 complete files at rung 3 (13,149 lines), three complete at rung 2
(2,189), three partial at rung 3 (1,096), one partial at rung 1
(1,430) and 40 untouched (23,317). The group ledger and evidence for
that change are in expr/. The lead's four partial files remain lib.rs,
parser.rs, parser/blocks.rs and parser/migration.rs.

The focused run at d36774249 adds expression side records, default
arm repairs and malformed token windows. The cursor passed 88 tests
and rejected 13 new mutations. The 16 joint tests at 746a1a017
exercise the lexer, typed bounds and retired arm text together.
These two entries in lead-evidence.json give the scope of each run.

## Combined evidence on base 006

[evidence.json](evidence.json) records the successful combined run
at 1f1d42eb45 on compiler 335a4d45 and Exact3 fa6a2bcc. All seven
group commands and the root lexer passed. The two build forms agreed
on native64 and wasm32. Lean certified 7,014 of 11,068 sites. The
remaining 4,054 retain runtime checks. The record readers passed
123 tests. The joint checks passed 18 tests, 115 traces and 59
mutations. Both lexer targets matched 17,332 vectors. All 52
corpus shards ran independently on this same compiler, then the
root check verified matching inputs and reused those parity logs.

The ledger covers 93 files and 41,181 lines. Of those, 46 files
are complete at rung 3, three complete at rung 2, four partial and
40 untouched. All 12 test files remain untouched. Rust integration
tests and generated comparisons are evidence for the implementation
rows. They do not constitute ports of the Rust test files.

The tree CLI comparison has 28 passes and the same three failing
assertions on stock and adapted builds. The view group reports 18
inputs on which Rust stalled and K returned a diagnostic. Those
are distinct outcomes. See research.md for details.

The [cursor report](cursor/evidence.json) at 1f1d42eb45 on compiler
335a4d45 covers 88 parity tests, 122 trees, 434 rejected mutations,
168 integrations and 64 detected omissions. The million generated
inputs include 496,809 partial parse refusals. The reference and
installed outputs matched for all inputs.

At d93169cd3, cs_p_collect_calls turns the expression log into
the two call sections needed for resolution. The 18 joined tests
passed, and all 14 new targeted mutations were rejected. Both
native and Wasm builds matched the 115 action traces. The Rust
adapter still supplies its own call lists during integration.

## Generated lexical comparisons

The root check compiles the same observer into two isolated copies,
one with unchanged Rust bodies and one with the installed lexer.
A seeded generator sends one million UTF-8 sources to both and
compares raw tokens, logical tokens, private raw indices, numeric
bits, errors and recovery. Public first-error and all-error entry
points run separately. Unit queries use ASCII unit candidates, as
the Rust splitter expects. Another million byte strings verify the
raw and logical scanners' invalid UTF-8 offsets against Rust string
validation. Each omission trial suppresses one generated binding in
isolation and requires a failed comparison or an adapter assertion.

The lead and cursor checks disable Cargo release LTO for standalone
rustc drivers that link ordinary object code. Tree and members request
thin LTO explicitly and build their dependencies with the same setting.
The exact-motion dependency comes from
the Cargo artifact record of this build.

The cursor group also checks one million generated sources through
the installed tree and parser interfaces and suppresses each of 64
cursor calls in turn. Its geometry comparison borrows the raw token
rows to distinguish a delimiter leaf from the end of a comment.
Set CS_MUTATION_JOBS to 1, 2 or 3 for independent joint and cursor
mutation processes. The default is one. All jobs use separate
filenames and require failure in the selected test family.

## Current inventory on base 007

The 168-source join at aa4e82d684 includes all 16 groups. The
combined ledger uses all 93 paths and the 41,181 lines in the brief.
The earlier combined evidence covers seven groups. The table below
reports the strongest claim of each path's writer.

| Claim | Files | Rust lines |
| --- | ---: | ---: |
| Complete at rung 3 | 61 | 21,174 |
| Complete at rung 2 | 3 | 2,189 |
| Partial at rung 3 | 2 | 781 |
| Partial at rung 2 | 6 | 3,544 |
| Partial at rung 1 | 3 | 2,828 |
| Untouched | 18 | 10,665 |

## File, expression and attribute consumers

[EXPORTS.md](EXPORTS.md) lists the standalone shared/document.lsrk
interface for contract/lower and contract/cli. File assembly accepts
the live declaration stream in grammar order. The lease indexes the
checked syntax tree, retains original source occurrences across
expansion and rejects cycles before publishing a batch of edits.
The source.lsrk reader feeds the merged normalizer for the supported
declarations listed in EXPORTS.md. Unfinished productions return 4.
The dependent requests in SEAMS.tsv overlap each other and are
excluded from the Rust coverage totals.

Run bash shared/source-check.sh with RUST_TREE set to compare source
projections and first refusals against the pinned Rust implementation.
The fixtures include all 210 .contract files under the pinned contract
directory. Inputs through 480 bytes and 3,584 bytes retain their
earlier storage limits. The largest pinned file is 26,725 bytes.
The test driver reserves 32 KiB for input and callers choose their
own limits.
The same check exercises full, verification, selective and typed
component expansion, including ordered refusals, region tags,
their declaring instances and direct action calls before and after
caller hygiene. The host replays each Wasm
input against the native library and compares the status, all 36
summary words and all 1,024 output bytes, including untouched bytes.
This verifies target agreement for the probe. The Rust oracle checks
a subset of document fields and operand paths.
The equality-check.sh and expanded-check.sh scripts under shared/
exercise cleared-file comparison, thunks, owner and module lookup,
scoped expressions and ambiguous calls independently.

Run bash shared/document-check.sh for a sibling import, three-arm
tests and freestanding probes. The full check additionally uses
cursor/inspection.lsrk on the initialized prefixes returned by the
joined lexer, expression and statement grammar. The host checks both
preorder and direct child IDs against the independently decoded
grammar fields. It compares all initialized native words with Wasm.
The projection uses no Rust adapter inside the K parser.

## Source checks by stage

The Rust driver in oracle/source.rs reads inputs and projects File
fields and diagnostics. oracle/source_extensions.rs handles extended
declaration fields. oracle/source_expansion.rs checks expansion modes,
including operand and action traversal. The three files have 726, 403
and 605 lines respectively. They are test scaffolding.

The K entry and its loan setup live in shared/source_tests.lsrk.
shared/source-check.sh adds the region, view, declaration and expansion
probes in order. All three test arms and both release targets use the
same assembled entry in the scratch directory. The K expander is
assembled separately by shared/action-vendor.py, which is also the
consumer build path in EXPORTS.md.
