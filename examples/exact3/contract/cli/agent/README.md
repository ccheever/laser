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
Tests and integration for these entries are in progress.
