# Spatial rigid bodies in Laser K

[GROUPS.tsv](GROUPS.tsv) is the assignment in dependency order. The 14
groups cover the 111 files and 35,486 lines at the pin. Each group owns
only its directory, including its oracle, production source list `join`
(paths relative to the group, one per line), local check, coverage,
research and evidence. The lead owns rotation and the root files. The
root coverage table covers rotation only. Until a group's table lands,
all its assigned files have no evidence. Use [PORTING](../../../PORTING.md).
The [public interface](README.md) gives names independent of file order.

## Frozen exchange

[types.lsrk](types.lsrk) is the only writer's copy of all shared records
and sums. SHA-256 is
`34430fc8892062240d5340561cfc7a08380d61b0847b30e5e3056fc51a162c4b`.
No group may fork or shadow it. Send requests for additions through the
group's NOTES.md. Private scratch rows used by only one writer stay local.
Use `P3`, `p3_`, `P3_` and `test_p3_` with group-qualified private names.
Reuse GMV3, GMQuat, GMPose, PcPoint, PcKey, PcStepError and PcWork
unchanged. For a schema-only sibling concatenate vendor/game/math/types.lsrk,
vendor/game/physics/core/types.lsrk and types.lsrk once into fields.lsrk.
Use e.g. `from "fields.lsrk" import P3Span` in a native consumer.
P3Span, P3Result, P3Pair, P3PartPair and P3StepReport have only public
fixed-width integers. Compiler update 3 permits calls over these integer headers between native
siblings as well as scalar and slice calls. The float, nested and private
records used in rotation still require a single module.
For that build join the vendor declarations once before the 3D declarations,
then the needed vendor functions and group joins in TSV order. Keep tests
and stand-ins outside production joins. List exact vendor dependencies
in each group's README. Never copy a different version of a provider
into a join. Independent native builds can use an integer schema where
they do not share calls over typed records.

All positions are u32, and 0xffffffff is absent for optional row indices.
A span counts rows starting at a zero-based index in its owner's table.
Check start <= len and count <= len - start before a loan. No captured
slices. PcKey orders low then high (index high word, generation low)
then part ordinals i and j. Use binary32 elements for GM values, xyzw
for quaternions, xx yy zz xy xz yz for symmetric tensors. Wide momentum
stays binary64. Use separate u32 words for flags and float bits at an
ABI, u64 words for identities, total bytes and work. Sum tags are in
declaration order from zero. A round shape stores its half length in half.y.
Store patch points in p0..p3 order, with only the count prefix valid.

## Groups and exchange calls

Ready means a lane can begin a real isolated slice with the frozen inputs.
Needs lists providers for integration. For example, mesh sealing needs
no working solver. Use captured provider results as test fixtures only.
Functions below are internal K contracts. A list argument is a checked
span with its owner's backing store loaned alongside. Each group controls
the physical layout of its private tables and exports accessors. The
highest caller supplies the storage for an edit. Report all allocation
requirements before publication. Scalar errors use zero for success,
PcStepError for the detailed physics refusal. P3Result carries status,
detail index, completed prefix and remaining credit at a suspension.

