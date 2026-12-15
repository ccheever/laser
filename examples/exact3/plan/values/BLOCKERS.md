# Plan values

## Current disposition

The native shared.rs and value.rs ports have no remaining source blocker.
The previously missing borrowed views are now immutable host projections
of K roots, checked by extent. The Rust test adapter uses the generated
PlanValuesStore owner for live roots and their published lengths, counts,
identities and releases. The K implementation uses indices exclusively.

| Capability | Probe in repro/ | Consequence at the current pin | Native Rust lines blocked |
| --- | --- | --- | ---: |
| Arena slice loan | read_loan.lsrk | Cache the host view by index | 0 / 344 shared, 0 / 1032 value |
| Owner plus imported records | import_owner.lsrk and fields.lsrk | Build the owner from the standalone join | 0 / 1376 |
| Freestanding growable storage | arena_wasm.lsrk | Page and scalar Wasm only, arena consumers require native builds | 0 / 1684 |

All three probes were rerun on 378c10b8. In repro/ the command
`laser build import_owner.lsrk --release --lean --owner PlanValuesProbe --emit-abi "$TMPDIR/probeabi" --static-lib "$TMPDIR/libprobe.a"`
produced the following diagnostic.

    experimental native options require a standalone native K module with --emit-abi

I wanted to link the owner directly to the qualified record provider.
Both the native imported variant and the standalone owner build are now
gated. The other two diagnostic outputs are recorded below.

## For the lead

G1 / R6 — Lead, remove plan/src/{mismatch,page,shared,value}.rs from plan/coverage.csv and its regeneration path. Only plan/values/coverage.csv lists these four rows (85, 223, 344 and 1032 lines). Keep the lead table limited to its own files.

No layout changes requested. The group order file includes unchanged
numeric support via relative links. Use the lead's base/text once. The
native build imports PlanPage and PlanValue along with 24 other frozen
records and PlanValuesSlot. Nested, boolean and private records, sums,
functions with record arguments and arena owners still need a join.

At merge 5da7b1d2 the 68-file join of schema, envelopes, code, values
and texts with lead dependencies passed Lean verification and a release
static-library build. Lean certified 3036 of 4465 sites with 1429
residual checks. The old texts failures are resolved.

### Historical Update 2 integration check

The lead's unmodified groups.combine(groups.sources()) stopped on
the 81-file set after semantics landed. The exact exception follows.

```text
joined definitions: duplicates set(), unresolved {'plan_families_read', 'plan_regions_read', 'plan_locales_read', 'plan_slots_read', 'plan_resource_pages_read', 'plan_surfaces_read', 'plan_routes_read', 'plan_list_maxima_read', 'plan_schema_optional_mask', 'plan_stack_members_read', 'plan_schema_frames_mask', 'plan_activity_slots_read', 'plan_route_inspectors_read', 'plan_schema_all_mask', 'plan_arms_read', 'plan_schema_paginated_mask', 'plan_fields_read', 'plan_texts_read', 'plan_component_use_frames_read', 'plan_stacks_read', 'plan_derives_read', 'plan_resources_read', 'plan_schema_base_mask', 'plan_nodes_read', 'plan_component_uses_read', 'plan_schema_component_mask', 'plan_mutations_read', 'plan_types_read', 'plan_looks_read', 'plan_faces_read', 'plan_component_def_frames_read', 'plan_component_slots_read', 'plan_surface_args_read', 'plan_component_defs_read', 'plan_timers_read', 'plan_schema_core_mask'}
```

Include semantics/oracle/typed.lsrk as in semantics/oracle/check.py
until the generated readers land in a shared location. Exclude comments
and byte literals when scanning for unresolved calls. The seven
plan_schema_*_mask names above occur in emitted source strings in
schema/constants.lsrk. They are not calls in the compiled program.

In scratch I added the typed readers to the source list and left K
source literals unchanged. This eliminated duplicate or missing symbols
in the code. Lean verified it but clang refused the envelope call.

```text
clang failed (exit status: 1):
<stdin>:21400:16: error: invalid operands to binary expression ('PlanSchemaDigest' and 'unsigned int')
 21400 |     if ((l_20) == (0u)) {
       |         ~~~~~~ ^  ~~~~
<stdin>:21406:20: error: operand of type 'PlanSchemaDigest' where arithmetic or pointer type is required
 21406 |     if (((uint64_t)(l_20) > (uint64_t)(l_22.len))) { return LASER_TRAP_BOUNDS; }
       |                    ^~~~~~
<stdin>:21407:48: error: operand of type 'PlanSchemaDigest' where arithmetic or pointer type is required
 21407 |     l_23 = (LaserSliceU8){ l_22.ptr, (uint32_t)(l_20) };
       |                                                ^~~~~~
```

