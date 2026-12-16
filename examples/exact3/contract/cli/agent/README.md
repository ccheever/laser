# Agent manifests and tool faces

The frozen record layouts are in ../shared.lsrk. Each record crosses
the ABI as an array in declaration order. The physical storage belongs
to one synchronous operation. K owns all offsets, traversal frames and
which entries are published. A -1 requests larger storage, with no
partial result. A -2 indicates an invalid table or entry argument.

## Faces

faces.lsrk takes borrowed exact-plan rows with their original ordinals.
The eight-word directory locates strings, types, fields, parameters,
actions, derives, tools and end. cli_type_text iterates over nested
records, lists and options. cli_tool_signature selects the action,
parameters, modifiers and return type and builds a typed tree.
cli_face_digest sorts object keys, removes only the outer digest field
and hashes the compact JSON pair with the base 006 SHA-256 routine.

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
web_rows.lsrk emits all seven fields of the selected record, rebases
nested offsets and leaves its digest empty for the K hash. The adapter
converts this tuple and copies the K digest. The projection comparison
preserves the original answers and separately replays 21 web tuples
on native and wasm32. The reference and combined
adapters passed all three original agent_manifest cases. The full
contract suite has failures elsewhere.

## Building the manifest

cli_manifest_start filters routes, splits path parameters, builds
templates and sorts and deduplicates query names and record names.
cli_prepare_face decodes a tool face, checks the digest and returns
the original refusal text on failure. cli_append_tool queries the
vendored plan-analysis bytecode scan, constructs both schemas and
annotations and stages one tool. cli_commit_tool uses the five-word
checkpoint in shared/manifest_tools.lsrk and the typed payload reader
in shared/tool_entry.lsrk. It checks the exact tuple end before
committing the next cursor. Short output, an invalid tool payload
or a stale cursor leaves the published prefix unchanged. The 38
reference Plans are replayed again through this transaction on both
targets, alongside malformed writer results.
cli_manifest_finish seals the
manifest. K then builds the digest body and hashes it. The adapter
passes through only the declared tuples, Plan columns and borrowed
byte pools, and retries with larger loans when K requests more room.

For a K-only build stage agent/*.lsrk, ../paths/{exports,workspace_policy}.lsrk,
../shared.lsrk, ../shared/{manifest_tools,tool_entry}.lsrk and
../vendor/base/*.lsrk as siblings outside the checkout.
Run python3 with the path to oracle/scans.py from that directory. This
assembles the plan-analysis scans module with the same base text code
the other modules import. Build agent_manifest.lsrk, commit.lsrk and routes.lsrk
with the release and Lean switches. Include faces, web, web_rows and mcp for the
standalone public projections.

The full group check uses the environment and toolchain described in
the parent README. The manifest harness compares each field, including
the final hash, against the linked stock crate. Its three-mode replay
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