| Group | K inputs and outputs | Storage and release |
|---|---|---|
| rotation | p3_integrate_quat(q,omega,dt) → P3Rotation, p3_tangent_basis_3d(n) → P3Basis, p3_mul_vec(m,v) → GMV3, p3_world_inv_inertia(q,local) → P3Sym, p3_solve_2x2_friction(k00,k01,k11,rhs0,rhs1) → GMV2, p3_axes(i) → P3Axes, p3_normal_spin(body,normal), p3_speed_bound(body), p3_turn_new(body,h), p3_turn_straight(rate), p3_turn_finish(turn,body) | body here is P3Spin. Turn owns optional momentum until finish returns a new P3Spin. Values expire with the call. |
| convex | p3_hull_seal(vertices,faces,edit hull), p3_sat(a,b,slop,edit scratch), p3_gjk(a,b,edit scratch), p3_reduce(edit patch,points) | Seal validates before transferring the P3Hull to the shape table. Clipping and support use P3Geometry and P3GeoScratch, return P3Patch. |
| mesh | p3_mesh_seal(vertices,triangles,edit mesh), p3_mesh_contact(part,other,slop,edit scratch) → P3Patch, p3_mesh_regions(part,bounds,edit ids) | P3Mesh owns adjacency, cluster, normal and node spans as one sealed set. Regions return ordered ordinals. |
| geometry | p3_shapes_seal(hulls,meshes), p3_place(geometry,body), p3_bounds(geometry,margin), p3_volume_moment(geometry,scale,edit moment), p3_contact(a,b,slop,edit scratch), p3_query_parts(geometry,edit parts) | P3Shapes retains sealed tables through last world or snapshot. Placed P3Geometry copies borrow by ordinal. Caller resets contact scratch. |
| bodies | p3_body_read(world,id,dt,edit body), p3_accelerate(edit body,g,h), p3_drift_along(edit body,h,turn), p3_automatic_mass(parts,density,edit mass) | Validated P3Body from world rows. Solver edits its gathered copy. Authoring validates all parts before world edits. |
| broad | p3_tree_update(id,bound), p3_tree_query(bound,edit ids), p3_refresh(world,edit derived,edit frontier,repair), p3_neighbors(id,edit pairs), p3_accepted(edit derived,revision) | P3Derived owns proxy, tree, adjacency, saved pairs, edit, joint and retry tables. Drop invalidated entries and release backing on session drop. |
| terrain | p3_prepare(world,derived), p3_active(pair,a,b,slop,active,edit parts), p3_cold(pair,at,slop), p3_rediscovered(pair,paths), p3_source_patch(parts,edit scratch) | Window capability caches mesh indices by digest. Attempt owns extra keys, paths and source receipts. Settle sources and budget only on success. |
| rows | p3_row_prepare(edit row,edit points,poses), p3_row_solve(edit row,edit points,edit velocities), p3_resist(edit roll,edit velocities) | Rows own anchors and impulses in solver storage. Scalar point arms, gap, order, coupling and response flags reset on prepare. |
| packs | p3_pack_fill(group,rows,edit pack), p3_pack_apply(op,edit pack,edit velocities), p3_pack_writeback(pack,edit rows) | Solver owns packs and auxiliaries by group index. Use four slots, preserve operation order and verify against scalar rows with private shadow storage. |
| search | p3_at_time(body,flight,t), p3_carry(edit body,flight,t), p3_search(pair,flights,limit,edit scratch) → P3Hit | Search owns clearance stamps and witness candidates. Return earliest time and event, invalidate clear entries on path changes. |
| drift | p3_ccd_drift(edit bodies,edit drift,h,paths), p3_sweep(pair,edit drift) | P3Drift owns P3Flight, load, sweep, impact, discovery, changed-path and uncertified buffers per attempt. Retry returns extra keys to step. |
| solver | p3_gather(edit solver,body), p3_solve(edit solver,pairs,joints,dt), p3_clear(edit solver) | P3Solver owns dense bodies, vels, poses, map deltas, batches, groups, roll and point tables, profile and drift. Charge scratch before batch selection. Resync poses and velocities around drift. Reset lengths on clear. |
| commit | p3_finalize(edit world,edit derived,edit solver,next,edit tools) | Preflight writes. Publish changed poses, sleeping rows, impulses, incidences, touching reconciliation, ordered events, capped impacts and diagnostics. Propagate once, return P3ToolReport. |
| step | p3_step(edit world,edit physics,edit report), p3_reopen(edit physics,world,owed), p3_owe(edit physics,world,edit owed) | P3Physics owns workspace, settings flags, kernel choice, edit debt and last tools. Session owns capability key and lifetime. World owns saved resources. |

## Attempt boundary

* K sizes, reserves and releases the session buffers. Expose clock and
  world operations as explicit requests where required. The driver may
  lend backing memory. No Rust computation of indices, charges or contacts
  counts as ported. Scratch is never saved. On restore, carry Owed and
  repair from marks or rebuild before returning to the ordinary walk.
* Step takes the workspace exclusively, settles unopened debt, validates
  settings, stamps the frontier and expands candidates. Discovery retries
  with extra keys in the same attempt before commit. Charge work already
  done even when a later operation fails. Copy report and capture saved
  pairs and accepted revision only after successful publication.
* On ordinary refusal preserve world, last report and source inputs.
  Keep known joints and, if a prior revision exists, retry indices,
  targets and classification. Invalidate stamps, cold neighbors and
  partial derived state, retaining retry_since. Restore the workspace.
  Cancel releases unpublished reservations. A trap discards the whole
  unpublished job with unknown charge. No recovery by inspecting edits.
* Group evidence runs independently. A release join must remove every
  stand-in and run unmodified 3D and physics-hulls tests. Individual
  integrated rows describe only the bodies actually replaced.
