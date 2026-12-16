# Spatial lane

## Friction

The shared join emits ordinary ABI functions. Persistent native owners
require a separate --owner session. The current order observer is called
through the records trait while the Rust tests inspect and mutate its
private vectors directly. K uses exclusive slice loans with an explicit
published prefix. A retained owner loan across sync would avoid packing
and copying the progress fields. See spatial/NOTES.md.

The combined manifest before building the join reported
`AssertionError: game/render-core/src/faults.rs` at oracle/join.py:42.
The lead's inventory has 238 and the values ledger has 237. The spatial
driver validates its ten rows and invokes the lead join in GROUPS.tsv
order. It cannot change the values ledger.

RcBoundId(renderer:,owner:,index:) was rejected even with named fields.
The first diagnostic is LSR0109, "expected constructor field `index`".
RcBoundId(index:,owner:,renderer:) works. Prefer permitting named fields
in any order only if evaluation order remains clear. No change needed
for this port.

## Persistent observer in a combined archive

The observer in game/render-core/src/spatial.rs is retained by
OptionalRecords in the records store. Its counterpart in spatial/store.rs
needs the same owner while running list callbacks. A minimal attempt
to carry the owning object through the combined native ABI follows.

```
owner Bounds:
	ids: Arena[u32]=arena_new(0)
	fn add(id: u32) -> bool:
		facets no_gc, fuel
		return ids.push(id)

@export_abi
pub fn append(edit table: Bounds, id: u32) -> bool:
	facets no_gc, fuel
	return table.add(id)
```

`$LASER build observer.lsrk --release --lean --emit-abi abi --static-lib libobserver.a`
under compiler 3214567e printed

```
[LSR0101] unknown type `Bounds`
[LSR0101] unknown type `Bounds`
[LSR0107] unknown method `add` for this receiver
```

A separate native --owner session exists. PLAN requires a single
ordinary archive with the same sources for wasm32. Also, records/seams
reads Spatial.ids directly, cull_frame writes it and cull_edits constructs
private chunk rows. Until the lead publishes a persistent store or an
equivalent checked loan shared by records, order, spatial and frame,
the host owns those vectors and the renderer hooks. K controls prefix
edits, order, membership, seek, refit, rekey and sync requests. The
owner-bearing Row, Scope and subscription list also remain with records.
No compiler edits or changes to these external types.

## Short edit loans

In the epoch refusal test, lending pair.as_mut_slice().take(1)
to an edit parameter gave this diagnostic.

```
[LSR0105] argument `counters` of `rc_spatial_keep`: expected `MutSlice[u64]`, found `Slice[u64]`
[LSR1003] aliasing conflict on `pair`: cannot acquire Exclusive access while Exclusive lock (from 51256..51278) is active (Law 1)
```

The test now lends short.as_mut_slice() from a separate one-word
FixedArray. A checked, exclusive fixed extent loan could express
the intended operation. See the spatial group's fixed-extent.rfc.md.
This does not block either complete file.
