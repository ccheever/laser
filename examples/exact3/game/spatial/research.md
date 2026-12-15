# Spatial findings

## Ownership and scope

A batch is a complete native K owner. The caller lends rows, commands
and output. There is no Rust callback during traversal. Generation-aware
lookup uses a compact directory so an isolated high u32 handle does not
allocate a huge gap. Insertions create chained memberships. Removing a
row rewires the affected cell links and recycles the link indices.
Refitting an envelope removes its incident edges and derives new neighbors
from the grid. Moving inside the retained envelope leaves the graph alone.

The local core projection in components.lsrk and world.lsrk covers handles,
poses, shear matrices, extents, optional offsets and layers. The caller
must supply changes. Only the actual engine knows its revision stream,
registration, store identity, save schema and rollback semantics.
The current core snapshot has no World or EngineKey implementation.
vendor/data holds the unchanged text and SipHash modules from game/data.
The snapshot file names the source tree by its Git object ID. The
simulation supplies world rolls, propagation and the final world hash.
The digest entry point receives the recorded word stream. Independently,
the script replay checks every hunter and survey result including order
and floating-point bits in K.

The index uses a chained hash and a dense table under the original
volume rule. It rebuilds the window after structural changes. Vacated
cells remain allocated until batch exit. It sorts bounded selections and
uses an occupied-cell fallback for unbounded queries. The reference
shares frontiers, traverses rays in stretches and skips whole runs of
excluded masks. The different traversal can do more work. The aggregate
work counters do not demonstrate its work laws. A successful native
answer replay of a large lattice does not certify allocation counts,
amortized bounds, save bytes or the engine's seeded misuse behavior.

## Evidence

The first 106 worlds matched all 11440 requests. Widening to the caller's
200-query candidate world produced 115/116 passes. Pilot reported
`Trap(FuelExhausted)` with both compiled arms returning zero. Four
50-query shards reuse the same immutable world. The completed sweep
covers 16583 requests across 146 snapshots plus an incremental graph
trace. The script adds 4560 requests with 1872 edits across 60 ticks.
The answer digest matches 0xb69420f927aa4289. Further captures cover
2005 exact placements, offset changes, dense and sparse changes, same-tick
writes, component removal, generation reuse and 17 rejected inputs.
The refusal oracle checks the original Rust diagnostic messages. K
compares refusal and progress and distinguishes extent and box errors.

The portable checks retain all 200000 integer-root inputs with their
original state, exponent and absolute index, 6000 corner placements and
two wide scan laws. The root loop needed 200 fuel budgets. Wasm could
not link a saturating multiply through __multi3. Splitting the product
into 32-bit halves works. Dynamic arenas still fail on Wasm. Update 1's
integer record imports cannot transport these nested floating point
values or record-valued calls. The generated Rust Arena parameter is a
pointer to u64 where C needs the full descriptor. See BLOCKERS.md.
K owns one batch and the adapter passes only ordinary value records
and slices. A typed heterogeneous reader and persistent owner binding
are the next integration dependencies.

The original debug geometry integration passed 123 spatial and 65 steer
checks, with the two upstream steering measurements ignored. Native
geometry matched 300000 placements and 100000 numeric and grid inputs.
The tied exit sign mask was 0xee with zero sign differences. The
unmodified release reference failed its own layout assertion.

```
thread 'index::release_index_has_no_work_counter_storage' panicked at spatial/src/index.rs:550:5:
assertion `left == right` failed
  left: 624
 right: 672
```

## One timing smoke run

offset-box computed 100000 placements in each arm. Raw nanoseconds in
order were Rust 1355583, K 2262375, K 2278542, Rust 1359500, Rust 1362792,
K 2278292. Every checksum was 1083172401384368. K was slower in all
three pairs. Maximum RSS was 1949696 bytes and peak footprint was
1262000 bytes for the combined process. This measures the placement call
through the generated ABI. It says nothing about the cost of a complete
world. The full benchmark campaigns in the Rust examples were not run.

## Storage, scaling and proof limits

A separate packed directory owns a list of active masks and reusable
buffers. It charges 32 bytes per relocated member and per relocated
directory record on this target. A scalar native replay checks the
original sequence. Grouped replay preserves every item, ordinal, moved
identity, comparison count, occupancy change, growth cost and resulting
layer union. A change in any of these fields ends the group. It never
groups across a capacity increase. The original tests produced 128000
normal operations, 507 from the seeded linear allocator and six changes
in the occupancy test. The linear allocator crosses the original bound
on exactly the same edit.

