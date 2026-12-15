# Exact agent MCP

Experimental port at Exact3 fa6a2bcc. See [coverage](coverage.csv) for implemented portions of this interface. The process consumer is exact-cli's dev_preflight integration suite. There is no Cargo reverse dependency.

## Interface and ownership

The prefix for K functions is mcp_ and for constants MCP_. Borrowed bytes are UTF-8. Positions are u32 offsets into a compact JSON message. Only the session publishes a completed reply, replaces a registry or charges usage. Its storage loans and host handles live until drop. Partial buffers are discarded on refusal or trap. A trap loses exact charge. No notification grants initialization or causes a commit.

| Public Rust items | K counterpart and owner |
| --- | --- |
| MAX_FRAME_BYTES, AUDIT_CAP, COMMIT_AUDIT_CAP, MAX_PROBE_CANDIDATES, MAX_QUERY_ROWS, MAX_CURSOR_BYTES, MAX_CONTEXT_BYTES, MAX_CONTEXT_QUERY_PARAMS, MAX_CONTEXT_SELECTION, MAX_CONTEXT_ENTRY_BYTES, MCP_PROTOCOL_VERSION | MCP_ constants, immutable session limits |
| OwnedDelegationPolicy (ceiling, allowed_collections, max_changed_rows, max_changed_fields), as_policy | mcp_policy, session lends the policy to op_decide |
| SessionBudget (max_calls, max_commits, max_total_changed_rows, max_total_changed_fields), Default, SessionBudgetUsage (calls, commits, changed_rows, changed_fields), Default | mcp_init, mcp_budget, four limits then four usage words per session |
| OwnedValue (Text, Int, Bool) | mcp_scalar, one typed JSON token owned by its enclosing document |
| VerifiedFieldDiff (field, field_name, before, after, redacted), VerifiedDiff (collection, collection_name, key, fields) | mcp_rows, session renders actuals for approval and masks sensitive values for the agent |
| ApprovalRequest (delegate_id, operation, receipt, changed_rows, changed_fields, arguments, diffs, handoff_url), CommittedChange (collection, key, fields) | mcp_invoke issues synchronous approval and commit requests, host owns persistent storage |
| QueryRequest (query, arguments, cursor, max_rows), QueryRow (collection, key, fields, cursor), QueryPage (rows, next_cursor) | mcp_query lends a request, validates host completion, publishes only whole rows |
| ContextSnapshot (active_route, query_params, selection), ContextError (InvalidRoute, TooManyQueryParams, TooManySelectionItems, InvalidEntry, TooLarge), Display and Error | mcp_context validates before replacement, refusal tag with detail |
| OperationHost, Row, ReadError, Snapshot, snapshot, approve, commit, query | mcp_step requests effects, host owns row handles, borrowed snapshot, human decision, atomic writes and query execution |
| RegisteredOperation (name, description, form, param_names, refusal_codes, handoff_route), RegisteredQuery (name, description, read_collections, params) | mcp_register, session owns sorted descriptors and lends opaque checked form handles |
| RegisterError (EmptyName, DuplicateName, ParamCountMismatch, InvalidParamName, DuplicateParamName, InvalidHandoffRoute, EmptyReadCollections), Display and Error | mcp_register refusal tag and detail, Rust presents the error trait |
| AuditEntry (seq, delegate_id, operation, kind, outcome, committed, receipt, read_count, changed_rows, changed_fields, handoff_url) | mcp_audit publishes to independent bounded session histories |
| McpSession, new, set_session_budget, session_budget, budget_usage, commit_epoch | mcp_init, mcp_budget and published state words, one session per host |
| set_collection_name, set_field_name, redact_field | mcp_label, session metadata |
| register_operation, register_query, set_context | mcp_register, mcp_context |
| audit_log, commit_audit_log, host, host_mut | mcp_audit and host-side borrowed views |
| serve_stdio, handle_line | mcp_frame, mcp_step, mcp_reply. Host performs reads, writes and flushes |
| dev_preflight, DevPreflightSession (also re-exported), new, with_budget, usage | mcp_init in development mode, separate budget and compiler session |
| dev_preflight MAX_SOURCE_BYTES, MAX_COMPILE_READ_BYTES, MAX_WALK_DEPTH, MAX_WALK_ENTRIES, MAX_LIST_FILES, DEFAULT_LIST_FILES, MIN_RESPONSE_BYTES, DEFAULT_RESPONSE_BYTES, MAX_RESPONSE_BYTES | MCP_ constants for the Contract workspace and response limits |
| cache_stats, workspace_root | views of Contract-owned compiler and policy handles |
| tools_schema, serve_stdio, handle_line | mcp_schema, mcp_frame, mcp_step, mcp_preflight and mcp_reply |
| exact-agent-mcp executable | mcp_cli selects commands and projections, host performs process and Contract calls |

## Verification

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Run ./check.sh for evidence or ./check.sh bench for paired release samples. The planned workload is initialized ping, comparing complete returned bytes, alternating order, reporting raw times and memory. Shipping Rust remains in place.
