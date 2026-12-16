# Contract syntax parser cases

All nine assigned Rust files are tests. They export no public Rust items.
The original tests keep the assertions and own each fixture. The table maps
the private helpers and test entry points to the K operations they exercise.
See coverage.csv for verified scope. The table names the planned group interfaces.
For operations still in Rust the final column gives the current owner.

| Rust file and private entry | K operation | State owner |
| --- | --- | --- |
| src/ast/extent_tests.rs — value_range, attribute, check_state_range, authored_kinds!, kind, check_authored_occurrences | cs_ex_parse, cs_ex_occurrence, cs_visit_spans, expression ranges | Expression builder assigns occurrences. Tree owns source maps. Walk orders visits. |
| src/parser/collections_tests.rs — census and direction table | cs_decl_parse, cs_collection_decl_forms, cs_collection_form_word, cs_collection_form_tail, cs_collection_form_example | Decl owns admitted directions and declaration rows. Tree owns spelling and ordered forms. |
| tests/extents.rs — assignment, child, deep element and match cases | cs_p_interval_mark, cs_p_interval_end, cs_p_node, cs_view_step | Cursor owns positions. View owns suspended nodes. |
| tests/it/parse.rs — parse, token and recovery cases | cs_lex, cs_p_session_open, cs_p_session_finish, cs_decl_step, cs_ex_parse, cs_view_step, cs_steps_parse | Lexer owns raw and decoded prefixes. Parser groups own their row builders and diagnostics. |
| tests/origin_collections.rs — origin reads, writes and formatting | cs_decl_parse, cs_steps_parse, cs_format (pending) | Decl owns collection lookups. Rust prints the result. |
| tests/it/main.rs — mod parse, fmt, migrate | Joined suite, cs_format and cs_migrate (pending) | Cargo selects the modules. The other groups own the fmt and migrate tests. |
| tests/llp1248_slate.rs — root, collect_contract_files and round trips | Raw parser, cs_format_slate and cs_semantic_eq (pending) | Rust enumerates sorted fixtures, prints and compares. |
| tests/llp1254_ergonomics.rs — continuations and conditionals | cs_lex, cs_ex_parse, cs_semantic_eq (pending) | Lexer decides continuation. Expr owns lowering. Rust compares files. |
| tests/llp1259_ergonomics.rs — option and list helpers, optional match branches | cs_ex_parse, cs_normalize_merged, cs_view_step, cs_format_slate (pending) | Expr, normalization and view own their builders. Rust prints Slate. |

The group has no production declarations. Its empty source manifest keeps
test code out of the lead join. Replay functions under oracle/ borrow
immutable vectors and own fresh temporary buffers. No reference escapes
a call. A disagreement refuses the vector. A trap discards the attempt.

## Running the checks

Set RUST_TREE to the pinned Exact3 checkout. Use the shared environment
for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN and the pinned Rust toolchain. Run from this directory.

- `./check.sh build` builds the joined native library and Wasm graph
  with Lean. This mode needs no Rust source.
- `./check.sh` captures the original inputs in scratch, gets reference
  answers from a separate untouched release build, checks native and
  Wasm scans, and runs the K replays and fault injections. It then
  runs the original syntax and contract-validate tests through the
  joined adapters. It compares the adapted observer's full byte stream
  with the reference. Results go in evidence.json. The first output
  line names the scratch directory containing the logs and vectors.
- `./check.sh bench` compares ordered collection form selection with
  identical inputs on both sides. See research.md for the costs included.

The 85 tests defined here and the 56 additional tests selected through
the integration entry all reach K. Each trace must include the lexer
for tokenization inputs and file requests and session completion for
parser inputs. The adapter is a combined test of the landed groups.
The host still owns file dispatch, loan allocation, Rust AST materialization,
CST event transport, formatting, migration, inlining and semantic comparison.
The test replay makes no production coverage claim on those paths.

## Scaffolding

The oracle has 991 source lines including 207 in K. The adapter adds
252 lines including its audit and trace hooks. The shell driver adds 14.
These counts exclude vectors, JSON, generated bindings, and other groups'
sources and adapters. All of this group's code is test scaffolding.
