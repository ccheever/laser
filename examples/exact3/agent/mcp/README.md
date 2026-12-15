# Exact agent MCP

Experimental port at Exact3 fa6a2bcc. See [coverage](coverage.csv) for status by Rust file. The process consumer is exact-cli's dev_preflight integration suite. There is no Cargo reverse dependency.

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
| AuditEntry (seq, delegate_id, operation, kind, outcome, committed, receipt, read_count, changed_rows, changed_fields, handoff_url) | mcp_record and per-tool audit writers emit entries. mcp_log, mcp_enqueue and mcp_entry select the sequence, slot and stored bytes |
| McpSession, new, set_session_budget, session_budget, budget_usage, commit_epoch | mcp_init, mcp_budget and published state words, one session per host |
| set_collection_name, set_field_name, redact_field | mcp_label, session metadata |
| register_operation, register_query, set_context | mcp_register, mcp_context |
| audit_log, commit_audit_log, host, host_mut | mcp_history_index for each ring, host-side borrowed views |
| serve_stdio, handle_line | mcp_frame, mcp_step, mcp_reply. Host performs reads, writes and flushes |
| dev_preflight, DevPreflightSession (also re-exported), new, with_budget, usage | mcp_workspace and mcp_init in development mode, separate budget and compiler session |
| dev_preflight MAX_SOURCE_BYTES, MAX_COMPILE_READ_BYTES, MAX_WALK_DEPTH, MAX_WALK_ENTRIES, MAX_LIST_FILES, DEFAULT_LIST_FILES, MIN_RESPONSE_BYTES, DEFAULT_RESPONSE_BYTES, MAX_RESPONSE_BYTES | MCP_ constants for the Contract workspace and response limits |
| cache_stats, workspace_root | views of Contract-owned compiler and policy handles |
| tools_schema, serve_stdio, handle_line | mcp_schema, mcp_frame, mcp_step, mcp_preflight and mcp_reply |
| exact-agent-mcp executable | mcp_process, mcp_cli, mcp_cli_suffix, mcp_exit and base_json_pretty. Host performs process and Contract calls |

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
An unrepresentable audit sequence is refused before publication. As in
the pinned Rust test profile, this refusal raises an overflow panic in
the adapter. The generated bindings check slice lengths and the host
checks its audit count before it converts to u32.

| Action | Who performs it |
| --- | --- |
| 10, 11 | Contract workspace list or compile, with K limits and report formatting |
| 12 | OperationHost query, with K validation, masking, pagination and audit |
| 13–15 | K operation probe, dry run or authorization over borrowed snapshots |
| 16 | Host approval over the K-built request with verified values |
| 17, 18 | Fresh K receipt check and host commit, in that order |
| Terminal | K reply, suppression or refusal. Host writes the bytes and flushes |

mcp_catalog and mcp_section construct a new session catalog or replace
one section after validation. The checked forms stay opaque. K stores
two history heads and counts in separate pairs of loaned u32 words.
It selects a slot before writing a row and determines the order for
reading rows after wraparound. The adapter keeps the slot bytes and
materializes a borrowed VecDeque on demand, invalidated on the next
write to that history.

mcp_workspace requests policy creation, compiler creation, listing,
resolution of a supplied source path or reading a file, and checking
source after a successful read or resolution. mcp_paths requests
normalization for diagnostic, related and fix paths and chooses the
fallback or redaction. mcp_process consumes process completions,
including failures, and selects the next action through output or exit.

Rust supplies storage loans, typed handle lifetimes, borrowed views,
I/O and typed host values. mcp_encode writes those values through the
base JSON port. base_pull and base_unquote supply the typed events for
borrowed views, effect requests and error messages. The overlay retains
public constants, declarations, derives and the borrowed as_policy
conversion from the pin. The shipping session, server, tool and
executable bodies are absent from that overlay.

The missing Contract compiler, policy, edit and manifest interfaces
still run in Rust. The CLI uses the original Contract projection functions
and the host's path and I/O operations. K contains the constant progressive
schema in schema.lsrk. The operation port, its adapter, the Contract shared
schema and base snapshot 004 are vendored unchanged. Build-time joins
are defined by order and oracle/run.py. They isolate private symbols and
remove imports between joined modules.

## Verification

Supply LASER, LASER_LEAN_CHECK, K_PIN (or LASER_PIN), EXACT3_PIN and
RUST_TREE pointing at the pinned workspace. The full check and benchmark
also accept EXACT3_BASE as the workspace fallback. Set CARGO_TARGET_DIR
and LASER_CACHE_DIR to writable directories outside the checkout. If
omitted, the script creates a temporary build directory and cache.
Use the pinned Rust toolchain, the offline Cargo dependencies, Python 3,
Clang, Node and wasm-ld. Cargo reports the artifact and executable paths.
The comparison uses byte strings and integers. There are no platform
math calls or NaN-valued outputs.

* `./check.sh` builds both archives, collects the Rust oracle, checks
  frozen vectors, runs three-arm and Wasm replays and negative tests,
  and exercises the disposable Cargo overlay. A separate diagnostic
  build checks entry into every MCP function using the generated C.
  The seeded differential checks a million inputs apiece for JSON-RPC,
  stdio, CLI, context and cursor handling. Two deliberate adapter bypasses
  must fail Cargo integration tests. See [audit response](AUDIT-RESPONSE.md).
  The check prints its evidence path under `$CARGO_TARGET_DIR/mcp`.
  [Committed evidence](evidence.json) is a snapshot of a successful run.
  The check leaves that file and the rest of the checkout untouched.
* `./check.sh k` builds the K artifacts without a Rust workspace.
  Run `env -u RUST_TREE -u EXACT3_BASE ./check.sh k` to verify this.
* `./check.sh bench` prints paired release samples of initialized
  development-session ping, with allocations and allocated bytes per call.
  The timer covers 10,000 calls per sample. See [samples](bench-steer.csv).

For the external mutation sweep, run the following from this directory
with a scratch TMPDIR outside the source tree. Use each top-level K file
once. The runner builds and tests the mutated copy. The recorded sample
uses the default seed and up to 40 faults per file.

```sh
for file in *.lsrk
do
    kmutate "$file" --root "$PWD" --jobs 3 --run 'python3 -B oracle/fault.py' --out "$TMPDIR/$file.tsv"
done
python3 -B oracle/recheck.py oracle/mutations.tsv
```

[Trials](oracle/mutations.tsv) retain the first result, time in seconds
and disposition after tests. The recheck repeats the initially accepted
edits, skipping [equivalent changes](mutation-survivors.tsv). The ordinary
gate runs the added tests on all arms and has its own 38 negative tests.

Scaffolding excluded from coverage includes 1,133 Rust lines under
oracle/adapter, 2,408 lines of other Rust, Python, K, C and JavaScript in
oracle, plus 827 Rust lines and a 97-line Python overlay vendored from
operation. Generated bindings and copied declarations are build output.
See [research](research.md) for coverage limits and the timing method.