In envelopes/digest.lsrk line 34 the caller needs a message length.
Use plan_schema_message from schema/digest.lsrk line 20 with the
same arguments. The caller hashes the resulting bytes itself.
plan_digest at line 27 returns a PlanSchemaDigest record. With only
this change to the scratch join the 82-file diagnostic verified and
built a native release static library. Lean approved 4528 of 6246
sites, leaving 1718 residual checks. The lead and other groups' files
are untouched. This diagnostic does not establish aggregate test passage.

### Historical aggregate failure

At merge 4ee27804 the lead's sources() and combine() produced a wider
module with eight failures under laser verify --lean. Rebuilding
without values produces the same eight failures. Keeping values and
omitting texts removes all eight. The values-only gate with lead
dependencies passes. These are the aggregate diagnostics.

```text
  all.plan_texts_equal_ci (function 498), declared on K line 7266: Lean cutpoint check failed. Function not proved.
  all.plan_texts_table (function 499), declared on K line 7272: Lean cutpoint check failed. Function not proved.
  all.plan_resolve_locale (function 500), declared on K line 7281: Lean cutpoint check failed. Function not proved.
  all.plan_localized (function 502), declared on K line 7308: Lean cutpoint check failed. Function not proved.
  all.plan_format_data (function 503), declared on K line 7318: Lean cutpoint check failed. Function not proved.
  all.plan_texts_check_rows (function 506), declared on K line 7359: Lean cutpoint check failed. Function not proved.
  all.plan_validate_texts (function 507), declared on K line 7369: Lean cutpoint check failed. Function not proved.
  all.plan_texts_locale_call (function 508), declared on K line 7386: Lean cutpoint check failed. Function not proved.
```

The full local logs are scratch/aggregate.log, scratch/without_values.log
and scratch/without_texts.log. No other group's sources were modified.

## Friction
The frozen types file mixes private records, sums, constants and functions.
The new sibling import only takes public fixed integer records from a
declaration-only sibling. Keep the joined module for record calls.

### Sibling declarations and target selection
Plan::Value needs to pass allocation records. With slots.lsrk beside it,
the following consumer works under laser test and verify --lean.

    from "slots.lsrk" import PlanValuesSlot
    pub fn test_plan_slot() -> bool:
        facets no_gc
        var slots: Arena[PlanValuesSlot]=arena_new(0)
        return slots.push(PlanValuesSlot(first: 0, capacity: 0, len: 0, kind: 0, generation: 0, next: 0, refs: 0))

Adding --target=native64 reports “--target requires a standalone K or Beam source file”.
Use implicit native width with these portable fields. Wish for explicit target selection
on the same module graph. Page stays a standalone Wasm build.

### Page fields
In a for loop over names, used an inner for loop to compare name[j] with words[start+j].
“page.plan_values_field_index (function 50), declared on K line 1161: Lean cutpoint check failed. Function not proved.”
Moved the inner loop into plan_values_equal_at. Wish the diagnostic identified the failing edge.

### Persistent Rust views before the owner adapter
plan/src/shared.rs returns lifetime-bound &str and &[Value] from Deref,
AsRef, Borrow and as_slice. Native session calls can pass byte slices
synchronously. A copyable PlanValue cannot carry or return a persistent
Rust view of a K arena. This is the minimal desired shape.

    pub fn plan_values_view(data: Slice[u8]) -> Slice[u8]:
        facets no_gc
        return data

The first adapter left the enum and ArcStr, ThinArc and Rc carriers
in place. The current one replaces both shared types, uses a persistent
K store and caches only the public Rust projections.

```text
check $LANE_ROOT/scratch/view.lsrk: FAILED (0.16 ms, 1 diags, 0/0 checks deleted)
  [LSR1002] Error line 1:1 (0..54): function `plan_values_view` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)
    hint: Mark exactly one `in`/`inout` parameter `project`, or return a value `Span`/`Handle[T]`.
@export_abi
pub fn plan_values_view(project data: Arena[u8]) -> Slice[u8]:
	facets no_gc
	return data.as_slice()
$LANE_ROOT/scratch/project.lsrk: K line 2: expected parameter or edit parameter

```

