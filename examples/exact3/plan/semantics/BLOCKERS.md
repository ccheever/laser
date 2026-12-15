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

## Remaining dependency for plan/src/lib.rs

The missing capability is the shared whole-plan codec. At ff3c572c6
there is no codec group directory. PLAN.md assigns build/codec.rs to
that group and places redecode after it. Its three missing entry points
block five direct call sites out of 1,499 Rust lines (0.33%). Lines 408,
410 and 411 encode the plan and decode for the selected surface. Lines
1362 and 1363 request structure images and the overwrite mask. The two
affected methods span 45 lines including the K-owned decisions. Those
call counts describe the dependency only. The entire file stays partial.

The adapter calls Rust at those sites. K owns the surface choice,
compatibility check, borrow decision, overwrite policy, ID assignment
and remapping. Keep Rust Plan and Cow publication in the adapter until
the K codec can supply a validated candidate. No compiler change is
requested for this dependency.

Append repro/codec.lsrk to sem.lsrk in the scratch directory printed
by ./check.sh build, then run laser check codecprobe.lsrk. This checks
name resolution only. Final signatures belong to the codec group.

```
check codecprobe.lsrk: FAILED (1604.10 ms, 3 diags, 871/1540 checks deleted)
  [LSR0102] Error line 6330:2 (570945..570968): unknown K function `plan_encode`
    hint: Declare the function or import it from its defining module.
  [LSR0102] Error line 6331:2 (570970..571000): unknown K function `plan_structure`
    hint: Declare the function or import it from its defining module.
  [LSR0102] Error line 6332:2 (571002..571036): unknown K function `plan_decode_admitted`
    hint: Declare the function or import it from its defining module.
```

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
joined-module boundary. The adapter retains Rust type
declarations, derives and the Error marker. K supplies the icon reader,
redacted debug string, error attachment and diagnostic formatting.
The join resolves the record limitation on native builds.

## Freestanding Wasm arenas

This is a target limitation, separate from native file coverage.
The shared Plan store, typed readers and component graph all use
arenas. Caller slices work for the standalone predicates. Replacing
just the graph scratch would still leave the arena-based schema and
plan stores. The lead would need to coordinate a slice-backed store
across groups. The graph runs natively. The predicate module passes
in Node. This probe at 378c10b8 uses repro/arena.lsrk.

```
laser build arena.lsrk --release --lean --target=wasm32 -o arena.wasm
wasm32 clang failed (exit status: 1):
<stdin>:1310:5: error: use of undeclared identifier 'LaserArena'
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |     ^~~~~~~~~~
<stdin>:1310:21: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ^~~
      |                     l_0
<stdin>:1308:36: note: 'l_0' declared here
 1308 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1310:24: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ~~~^~~~~
<stdin>:1310:38: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ^~~
      |                                      l_0
<stdin>:1308:36: note: 'l_0' declared here
 1308 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1310:41: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ~~~^~~~
<stdin>:1310:52: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ^~~
      |                                                    l_0
<stdin>:1308:36: note: 'l_0' declared here
 1308 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1310:55: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ~~~^~~~
<stdin>:1310:66: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ^~~
      |                                                                  l_0
<stdin>:1308:36: note: 'l_0' declared here
 1308 | uint32_t laser_plan_probe(uint32_t l_0, uint32_t *out_ret) {
      |                                    ^
<stdin>:1310:69: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1310 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ~~~^~~~~
<stdin>:1313:5: error: call to undeclared function 'laser_arena_init'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1313 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |     ^
<stdin>:1313:23: error: use of undeclared identifier 'l_1'
 1313 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |                       ^~~
<stdin>:1313:29: error: use of undeclared identifier 'LaserLayoutDesc'
 1313 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |                             ^~~~~~~~~~~~~~~
<stdin>:1314:11: error: call to undeclared function 'laser_arena_push_u32'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1314 |     l_2 = laser_arena_push_u32(&l_1, (uint32_t)(l_0));
      |           ^
<stdin>:1314:33: error: use of undeclared identifier 'l_1'
 1314 |     l_2 = laser_arena_push_u32(&l_1, (uint32_t)(l_0));
      |                                 ^~~
<stdin>:1316:9: error: call to undeclared function 'laser_arena_drop'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1316 |         laser_arena_drop(&l_1);
      |         ^
<stdin>:1316:27: error: use of undeclared identifier 'l_1'
 1316 |         laser_arena_drop(&l_1);
      |                           ^~~
<stdin>:1320:39: error: use of undeclared identifier 'l_1'
 1320 |     if (((uint64_t)(0u) >= (uint64_t)(l_1.len))) { _trap_code = LASER_TRAP_BOUNDS; goto _laser_trap; }
      |                                       ^~~
<stdin>:1321:11: error: call to undeclared function 'laser_arena_get_u32'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1321 |     l_3 = laser_arena_get_u32(&l_1, (uint32_t)(0u));
      |           ^
<stdin>:1321:32: error: use of undeclared identifier 'l_1'
 1321 |     l_3 = laser_arena_get_u32(&l_1, (uint32_t)(0u));
      |                                ^~~
fatal error: too many errors emitted, stopping now [-ferror-limit=]
20 errors generated.
```
