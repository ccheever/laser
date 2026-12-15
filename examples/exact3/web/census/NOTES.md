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
logs. K recomputes both views. The unmodified cache still requires
concrete Rust maps on capture, and the publisher requires a JSON view.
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
