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

The initial slice builds look.lsrk. The other methods in the table
describe the intended interface. The initial Rust oracle and packing
scaffold use the line counts reported by
`wc -l oracle/*.rs oracle/adapter/*.rs`. No adapter is installed yet.
