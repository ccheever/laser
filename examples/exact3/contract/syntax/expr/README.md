# Expression parser group

This group owns the four parser modules below. None exports a public
crate item. The table covers the parser-visible interface, including
the two module functions. Private grammar steps can share the explicit
continuation stack. See coverage.csv for what is implemented.

The cursor owns token position, source identity, recovery and publication.
The lexer loans an initialized token stream and decoded UTF-8 bytes.
K owns grammar decisions, nesting, row allocation, ordered edges, text
and side effects inside caller-loaned storage. Only a successful result
publishes a tree. A capacity refusal discards the attempt, including its
lengths. A trap discards it with unknown charge. The caller can retry from
the saved input with larger disjoint buffers. No loan escapes the call.

| Module | Rust | K target | State owner |
|---|---|---|---|
| expr | `record_expression` | `cs_p_record_expression` | document side tables |
| expr | `expr` | `cs_p_expr` | expression parser |
| expr | `built` | `cs_p_built` | expression parser |
| expr | `nest` | `cs_p_nest` | expression parser |
| expr | `ternary` | `cs_p_ternary` | expression parser |
| expr | `binary` | `cs_p_binary` | expression parser |
| expr | `unary` | `cs_p_unary` | expression parser |
| expr | `postfix` | `cs_p_postfix` | expression parser |
| expr | `primary` | `cs_p_primary` | expression parser |
| expr | `arrow_ahead` | `cs_p_arrow_ahead` | cursor (read only) |
| expr | `arrow_params` | `cs_p_arrow_params` | expression parser |
| expr | `arrow` | `cs_p_arrow` | expression parser |
| expr | `template` | `cs_p_template` | expression parser |
| enums | `id_type` | `cs_p_id_type` | declaration builder |
| enums | `parse_id_expr` | `cs_p_parse_id_expr` | expression parser |
| enums | `is_enum_match_ahead` | `cs_p_is_enum_match_ahead` | cursor (read only) |
| enums | `parse_match_pattern` | `cs_p_parse_match_pattern` | expression parser |
| enums | `enum_match_expr` | `cs_p_enum_match_expr` | expression parser |
| slate | `eat_block_colon` | `cs_p_eat_block_colon` | expression parser |
| slate | `eat_block_colon_newline` | `cs_p_eat_block_colon_newline` | expression parser |
| slate | `slate_type_decl` | `cs_p_slate_type_decl` | declaration builder |
| slate | `is_slate_enum_eq_ahead` | `cs_p_is_slate_enum_eq_ahead` | cursor (read only) |
| slate | `slate_enum_eq_decl` | `cs_p_slate_enum_eq_decl` | declaration builder |
| slate | `eat_tag_hash_id` | `cs_p_eat_tag_hash_id` | node builder |
| slate | `parse_slate_style_when` | `cs_p_parse_slate_style_when` | node builder |
| slate | `slate_indented_match_expr` | `cs_p_slate_indented_match_expr` | expression parser |
| vnext | `format_unit_number` | `cs_p_format_unit_number` | text writer |
| vnext | `canonical_html_tag` | `cs_p_canonical_html_tag` | text writer |
| vnext | `at_slashdash` | `cs_p_at_slashdash` | cursor (read only) |
| vnext | `skip_slashdash_node` | `cs_p_skip_slashdash_node` | expression parser |
| vnext | `node_hole` | `cs_p_node_hole` | node builder |
| vnext | `node_empty` | `cs_p_node_empty` | node builder |
| vnext | `view_rest_let` | `cs_p_view_rest_let` | node builder |
| vnext | `parse_action_type` | `cs_p_parse_action_type` | declaration builder |
| vnext | `apply_optional_suffix` | `cs_p_apply_optional_suffix` | declaration builder |
| vnext | `parse_optional_refinement` | `cs_p_parse_optional_refinement` | document side tables |
| vnext | `parse_enum_vocab` | `cs_p_parse_enum_vocab` | document side tables |
| vnext | `build_nullish_coalesce` | `cs_p_build_nullish_coalesce` | expression parser |
| vnext | `build_optional_member` | `cs_p_build_optional_member` | expression parser |
| vnext | `try_vnext_collection_method` | `cs_p_try_vnext_collection_method` | expression parser |
| vnext | `try_outcome_is` | `cs_p_try_outcome_is` | expression parser |
| vnext | `parse_typed_hole` | `cs_p_parse_typed_hole` | document side tables |
| vnext | `at_percent_unit` | `cs_p_at_percent_unit` | cursor (read only) |
| vnext | `apply_physical_unit` | `cs_p_apply_physical_unit` | expression parser |
| vnext | `parse_duration_expr` | `cs_p_parse_duration_expr` | expression parser |
| vnext | `parse_paren_element_args` | `cs_p_parse_paren_element_args` | node builder |
| vnext | `wrap_for_empty` | `cs_p_wrap_for_empty` | node builder |
| vnext | `parse_view_let_header` | `cs_p_parse_view_let_header` | node builder |
| vnext | `node_section` | `cs_p_node_section` | node builder |
| vnext | `node_with_style` | `cs_p_node_with_style` | node builder |
| vnext | `finalize_element` | `cs_p_finalize_element` | node builder |
| vnext | `parse_component_call_args` | `cs_p_parse_component_call_args` | declaration builder |
| vnext | `parse_component_inline_params` | `cs_p_parse_component_inline_params` | declaration builder |
| vnext | `parse_directional_member` | `cs_p_parse_directional_member` | declaration builder |

