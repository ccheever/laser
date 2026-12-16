# Render storage

## Friction

* The K parser at 3214567e reported
  `claims.lsrk: K line 68: [LSR0010] mixing operator precedence classes requires explicit parentheses `(...)``
  on `if result>>32!=as_u64(row.users-1): return 0`. I wrote
  `if (result>>32)!=as_u64(row.users-1): return 0`. A diagnostic
  identifying the offending operator would have avoided editing the
  second mixed comparison first.
* The unchanged Cargo programs initially selected Bun 1.3.14 and no Vulkan
  driver. The pinned Bun and a pre-existing SwiftShader manifest on this
  host work for both pose endpoint readbacks. No installation required.

## Storage boundary probes

Pinned compiler 3214567e49a7c269f30b969994aa3e2fde1541a2.
Use `"$LASER" build NAME.lsrk --release --lean --emit-abi bindings` in
a scratch directory for each separate example. The probes below supersede
older parser diagnostics in the lead's history.

### Retaining owners in order.rs and poses.rs

`Entry((u64, Owner, u16), u32)` and `Instances::taken` both require the
real owner. The instance variant carries a scope and an Rc of key bytes.
A borrowed slice cannot survive a caller dropping the source.

```text
record RcTaken:
	scope: u64
	key: Slice[u8]

pub fn rc_key_size(t: RcTaken) -> u32:
	facets no_gc
	return t.key.len
```

```text
[LSR0105] unsupported K expression has no executable value
[LSR1001] record `RcTaken` field `key` stores a second-class view type (violates Law 1/2)
```

Keep the lifetime restriction. The desired alternative is a retained
game-core claim with a persistent owner table shared by the renderer,
records and spatial observers. The lead supplies an arena-backed instance
contract as sibling modules. The following example probes the Rust bridge.

```text
@export_abi
pub fn rc_shared(edit a: Arena[u8]) -> u32:
	return a.len
```

The build succeeds, including with `--static-lib libarena.a`. The C
header and generated Rust binding respectively contain

```text
uint32_t laser_rc_shared(LaserArena * a, uint32_t *out_ret);
    // C only. No Rust ABI for rc_shared.
```

A checked Rust arena loan or a persistent handle API in the joined
library would allow using that arena across calls. The current join
excludes shared/contracts/instance_rows.lsrk and its arena providers.
The sibling-module replay exercises the actual retained contract. The
production K slice comparator uses the live scope and canonical bytes.
K owns the active and pending claims, slot lifetimes, bucket links,
free stack and FIFO. Rust still retains actual Rc values at the selected
ids and transports records::Users. Substituting a compacting byte offset
would lose the ownership guarantee.

### Observer projection in order.rs

`Observer::touch` accepts a borrowed Rust `&[Entry]`. The K counterpart
needs 512 RcOrderEntry values per chunk and the owner table above.

```text
pub record RcOrderEntry:
	sort: u64
	owner: u32
	part: u32
	slot: u32

pub fn rc_chunk() -> u32:
	facets no_gc
	var entries: FixedArray[RcOrderEntry,512]=fixed_new()
	return entries[0].slot
```

```text
[LSR1003] local record arrays exceed 4096 bytes in this function (12288 requested, 4096 left)
```

A local chunk exceeds the stack budget. The solution for rows is already
in use. K edits two distinct caller-backed record slices and publishes
prefix lengths. To remove the duplicate projection the records and
spatial observers must accept those prefixes with retained owner ids.
Until then the adapter materializes the changed Rust suffix, including
the private fixture which constructs chunks directly.

### Encoder in poses.rs

`Generations::write_entity_run` accepts an `impl FnOnce(&mut [u8])`.
The natural loan would invoke a nonescaping encoder exactly once.

```text
pub fn rc_writing(edit row: Slice[u8], encode: fn(Slice[u8]) -> u32) -> u32:
	return encode(row)
```

```text
[LSR0105] function parameters require a private function. Export a wrapper with a concrete target
```

The original encoder can capture caller state. A private function
specialized to a K target cannot take an arbitrary Rust closure.
K plans the exact write and commits the dirty run only on success.
The caller still invokes the encoder on the borrowed window.

### Mirror capacity

The inherited mirror row covers the renderer's u32 byte offsets. The
native Rust Vec may exceed that domain. A stride of four and 1073741824
elements require 4294967296 bytes. rc_mirror_required returns −1 before
allocation. The generated Rust slice bridge converts length to u32.
Extending the protocol requires chunked byte loans and one logical dirty
commit across them, including the contiguous writer callback. There is
no claim for a larger backing or an allocation failure on this host.