The second reproducer shows why marking an input as a projection alone
does not express this K interface. WORKAROUNDS 05, 12 and 25 confirm
the ABI and arena restrictions. The Rust mirror now uses K-published indices and lengths. No requirement for a new Plan layout in the joined K module.

Even the synchronous conversion without a returned loan fails. Run
`laser check read_loan.lsrk` on this smaller probe.

```text
fn plan_values_accept(s: Slice[u8]) -> u32:
	facets no_gc
	return s.len

fn plan_values_read_loan(data: Arena[u8]) -> u32:
	facets no_gc
	return plan_values_accept(data.as_slice())

check read_loan.lsrk: FAILED (1.33 ms, 1 diags, 0/0 checks deleted)
  [LSR0107] Error line 7:2 (138..180): unknown Arena method `as_slice`
```

### Freestanding Wasm

G4 reproduced at compiler 378c10b8 after the d45a2a5d3 merge.
From values, the following commands reproduce the failures individually.

```sh
./check.sh build
work="$CARGO_TARGET_DIR/plan-values-scratch/build"
"$LASER" build repro/arena_wasm.lsrk --target=wasm32 --release --lean -o "$work/probe.wasm"
"$LASER" build "$work/wire.lsrk" --target=wasm32 --release --lean -o "$work/wire.wasm"
"$LASER" build "$work/values.lsrk" --target=wasm32 --release --lean -o "$work/values.wasm"
```

The shared join (lead dependencies plus order through value.lsrk), wire
(through encode.lsrk) and full join (including mismatch) all exited 1.
Their first errors in laser_plan_writer_len were respectively

```text
<stdin>:2445:38: error: unknown type name 'LaserArena'
<stdin>:2452:38: error: unknown type name 'LaserArena'
<stdin>:2553:38: error: unknown type name 'LaserArena'
```

The isolated five-line probe needs no plan code and no imports.
Freestanding C emission uses the arena type and init, push and drop
operations without providing their declarations. Please supply the
arena runtime on wasm32 or diagnose the unsupported operation in K.
A fixed buffer would change the accepted input sizes and failure model.

plan/src/value.rs uses growable stacks and shared values.
A native session can allocate them. The same minimal operation fails
under laser build --target=wasm32 --release --lean. Use the page and
scalar slice build for Wasm. A bounded loan would require explicit
capacity in every call. The full compiler output follows.

```text
@export_abi
pub fn plan_values_probe_byte(c: u8) -> bool:
	facets no_gc
	var bytes: Arena[u8]=arena_new(0)
	return bytes.push(c)
wasm32 clang failed (exit status: 1):
<stdin>:1309:5: error: use of undeclared identifier 'LaserArena'
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |     ^~~~~~~~~~
<stdin>:1309:21: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ^~~
      |                     l_0
<stdin>:1308:47: note: 'l_0' declared here
 1308 | uint32_t laser_plan_values_probe_byte(uint8_t l_0, bool *out_ret) {
      |                                               ^
<stdin>:1309:24: error: member reference base type 'uint8_t' (aka 'unsigned char') is not a structure or union
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ~~~^~~~~
<stdin>:1309:38: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ^~~
      |                                      l_0
<stdin>:1308:47: note: 'l_0' declared here
 1308 | uint32_t laser_plan_values_probe_byte(uint8_t l_0, bool *out_ret) {
      |                                               ^
<stdin>:1309:41: error: member reference base type 'uint8_t' (aka 'unsigned char') is not a structure or union
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ~~~^~~~
<stdin>:1309:52: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ^~~
      |                                                    l_0
<stdin>:1308:47: note: 'l_0' declared here
 1308 | uint32_t laser_plan_values_probe_byte(uint8_t l_0, bool *out_ret) {
      |                                               ^
<stdin>:1309:55: error: member reference base type 'uint8_t' (aka 'unsigned char') is not a structure or union
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ~~~^~~~
<stdin>:1309:66: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ^~~
      |                                                                  l_0
<stdin>:1308:47: note: 'l_0' declared here
 1308 | uint32_t laser_plan_values_probe_byte(uint8_t l_0, bool *out_ret) {
      |                                               ^
<stdin>:1309:69: error: member reference base type 'uint8_t' (aka 'unsigned char') is not a structure or union
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ~~~^~~~~
<stdin>:1311:5: error: call to undeclared function 'laser_arena_init'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1311 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint8_t), (uint32_t)_Alignof(uint8_t), NULL }, (size_t)(0u));
      |     ^
<stdin>:1311:23: error: use of undeclared identifier 'l_1'
 1311 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint8_t), (uint32_t)_Alignof(uint8_t), NULL }, (size_t)(0u));
      |                       ^~~
<stdin>:1311:29: error: use of undeclared identifier 'LaserLayoutDesc'
 1311 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint8_t), (uint32_t)_Alignof(uint8_t), NULL }, (size_t)(0u));
      |                             ^~~~~~~~~~~~~~~
<stdin>:1312:11: error: call to undeclared function 'laser_arena_push_u8'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1312 |     l_2 = laser_arena_push_u8(&l_1, (uint8_t)(l_0));
      |           ^
<stdin>:1312:32: error: use of undeclared identifier 'l_1'
 1312 |     l_2 = laser_arena_push_u8(&l_1, (uint8_t)(l_0));
      |                                ^~~
<stdin>:1313:5: error: call to undeclared function 'laser_arena_drop'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1313 |     laser_arena_drop(&l_1);
      |     ^
<stdin>:1313:23: error: use of undeclared identifier 'l_1'
 1313 |     laser_arena_drop(&l_1);
      |                       ^~~
16 errors generated.
```