Build from this directory with `./check.sh build`. Set RUST_TREE to
the pinned checkout for `./check.sh` and `./check.sh bench`. Use the
compiler, Lean checker, cache and Cargo environment from PORTING.md.
The first benchmark is arrow lookahead over a fixed token stream.
Compare alternating optimized runs with equal result counts, excluding
tokenization and recording both time and backing storage.

## Assembly and ownership

Join `lex tree members cursor expr` with the lead's `oracle/join.py`.
The group contributes 16 K sources, 2,326 lines in manifest order.
Only the lexer or an equivalent trusted packer may supply tokens.
Use valid UTF-8, half-open byte ranges, eleven words per token and a
terminal EOF. Preserve raw token IDs for CST events. The scanner owns
validation. Arbitrary integer slices are outside the parser contract.

Before parsing a stream with templates, call `cs_ex_expand` once on a
writable loan. It appends bounded fragment streams after the original
EOF, preserving byte columns, nested interpolation and deferred errors.
Keep the expanded tokens immutable for the remaining calls. Pass the
original count to the parser. Other groups can use `cs_p_expr` on
their existing document or `cs_ex_parse` on a fresh output generation.
The latter accepts these modes.

| Mode | Entry | Result |
|---|---|---|
| 0 | expression | Expr row |
| 1 | arm pattern | MatchPattern row |
| 2 | Id after the keyword | TypeExpr row |
| 3 | duration | Expr row |
| 4 | arrow parameters | ordered list of name and span pairs |
| 5 | callback | Expr row |

The 22-word state starts with position, original count, depth, last tree
height, binder counter, occurrence count, strict equality stop flag,
CST enabled flag and anchor token. On return 7 holds the event count
or CS_NONE. Word 9 counts four-word effect records. Words 10 through
13 hold a refusal span, 14 the message size, 15 occurrence work and
16 through 20 the row, cell, range, edge and byte lengths. The ordered
log records ranges, holes, method calls, retired syntax, unresolved
free calls and name spans. In an expression record of kind 3 the
three payloads identify the else token, message range and edit range.
The caller publishes those tables alongside
the accepted document. CST and recovery belong to cursor.

## Continuations

