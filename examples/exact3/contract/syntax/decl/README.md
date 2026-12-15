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

## Joining and running

Run `./check.sh` here with the compiler, Lean checker, caches, Cargo target, Rust toolchain and pins in the environment. Set `RUST_TREE` to the unmodified Exact3 checkout. The command prints its fresh scratch path and replaces evidence.json only after the checks succeed. Use `./check.sh build` for both K targets alone and `./check.sh bench` to repeat the focused timing and memory baseline. The lead join includes the unchanged snapshot 004 helpers once. None of these productions calls exact-motion directly.

## Calling the parser

The direct calls in the table accept a shared parser cursor. The exported `cs_decl_parse` starts a fresh cursor over a validated lexer suffix ending in EOF. Each token has the eleven words in PLAN.md. Its text offsets refer to decoded bytes packed in token order, with original number spellings. Adjacent parameter kind pieces and dotted command names use the contiguous spelling range. The private lookahead operation 300 needs only three tokens. Supply trusted lexer records and child handles from the same document. The ABI checks encoding, record width, cursor progress and available space. It does not authenticate arbitrary token offsets.

| Operation | Production |
|---|---|
| 25, 38, 39, 41 | Source, type, component, state or derive |
| 42, 46, 49, 52 | Resource, mutation, action body, task |
| 68, 70, 71, 75 | Collection, write, property, requires |
| 105, 139, 142, 156, 165 | Routes, members block, params, sequence, tool |
| 201–204 | Props, inject, provide, disabled props or inject |
| 300–303 | Write lookahead, implicit key expression, view diagnostic, retired list diagnostic |

The twelve header words are used length, next token, consumed reply words, diagnostic length, three request or diagnostic operands, last CST or edit event, two scratch operands, context and last span event. A row is a schema number, variant, next link and ordered payload. A list stores its last row and links that row back to its first. This gives constant-time append without moving a partially built declaration. Unsigned all-ones means absent in handle fields. Typed atom values such as a list maximum can still use every valid bit pattern.

Status 402 returns the first token of the requested child. Header words 4 and 5 give its operation and argument. Append the operation, first token, end token and result handle to the immutable replies, followed by any projection. Repeat the same parent call with the extended replies. The child runs once. Repeating earlier K decisions costs time but requires no callback or live borrow across the boundary. Component replies start with the recovery flag. Collection replies start with direction-table byte length, count of prior declarations and four words per prior name and location.

| Child | Supplied result |
|---|---|
| 1–5 | Expression, argument list, source target, duration, statement |
| 6–9 | Play arguments, constructed ternary, preorder call spans, attribute and positional handles |
| 10–11 | Inline parameters and existing slot information for a component or members file |
| 20–46 | Section ordinal in CS_DECL_SECTIONS plus 20, including nested K calls |
| 50–51 | Recover a member and record its hidden name, or propagate its refusal |
| 60–64 | State refinement, initializer with none flag, bare read, prop refinement, prop default |
| 120–141 | Corresponding disabled section under the cursor's discard scope |

A successful parse returns a private root handle. Status 401 is a diagnostic with the offending token and the byte count in word 3. Cursor name and newline refusals use the same byte channel. A refusal can still publish name locations and completed edits. A short loan requires retry and publishes no root. A stale child response is an input error. Callers discard the entire attempt after a trap. The tests compare the initialized prefix only, excluding unused capacity.

## Boundaries

The adapter packs borrowed tokens, decodes rows into Exact3's Rust types and forwards requests to siblings. The staged Rust component is the sink for completed child values. It retains the actual Rust objects used by sibling calls. Expression parsing, statement parsing, action headers, views, inline parameters, refinements, CST storage and document publication belong to other groups. K chooses sections, recovery points, scope limits, child order, list membership, key shapes and diagnostics. Sibling display supplies the inner type spelling for a retired list. The static directions mirror is generated from K for Rust callers. No public crate API is introduced here.

## Verification and size

The full Rust test run supplies the parser inputs through an observation hook in a disposable copy. The harness reruns the distinct byte strings against the original release library and the adapted library and compares their ordered projections. It separately records a focused transcript of grammar calls, their replies, private rows, positions and refusal bytes. The committed gzip files freeze the focused inputs, original answers and binary transcript. The digest files cover the full corpus, focused cases and capacity checks. Laser replays every focused call on three builds. Node checks the Wasm exports and every smaller arena prefix. The script runs kmutate on each production file, then tests targeted grammar changes in separate exports. The two Cargo packages use unchanged tests with all nine bodies removed from the adapter copy.

The 18 production K files total 2,706 lines. Scaffolding is excluded from that number. The adapter has 1,177 Rust lines and 41 lines of installation and launch scripts. The remaining oracle harness has 788 lines across Rust, K, Python, JavaScript and shell. The group check script adds 53 lines. Counts exclude data, generated files and documentation.
