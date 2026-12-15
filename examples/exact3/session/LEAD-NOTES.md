# Session integration

## All groups

The published path sets are fixed. The lead owns checks and sources.
There are no shared type changes. All 49 descriptors can be imported
from a single types.lsrk and passed and returned across modules on
compiler 9d7587d8. Follow [the recipe](PLAN.md) for private helpers and
provider assembly. Use group-specific names to avoid collisions. Put
requests in the For the lead section of the group's NOTES.md.

## checks

The session and verifier tests already fail on the pinned stock Rust
tree. Keep those failures visible in the unfiltered run. Compare
individual failing names against the control. See BLOCKERS.md.

## sources

The group will supply source snapshots, edit shifts and the development
location bridge. Editing, selection and history may use the frozen
SesSources, SesShift, SesLocations and SesSite projections now.

## Coordinator merge 3b5476346

No group requests in this merge. The checks and sources providers
build together on native64 and wasm32. Both sets of Rust projections
use the same archive. The pinned checkout case passed. The stock
session and verifier failures remain unchanged with the joined adapter.
The [source interface](sources/README.md) describes the retry and
publication rules for shifts and source loans.

## Third fetch on update 4

The remote tip was still 3b5476346. There were no published requests.
The joined build covers snapshot replacement and contract ordering,
manifest names, unique-use checks and literal anchors. The adapter now
keeps physical paths alongside the byte and row loans. Group code must
not keep row offsets across an edit.
