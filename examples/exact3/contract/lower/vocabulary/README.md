# Contract lowering vocabulary

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the port environment.
The table defines the interface. See coverage.csv for implementation status.
Inputs are borrowed UTF-8 and fixed-width IDs. Callers lend disjoint output
slices for one call, publish only successful results and release all storage.
CL_NONE means absent or an unpublished short write for byte writers.
The frozen ClCompileAttr and ClStyleHost fields index immutable text ranges.

| Rust item | K counterpart | State |
|---|---|---|
| `dataset::PAINT_PARTS` | `CL_DATASET_PAINT_PARTS` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::data_words, data_words` | `cl_dataset_data_words` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::hatch_words, hatch_words` | `cl_dataset_hatch_words` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::is_word` | `cl_dataset_is_word` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::part_value` | `cl_dataset_part_value` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::reserved` | `cl_dataset_reserved` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::word` | `cl_dataset_word` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `editor_grammar::KEYWORDS` | `CL_EDITOR_GRAMMAR_KEYWORDS` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `editor_grammar::check_source` | `cl_editor_grammar_check_source` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `editor_grammar::generate_textmate_grammar` | `cl_editor_grammar_generate_textmate_grammar` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `editor_grammar::generate_treesitter_grammar` | `cl_editor_grammar_generate_treesitter_grammar` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `mod dataset` | `cl_dataset_*` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `mod editor_grammar` | `cl_editor_grammar_*` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `mod part_colors` | `cl_part_colors_*` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `mod vocab` | `cl_vocab_*` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `part_colors::COLORS` | `CL_PART_COLORS_COLORS` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `part_colors::components` | `cl_part_colors_components` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `part_colors::property` | `cl_part_colors_property` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `vocab::ATTR_CANDIDATES` | `CL_VOCAB_ATTR_CANDIDATES` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::BOX_TRANSFORM_REFUSAL` | `CL_VOCAB_BOX_TRANSFORM_REFUSAL` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::BUTTON_DEFAULT_NOTE` | `CL_VOCAB_BUTTON_DEFAULT_NOTE` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::COMPILE_ATTRS` | `CL_VOCAB_COMPILE_ATTRS` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::CONTEXTUAL` | `CL_VOCAB_CONTEXTUAL` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::CompileAttr` | `ClCompileAttr` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::CompileAttr.{name, accepts, only, note}` | `ClCompileAttr.{name, accepts, only, note}` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::DATA_NOTE` | `CL_VOCAB_DATA_NOTE` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::HTML_CANDIDATES` | `CL_VOCAB_HTML_CANDIDATES` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::MODULE_NOTE` | `CL_VOCAB_MODULE_NOTE` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::RENAMED_CANDIDATES` | `CL_VOCAB_RENAMED_CANDIDATES` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::STYLE_DEFAULTS` | `CL_VOCAB_STYLE_DEFAULTS` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::STYLE_HOSTS` | `CL_VOCAB_STYLE_HOSTS` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::StyleHost` | `ClStyleHost` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::StyleHost.{host, on, none, why}` | `ClStyleHost.{host, on, none, why}` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::TAG_CANDIDATES` | `CL_VOCAB_TAG_CANDIDATES` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::TAG_NOTES` | `CL_VOCAB_TAG_NOTES` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::TRANSFER_FIELDS` | `CL_VOCAB_TRANSFER_FIELDS` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::accepts` | `cl_vocab_accepts` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::attrs` | `cl_vocab_attrs` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::authored_names` | `cl_vocab_authored_names` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::codec` | `cl_vocab_codec` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::collection_edge_refusal` | `cl_vocab_collection_edge_refusal` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::color_roles` | `cl_vocab_color_roles` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::compile_attr` | `cl_vocab_compile_attr` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::default` | `cl_vocab_default` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::detent_out_of_order` | `cl_vocab_detent_out_of_order` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::detent_word` | `cl_vocab_detent_word` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::html_tags` | `cl_vocab_html_tags` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::open_set` | `cl_vocab_open_set` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::refusal` | `cl_vocab_refusal` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::renamed` | `cl_vocab_renamed` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::screen_lock_note` | `cl_vocab_screen_lock_note` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::shorthand_rows` | `cl_vocab_shorthand_rows` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::style_hosts` | `cl_vocab_style_hosts` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::tag_note` | `cl_vocab_tag_note` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::tags` | `cl_vocab_tags` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::takes_roles` | `cl_vocab_takes_roles` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| `vocab::transition_properties` | `cl_vocab_transition_properties` | K owns immutable tables, selection, formatting and order. Tags supplies target descriptors. |
| build.rs lex, scan, default_text, main | cl_vocab_build_scan, cl_vocab_build_schema | K owns tokens, candidate extraction, defaults, hints and host expansion. Build host lends input bytes and persists output. |
| vocab::IMAGE_HINTS | CL_VOCAB_IMAGE_HINTS | K owns the immutable hint table. |
| vocab::attrs_ref, style_longhand | cl_vocab_attrs, cl_vocab_style_longhand | K owns deduplication and reverse lookup. |
| style_hosts::undrawn | cl_style_hosts_undrawn | K owns scope traversal, grouping, target order, counts and warning text. |
| dataset::refused, paint_part, data_row, dataset_bindings | cl_dataset_refused, cl_dataset_paint_part, cl_dataset_data_row, cl_dataset_bindings | K owns selection, refusal order and binding keys. Expressions supplies typed code. |
| part_colors::declaration, Lowerer::check_part_colors | cl_part_colors_declaration, cl_part_colors_check_part_colors | K owns lookup, refusal and ordered color requests. Values checks each TextColor. |
