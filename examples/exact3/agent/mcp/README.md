# Exact agent MCP

Experimental port at Exact3 fa6a2bcc. See [coverage](coverage.csv) for implemented portions of this interface. The process consumer is exact-cli's dev_preflight integration suite. There is no Cargo reverse dependency.

## Interface and ownership

The prefix for K functions is mcp_ and for constants MCP_. Borrowed bytes are UTF-8. Positions are u32 offsets into a compact JSON message. Only the session publishes a completed reply, replaces a registry or charges usage. Its storage loans and host handles live until drop. Partial buffers are discarded on refusal or trap. A trap loses exact charge. No notification grants initialization or causes a commit.

| Public Rust items | K counterpart and owner |
| --- | --- |
| MAX_FRAME_BYTES, AUDIT_CAP, COMMIT_AUDIT_CAP, MAX_PROBE_CANDIDATES, MAX_QUERY_ROWS, MAX_CURSOR_BYTES, MAX_CONTEXT_BYTES, MAX_CONTEXT_QUERY_PARAMS, MAX_CONTEXT_SELECTION, MAX_CONTEXT_ENTRY_BYTES, MCP_PROTOCOL_VERSION | MCP_ constants, immutable session limits |
| OwnedDelegationPolicy (ceiling, allowed_collections, max_changed_rows, max_changed_fields), as_policy | mcp_query reads the collection set. Rust lends a typed policy to the operation K adapter |
| SessionBudget (max_calls, max_commits, max_total_changed_rows, max_total_changed_fields), Default, SessionBudgetUsage (calls, commits, changed_rows, changed_fields), Default | mcp_init, mcp_budget, four limits then four usage words per session |
| OwnedValue (Text, Int, Bool) | mcp_scalar, one typed JSON token owned by its enclosing document |
| VerifiedFieldDiff (field, field_name, before, after, redacted), VerifiedDiff (collection, collection_name, key, fields) | mcp_rows, session renders actuals for approval and masks sensitive values for the agent |
| ApprovalRequest (delegate_id, operation, receipt, changed_rows, changed_fields, arguments, diffs, handoff_url), CommittedChange (collection, key, fields) | mcp_invoke issues synchronous approval and commit requests, host owns persistent storage |
| QueryRequest (query, arguments, cursor, max_rows), QueryRow (collection, key, fields, cursor), QueryPage (rows, next_cursor) | mcp_query lends a request, validates host completion, publishes only whole rows |
| ContextSnapshot (active_route, query_params, selection), ContextError (InvalidRoute, TooManyQueryParams, TooManySelectionItems, InvalidEntry, TooLarge), Display and Error | mcp_context validates before replacement, mcp_display renders errors |
| OperationHost, Row, ReadError, Snapshot, snapshot, approve, commit, query | mcp_step requests effects, host owns row handles, borrowed snapshot, human decision, atomic writes and query execution |
| RegisteredOperation (name, description, form, param_names, refusal_codes, handoff_route), RegisteredQuery (name, description, read_collections, params) | mcp_register, session owns sorted descriptors and lends opaque checked form handles |
| RegisterError (EmptyName, DuplicateName, ParamCountMismatch, InvalidParamName, DuplicateParamName, InvalidHandoffRoute, EmptyReadCollections), Display and Error | mcp_register refusal tag and detail, mcp_display renders errors |
| AuditEntry (seq, delegate_id, operation, kind, outcome, committed, receipt, read_count, changed_rows, changed_fields, handoff_url) | mcp_record and per-tool audit writers emit entries. mcp_log supplies sequence and queue actions |
| McpSession, new, set_session_budget, session_budget, budget_usage, commit_epoch | mcp_init, mcp_budget and published state words, one session per host |
| set_collection_name, set_field_name, redact_field | mcp_label, session metadata |
| register_operation, register_query, set_context | mcp_register, mcp_context |
| audit_log, commit_audit_log, host, host_mut | mcp_audit and host-side borrowed views |
| serve_stdio, handle_line | mcp_frame, mcp_step, mcp_reply. Host performs reads, writes and flushes |
| dev_preflight, DevPreflightSession (also re-exported), new, with_budget, usage | mcp_init in development mode, separate budget and compiler session |
| dev_preflight MAX_SOURCE_BYTES, MAX_COMPILE_READ_BYTES, MAX_WALK_DEPTH, MAX_WALK_ENTRIES, MAX_LIST_FILES, DEFAULT_LIST_FILES, MIN_RESPONSE_BYTES, DEFAULT_RESPONSE_BYTES, MAX_RESPONSE_BYTES | MCP_ constants for the Contract workspace and response limits |
| cache_stats, workspace_root | views of Contract-owned compiler and policy handles |
| tools_schema, serve_stdio, handle_line | mcp_schema, mcp_frame, mcp_step, mcp_preflight and mcp_reply |
| exact-agent-mcp executable | mcp_cli, mcp_cli_suffix, mcp_exit and base_json_pretty. Host performs process and Contract calls |

