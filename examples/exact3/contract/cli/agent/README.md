# Agent manifests and tool faces

The frozen record layouts are in ../shared.lsrk. Each record crosses
the ABI as an array in declaration order. The physical storage belongs
to one synchronous operation. K owns all offsets, traversal frames and
which entries are published. A -1 requests larger storage, with no
partial result. A -2 indicates an invalid table or entry argument.

## Public interface and ownership

The input plan and existing values belong to the caller. The K manifest
writer owns the output prefix and the decision to publish. All typed
offsets expire with the borrowed tree. The adapter supplies initialized
backing, copies the published result and drops the loans on every exit.
The last column identifies the K owner. The modes below are the adapter
dispatch numbers. For JSON entries the K kind is mode minus four.

| Rust item | K counterpart | Owner |
|---|---|---|
| faces::type_text | cli_type_text | Type traversal |
| faces::tool_signature | cli_tool_signature | Signature writer |
| faces::face_digest | cli_face_digest | Canonical writer and SHA-256 |
| AgentManifest | CliAgentManifest | Manifest writer |
| RouteEntry | CliRouteEntry | Route writer |
| ShapeEntry | CliShapeEntry | Schema writer |
| ToolAnnotations | CliToolAnnotations | Tool writer |
| ToolEntry | CliToolEntry | Tool batch |
| agent_manifest | cli_manifest_start, cli_prepare_face, cli_append_tool, cli_manifest_finish, cli_manifest_hash | Manifest writer |
| public_web_manifest | cli_public_web, cli_web_manifest, cli_manifest_hash | Web projection |
| mcp_progressive_tools | cli_mcp_progressive (3) | MCP writer |
| project_mcp_progressive | cli_mcp_progressive (4) | MCP writer |
| project_webmcp | cli_project (0) | Platform writer |
| project_apple_intents | cli_project (1) | Platform writer |
| project_android_appfunctions | cli_project (2) | Platform writer |
| AgentManifest::to_json | cli_to_json (5) | Value writer |
| RouteEntry::to_json | cli_to_json (6) | Value writer |
| ShapeEntry::to_json | cli_to_json (7) | Value writer |
| ToolAnnotations::to_json | cli_to_json (8) | Value writer |
| ToolEntry::to_json | cli_to_json (9) | Value writer |

The K writer stages the five cursor words, appends into the unpublished
tail and extracts a CliToolEntry before commit. Shared cli_tool_extract
adds each row with cli_tools_add. The checked writer finds the row by
its name handle, verifies digest presence and compares the exclusive
tuple end with the staged row count. Only then can cli_tools_commit
publish the five words. A failed append leaves the published prefix live. The caller can enlarge its loans and retry the same
ordinal. The short-lived typed batch ends before any backing loan changes.

## Faces

faces.lsrk takes borrowed exact-plan rows with their original ordinals.
The eight-word directory locates strings, types, fields, parameters,
actions, derives, tools and end. cli_type_text iterates over nested
records, lists and options. cli_tool_signature selects the action,
parameters, modifiers and return type and builds a typed tree.
cli_face_digest sorts object keys, removes only the outer digest field
and hashes the compact JSON pair with the shared base SHA-256 routine.

values.lsrk represents an existing JSON value as six-word nodes in
preorder. The first word distinguishes null, false, true, unsigned,
signed, float, string, array and object. The next two words identify
the key. The next pair holds string bounds or numeric bits. The final
word is the next sibling offset. The adapter passes existing values
without parsing, encoding, sorting, field lookup or serde derives.
The returned tree is moved into the original Value layout.

The face oracle retains the three original agent_manifest.rs tests
and records each borrowed face before it is stamped. The generated
differential uses independent binary64 bits, signed and unsigned
integers, nested objects, malformed-looking strings and plan variants.
The adapter bypass checks are injected only into scratch copies.

## Manifest projection

manifest_value.lsrk builds the five to_json shapes and the domain
separated digest body. projection.lsrk applies the platform policies
and constructs web, Apple and Android entries. web.lsrk follows
transitive references in the web subset. mcp.lsrk builds the five
constant descriptors in typed fields and projects summary counts.
Both platform and web writers borrow typed tool rows extracted into
operation-local K arenas. cli_web_manifest copies the selected subtrees,
rebases every offset and publishes the seven-field tuple with a blank
digest. Both manifest producers use the same K body writer and hash.
The caller converts the result to Rust fields and inserts the K digest.

## Building the manifest

cli_manifest_start filters routes, splits path parameters, builds
templates and sorts and deduplicates query names and record names.
cli_prepare_face decodes a tool face, checks the digest and returns
the original refusal text on failure. cli_append_tool queries the
vendored plan-analysis bytecode scan, constructs both schemas and
annotations and publishes one tool. cli_manifest_finish seals the
manifest. K then builds the digest body and hashes it. The adapter
passes through only the declared tuples, Plan columns and borrowed
byte pools, and retries with larger loans when K requests more room.

