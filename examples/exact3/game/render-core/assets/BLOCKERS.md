# Render core assets

## Friction

The combined join rejects a ledger using newline counts with
`AssertionError: game/render-core/src/faults.rs`. Check both counts
against the Rust input and convert the copied ledgers in scratch.
The shared contracts for reach, writer and mip choice exist but are
absent from both joins. See assets/NOTES.md for the requested change.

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
Producer subscriptions. The array length callback still belongs to
the registration. Do not retain a loan across these calls.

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
