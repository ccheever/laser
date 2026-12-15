# Contract syntax scope

This group owns the five files in coverage.csv. The contract follows
[PLAN.md](../PLAN.md). Counterparts below describe the interface.
Coverage and evidence distinguish implemented and tested entries.

| Rust interface | K counterpart | State owner |
|---|---|---|
| STATUS_CALLS | CS_SCOPE_STATUS, cs_scope_status | K immutable spellings in declaration order |
| Kind (Component, Call, Style, Decoration, Atom, Keyframes, Timeline), Kind::what | CsKind tags 0 through 6, cs_scope_what | K writes the refusal noun into a loan |
| Elsewhere (file, unit, declared, declaring) | CsElsewhere | Loader supplies document IDs, including the list of declaring units |
| Missing (kind, name, span) | CsMissing | Scope pass appends references in encounter order |
| Scope (names, unit, elsewhere, missing, refused, roster, builtin_types, shapes, foreign_shapes, modules, data_bindings) | CsScope and indexed lookup loans | Loader lends immutable name tables and answers roster requests. K owns lookup, shadowing, ordered missing and refusal logs |
| Scope::elsewhere, Scope::foreign_shape | cs_scope_elsewhere, cs_scope_foreign_shape | K returns an index into loader storage |
| rescope | cs_rescope | Pass owns traversal, local frames, rewrites, rekeying and diagnostics |
| bindings, calls, sources, type_names | cs_scope_collect channels bound, called, sources and typed | K owns unique sets for a File |
| component_sources, component_sources_with_commands | cs_scope_collect on a Component | K also emits command visits in order. Caller executes the callback |
| summary, FileRefSummary (bound, members_bound, called, sources) | cs_summary, CsFileRefSummary | K reads one File and owns four distinct sets |
| motion::Part (Text, Computed), literal_roles, split_top | TemplatePart IDs, cs_scope_roles, cs_scope_split | K owns token offsets and forward and backward slot sets |
| resolve_clock_timelines, resolve_clock_timelines_in | cs_resolve_clock_timelines with local declarations or an explicit name table | K owns style and component traversal, shadowing, replacements and first diagnostic |
| implicit_notfound, implicit_notfound_view | cs_implicit_notfound, cs_implicit_notfound_view | K selects eligible route loops and builds replacement bodies in a private view |

All document handles are local to a single checked UTF-8 occurrence tree.
Rows, ranges, edges and backing bytes remain with its owner. A pass borrows
a private generation. A successful pass publishes the initialized prefixes.
The adapter can inspect the completed prefix on a language diagnostic to
preserve Rust's observable edits. Capacity failure cancels the tentative
generation. Retry starts with the original input. A trap discards all
unpublished work with unknown charge. No loan escapes.

Run ./check.sh with the environment in [PORTING.md](../../../PORTING.md)
and RUST_TREE pointing at the pinned Exact3 tree. Build output goes under
CARGO_TARGET_DIR. The harness and Rust adapter are excluded from coverage.
