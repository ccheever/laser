# Text engine integration

The frozen interface and join order are in [PLAN.md](PLAN.md). At
95645d51d there were no requests under `## For the lead` and no
outstanding group failures. All 78 shared declarations are unchanged.

## Flow

The [flow contract](flow/README.md) now includes the projected cell
page, shape indices, optional table selection and byte-index lookup.
The joined unit supplies these functions through the flow manifests.
Pass completed rows and sorted edges to the query helpers. Keep typed
box and atomic payloads in the producer until the last borrower retires.
Bidi supplies the edge control sequence as UTF-8 to TeItemsOwner.append
with virtual_edge set. The virtual sequence has a zero-width source
range. No shared layout change is needed.
