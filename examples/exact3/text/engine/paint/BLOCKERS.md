# Paint ownership blockers

The 2,642 physical lines below count entire files held at partial.
They are not a count of lines of remaining adapter code. The compiler
pin is 3214567e49a7c269f30b969994aa3e2fde1541a2. The runtime builds
a separate native owner and imports the shared modules from the lead.

| File | Lines | Capability still needed | Minimal example |
|---|---:|---|---|
| paint.rs | 1,276 | Resume a typed provider request with its shaped payload, error and cancellation hook | [provider](repro/provider.lsrk) |
| paint/fast.rs | 619 | Borrow the prepared glyph and cluster rows through the lifetime of a cached line | [borrow](repro/borrow.lsrk) |
| paint/alignment.rs | 381 | Resolve an authored layout length against its exact calc table and basis | [length](repro/length.lsrk) |
| pieces.rs | 366 | Transfer an owned list to the layout retirement queue across the portable boundary | [arena](repro/arena.lsrk) |

The length resolver is a dependency gap. The other examples describe
representation limits. [NOTES.md](NOTES.md) lists the payload fields
and operations requested from the lead. The published ID tables do
not themselves grant ownership of the referenced Rust payloads.

## Exact3 call sites and current adapters

Paths below start at text/engine/src/lines. The repro files are in
laser/examples/exact3/text/engine/paint/repro from the lane root.

* In paint.rs, PaintJob::poll resumes a shape and owns slots across
  polls. The callback example isolates the missing typed handoff.
  The adapter keeps the Rust provider and lends K a wait ticket.
* In paint/fast.rs, SimpleLtrSlice::as_slices borrows single or
  multiple run ranges. The adapter keeps the prepared glyph loan
  and projects cluster and advance pairs for the duration of a call.
* In paint/alignment.rs line 349 the caller uses
  `-resolve_length(value, Some(basis), &table)`. The Rust resolver
  remains in the adapter. The example checks for that export in
  the available K unit library.
* In pieces.rs line 80 the caller uses
  `arena.retire_list(core::mem::take(&mut self.members))`.
  The adapter still transfers those blocks. The example isolates
  the portable arena boundary.

## Reproduction

Copy the examples under repro to scratch. For length.lsrk, concatenate
the engine's vendor/base/007/libm/integral.lsrk and the two files
vendor/layout/unit/types.lsrk and vendor/layout/unit/lib.lsrk, in that
order, into lib.lsrk beside it. Build each example in that directory
with the pinned compiler.

```
"$LASER" build provider.lsrk --target=wasm32 --release --lean -o provider.wasm
"$LASER" build borrow.lsrk --target=wasm32 --release --lean -o borrow.wasm
"$LASER" build length.lsrk --target=wasm32 --release --lean -o length.wasm
"$LASER" build arena.lsrk --target=wasm32 --release --lean -o arena.wasm
"$LASER" build arena.lsrk --target=native64 --release --lean --emit-abi arena_native
```

Observed diagnostics follow.

```
provider.lsrk: K line 2: expected one typed field per line
borrow.lsrk: K line 2: public record fields require a fixed-width integer, float, bool or shared record
length.lsrk: K line 5: [LSR0102] unknown K function `resolve_length`
length.lsrk: K line 1: [LSR0203] module `lib` does not export public symbol `resolve_length`
error: arena.te_store: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.
```

The native build of the arena export succeeds. Its generated binding
says `// C only. No Rust ABI for te_store.` A native owner retains
arenas across calls and is in use for glyphs and maps. FragmentArena
still takes a typed Rust list. It has no owner-transfer operation.

## Friction

* The first TeExtent alias failed in walk.rs with E0609 for above and
  below. TeExtent stores bits. A K numeric record TePaintExtent now
  supplies the unchanged caller's fields. A shared numeric projection
  could serve the walker and paint together.
* The owner parser reported `declare fields and private records before
  methods`. The code groups all arenas before the first method. An
  owner with executable imports would avoid flattening the shared
  source text for the native build.
* A direct read of an edit slice in te_alignment_offset reported
  `[LSR0105] expected SlabView[TePaintGroup], found Slice[TePaintGroup]`.
  A helper now takes a copied group. A short immutable reborrow would
  express the parent read directly.
* The parser rejected `assert q.diagnostic==0` after lu_saturating with
  `use an explicit return, binding or assignment`. A requires clause
  expresses the input contract. A checked assertion would expose
  the diagnostic at its origin.
* The first extra cache test reported LSR0109 for field order.
  Constructor arguments now follow the declaration. Named arguments
  in any order would avoid edits when record layout changes.

The portable native build now has 461 approved sites, down from 462.
The group and piece search trees moved out of that program into the
owner. The site sets differ. The native owner build separately reports
209 approvals and 54 residual sites. Neither count proves elimination
of all runtime checks.

Reverified the portable unit from 2b7cc393f9 and this unit with the
same native64 Lean checker. The totals are 462/672 and 461/672.
Comparing residuals by function and source expression shows 45 new
checks and 44 removed checks. For example, fast.lsrk lines 275 and
277 in te_cluster_probe have LEAN_UNTRACKED_FIELD for q.at, q.hi
and q.lo at sites 668, 669 and 671. The new alignment request in
alignment.lsrk line 215 retains checks on opening[s.depth-1].
The old doubled indices in te_logical_pen were removed. A single
lost proof at an unchanged site would not explain this difference.
