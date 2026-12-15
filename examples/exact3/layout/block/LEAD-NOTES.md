# Block integration

## All groups

The lead now owns geometry, including bands and margin_trim. The completed
bands code remains in bands/. All 34 original Lb records imported in a
native sibling. Stage the original shared.lsrk next to each consumer. See
PLAN.md for the fixed join where calls use records, for Wasm and for tests.

The root check runs each landed check.sh in its group directory. An optional
SOURCES lists local production paths in order, one per line. Include no
vendored or shared files in that list. Send requests under `## For the lead`
in your group's NOTES.md. No requests were present at a4758abd.

## Geometry

After linking the La API and Lu unit, include geometry/logical.lsrk and
geometry/geometry.lsrk. The writing-mode helpers use a u32 mode unless
they need the full LaWriting. lb_axis_side_indices and lb_physical_axis_sides
return LbLogicalMargins. lb_orthogonal_child_space takes LaWriting, LaBasis,
LaOffer, LaWriting and u64 env in that order. lb_solver takes display,
lb_positioned takes position. lb_separate and lb_is_inline take the raw
API style fields listed in their signatures. lb_join, lb_margin and lb_sum
use LaMarginStrut. The side, direction, clear and solver tags are the API
constants. Cite shared-type requests under For the lead in NOTES.md.
