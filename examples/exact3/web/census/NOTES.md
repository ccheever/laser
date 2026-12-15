# Integration notes

Use the source order in `order`. The private join calls web_records_path
from records/names.lsrk. Common dependencies are the lead's WebSpan and
the base snapshot's text and number modules. The group does not redefine
shared records.

## For the lead

Projection clears Census.document_handlers directly. Activation cache
copies and extends document and publication maps. Region transactions
also extend the latter. To remove the Rust mirrors, supply a common class
row at those call sites and make the cache return deltas. Proposed addition
to types.lsrk for projection, transaction and publication follows.

```
pub record WebCensusEmission:
	key: u32
	class_name: u32
	document: u32
	destinations: u8
```

Use byte-store span handles for key and class_name. Bit 0 of destinations
marks publication, bit 1 marks the document. Only the census owner commits
rows. Its current standalone input uses inline bytes and one call per
document. Borrow the current published document ID for cache replay.

web_census_claims now consumes the facts group's web_plan_baked_path.
It uses immutable node pairs, region rows and arm IDs. The active dependency
queries and publication prepare_checked entry still need K providers. Keep the Rust adapter
confined to the oracle until those owners land.

The full index web_census_entries consumes one immutable event log. Tags
0 and 1 handle wants and records, 4 resets the current document, and 5
and 6 let the cache replay destinations separately. The three views
return first-occurrence ordinals sorted by key then class. This avoids
loss of arbitrary classes when another group needs the publication map.
The linked experiment still reads the shared Rust maps.

For diagnostics, pass the plan's per-node binding or handler ids in row
order to web_census_owner, with exclusive end offsets. Use the same
convention for web_census_replacements over per-binding hatch kinds.
Apply the returned one-based substitutions only after success.
