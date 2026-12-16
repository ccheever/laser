# Selection handoff

This lane continues the selection code already in the integration tree.
Keep the production order, shared AtRequiredLinks import, lead vendor
sources and exported spellings. The standalone check uses the same
Rust replacement routine as the combined build. The original interface
list in the parent README names three convenience calls conceptually.
The local README gives the actual wire and style entry points.

## For the lead

No shared declaration changes requested. The selection group owns
the eleven paths from GROUPS.tsv for this run.

Keep the original point queries for existing clients. The selection
adapter now also needs handoff.lsrk at the end of selection/order.
It provides at_selection_image_page and at_selection_vector_ids.
The latter returns the ordered IDs in the walk stack. Update
link_value.rs and views.rs with the adapter. The original worker
event 3 retry contract is unchanged.

Both the stock and linked runs have now produced the intermittent
AppKit navigation failure at different times. The standalone receipt
compares test names and outcomes, including the Swift ratchet and
ignored suspension assertion. See BLOCKERS.md for the exact failures
and unobserved platform behavior.
