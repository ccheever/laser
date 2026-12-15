# Game core content

## Friction

* Rust command_value.rs recurses over user shapes. The documented Lean
  recursion limit (workaround 26) calls for an explicit stack. K uses six
  words per frame and two traversal modes. I wanted a depth-checked recursive
  call with a verified maximum depth.
* For little-endian reads, `as_u64(bytes[i])<<(8*%i)` produced
  `[LSR0105] Error ... binary operands have different integer types: u64 and u32`.
  Writing `i*%8` works. Inference for either order would help.
* For command diagnostics I wanted a shortest-round-trip decimal writer for
  f64. The guessed call `f64_format(x:, edit buf:)` on 378c10b8 gives
  `[LSR0102] Error line 2:2 (60..92): unknown K function \`f64_format\``.
  On dc92ac9b the same probe passed check, returned zero natively and
  failed Pilot with `Trap(Unsupported("binary operand type mismatch"))`.
  Implemented bounded limb arithmetic in display.lsrk. Resolved.
* The first wasm build of that writer hit workaround 19. Multiplying two
  u64 values in `let wide=as_u64(a[i])*factor+carry` gives
  `wasm-ld-18: error: ...: undefined symbol: __multi3`. I wanted a checked
  multiply. The known bounds allow `*%` and `+%` here. Resolved.

## Function parameters and captures

At compiler 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe run laser check callbacks.lsrk.

```
pub fn gc_content_apply(value: u32, make: fn(u32) -> u32) -> u32:
	return make(value)
```

```
callbacks.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

game/core/src/content.rs uses `computed<R, A>(..., make: fn(&A) -> R)`,
`supplied<R>(..., resolve: fn(R, &Registration) -> Result<R, Fragment>)`
and a boxed FnOnce to publish into Sim. The adapter can invoke arbitrary
game callbacks and retain erased values. K can specialize a known plan,
including the fixture Blob makers and resolvers, without invoking Rust.
A typed function slot or a generated dispatch table with payload ownership
would let registrations carry the actual game operations. Arbitrary
callbacks and deferred publication remain outside this port.

## Generic resource and row data

Run laser check typed.lsrk with the same compiler.

```
pub fn gc_content_value[T](value: T) -> T:
	return value
```

```
typed.lsrk: K line 1: use fn name(parameters) -> type:
```

game/core/src/look_read.rs reads `look_row<T: LookRow>`, look_rows.rs
allocates `Rc<dyn Any>`, dispatches T's Data decoder and clones a value
after downcasting, and content.rs carries `Rc<dyn AnyResource>`. K would
need specialization over T and a compatible slot table with ownership
and a registered decoder per game type. K owns byte stores and slot
selection. Rust supplies the live typed roots, downcasts, Data methods
and their reference counts. The current world resource pool specializes
u32. It cannot itself hold the open set of these erased game values.

## Authored traits and reflection

Run laser check trait.lsrk.

```
trait GcAuthoringAuthored:
	fn gc_list() -> u32
```

```
trait.lsrk: K line 1: expected fn or pub fn
```

game/core/src/authoring.rs needs Authored::list, Listing, LookRow,
T::shape, T::about, type_name and the derive-generated data of each game.
The static specialization accepts explicit ordered tool descriptors.
The Rust game still provides a typed listing, reflects the initial shapes,
assembles the in-memory Description and supplies bake constants. Generated
K listings with the registered games' metadata would remove this boundary.
Sharing plain records across native files cannot express these operations
or transport the slice-backed session roots. The joined build uses the
lead's types once.

## Export-only edits and the native cache

Resolved with WORKAROUNDS.md item 32. In content.lsrk I changed
`fn gc_registration_computed` and `fn gc_registration_supplied` to
exported functions with identical bodies. The adapter needs their
symbols to construct the initializers in game/core/src/content.rs.
A small version of the same edit starts with

```
fn gc_content_slot(id: u64) -> u64:
	return id
```

Build with `laser build content.lsrk --lean --target=native64 --release
--emit-abi abi --static-lib libcontent.a`. Prefix the function with
`@export_abi` and change `fn` to `pub fn`, then repeat with the same cache.
On the actual content join the second build and subsequent link reported

```
built content (-O3, CAS HIT, 6595.00 ms, elided=952, emitted=1518, cache=31294 KiB)
rust-lld: error: undefined symbol: laser_gc_registration_computed
```

The generated bindings included both functions. nm showed neither in
the archive. I wanted export changes included in the object cache key.
Building with an empty cache produced both global symbols and identical
Rust declarations. check.sh now makes a fresh cache directory per run.
