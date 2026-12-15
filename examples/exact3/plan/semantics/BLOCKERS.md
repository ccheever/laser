# Plan semantics

## Friction

At dc92ac9b a local arena inside a page loop failed to build.
The desired K uses a fresh query-key writer per page, scoped to the loop.

```
pub fn plan_probe(n: u32) -> bool:
	facets no_gc, fuel
	for i in 0..<n:
		var dst: Arena[u8]=arena_new(0)
		if not dst.push(1): return false
	return true
```

I used a separate plan_semantics_query with the local writer. This
matches the lifetime of key.finish() in plan/src/lib.rs. The nested
word scan also failed Lean in plan_semantics_words. The replacement
runs a single for loop with explicit cursor and match flag. In
components K accepts index[rid].carrier=i with a separate let rid
but index[a.region].carrier=i gives invalid assignment target.

`laser check probe.lsrk` at the pin printed
`[LSR1005] Error line 3:2 (56..71): cannot consume outer moved value inside a loop body`.

## Codec dependency for lib.rs

At the last local merge there is no plan/codec group source.
The adapter still invokes Rust Plan::encode, decode, decode_terminal
and structure_parts. The K port decides the surface and applies the
actual design, including borrow eligibility and string-ID remapping.
Whole-plan redecode and generation of the design mask require the codec
owner's implementation (PLAN.md). No competing implementation of
build/codec.rs is in this group.

## Private records and traits

PlanError nests PlanCodeError. PlanTable has a bool and a nested span.
The plan store and callers must share a joined module. The record
import probe in plan/oracle/records.py runs this example.

```
// fields.lsrk
pub record PlanPage:
	bits: bool
// consumer.lsrk
from "fields.lsrk" import PlanPage
pub fn plan_probe() -> u32:
	let x=PlanPage(bits: 0)
	return x.bits
```

`laser check consumer.lsrk` reports
`consumer.lsrk: K line 1: fields.lsrk: K line 2: public record fields require a fixed-width integer`.
Use the lead join for the rest. The private icon ID relies on the
joined-module boundary. Rust derives, fmt and Error remain Rust ABI
responsibilities. The K store uses the lead's discriminants instead.

## Freestanding Wasm arenas

The component validator in plan/src/components.rs needs dynamic
edges and colors. Native K owns those arenas. Wasm needs a provider
with the same cleanup and failure rules. The slice-only kernels run
under Node. Here is the exact output from the standalone probe.

```
@export_abi
pub fn plan_probe(n: u32) -> u32:
	var edges: Arena[u32]=arena_new(0)
	if not edges.push(n): return 0
	return edges.at(0)
laser build arena.lsrk --release --lean --target=wasm32 -o arena.wasm
wasm32 clang failed (exit status: 1):
<stdin>:1303:5: error: use of undeclared identifier 'LaserArena'
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |     ^~~~~~~~~~
<stdin>:1303:21: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ^~~
      |                     l_0
<stdin>:1301:36: note: 'l_0' declared here
 1301 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1303:24: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ~~~^~~~~
<stdin>:1303:38: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ^~~
      |                                      l_0
<stdin>:1301:36: note: 'l_0' declared here
 1301 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1303:41: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ~~~^~~~
<stdin>:1303:52: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ^~~
      |                                                    l_0
<stdin>:1301:36: note: 'l_0' declared here
 1301 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1303:55: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ~~~^~~~
<stdin>:1303:66: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ^~~
      |                                                                  l_0
<stdin>:1301:36: note: 'l_0' declared here
 1301 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1303:69: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1303 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ~~~^~~~~
<stdin>:1306:5: error: call to undeclared function 'laser_arena_init'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1306 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |     ^
<stdin>:1306:23: error: use of undeclared identifier 'l_1'
 1306 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |                       ^~~
<stdin>:1306:29: error: use of undeclared identifier 'LaserLayoutDesc'
 1306 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |                             ^~~~~~~~~~~~~~~
<stdin>:1307:11: error: call to undeclared function 'laser_arena_push_u32'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1307 |     l_2 = laser_arena_push_u32(&l_1, (uint32_t)(l_0));
      |           ^
<stdin>:1307:33: error: use of undeclared identifier 'l_1'
 1307 |     l_2 = laser_arena_push_u32(&l_1, (uint32_t)(l_0));
      |                                 ^~~
<stdin>:1309:9: error: call to undeclared function 'laser_arena_drop'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1309 |         laser_arena_drop(&l_1);
      |         ^
<stdin>:1309:27: error: use of undeclared identifier 'l_1'
 1309 |         laser_arena_drop(&l_1);
      |                           ^~~
<stdin>:1313:39: error: use of undeclared identifier 'l_1'
 1313 |     if (((uint64_t)(0u) >= (uint64_t)(l_1.len))) { _trap_code = LASER_TRAP_BOUNDS; goto _laser_trap; }
      |                                       ^~~
<stdin>:1314:11: error: call to undeclared function 'laser_arena_get_u32'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1314 |     l_3 = laser_arena_get_u32(&l_1, (uint32_t)(0u));
      |           ^
<stdin>:1314:32: error: use of undeclared identifier 'l_1'
 1314 |     l_3 = laser_arena_get_u32(&l_1, (uint32_t)(0u));
      |                                ^~~
fatal error: too many errors emitted, stopping now [-ferror-limit=]
20 errors generated.

```