For a K-only build stage agent/*.lsrk, ../paths/{exports,workspace_policy}.lsrk,
../shared.lsrk, ../shared/{manifest_tools,tool_entry}.lsrk and
../vendor/base/*.lsrk as siblings outside the checkout.
Run python3 with the path to oracle/scans.py from that directory. This
assembles the plan-analysis scans module with the same base text code
the other modules import. Build agent_manifest.lsrk and routes.lsrk
with the release and Lean switches. Include faces, web and mcp for the
standalone public projections.

The full group check uses the environment and toolchain described in
the parent README. The manifest harness compares each field, including
the final hash, against the linked stock crate. Its four-target replay
compares the tuple before the last hash and the complete refusal text.
Separate projections replay the digest body and hash. Neither the Rust
tests nor the reference checkout are modified.

The projection harness probes truncated input headers, unknown operation
codes, incomplete rows, short text and identifier buffers and short work
arrays. It compares all complete projections to the reference, including
an empty tool name with an empty app ID. Malformed schema titles,
same-length property names, unrelated siblings and an otherwise
irrelevant face digest named like a door exercise the web closure.
The work queue can visit at most as many shapes as input nodes. An
entry is queued only when at least one unmarked input shape is marked.

Private manifest tests inspect the row and byte cursors before serialization.
A key on an array element can waste buffer space even when the JSON text
is identical. The tests also exercise both sides of the nested frame
limit, partial headers and type graphs with a back edge.


## Reproduction

With the pinned tools and RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR
set, run ./check.sh from this directory. The lane environment supplies
defaults when present. Use ./check.sh --group for the lead's aggregate
build. Run ./check.sh bench for raw paired samples and the scratch
cli-agent/benchmark.json file. All Cargo commands are locked and offline.
Set CLI_AGENT_EVIDENCE to a writable scratch file to run the checks
without rewriting evidence.json in the source directory. The group run
leaves the Cargo suite section empty. Use the full run for the committed
report.

The normal check verifies all modules, compares the committed transcripts
with the linked Rust crate, replays them on native, sanitizers, Pilot and
Wasm, exercises generated inputs and tests the adapter with both skipped
calls and substituted Rust answers. The latter check builds a copy of K
with distinctive values, then requires each adapter to propagate them.
The only test-specific Rust code is in the oracle and scratch copies.

Each manifest vector and each generated plan also checks the K transaction
and result bytes inside the process running the comparison. The test
driver repeats a sample with a changed digest or error byte, and rejects
an adapter that skips K or replaces that return with Rust's. The M5
test changes only a scratch copy and checks for exactly the two addNote
refusals on object and array digests. See AUDIT-RESPONSE.md.

For each implementation file, oracle/mutations.py stages its generated
test, every imported K dependency and the replay scripts. The reuse key
covers those bytes, the corresponding Rust transcript, both pins, the
full command and the kmutate executable. The runner checks scratch
results first, then oracle/recorded. Every table must match its recorded
SHA-256, sample size, module and survivor ledger. After staging, run
python3 oracle/verify_records.py to test reuse and invalidation against
the committed records alone. CLI_FRESH_MUTATIONS=1 forces every sweep.
CLI_FRESH_MUTATIONS=routes,schema forces just the two named sweeps.

For changed inputs, kmutate runs at most 40 faults on two workers.
The --fast stage runs only that module's fixed Wasm comparison. For
a surviving fault the full command runs the Wasm check and then the
native, sanitizer and Pilot arms. The command stops at the first
failure. Neither command recompiles Rust or runs generated sweeps.

The final step runs the lead's isolated Cargo comparison and
retains both exit codes and named failures. Added failures, missing
cases and changes in suite size or ignored counts fail the group check.

If a stack overflow aborts the it binary, oracle/recovery.py lists its
cases, runs each depth case in a separate process and runs all remaining
tests together. It repeats this on stock Rust after restoring the scratch
tree. The same explicit stack sizes and ordinary ignore settings apply.
Every listed case must have a result. The comparison records aborts and
failures by name under it_recovery in evidence.json. Both original Cargo
exits and missing tests stay under rung 3. A clean comparison against a
failing baseline establishes only differential agreement.

## Scope and sizes

The group has 1,641 K lines. Excluding recorded data, oracle/ has 3,450
lines of harness and replay templates. Its adapter subdirectory adds
895 lines including the installer and the binding list. Neither count
contributes to port coverage.

The K inputs are compiler-validated Plan tables or typed Rust values.
The index and byte fields in any one loan must fit u32. Rust strings
already carry the UTF-8 invariant. The raw face reader checks bytes,
including malformed input. The adapter caps initial digest buffer
estimates and subsequent growth at u32::MAX. The projections driver
checks capacity arithmetic without allocating the maximum. It compares
finite JSON numbers by bits and checks that nonfinite inputs map to
null before K sees them.
The five record-to-JSON bindings split keys and text into pages of up
to 8 MiB at UTF-8 boundaries. K produces the output shape and constant
keys. The transport joins returned bytes at each output ordinal. Other
operations need complete text and tree loans. The checks do not
establish equivalence beyond those ranges.
