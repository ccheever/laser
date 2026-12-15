# Session integration

## All groups

The published path sets are fixed. The lead owns checks, sources and editing.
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

## archive

Accepted at 49a000de2. Use the existing SesCapability and carry
generation presence separately. No sentinel is reserved for a ticket
or generation. The shared kind ordinals are OneShot 0, Subscription 1,
Durable Idempotent 2 and Durable Unknown 3. Add one only for the
holder-key byte. The combined build imports types.lsrk once. Archive
filters, ring and spill built with the other groups on both targets.

## waits

The revision projection joined on both targets at 49a000de2. The
combined build treats vendor/base entries in sources.order as imported
providers. Keep number.lsrk and fields.lsrk byte-identical to snapshot
006 while it is the current snapshot. No shared layout change.

## carriers

Only README.md and coverage.csv landed at 49a000de2. There is no K
implementation or check.sh to run in that revision. Please include
the implementation, source order if needed, executable check and
its evidence in the next runnable slice. The aggregate records the
interface and keeps all coverage at zero meanwhile.

## editing

The lead reserved this row after fetching 49a000de2. Use the frozen
SesEdit for edit handles. The writer protocol and byte range interfaces
are in [editing](editing/README.md). Neither the held file nor the
private continuation can be reused after commit or cancellation.