## The session boundary

A caller loans 12 u64 words to mcp_init. In order these hold four limits,
four charges, the epoch, the initialization flag, the development flag
and the audit sequence. K validates a complete replacement catalog or
context before the driver installs it. On the request path mcp_frame
checks framing and UTF-8. Base 004 parses and canonicalizes the JSON.
mcp_step consumes a compact array containing the request, ordered effect
completions and the catalog. Its high word selects the action and its low
word reports the required byte length. A short buffer can be grown and
the step repeated before executing any action. Bit 5 marks a charged
call. mcp_publish updates persistent counters once on completion.

| Action | Who performs it |
| --- | --- |
| 10, 11 | Contract workspace list or compile, with K limits and report formatting |
| 12 | OperationHost query, with K validation, masking, pagination and audit |
| 13–15 | K operation probe, dry run or authorization over borrowed snapshots |
| 16 | Host approval over the K-built request with verified values |
| 17, 18 | Fresh K receipt check and host commit, in that order |
| Terminal | K reply, suppression or refusal. Host writes the bytes and flushes |

mcp_paths issues separate normalization requests to WorkspacePolicy.
K chooses the fallback or redaction for the diagnostic, related paths
and files inside fixes. The driver releases the compiler and policy on
drop. It owns buffer allocation, JSON transport for typed host values,
the checked form handles, borrowing views, and two Rust VecDeque audit
stores. The overlay retains public constants, declarations, derives and
the borrowed as_policy conversion from the pin. The shipping session,
server, tool and executable bodies are absent from that overlay.

The missing Contract compiler, policy, edit and manifest interfaces
still run in Rust. The CLI uses the original Contract projection functions
and the host's path and I/O operations. K contains the constant progressive
schema in schema.lsrk. The operation port, its adapter, the Contract shared
schema and base snapshot 004 are vendored unchanged. Build-time joins
are defined by order and oracle/run.py. They isolate private symbols and
remove imports between joined modules.

## Verification

Set RUST_TREE to the pinned Exact3 workspace. Supply LASER,
LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. The lane
environment supplies these except for the optional RUST_TREE override.
Use a writable target directory with the pinned Rust toolchain, the
offline Cargo dependencies, Python 3, Clang, Node and wasm-ld available.

* `./check.sh` builds both archives, collects the Rust oracle, checks
  frozen vectors, runs three-arm and Wasm replays and negative tests,
  and exercises the disposable Cargo overlay. See [evidence](evidence.json).
* `./check.sh k` builds the K artifacts alone without reading Exact3.
* `./check.sh bench` prints paired release samples of initialized
  development-session ping, with allocations and allocated bytes per call.
  The timer covers 10,000 calls per sample. See [samples](bench.csv).

Scaffolding excluded from coverage includes 919 Rust lines under
oracle/adapter, 1,035 lines of other Rust, Python, K and JavaScript in
oracle, plus 827 Rust lines and a 97-line Python overlay vendored from
operation. Generated bindings and copied declarations are build output.
See [research](research.md) for coverage limits and the timing method.
