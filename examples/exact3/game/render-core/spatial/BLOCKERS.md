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

## Update 7 remaining files

* game/render-core/src/spatial.rs has 542 physical lines (543 in the
  lead inventory). One missing capability keeps the file partial,
  a retained K observer shared by the records and frame callers in
  the ordinary joined ABI. See repro/observer.lsrk and the LSR0101
  and LSR0107 output above. A pub record in a mutable slice solves
  the chunk representation and edits. It cannot retain its own
  allocation between calls. Renderer::write_present_run and the pass
  reports still need the live renderer.
* game/render-core/src/spatial/store.rs has 146 physical lines (147
  in the inventory). It needs a callback with the live records store
  as context. In repro/subscription.lsrk the compiler emits LSR0105
  for append, "function parameters require a private function".
  A concrete wrapper can call another K function, but cannot clone
  the current Owner, append the subscription or reacquire a bucket
  through ScopeKey after the external list changes. The lead retains
  these callbacks pending publication of the live store interface.

The counts identify files held at partial, including the work already
in K. Both reproducers use the ordinary build command above, substituting
the input filename. Neither requires the renderer dependencies.

### Friction in the new typed path

The comparison `if action>>33!=0` produced LSR0010. The explicit
`if (action>>33)!=0` works. A diagnostic suggesting parentheses
around the shift would locate the intended expression.

### Published records at 2eb275736a

The live registration header and plan range now cross by value. The
two capabilities above still block the same 542 and 146 physical
lines. In particular RcRegistrar lacks the Initial.spatial storage
loan. RcPayloadLease has only generation and length. It cannot look
up an owner or deliver a subscription. See NOTES.md for the exact
producer interfaces requested. Reproducers are under repro/.

### More friction

The typed slice in the test did not accept pair.as_slice().take(1)
(LSR0107). FixedArray lengths must be positive (LSR0102). Use a
separate one-element array and exercise an empty change set at the
native ABI. A typed prefix operation could cover both tests. The
instrumented Rust wrapper declared a local mode of type u8, hiding
an argument of type u32 (E0308). Naming that argument page_kind
works. The ordinary binding has no such collision.

### Live page selection

In the subscriber test, `var out: FixedArray[u32,5]` failed with
LSR0002, "expected binding name". The name `dst` works. A diagnostic
identifying the reserved keyword would avoid another edit. The
new operation now selects live subscribers in K using a short read
loan of the presence bytes. It cannot acquire the canonical Owner
for the subsequent pose subscription. That remains the Store limit.