Two full-size jobs were stopped after sustained interpreter copying.
The scalar membership test was still in Pilot after 4m45s of CPU.
The first nearest request from the 64000-row lattice was still running
after 8m04s of CPU. Both had empty diagnostic logs. The grouped member
path finished in seconds. A large grid cannot be split into independent
small grids without changing the operation. The native-only large
capture compared 15424 requests from 34 snapshots and the oversized
fallback test added 10420 requests from four snapshots. Only answer
equality is established. The test's work-sharing assertion applies to
the Rust oracle.

The main native build has 314 approved and 151 residual sites. The
portable geometry build has 411 approved and 5 residual, the digest
78 approved and 15 residual, and the example helpers 65 approved and
38 residual. The checks retain runtime guards for residual sites.
The updated workaround list confirms the edit Arena binding problem.
No exported function takes an arena. The root and candidate sharding
keeps the original case counts.

A fourth membership trace interleaved 19 masks over four rounds and
matched 152 edits. The directory, item buffer and spare capacity charges
match the observed Rust allocation counts. Three mutations of the
occupancy, linear growth and spare policies failed. Lean approved
51 of 148 sites for these helpers and retained 97 runtime checks.

The nearest and ray extreme cases added 17 calls including three panics
for outputs beyond f32. Each refusal preserved the output credit,
published no words and returned code 8. The diagnostic strings remain
in the Rust caller. Suppressing code 8 failed the captured nearest and
ray cases. An earlier harness build reported the following.

```
K: invalid lowered Beam [LSR0002] expected binding name; found `out`
```

Renaming that local to sink passed all 17 checks. The aggregate checks
are 150 world and graph tests, 226 portable tests, 60 script ticks, one
digest, 40 additional tests, 17 narrowing calls, two example tests and
four membership traces. The mutation controls repeat a subset.

## Persistent overlap grid

Each node carries an offset, length and capacity. A capacity check
precedes deletion of any old edge. Reusing segments and asking the
caller to resize on demand makes the graph persist across calls without
exporting an Arena. Queries scan the live rows in index order. This
costs more on sparse grids and can retain abandoned segments until
drop. The caller supplies zeroed backing and invokes the visitor.

The separate-call trace matched the batch oracle and the public Rust
adapter reproduced the complete captured file. The two graph tests
also exercised short loans, invalid bounds, overflow, generation changes,
cloning and removal. The removal and exact-credit mutations both failed.
The full spatial and steer suites passed. A supplementary physics-2d
run failed in earlier_rows.rs:48. Stock Rust failed the same case with
the same first difference. The rest of this optional suite is reported
in the lane report. Set CHECK_PHYSICS=1 to include it.

```
raw_worlds_continue_as_the_earlier_tree_stepped_them
left:  resting reserved [0, 1] Invalid("reserved_body_flags") ...
right: resting reserved [0, 1] 857c737db5c9ef56 ...
```

## Member protocol

The reader requires a real borrow of each run. The caller retains its
Vec backing. K requests masks by position, chooses insertion offsets,
spare reuse and capacities, plans all movement callbacks and computes
the accounting record. A K heap permutation orders the diagnostic
listing. The standalone packed version retains all storage inside K.
The unchanged private tests and public suites passed through the live
adapter. The reference has direct access to capacity in these tests.

A reversal of the directory comparison survived the first four controls
(`4/4 passed`). Searching and inserting in consistently reversed order
preserved layer unions. The new private invariant checks both insertion
positions beside one existing mask. It rejects the reversal with
`FAIL test_space_member_callbacks: pilot=Ok(10)`. Suppressing the shift
source increment fails at step 1. The protocol now passes five tests and
rejects five membership mutations.

## Live cell directory

The persistent path uses two u64 words per sparse slot and one per
dense slot. It reuses addresses of retired cells. The caller supplies
the key and a possible free place. K chooses placement, closes probe
gaps, computes the dense bounds with hysteresis, masks slots and
advances a row cursor. A separate oracle built with the source cells
and members modules recorded 80 additions and removals across growth
thresholds, reuse, tile order, dense layout and a final sorted walk.
Changing the growth test by one slot failed at step 108 in the trace.
The unmodified debug spatial and steering suites passed. The registry
of Rust Members remains borrowed through the adapter. The maximum
size of one flattened buffer is u32 words.