### Traversal and ownership diagnostics

In the value.rs decode stack, replacing the read below with the direct
arena read fails at a Lean cutpoint. This one-line change in
plan_values_step of the joined wire.lsrk reproduces it.

```diff
-        let f=plan_values_top(frames)
+        let f=frames.at(frames.len-1)
         frames.pop()
```

```text
  cut.plan_values_step (function 158), declared on K line 2278: Lean cutpoint check failed. Function not proved.
  cut.plan_values_read (function 159), declared on K line 2312: Lean cutpoint check failed. Function not proved.
  cut.plan_value_decode (function 160), declared on K line 2328: Lean cutpoint check failed. Function not proved.
  cut.plan_value_from_bytes_bounded (function 161), declared on K line 2333: Lean cutpoint check failed. Function not proved.
  cut.plan_value_from_bytes (function 162), declared on K line 2351: Lean cutpoint check failed. Function not proved.
  cut.plan_values_roundtrip (function 172), declared on K line 2462: Lean cutpoint check failed. Function not proved.
```

The three-statement read/pop/return alone did not reproduce. I kept
the read helper and the identical bounds guard. In shape.lsrk I also
isolated advancing the parent and pushing the child in plan_values_descend.
I would like a local read and pop in either branch and diagnostics naming
the edge and facts that the proof lost.

The shared.rs text-pair driver initially declared its scratch writer
inside the two-item loop. The test reported

    texts_test.lsrk: K line 2104: [LSR1005] cannot consume outer moved value inside a loop body

I moved `var dst: Arena[u8]=arena_new(0)` before the loop and used
`dst.clear()` for each item. I wanted the local writer to die at the
end of each iteration. Using a plain local for each nontrivial loop
end also avoids the cutpoint issue in WORKAROUNDS 11.

### Host build attempts

Apple ar rejected rcsD with `illegal option -- D`. Select llvm-ar via
a scratch PATH entry. Apple LLVM rejected the Rust bitcode with
`Not an int attribute` (LLVM 23 producer, Apple LLVM 21 reader).
Use Rust-side fat LTO for direct harness links. Supplying only the
release dependencies directory also gave
`error[E0463]: can't find crate for exact_plan`. Use Cargo's compiler-artifact
messages for both library lists and pass the binding directory to the dependent.
The first shared empty-text differential failed because two forced
empty strings must share an immortal identity. Slot zero now represents
that text without borrowing free-list state.


### Explicit limits and dispatch

The old physical allocation tests deliberately use exactly 1024 bytes,
where both arms agree. Production uses arena_new(0). I added explicit
capacity tests for one child and six output bytes using remaining counts
in plan_values_list_limit and plan_values_encode_limit. Raw allocation
rounding no longer determines these application limits.

The first version of the test used `let fail=...`. A reserved word gave

    counter.lsrk: K: invalid lowered Beam [LSR0002] expected binding name; found `fail`

I used `let refused=...` instead. A diagnostic before lowering would
make the source location easier to find.

The owner binding is thread-affine. I used synchronous messages from
Rust to a single owner thread to preserve Str's cross-thread behavior.
A movable, exclusively locked binding would avoid these round trips.
The large measured adapter penalty blocks adoption. The transport does
not participate in joined K calls.
