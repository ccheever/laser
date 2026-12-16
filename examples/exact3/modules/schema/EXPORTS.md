# Stable schema exports

## CLI local release and inspection

| Needed by cli | Files to vendor | Stable v1 K interface |
| --- | --- | --- |
| local Release, inspection result and structured manifest errors for module.rs and release.rs | [shared/local_release.lsrk](shared/local_release.lsrk), [shared/provider.lsrk](shared/provider.lsrk) and the core including [shared/module_schema.lsrk](shared/module_schema.lsrk) | MsReleaseLoan, MsInspection, MsManifestError, schema_release_read, schema_receipt, schema_local_inspect, schema_local_release, schema_inspection_display, schema_manifest_error, schema_manifest_failure |

Join [oracle/order](oracle/order) then [oracle/cli-order](oracle/cli-order)
with [the existing joiner](oracle/replay.py). Keep each declaration once.
The provider and Apple orders overlap. When using both, append just
shared/local_release.lsrk to the Apple join. A CLI with its own vendored
validator, printer and base can link the schema library separately and
pass slices across the generated bindings. The new file uses internal
schema helpers and is not a standalone import.

### Reading a native receipt

Pass one JSON document to schema_release_read(raw, edit index, edit stage,
edit dst). The first two buffers are scratch. Success returns the byte
length of an immutable tag 32 local::Release in dst, suitable as the
native argument of xcli_push_receipt. Empty maps default only for
swift_pins and protocol_routes. The reader rejects unknown root fields,
checks known field duplication, orders and deduplicates the entry and
grant sets and retains the last value of each sorted map key. A -2
means no native match. Preserve the CLI's separate JSON syntax, trailing
input and State-first checks. The reader takes a single complete object.

Open that exact slice with schema_receipt. MsReleaseLoan holds six u32
fields in order, target ordinal followed by offsets of surface, grants,
implementations, swift_pins and protocol_routes. The missing target
sentinel is 4294967295. Read children with schema_child. Release rows
are immutable. To check an update, lend the installed and candidate
rows inside one tag 7 tuple to ms_release_check. This is the same
representation used by the vendored validator. ms_release_json takes
the compact JSON, not the typed row.

### Inspecting an app

1. Pass the existing ms_inspect input to schema_local_inspect(s, optional,
   edit work, edit dst). The tag 7 tuple contains the extension groups
   (modules, views, module_events, each a list of extension/package text
   pairs) and a missing row or the raw app.json row, tag 99. With
   optional=false an empty candidate is still inspectable. With true,
   zero means no selected local packages and no receipt. On read:app.json
   retry with the manifest. A positive result is the artifact ID followed
   by the distinct sorted local IDs. Each string has an eight-digit hex
   byte count. This framing is only for this planning step.
2. Pass the ms_release_for completion frame to schema_local_release(s,
   edit work, edit compact, edit receipt, edit display). It is a tuple
   of target, artifact ID, packages, protocol routes and a pair of
   resolved units and optional Swift pins. Each unit contains schema,
   defaults, origins, optional implementation hash and optional Apple
   approvals. Follow unit:, hash:, access: and pins: requests in order,
   appending the result before retrying. See [the completion loop](oracle/adapter/release.rs).
   K owns request selection and builds the closure. The host supplies
   filesystem observations and the plan.
3. MsInspection has fields status (i64), receipt and display (u32).
   A positive status gives the compact JSON byte count. The other
   fields give the byte counts of the typed release and display loan.
   Pass compact and display directly to xcli_module_inspect as release
   and row. To reconstruct just the display from a successful typed
   release use schema_inspection_display(s, edit dst). It writes the
   artifact ID, entries with command lists, protocol routes and grant
   JSON in CLI order, with little-endian u32 counts and string lengths.
4. For a negative status discard both result loans. On -1 grow the
   disjoint buffers and retry, on -2 reject invalid input. Smaller codes
   give the length of the request or refusal in compact as -3 minus the
   status. The same convention applies to dst in step 1.

### Manifest errors

Use schema_manifest_error(raw, operation, edit dst) for syntax and
schema_manifest_failure(detail, operation, edit dst) for a UTF-8
diagnostic without a source span. Operation 1 denotes inspection and
2 denotes creation. MsManifestError has status (i64), then message,
location and operation (u32). A zero status means no syntax error.
Positive status is the exact loan length. Copy the last three fields
directly to XcliManifestError and pass that length of dst plus the
original source length to xcli_manifest_error. Negative -1 and -2
denote capacity and invalid arguments.

Offsets are byte positions in dst with four reserved bytes at the front.
Text uses a little-endian u32 byte count. Nonzero location points to
four little-endian words holding the app.json subject offset, message
offset and the same terminal source byte cursor twice. No source span
uses location zero. The producer keeps no references. Retain each
borrowed buffer unchanged while reading its offsets.

Run ./check.sh cli with the CLI tree present to regenerate the Rust
answers, link the CLI's own consumers, and run the comparisons. See
[oracle/cli_cases.py](oracle/cli_cases.py) for the call sequence.

## Apple build consumers

