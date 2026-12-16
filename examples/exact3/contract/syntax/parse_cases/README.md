# Contract syntax parser cases

All nine assigned Rust files are tests. They export no public Rust items.
The original tests keep the assertions and own each fixture. The table maps
the private helpers and test entry points to the K operations they exercise.
See coverage.csv for verified scope. The table describes the intended
interfaces, including dependencies still being integrated.

| Rust file and private entry | K operation | State owner |
| --- | --- | --- |
| src/ast/extent_tests.rs — value_range, attribute, check_state_range, authored_kinds!, kind, check_authored_occurrences | cs_p_expr, cs_p_expr_effects, cs_visit_spans, expression ranges | Expression builder assigns occurrences. Tree owns source maps. Walk orders visits. |
| src/parser/collections_tests.rs — census and direction table | cs_p_collection, cs_collection_decl_forms, cs_collection_form_word, cs_collection_form_tail, cs_collection_form_example | Decl owns admitted directions and declaration rows. Tree owns spelling and ordered forms. |
| tests/extents.rs — assignment, child, deep element and match cases | cs_p_record_extent, cs_p_node, cs_view_step | Cursor owns positions. View owns suspended nodes. |
| tests/it/parse.rs — parse, token and recovery cases | cs_lex, cs_p_session_open, cs_p_session_finish, cs_decl_step, cs_ex_parse, cs_view_step, cs_steps_parse | Lexer owns raw and decoded prefixes. Parser groups own their row builders and diagnostics. |
| tests/origin_collections.rs — origin reads, writes and formatting | cs_p_collection_write, cs_p_implicit_collection_key, cs_format | Decl owns collection lookups. Formatter owns printed bytes. |
| tests/it/main.rs — mod parse, fmt, migrate | Joined suite, cs_format, cs_migrate | Cargo selects the modules. The other groups own the fmt and migrate tests. |
| tests/llp1248_slate.rs — root, collect_contract_files and round trips | cs_format_slate, cs_semantic_eq, raw parser | Rust enumerates sorted fixtures. Formatter owns output and comparison. |
| tests/llp1254_ergonomics.rs — continuations and conditionals | cs_lex, cs_p_expr, cs_semantic_eq | Lexer decides continuation. Expr owns lowering. |
| tests/llp1259_ergonomics.rs — option and list helpers, optional match branches | cs_ex_parse, cs_normalize_merged, cs_view_step, cs_format_slate | Expr, normalization, view and format own successive results. |

The group has no production declarations. Its empty source manifest keeps
test code out of the lead join. Replay functions under oracle/ borrow
immutable vectors and own fresh temporary buffers. No reference escapes
a call. A disagreement refuses the vector. A trap discards the attempt.

Run `./check.sh` with RUST_TREE set to the pinned checkout and the shared
compiler and target environment loaded. The benchmark workload will compare
the ordered collection form census on identical input flags, alternating
optimized Rust and K and reporting raw timings and memory. No speed claim.
