# Paint

## Friction

An assertion written as `assert q.diagnostic==0` after lu_saturating in
the conversion of lines.rs::unit failed with "K line 1360: use an
explicit return, binding or assignment". A checked helper with a
requires clause can enforce the same condition on a valid flow.

The call `te_alignment_offset(groups:, at: child.attachment)` inside a
step taking `edit groups: Slice[TePaintGroup]` reported
"[LSR0105] argument `groups` of `te_alignment_offset`: expected
`SlabView[TePaintGroup]`, found `Slice[TePaintGroup]`". The Rust
alignment walk reads a parent during resolution. A helper taking the
single copied row works. A short immutable reborrow would avoid that split.
The local name `out` is reserved (LSR0002). Use `changed`.

## Persistent row storage and provider payloads

Pinned compiler 3214567e, with `laser build arena.lsrk --target=wasm32 --release --lean -o arena.wasm`:

```
@export_abi
pub fn te_store(edit rows: Arena[u32], value: u32) -> bool:
    return rows.push(value)
```

> error: arena.te_store: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.

The native64 --emit-abi build succeeds. Its generated Rust contains
`// C only. No Rust ABI for te_store.` The Rust PaintJob Vec<Slot>,
Alignment groups, Pieces members and CachedRunSlices need storage
across polls. K controls live lengths, maps and capacity replies.
The caller lends numeric backing buffers. A native owner would need
a separate linked session outside the lead's portable engine ABI.
Need a portable owner that can lend numeric rows across invocations
and expose checked reserve and release to Rust as well as Wasm.

In borrow.lsrk the PreparedRef loan cannot survive suspension:

```
pub record TeBorrow:
    rows: Slice[u32]
```

> borrow.lsrk: K line 2: public record fields require a fixed-width integer, float, bool or shared record

In provider.lsrk the stored Shaper callback cannot be projected:

```
pub record TeProvider:
    call: fn(u32) -> u32
```

> provider.lsrk: K line 2: expected one typed field per line

Both used the same Wasm command with the respective basename. K asks
for one step and takes a result. The provider retains its actual
IsolatedShape and borrowed input. The lead's integrated() runtime
join currently omits shared/shape_wait and all shared arenas except
flow. The joined verification alone does not provide those bindings.

## Remaining rows

* In pieces.rs, `Pieces::retire` transfers a typed list into
  `FragmentArena`. The portable runtime has no handle for that list
  or acknowledgement that the layout queue has accepted it. Rust
  lends row storage and transfers the list. An internal index cannot
  transfer ownership of the original allocation.
* In paint/alignment.rs, open groups and pending slots survive
  suspension in growable storage. The portable entry takes caller
  slices. The joined unit supplies layout units but lacks
  `resolve_length` with the exact authored percentage and calc table.
  Rust supplies those length answers. Converting the fraction to f64
  early would change the rounding contract.
* In paint.rs the job owns shape payloads, slot vectors, output and
  retirement across polls. The shared K session now cancels tickets,
  retains and releases a prepared core and publishes placement IDs.
  It cannot import the provider's typed payload or retain a caller
  slice on the next exported call. The adapter still handles provider
  effects including discretionary and tab data, final source clipping
  and the typed line transfer. A native owner alone would leave Wasm
  without the same lifetime contract.
* In paint/fast.rs, cached glyph and run views are borrowed from
  the prepared core. The portable call needs the same persistent
  owner or a projection. Rust retains that loan and provides the
  projection and output buffers. Single-run metrics can now allocate.
  The size guard routes unrepresentable two-word slices to the
  general path. The measured workloads do not establish parity.

## Integration inventory

The lead's `oracle/groups.py` at line 40 reported
`AssertionError: .../rust/text/engine/src/bidi.rs`. All three bidi
line counts omit the final empty line. Other groups including paint
agree with the lead. I left that sibling checkout unchanged and
reported the exact counts in NOTES.md. The joined compiler and
runtime checks consume GROUPS.tsv independently.
