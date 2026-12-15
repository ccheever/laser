# Contract declaration parser

This group owns the following parser-internal surface. None of the nine files exports a crate-public symbol. The table gives the target interface. See coverage.csv for what currently runs.

| Rust module | Rust item | K counterpart | State owner |
|---|---|---|---|
| component | component, members_block | cs_p_component, cs_p_members_block | Parser builds sections and scopes hidden names |
| decls | clause_ahead | cs_p_clause_ahead | Parser advances only on a match, enclosing declaration owns continuation |
| decls | mutation, resource, task | cs_p_mutation, cs_p_resource, cs_p_task | Declaration owns ordered clauses, limits and schedules |
| decls | type_expr | cs_p_type_expr | Parser owns nesting stack, suffixes and rewrite requests |
| collections | ORDER_DIRECTIONS | CS_DECL_DIRECTIONS | Immutable spelling and direction table |
| collections | implicit_collection_key, at_write, view_write_error | cs_p_implicit_collection_key, cs_p_at_write, cs_p_view_write_error | Parser reads declaration keys and publishes reads |
| collections | collection_write, collection | cs_p_collection_write, cs_p_collection | Parser owns writes and ordered declarations |
| params | params_section | cs_p_params_section | Section owns parameters, values and duplicates |
| properties | property_decl, requires_clause, action_body | cs_p_property_decl, cs_p_requires_clause, cs_p_action_body | Parser owns tests, preconditions and statement order |
| sequence | gate, sequence | cs_p_gate, cs_p_sequence | Parser owns gate, key and play options |
| source_decl | source_decl | cs_p_source_decl | Parser owns typed parameters, profile and ordered words |
| tool | tool | cs_p_tool | Parser owns flags, clauses and derived bindings |
| routes | routes_decl | cs_p_routes_decl | Parser owns path normalization, queries, guards, redirects and parent indices |

The document lends packed token words and decoded bytes. Token indices identify spelling and span within the loan. The parser advances CsParser.pos and returns CsResult. A successful declaration publishes its root only when complete. The caller cancels unpublished storage on exhaustion, discards the attempt on a trap and starts a fresh attempt for retry. The caller owns backing memory and transport across the ABI. Sibling productions own their own results and side tables. No loan escapes.
