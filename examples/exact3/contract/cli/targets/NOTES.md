# Admission group integration

Read [ORDER](ORDER) then [EXTENSIONS](EXTENSIONS) after staging the dependencies in
[oracle/join.py](oracle/join.py) and [oracle/extensions.py](oracle/extensions.py). Import the shared declarations and
diagnostic batch from the lead verbatim. Keep only one copy of the
module schema helpers and syntax spelling code in a combined build.
`imports.lsrk` includes the syntax lexer's UTF-8 check for its spelling
helper. Omit those two local definitions when joining the full lexer.

## Current transport

Rows in the stand-in use the existing module schema length frame. Its
u32 length counts the tag and payload after the length. The reader
rejects invalid nesting, string encodings, scalar widths and map pair
shapes. The in-process adapter supplies typed fields, including grant
variants. This private format assumes a well-typed producer. It is not a
parser for untrusted sidecar bytes. See
[transport.rs](oracle/adapter/transport.rs) for field order.

A successful byte writer returns the published byte count. Discard
output on a negative result. At -1 retry from the same immutable input
with more storage. The bridge caps growth at the u32 loan limit. It
does not split an individual object larger than one loan. All local
cursors and arenas expire at return. No files or effects occur on
retries. Invalid text or malformed input generally returns -2. For the
path writer -3 reports arithmetic overflow. Predicates use false or
the documented sentinel for invalid input.

* `cli_preflight` takes the snapshot flag, optional kind and optional
  manifest watch source. With no diagnostics field it publishes one
  capture byte and the selected entry spelling. Append a diagnostic
  batch to obtain a single acceptance byte. The caller retains the
  loader and manifest through the second turn.
* `cli_module_targets_check_plan_target` first emits package and
  digest pairs. The caller performs the requested lookups in order and
  supplies an array of replies, with null for absence. A completed
  result carries string fields, six u32 words per diagnostic and a
  trailing count. A span indexes the plan module. Rust resolves the
  corresponding source location. `cli_preflight_compile_error` uses
  the same layout with a leased input file.
* `cli_targets_provider` replays the prior replies to issue one new
  action. A zero action ends without a provider. Action 1 requests a
  membership check. Action 2 requests installation lookup. Action 3
  selects a returned installation. The live `cli_targets_provider_lease`
  publishes the selected reply index, while the probe compares its name.
  Action 4 selects a carried index
  and supplies its name. Action 5 publishes an error. Hold the selected
  object through the second-match check. `cli_targets_covers` checks
  the installation's implementation name and target. Range results 0
  and 1 map to false and true. Result 2 defers to the Rust parser.
* `cli_check_packages` accepts manifest, target, ordered uses and the
  completeness bit. The caller concatenates live and saved uses in
  that order. K creates the ordered findings within one call. Fields
  are little-endian lengths followed by UTF-8. Each named finding
  carries code, pointer, remedy and name. The manifest path is shared.
* The component reader receives names, edges and both binding tables.
  K resolves scopes and marks the closure. It consumes resolved call
  names and unit metadata separately to select package operations.
  `cli_preflight_order` returns distinct row positions in Rust field
  order. The file key is a sequence of typed path components encoded
  losslessly for byte comparison. The caller moves the leased rows.

The sidecar writer imports CliSavedPackage and CliProviderIdentity from
shared.lsrk. It assembles the package arena in K and borrows nested sets
from the immutable frame until the result is written. The plan bytes
are a separate SHA-256 loan. The adapter lends the original compiled
calls, events, views and clipboard classification. A source view path
uses Unix byte components. The portable spelling requires UTF-8.

The metadata pass imports CliModuleOperation and returns typed rows
with little-endian lengths. Its module form carries operations, config
keys, slice requirements, target refusal text and target requirements.
The interface and provider forms append inherited grant alternatives.
Provider config is validated and omitted. Empty output requests the
original decoding path. A malformed transport has a negative status.

## For the lead

No change to the frozen field order is needed. Please expose the
following borrowed views when joining packages, manifest and graph.

1. For a selected interface, lend the name, version, original JSON,
   declaration identity and ordered `CliEndorsed` IDs. Return an
   optional `CliWebProvider` ID on a lookup and keep that ID leased
   through the next choice. Supply the package file display name
   separately from its OS path.
2. Lend the inspected manifest with its file, original bytes and
   diagnostic list, along with watch, widget and activity rows.
   The admission owner needs both raw JSON keys and validated fields.
3. For each graph unit provide the component and call maps for unique
   and scoped names, declared module names and import flags, component
   use edges and declaration IDs. Keep plan module indices valid until
   the source map has resolved the last diagnostic span.

These requests describe the data the existing calls borrow. The group
does not own the other groups' persistent stores.