`cs_ex_next` runs one Slate or vNext production to a request, result
or error. Initialize a separate zeroed frame with 32 words plus one
word per input token for duplicate detection. Set word 0 to the start
position, 17 to view depth, 20 to the CST flag and 23 through 26 to
the input span. Keep one frame per open production. The parser owns
the remaining state across calls. A parent supplies the requested
child result and position before resuming. No Rust callback is needed
inside K. A failed child unwinds the open production. A disabled child
uses a separate effect store and retains its token progress and CST.

| Modes | Productions |
|---|---|
| 1–5 | shape, enum, hash ID, style condition, colon and newline |
| 6–9 | optional type, refinement, vocabulary, action type |
| 10–13 | inline parameters, directional member, element arguments, component arguments |
| 14–18 | discarded node, hole, empty, let with body, let header |
| 19–21 | section, with style, final element |

The result value selects a request or a constructor. Word 27 is zero
for a request alone. For a constructor its upper byte gives the shared
type and its lower byte the variant. On refusal it gives message size.
The event kind and half-open raw range occupy 28 through 30. Supply
resolved child IDs and primitive cells in shared schema order to
`cs_ex_commit` to obtain a checked row ID in the caller's tree.
The adapter materializes the same commands as Rust values, forwarding
child calls outside these four modules to the original owners. See
`oracle/adapter/requests.rs` for the request dispatch and field loans.
The parent owns previously built children and enclosing lists.
`cs_p_wrap_for_empty` emits postorder constructors over those children.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
For the reference checks also provide RUST_TREE, K_PIN and EXACT3_PIN
and select the pinned Rust toolchain. Run `./check.sh build` for Lean
verification and both K builds with RUST_TREE unset. Run `./check.sh`
for the complete comparison. The first output line names a fresh
scratch directory inside CARGO_TARGET_DIR. It contains evidence.json
after success. The copy here records a completed run. The check leaves
the source checkout alone. Before the join, the published base
refresh tool checks the contents of the shared vendor directory in a
scratch copy. It replaces recognized older files with the latest
published files and stops on unrecognized edits. The second pass
verifies the resulting copies. The report lists each match and
evidence.json records the snapshot and file hashes.

The fixed vectors compare the returned tree fields, exact diagnostics,
cursor and side effects. NaNs compare by class. All other floating
point values in these vectors compare bit for bit, including signed
zeros. The Wasm driver also tests a separate generated corpus.

The native generator uses seed 0x5ca1e1196000f00d. It runs one million
comparisons for each of the 38 retained adapter entries. Inputs include
the token stream, source origin and production arguments. Spellings
repeat for small grammars such as the empty node. A lexer error does
not count as a parser call. A separate million byte sequences exercise
the UTF-8 boundary of the joined lexer. See research.md for what each
comparison observes. The two workers write even.log and odd.log.
A mismatch prints the entry, index, random word and input. To replay
from the scratch directory, run `./generated` with no arguments.

Each call in the instrumented adapter must reach the K binding and
mode for its production. Child calls have separate checks. The audit
also substitutes the Rust let header with its K expression child and
requires both direct and nested probes to detect the substitution.

The audit driver also runs 82 regression inputs, including public
parse calls, followed by 1.2 million generated cases combining
ternaries, nullish coalescing, logical operators, percentages, failed
interpolations, calls, shorthand attributes and view headers. Run `./audit` in scratch to replay them.

The main check seeds 33 faults in two batches. Its boundary tests
include the retired boolean operator inside a nullish expression,
indented ternaries, trailing dollars, percent followers and duplicate
names. Each seeded fault must fail its designated replay case.

Run `./check.sh mutate` for the separate per-file kmutate sweep with
seed 20261215. EX_FILES selects files and EX_MAX changes the sample count
from two per file. Controls share a successful replay only within
the sweep and only for an identical SHA-256 digest of the joined test
program.

Scaffolding is excluded from coverage. The capture and test harness
has 958 Rust, 278 Python, 78 shell, 181 JavaScript and 532 K lines.
The adapter has 431 Rust, 160 Python and 12 shell lines. The group
launcher adds 46 shell lines. Generated bindings, derived codecs,
fixtures and logs are excluded from those counts.