For the local Apple build, vendor all three files below and the core
files listed in [oracle/order](oracle/order). Use the standalone pair
for lookups on already resolved rows. The local build also needs the
host completion loop described below.

The following v1 names, layouts and column numbers are fixed. Vendor the
listed files unchanged. All offsets are u32 and include the row header.
A missing row or invalid discriminant is 4294967295. The records borrow
the original slice, with no interior pointers or separate object graph.

| Needed by apple/tool | File to vendor under shared/ | Public K operations |
| --- | --- | --- |
| Target and local package selection | [module_schema.lsrk](shared/module_schema.lsrk), [provider.lsrk](shared/provider.lsrk), [local_build.lsrk](shared/local_build.lsrk) | MsTarget, MsProvider, schema_target, schema_target_named, schema_target_row, schema_target_apple, schema_provider, schema_local_provider, schema_contribution, schema_framework_alias, schema_local_build |
| ModuleSchema and provider discovery | [module_schema.lsrk](shared/module_schema.lsrk), [provider.lsrk](shared/provider.lsrk), [local_build.lsrk](shared/local_build.lsrk) | MsSchemaLease, schema_lease, schema_module, schema_lookup, schema_operation, schema_view, schema_binding, schema_local_node, schema_local_workspace, schema_discover, schema_local_build |
| BundleContribution and receipts | [module_schema.lsrk](shared/module_schema.lsrk) and [provider.lsrk](shared/provider.lsrk) | MsBundleContribution, schema_contribution, schema_adapter_paths, MsReleaseLoan, schema_receipt, schema_child, schema_row_stop |
| StreamContract | [provider.lsrk](shared/provider.lsrk) | MsStreamContract, schema_stream_contract, schema_needs_latest |
| FieldDecl, TypeRef | [provider.lsrk](shared/provider.lsrk) | MsFieldDecl, MsTypeRef, schema_field_decl, schema_type_ref, schema_shape_fields, schema_raw_string |
| Discovery, aliases, access and Swift generation | [local_build.lsrk](shared/local_build.lsrk) | schema_local_node, schema_local_workspace, schema_discover, schema_framework_alias, schema_local_build, schema_apple_access, schema_apple_frame, schema_apple_swift, schema_swift_type |

Keep module_schema.lsrk and provider.lsrk side by side for standalone
imports. The optional build functions use the complete implementation.
Join [oracle/order](oracle/order) followed by [oracle/provider-order](oracle/provider-order)
once, using [oracle/replay.py](oracle/replay.py) to remove import lines.
This includes the TOML, Contract and base dependencies. The Apple package
writers can stay in their own compilation unit with their existing
vendored schema readers. Do not join a second copy of the same readers.

### Lookup and traversal

* MsTarget.ordinal follows Target::ALL (ios, macos, tvos, android, web,
  linux, windows). Target rows have tag 101. Apple recognition includes
  tvos. The native package writers currently use ios and macos.
* Pass a validated loan to schema_module for exact package ID matching.
  schema_provider takes a target, provider name and slice name. An empty
  provider name selects the first matching default, then the first
  provider if no default matches. MsProvider holds provider, support,
  slice and status. Status 0 means selected, 1 missing or invalid and
  2 refused. Support field 3 holds the refusal. The selector checks
  slice predicates. schema_local_provider requires the local ID and core
  slice. It rejects unresolved shape 41 nodes.
* schema_child reads a zero-based product field or list element.
  schema_row_stop gives its exclusive end, zero for invalid framing.
  schema_row_tag returns its tag. schema_text_is compares text exactly.
  schema_find searches a list by name, including map pairs. schema_lookup
  searches a schema column. See the column order below. schema_binding
  selects a live stream or a non-live operation, published value or
  view.command. Validate the plan's metadata separately.
* Pass either a slice or provider offset and a contribution index to
  schema_contribution. Its record holds row, kind, first, second and third
  in declaration order. Kinds 0 through 13 follow [the typed loan](oracle/adapter/rows.rs).
  Kind 12 carries target and path list. Iterate all contributions until
  row is missing. schema_adapter_paths filters one index by target.
  For a successful ms_materialize shape 32 result, schema_receipt returns
  target ordinal, surface, grants, implementations, swift_pins and
  protocol_routes. Surface field 2 is the entry list. The last three
  receipt fields are lists of key/value pairs.
* Pass a validated tag 17 binding to schema_stream_contract. The result
  holds kind, amount and item. Kind 0 is latest-value with window_ms,
  1 lossless and 2 loss-tolerant with capacity. The full u32 amount is
  preserved. schema_needs_latest checks whether to include the latest
  samples helper. The Apple writer owns pump code.
* Operation arguments and result are fields 4 and 5. View props, commands
  and events are fields 2, 3 and 4. schema_field_decl returns name, ty,
  optional (0 or 1) and doc. MsTypeRef holds kind, first and second.
  Kinds 0 through 9 are unit, bool, int, float, string, bytes, option,
  list, handle and named. Follow first for an option or list. For named
  types schema_shape_fields returns the shape field list, missing for
  an enum. Bound named expansion by the shape count as in the Apple
  writer. schema_raw_string unwraps options only. schema_swift_type
  takes the type row offset and an optional flag.

