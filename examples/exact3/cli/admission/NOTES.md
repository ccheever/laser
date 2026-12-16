## For the lead

The six adopted check_admit entries in SEAMS.tsv are present and used.
No new fields are needed on XcliAdmissionContext, XcliAdmissionSites
or XcliAdmissionGuidance. Remove the seven duplicate placeholders from
the root sheet when integrating this group.

Check now consumes XcliAdmissionPlan, XcliRefusal, XcliDiagnosticEdit,
XcliDiagnosticFile, XcliDiagnosticReplacement and XcliReportAccumulator.
The plan and map are slots 1 and 2 of the current provider result. The
accumulator holds counts and freezes the compiler and engine prefix.
Contract still needs the graph driver for the source and target requests
on the same session with overlays, files, ordered diagnostics and typed
plan/map or compilation errors. CliCompletion identifies the provider
result but does not produce it. The link and platform providers still
supply the actual plan, map, admission and refusal events. Keep these
dependencies open.

Module uses XcliInspectionReceipt after link selection and XcliManifestError
with an XcliParseFailure offset on parser failure. The release handle needs
an inspection provider and a codec for the full release including grants
and protocol routes. The shared record alone cannot supply those bytes.
A manifest backend rejection without a pull-parser error tag has no
equivalent serde diagnostic. The adapter refuses publication in that case.

Fmt consumes XcliFormatCompletion with slot 1 retaining a diagnostic.
The span loan uses line, col, end_col and source_id in Contract order.
The format_source_at provider and the diagnostic display and JSON
materialization remain external. No new fields are needed for this call.

Overlay ingestion uses XcliBufferSet and XcliBuffer for ordered UTF-8
loans before any overlay insertion. The records do not describe failed
deserialization. The shared reader needs serde-compatible field errors,
duplicate and missing keys, expected types, unknown keys, and byte offsets
for both object and sequence shapes. Compilation still needs the graph
driver above.

The joined native and Wasm builds at 31a620780c fail in catalog/vendor/base/position.lsrk
on the no_alloc certification for base_toml_position with the lane compiler
3214567e. Please check the catalog vendor against the active compiler.
