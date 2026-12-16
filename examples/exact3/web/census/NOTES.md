# Integration notes

Use the source order in `order`. The private join calls web_records_path
from records/names.lsrk. Common dependencies are the lead's WebSpan and
the base snapshot's text and number modules. The group does not redefine
shared records.

## For the lead

Projection clears Census.document_handlers directly. Activation cache
copies and extends document and publication maps. Region transactions
also extend the latter. To remove the Rust mirrors, supply a common class
row at those call sites and make the cache return deltas. The lead accepted the following row in types.lsrk for projection,
transaction and publication.

```
pub record WebCensusEmission:
	key: u32
	class_name: u32
	document: u32
	destinations: u8
```

Use byte-store span handles for key and class_name. Bit 0 of destinations
marks publication, bit 1 marks the document. Only the census owner commits
rows. Pass WebCensusEmission directly to web_census_delta with the current
document ID, a flat table of byte offsets and lengths, and the backing
UTF-8 store. Key and class handles are zero-based indexes into that table.
Append the returned prefix to the attempt's log. A stale document-only
row returns zero. A row for both destinations keeps the publication
record when its document differs. A negative status publishes nothing.

web_census_claims now consumes the facts group's web_plan_baked_path.
It uses immutable node pairs, region rows and arm IDs. The active dependency
queries and publication prepare_checked entry still need K providers. Keep the Rust adapter
confined to the oracle until those owners land.

The full index web_census_entries consumes one immutable event log. Tags
0 and 1 handle wants and records, 4 resets the current document, and 5
and 6 let the cache replay destinations separately. The three views
return first-occurrence ordinals sorted by key then class. This avoids
loss of arbitrary classes when another group needs the publication map.
The scratch adapter now intercepts clear and extend on both live
logs. K recomputes both views. The original cache requires
concrete Rust maps on capture. The scratch adapter uses row lists for
both fields. Supply ordered key spans from web_census_entries to
web_census_heads. Each one byte starts a key, and a zero continues its
class list. Cache replay and serialization use this order. A shared K
cache should retain rows by handle for the publication lifetime.
For direct K use, web_census_events(data, destination, edit dst) projects
the document or publication class rows to the record stream used by
handler_count and finish. A buffer as long as the input log suffices.

For diagnostics, pass the plan's per-node binding or handler ids in row
order to web_census_owner, with exclusive end offsets. Use the same
convention for web_census_replacements over per-binding hatch kinds.
Apply the returned one-based substitutions only after success.

For editor checks, web_census_begin(epoch, handle, edit state) and
web_census_complete(epoch, serial, handle, status, edit state) take five
u64 words of retained state. The session owner should provide a mapped
plan and SourceMap under the same handle at operation 2. Publication
should supply the non-writing release prepare_checked result for that
pair at operation 3. A reply carries status 0 for success or 5 for a
domain refusal. See repro/admission.lsrk for both paths. Neither the
editor nor the census can reconstruct the prepared warnings or findings
from the plan alone.

### Diagnostic consumer for census.rs

The merged shared/ publishes plan_view and file_map. The diagnostic
entry in LEAD-NOTES points at ../../diag. Its DgRange, dg_new, dg_set,
dg_append, dg_render and dg_range are private. WebDiagnostic in
types.lsrk has no expected, fixes, host_fact, related or consequences
slots. The group imports that record and web_records_diagnostic from
the records owner. web_census_change returns exact-diag builder requests
30, 33 and 36. The diagnostic transport imports dg_run from the runtime
assembled by the diagnostic owner. It carries arbitrary previously
attached fields through each operation. The normal web join exports the
request functions. To consume replies in the common web build, stage
the exact-diag runtime once (see oracle/stage.py) and expose this import
to every group that issues record updates.

    from "dg_owner.lsrk" import dg_run

It needs the owner's signature dg_run(op: u32, s, aux: Slice[u8],
edit t: Slice[u64], edit b: Slice[u8], edit dst: Slice[u8]) -> u64.
A full diagnostic can then stay behind a payload handle for the web
attempt. Provide a mutable message update for lib.rs:1128, which
currently obtains a mutable Diagnostic for the 404 prefix. The census
adapter reconstructs the host value for that callback only as needed.

### Diagnostic consumer for admission.rs

The consumer now uses web_records_compiler_refusal for generic compiler
issues and web_records_location for account ranges, both using the
records owner's DgRange and dg_range. It also needs the expected field
(operation 32), independent of actual and source_range. A zero actual
handle must continue to differ from a handle containing the empty text.
Use the same dg_run binding requested above. A complete mapped result
needs a Diagnostic payload handle, the compiled file identities and
the matching source map for one session generation. The Contract
session and the 92-field census aggregate remain open in SEAMS.tsv.

For diagnostic transport above u32::MAX bytes, dg_run needs chunked
input and output with continuation state for the current record. The
adapter saturates scratch sizes at the binding's limit. Inputs and
encoded replies larger than one slice remain unsupported.

### Integration update at aa4e82d684

The diagnostic owner now publishes a version 1 projection under
../../diag/shared. It supports one command fix, one related range and
terminal rendering. EXPORTS.md directs consumers that need repeated
fixes and consequences to the full tree API. Census receives arbitrary
existing diagnostics, can append a style fix and must preserve every
earlier action and consequence. It therefore consumes dg_run from the
updated tree. The requested web payload handle should keep that full
tree. The projection alone would lose existing fields on update.

### After the integration merge at 9d23ff93aa

The current records implementation brings in the shared file map. The
joint check with facts, records and modes includes it. Census needs
ordered emission classes for a key and a document lifetime independent
of the publication. The file map's one payload per path does not supply
those semantics. web_census_heads and web_census_entries expose that
order directly. On the admission side the records owner still requires
source and selection tables from one compiler generation.
