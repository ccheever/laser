# Render core assets

## Friction

The combined join rejects a ledger using newline counts with
`AssertionError: game/render-core/src/faults.rs`. Check both counts
against the Rust input and convert the copied ledgers in scratch.
The shared contracts for reach, writer and mip choice exist but are
absent from the lead manifests. The assets check resolves them in scratch. See assets/NOTES.md for the requested change.

## Friction with mutable queue prefixes

Rust layers.rs gives the queue only its live rows. I tried to lend the
same prefix of a local array to the replay. With compiler 3214567e,
`laser check rows.lsrk` rejects this program.

```
record Row:
    x: u32

fn fill(edit rows: Slice[Row]) -> u32:
    return rows.len

pub fn test_rows() -> bool:
    var a: FixedArray[Row,2]=fixed_new()
    return fill(edit rows: a.as_mut_slice().take_mut(1))==1
```

```
[LSR0107] Error line 9:2 (145..200): unknown method `as_mut_slice` for this receiver
[LSR0107] Error line 9:2 (145..200): unsupported call target in K
```

The reproducer in scratch/rows.lsrk uses tabs. I wanted the same
take_mut as scalar arrays. Passing the whole array and checking the
live prefix separately keeps the queue logic in K.

## Producer callback and queue ownership

In game/render-core/src/layers.rs the registered producer returns a
borrowed mutable layer selected by an open-ended host implementation.
Even for a scalar answer in scratch/host.lsrk, laser check reports

```
pub fn retained(layer: fn(u32) -> u32, id: u32) -> u32:
    return layer(id)

[LSR0105] Error line 1:1 (0..55): function parameters require a private function. Export a wrapper with a concrete target
```

Static specialization cannot name a host-defined Producer. K selects
a request, checks the supplied slice and fills it. The lead must supply
registration and device command owners for the callbacks, typed
handles and final command publication. See LEAD-NOTES.md under
Producer subscriptions. The array length callback has since been replaced by the
producer group’s K mip calculation. Do not retain a loan across these calls.

## Live scope tables

Geometry carries a KeySet<ScopeKey> shared with records and arrival.
The storage adapter provides a key directory but no complete K owner
for the nested session and frame payloads. This local attempt to keep
one loan per geometry in scratch/nested.lsrk fails as intended.

```
record Users:
    rows: Slice[u32]

[LSR1001] Error line 1:1 (0..13): record `Users` field `rows` stores a second-class view type (violates Law 1/2)
    hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.
```

The current K header owns count, inline id and promotion state. The
adapter lends the matching rows and returns active ids to the real
scope set. Closing this gap needs live typed scope and seat loans from
the other groups, beyond this lane's six files. Do not relax the
second-class view rule. Mirror's backing is limited to u32 bytes.

The lead's reach.lsrk and writer.lsrk and the pass selector in
passes.lsrk are tested against local operations in oracle/contracts.lsrk.
The production join lacks those units. A sorted reach table would also
violate the descending work bound in tests/unit/reaches.rs. The storage
AVL is available in the production join and owns live reach lookups.

## Friction with the Rust test adapter

The witness injector uses `mode: u8`, shadowing a K scalar of the
same name and producing E0308 at laser_rc_assets_tracking. I used
`phase: u32` instead. The 12-byte RcAssetsUsers argument is passed by
value, while RcLayerWrite is a reference. Checked the emitted binding
and matched its argument modes. No compiler change requested.

## Update 7 follow-up

The open geometry boundary holds back the complete status of
records/geometry.rs (439 brief lines, 440 inventory lines). A K-owned
flat table now replaces nested storage for frame recordings and world
users. The renderer's shared scope set still has no K mutation loan.
The smallest attempt to append from a host-selected sink in
repro/scope.lsrk gives this diagnostic with compiler 3214567e.

```
[LSR0105] Error line 2:1 (70..127): function parameters require a private function. Export a wrapper with a concrete target
```

A fixed visitor cannot close over the live host KeySet. Supply a
typed scope owner through the renderer. K returns one scope per call
in the meantime. The earlier LSR1001 example is now resolved by
integer offsets for this group's own tables. The Mirror byte limit
is still a storage-provider dependency.

The nested owner rows can be lent to K for editing. A helper taking
an immutable row slice could not borrow from the edit parameter.
I tried `rc_assets_find_owner(rows:,n: world.owners,key:)` and
`rows.as_slice()`. The diagnostics were LSR0105, expected
`SlabView[RcAssetsOwner]`, found `Slice[RcAssetsOwner]`, and LSR0107,
unknown method `as_slice`. I used a read loop on the immutable path
and an edit loan on the update path. An explicit immutable reborrow
would avoid duplicating the search. Combining tight capacity checks
and publication gave `Lean cutpoint check failed`. Moving the
capacity traversal into rc_assets_room passed without relaxing checks.

## Layers after Update 7

The blocking capability for layers.rs (387 brief lines, 388 inventory
lines) is a loan from the open Producer::layer implementation. See
repro/host.lsrk for LSR0105 with an even simpler scalar signature.
The producer can be supplied by a downstream application. A closed
named operation cannot return that application's pixel slice. Keep
the callback in the host until the producer registry supplies typed
loans. The Gpu owner must still publish commands with its own handles.

K now owns the upload state, choice of command, window offsets and
lengths, queue retirement and epoch. It can request a subrange of a
mip chain beyond 4 GiB. The public Writer offsets still require u32.
The adapter reproduces Rust's profile-specific overflow behavior on
an epoch wrap and retains the registration's actual function pointers.
The dispatch decision for a mip upload is in K. The registration's
old length field now gives a dead-code warning. It belongs to producer.

## Friction with a shared read inside an edit

The combined cache originally tried to read and insert through one
edit loan. The minimal shape in repro/reach-read.lsrk passes a row
slice to a pure lookup. I wanted a temporary read before the write.
The compiler gave LSR0105 on the mutable record slice. The adapter
now holds the exclusive loan across separate K lookup and fill calls.