### Local package build

1. Start schema_local_workspace with the canonical app path, package ID,
   manifest bytes and an empty byte slice of nodes. On each read request,
   use the checked module path, run schema_local_node on its ID and UTF-8
   Contract text and append the resulting binary node to the node slice.
   Retry with all prior nodes. Success publishes a shape 42 workspace.
2. Run schema_discover on the module directory, an initially empty log
   and the target. Supply the requested filesystem observations in order.
   Each log is a concatenation of unwrapped Completion rows as in
   [fs.rs](oracle/adapter/fs.rs). For an alia request, run
   schema_framework_alias with a separate log. Return its result to
   the outer scan. The host owns file reads, link reads and metadata.
3. Pass the workspace and successful scan bytes to schema_local_build
   with the same target. Keep the scan's c fields for receipt inputs.
   K selects the p fields, validates the updated schema and refuses a
   missing implementation. Open the returned slice as shape 42.
4. Require schema_apple_access to succeed for that workspace, manifest
   and target before registration. Keep its purpose and scheme fields.
   schema_apple_swift emits the GeneratedFile path and content for core
   and ExactModules. schema_apple_frame emits one complete tuple for
   at_packages_adapter and at_packages_views (mode 0) and for
   at_packages_resolve (target ordinal) or at_macos. The Apple K writers
   consume the full schema row, including recursive byte layouts. No
   Rust projection is required. Keep release hashing and plan selection
   in the build sequence. [release.rs](oracle/adapter/release.rs) shows
   the existing ms_release_for request loop.
5. Pass disjoint scratch and output slices. Accept only the first n bytes
   on nonnegative return. On -1 grow the buffers and retry, on -2 reject
   invalid input, and for smaller results read -3 minus the status bytes
   of request or diagnostic. Discard unpublished buffers on failure.

[The build test](oracle/provider_pipeline.lsrk) shows the calls in order.
Run `./check.sh providers` in the full checkout to regenerate Rust
fixtures and test the readers, discovery and Apple writers.

## ModuleSchema for contract/cli

Vendor [shared/module_schema.lsrk](shared/module_schema.lsrk) unchanged. Its
v1 names and layout are fixed. It has no imports. When building the complete
schema library, use the files in [oracle/order](oracle/order) once each.
A separate K consumer can import the lease operations directly.

```k
from "module_schema.lsrk" import MsSchemaLease, schema_lease, schema_lease_field, schema_lease_replace
```

## Storage and lifetime

Keep exactly the first n bytes returned by a successful ms_materialize call.
Its input is one shape byte followed by the producer's compact JSON bytes.
Pass the unmodified result and that same shape to schema_lease. The caller
owns the buffer and must keep it unchanged for the life of the lease. Offsets
are relative to this exact slice and include the four-byte little-endian row
length, which counts the tag byte and payload. End offsets are exclusive.

MsSchemaLease contains seven u32 fields in order
`shape, end, schema, schema_end, uses, origins, defaults`. An invalid lease
has end zero. Missing offsets and failed field lookups return 4294967295.
The opening check covers framing and top-level field tags. Only use typed
rows from the producer. Nested payloads are trusted, and the two tuple
shapes have the same outer tag, so the caller must retain the shape.

| Shape | Producer | Row contents |
| --- | --- | --- |
| 27 | ms_module_schema_from_toml | ModuleSchema, tag 27 |
| 41 | ms_parse_read | tag 7 tuple of schema, uses, defaults |
| 42 | ms_interface | tag 7 tuple of schema, origins, defaults |

`schema_lease_field(s, lease, index)` finds a schema field. Indices 0 through
14 select package_id, kind, version, doc, allowed_profiles, coordinators,
shapes, enums, slices, providers, operations, published_values, streams,
views and activation_roots, respectively. `schema_lease_replace(s, lease,
replacement, edit dst)` writes a new loan into disjoint storage from a shape
27 replacement and preserves any side payloads byte for byte. Reopen the
returned n bytes with the original shape. A short destination returns -1
and bad framing or offsets return -2. Neither failure writes a partial loan.

## Declaration calls

* For a pinned module, pass the entire shape 27 result directly to
  ms_export_declaration_json.
* For local modules, append each entire shape 41 row as one element of
  the node list in the ms_interface input (app, id, raw manifest, nodes).
  Fulfill read requests and retry. Materialize its success with shape 42.
* Give ms_add_sources (workspace, targets, scans), fulfilling scan requests
  as needed. Its workspace success is already a binary shape 42 loan. Pass
  that directly to ms_module_schema_validate. Wrap it in a one-element
  tag 7 tuple for ms_declaration. This distinguishes K's JSON literal
  defaults from the older typed three-field input. Copy each row verbatim,
  without any string or byte-array wrapper.

[The resolver adapter](oracle/adapter/workspace.rs) demonstrates the local
flow. [The overlay](oracle/adapter/overlay.py) includes the pinned call.
The host still supplies file contents and directory observations.
