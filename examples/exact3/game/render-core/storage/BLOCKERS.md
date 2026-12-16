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
K now owns the active and pending claims, digest directory, retained
keys, slot lifetimes, free stack and FIFO on caller-backed arrays.
The pose adapter materializes Rc values only when delivering a
notification. Rust still transports records::Users. Substituting a compacting byte offset
would lose the ownership guarantee.

### Observer projection in order.rs · 373 physical lines held at partial

The missing capability is a live typed observer loan that can return
the original Rust `&[Entry]` from List::bucket. `repro/observer.lsrk`
reduces this to a borrowed row return. The pinned compiler reports

```text
[LSR1002] function `rc_bucket` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)
```

Adding `project` to the input gives `observer.lsrk: K line 5: expected
parameter or edit parameter`. A returned offset and length suffice
inside K. The records and spatial consumers require the projected
Entry slice with its live owner values. This holds back the entire
373-line coverage row. The additional probes are `repro/taken.lsrk`,
`repro/arena.lsrk` and `repro/chunk.lsrk`.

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

### Capturing writer in poses.rs · 838 physical lines held at partial

The missing capability is an exported synchronous call to a capturing
host writer on an exclusive byte loan. The minimal case is in
`repro/setter.lsrk`. The two signatures are at lines 509 and 758.
The concrete closure in renderer/world.rs also updates notification
state, slots and counters. It cannot be specialized to a pure K
encoder. The held range returns a mutable records::Users loan at line
698. This object belongs to the records consumer. The new range table
and lookup are K operations. The 838 lines are the whole row blocked
from promotion, including the operations already in K.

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

### Resolved byte loan limit

The compact rc_mirror_required interface rejects a stride of four
and 1073741824 elements. The storage adapter now uses window.lsrk.
The compiler still accepts u32 slice lengths. rc_storage_piece splits
large transfers and preserves the phase of a repeated fill across the
boundary. The verified native case used a 4294967304-byte Vec on
each side in turn, a single contiguous writer and one merged dirty
run. The tests also exercise 64-bit charge and shrink arithmetic.
The order and pose owners use multiple loans for long canonical keys.
A seven-byte cap exercises that path against the original Rust Entry
comparison. There is no claim of recovering from host allocation failure.

## Host and shared checks

Before driver and Bun selection, the stock run had 60 failures and
the first overlay reported `error: 13 targets failed:`. Initial output
included `this machine has no usable adapter: no adapter` and
`error: Bun 1.3.14 is older than the pinned Bun 1.4.5`. With the pinned
Bun and a preinstalled Chromium SwiftShader CPU Vulkan driver the final
two runs have no NOT RUN messages. Each still exits 101. The four
failures below agree by name and output. All lie outside storage.

```text
gpu::the_fixture_is_drawn_headless_and_its_pixels_are_the_reports
6578 pixels are [60, 90, 200, 255], and the report gives that colour 6412
gpu::two_views_are_drawn_each_with_its_own_overlay
6583 pixels are [60, 90, 200, 255], and the report gives that colour 6417
mesh::sprites_and_meshes_are_drawn_in_one_pass_and_the_nearer_shows
6583 pixels are [60, 90, 200, 255], and the sprites alone covered 6417
mesh::the_three_parts_of_the_fixtures_model_each_cover_what_the_report_gives
6583 pixels are [60, 90, 200, 255], and the report gives that colour 6417
```

The parent `../check.sh build` passed the 98 schema tests and then
failed in oracle/loans.py at the Wasm build of together.lsrk. The linker
printed the following line twice with the scratch object path.

```text
wasm-ld-18: error: --b5a366.o: undefined symbol: memmove
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

A direct call of the parent oracle/join.py manifest() stopped with
`AssertionError: game/render-core/src/faults.rs`. Its values ledger
lists 237 lines and the lead inventory lists 238. Calling join() with
the GROUPS.tsv order separately produced the native archive and Wasm
module. Both have 2390/3196 approved Lean sites. Neither shared gate
was edited. These findings are in NOTES.md for the lead.
