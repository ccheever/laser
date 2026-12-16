# Contract lowering vocabulary

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the port environment.
The table defines the interface. See coverage.csv for implementation status.
Inputs are borrowed UTF-8 and fixed-width IDs. Callers lend disjoint output
slices for one call, publish only successful results and release all storage.
CL_NONE means absent or an unpublished short write for byte writers.
Compile attribute fields are ordinals into CL_VOCAB_COMPILE_ATTRS.
ClStyleHost pairs a host code and fidelity bit with immutable schema offsets.

| Rust item | K counterpart | State |
|---|---|---|
| `dataset::PAINT_PARTS` | `CL_DATASET_PAINT_PARTS` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::data_words` | `cl_dataset_file_words`, `cl_dataset_data_words` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::hatch_words` | `cl_dataset_file_words`, `cl_dataset_hatch_words` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::is_word` | `cl_dataset_is_word` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::part_value` | `cl_dataset_part_value` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::reserved` | `cl_dataset_reserved` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `dataset::word` | `cl_dataset_word` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `editor_grammar::KEYWORDS` | `CS_KEYWORDS` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `editor_grammar::check_source` | `cl_editor_grammar_job`, `cl_editor_reply` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `editor_grammar::generate_textmate_grammar` | `cl_editor_grammar_generate_textmate_grammar` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `editor_grammar::generate_treesitter_grammar` | `cl_editor_grammar_generate_treesitter_grammar` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `mod dataset` | `cl_dataset_*` | Dataset pass owns word selection, binding order and diagnostics. The caller owns spans and plan storage. |
| `mod editor_grammar` | `cl_editor_grammar_*` | K owns ordering, escaping, output length and stage selection. Entry supplies lowering results. |
| `mod part_colors` | `cl_part_colors_*` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `mod vocab` | `cl_vocab_*` | K owns the tables and results. Tags supplies descriptors. |
| `part_colors::COLORS` | `CL_PART_COLORS_COLORS` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `part_colors::components` | `cl_part_colors_components` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `part_colors::property` | `cl_part_colors_property` | K owns color selection and component ranges. The caller lends source bytes and style validation results. |
| `vocab::ATTR_CANDIDATES` | `CL_VOCAB_ATTR_CANDIDATES` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::BOX_TRANSFORM_REFUSAL` | `CL_VOCAB_BOX_TRANSFORM_REFUSAL` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::BUTTON_DEFAULT_NOTE` | `CL_VOCAB_BUTTON_DEFAULT_NOTE` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::COMPILE_ATTRS` | `CL_VOCAB_COMPILE_ATTRS` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::CONTEXTUAL` | `CL_VOCAB_CONTEXTUAL` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::CompileAttr` | `CL_VOCAB_COMPILE_ATTRS` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::CompileAttr.{name, accepts, only, note}` | `cl_vocab_compile_field(index, field, dst)` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::DATA_NOTE` | `CL_VOCAB_DATA_NOTE` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::HTML_CANDIDATES` | `CL_VOCAB_HTML_CANDIDATES` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::MODULE_NOTE` | `CL_VOCAB_MODULE_NOTE` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::RENAMED_CANDIDATES` | `CL_VOCAB_RENAMED_CANDIDATES` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::STYLE_DEFAULTS` | `cl_vocab_build_default` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::STYLE_HOSTS` | `cl_vocab_style_hosts` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::StyleHost` | `ClStyleHost` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::StyleHost.{host, on, none, why}` | `ClStyleHost.{host, on, none, why}` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::TAG_CANDIDATES` | `CL_VOCAB_TAG_CANDIDATES` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::TAG_NOTES` | `CL_VOCAB_TAG_NOTES` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::TRANSFER_FIELDS` | `CL_VOCAB_TRANSFER_FIELDS` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::accepts` | `cl_vocab_accepts` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::attrs` | `cl_vocab_attrs` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::authored_names` | `cl_vocab_authored_names` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::codec` | `cl_vocab_codec` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::collection_edge_refusal` | `cl_vocab_collection_edge_refusal` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::color_roles` | `cl_vocab_color_roles` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::compile_attr` | `cl_vocab_compile_attr` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::default` | `cl_vocab_default` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::detent_out_of_order` | `cl_vocab_detent_out_of_order` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::detent_word` | `cl_vocab_detent_word` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::html_tags` | `cl_vocab_html_tags` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::open_set` | `cl_hint_open` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::refusal` | `cl_hint_refusal` | K constructs the synthetic Boolean visit and combines lint replies. |
| `vocab::renamed` | `cl_vocab_renamed` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::screen_lock_note` | `cl_vocab_screen_lock_note` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::shorthand_rows` | `cl_vocab_shorthand_rows` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::style_hosts` | `cl_vocab_style_hosts` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::tag_note` | `cl_vocab_tag_note` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::tags` | `cl_vocab_tags`, `cl_hint_tag` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::takes_roles` | `cl_vocab_takes_roles` | K owns the tables and results. Tags supplies descriptors. |
| `vocab::transition_properties` | `cl_vocab_transition_properties` | K owns the tables and results. Tags supplies descriptors. |
| build.rs lex, scan, default_text, main | cl_render_vocabulary, cl_vocab_build_scan, cl_vocab_build_field, cl_vocab_build_default, cl_vocab_build_image_hint, cl_vocab_style_hosts | K owns tokens, candidate extraction, defaults, hints and host expansion. Build host lends input bytes and persists output. |
| vocab::IMAGE_HINTS | cl_vocab_build_image_hint | K owns the immutable hint table. |
| vocab::attrs_ref, style_longhand | cl_vocab_attrs, cl_vocab_style_longhand | K owns deduplication and reverse lookup. |
| style_hosts::undrawn | cl_style_hosts_walk, cl_style_hosts_targets, cl_style_hosts_undrawn | K visits projected expressions, compares spans, groups rows and emits warnings in target order. |
| dataset::refused, paint_part, data_row, dataset_bindings | cl_dataset_refused, cl_dataset_paint_part, cl_dataset_data_row, cl_dataset_bindings, cl_dataset_project, cl_dataset_typed_resume, cl_dataset_binding_resume, cl_dataset_attach, cl_dataset_write_project | K owns selection, visit order, stable key merge and checked binding batches. The builder supplies admitted code and attaches rows. |
| part_colors::declaration, Lowerer::check_part_colors | cl_part_colors_declaration, cl_part_colors_check_part_colors, cl_part_colors_style | K owns lookup, refusal, literal and component visits and the style bit. Values checks each TextColor. |

## Reproduction and boundaries

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN, EXACT3_PIN and RUST_TREE set by the checkout environment. The k mode
uses no Rust source. The replay and sweep modes also work without RUST_TREE. The differential mode links the original crate, checks
the frozen answers and build declarations and runs the parity, release Wasm
and seeded mutation suites. The integrate mode requires matching evidence
from that build. The default runs both. Use bench for seven paired word
sweeps. A checkout keeps its pinned answers and evidence intact. The fresh
report goes to $CARGO_TARGET_DIR/vocabulary/evidence.json. A staged group
without a report also receives a local copy for the parent driver.

For a changed dataset job run `./check.sh sweep dataset_job.lsrk`.
It samples at most 40 faults with two jobs. The direct Wasm job runs
first. A survivor runs on optimized native, sanitizers and Pilot.
Review any survivor before copying the resulting .tsv and .json from
$CARGO_TARGET_DIR/vocabulary/mutations/dataset_job.lsrk.* to
oracle/job_sweep.*. The regular check verifies the program, dependencies,
tests, runner, results and pins. The origin file preserves the upstream
input hashes from the sweep. The equivalent joined program survived an
update to the enclosing Plan files. Historical samples for other K files
are recorded separately in oracle/mutations.tsv.

The bridge calls K for runtime choices. It borrows a projected syntax tree,
unexpanded style declarations, target origins, parser replies and
checked expression types. It owns FFI storage, static
string borrows and a typed attribute slice. Tag and style payloads,
including the shorthand arrays, come from K. The attribute cache only
supplies the lifetime required by the Rust signature. The providers still implement
shadow color resolution, TextColor, syntax, typing, analysis, expression and plan
assembly and lower_all. K emits the complete JSON byte stream. The Rust
adapter decodes it into serde_json::Value for existing consumers. The build
bridge persists the complete Rust file rendered by cl_render_vocabulary.
The schema is frozen at the supplied pin. It does not re-parse an arbitrary
replacement schema. See NOTES.md for field layouts and publication rules.

The combined join uses sources.txt for explicit service requests. See
[the integration notes](NOTES.md) for the standalone motion and paint
providers required by the Rust test bridge. The application comparison
requires class warnings at their original locations, all 13 paint triples and two admitted and two refused slider
declarations. It compares complete lines including diagnostic spans,
dataset binding rows and assembled bytecode. The check compares every
installed adapter entry with oracle/entries.txt. For each entry,
vocabulary_bypass.py runs a skip and a second probe that calls K,
then discards the result and all edits. Both must change the output
or fail after reaching the selected entry.
The separate compare mode checks just the linked Rust answers against
oracle/answers.tsv. The check, integrate and differential modes have
different costs. Only check and integrate run both Cargo suites.

K renders numeric attributes from raw bits through base_display.
The writer in shared/dataset_writer.lsrk interns keys, loans the
assembler, consumes checked value types and emits NativeProps and
Return. cl_dataset_write_project preserves absolute PCs from the
Rust expression compiler. PlanBuilder accepts only Asm, so the host
converts the resulting instructions to typed operands and checks
byte equality after insertion. See NOTES.md for the live builder.

For a changed seams.lsrk run ./check.sh sweep seams.lsrk. Its fast
stage compiles the shared dependency closure once per fault on Wasm.
The native stage replays all four focused tests on three arms.
The standalone join selects the actual service definitions from
the parent group assembly. It imports the shared records once.

The dataset document converter emits the syntax schema with child rows
before parents. Unrelated declarations are empty. The word visitor reads
component views, element attributes and literal strings. Name, value and
written projections for binding, style host and color checks use the same
syntax reader. The checked type projection keeps the tags and optional
child used by dataset admission. The expression compiler owns all other
type and scope details. Each invocation lends one scope and shape table.

The style bridge lends the raw preorder and widths of individual
child lists. K builds ClViewRow entries, expands classes and writes
descriptions from target origins. cl_hint_refusal creates its own
attribute and runs both lint providers. ClEditorJob selects the next
stage and owns ordered diagnostic IDs. Part colors drives style
requests until the first refusal or final success. Values retains
literal validation and the original token error. See NOTES.md for
the remaining cross-group interfaces.
