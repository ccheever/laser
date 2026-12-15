# Rigid obstacle sources

Experimental port of game/physics/sources. The table is the interface contract.
See coverage.csv for the implemented subset. The source files tier, hooks,
contact_world, candidates and prescribed are compiled by the two rigid tiers.
Their terrain tests also run in those dependents.

| Rust surface | K interface | Ownership |
|---|---|---|
| rigid, tiles, Binding, Budget, Heights, SourceError, SourceMotion, TileEdits, TileWatch | dependency types and borrowed handles | producer keeps layers, heights and shared writes |
| Input::{TileSource,HeightSource,Tiles,Heights}, binding, motion | ps_input, ps_motion | producer lends one collider until settlement |
| Refusal::{Source,Physics,Binding,Domain,PatchSlots,Embedded}, From<SourceError>, From<StepError> | ps_refusal and payload | failing operation names owner, caller retains committed state |
| Receipt::{Tiles,Heights}, Accepted::{extent,owner,planar,cells,list,part} | ps_receipt | accepted producer snapshot, borrowed geometry during listing |
| LastBinding::{collider,root,on,touches,friction,restitution}, From<Binding> | ps_binding | snapshot in saved row |
| Kept::{receipt,binding,motion,slots}, Data::{shape,encode,decode} | ps_kept, ps_saved | ordered store owns row and slot lifetimes |
| Records::{new,entries,register}, Obstacles, TileObstacles, HeightObstacles, each receipt and iter | ps_store, ps_lookup | registered world owns accepted generation |
| SourceKind::{Store,TILES,HEIGHTS,revise_input,settle_input} for all three receipts | ps_kind, ps_settle | revision borrows old receipt, concrete producers settle on commit |
| Slots::{default,rows,get,patches,valid,retire_contact,contact} | ps_rows, ps_get, ps_patches, ps_valid, ps_retire, ps_contact | retained manifolds own patch and feature references |
| Names::{default,after_patches,patch,feature} | ps_after, ps_assign, ps_feature | one solve owns provisional numbers |
| check_binding (revise::binding), Input accessors | ps_check_binding, ps_input | world lends live root, target and ancestor facts |
| Changed::{wake,bounds}, Revision::{kept,previous,changes,replaced,material_changed,names} | ps_stale, ps_revision | attempt owns pending changes in collider order |
| Attempt::{revisions,removed,budget,dirty,revise,commit} | ps_revise, ps_commit | only successful solve publishes rows and caller credit |
| union, windows, at_end, section | ps_union, ps_windows, ps_at_end, ps_section | K returns ordered value windows to visitor |
| Scratch::{default,reset,used,add} | ps_scratch | gather charges retained geometry and releases listed parts |
| Triangle::{points,features,neighbors,fans}, Faces::{platform,patch,segments,triangles}, group | ps_tile, ps_fan, ps_group | query owns grouped surfaces |
| MaterialShape::{Box,Line,Facet}, MaterialPiece::{solid,gate}, Kept::materials | ps_material | candidate borrows shape data, retains selected pieces |
| FaceQuery::{bounds,lowest,slop,solid_volumes}, Revision::query_faces | ps_query | revision lends names and scratch during traversal |
| tier::{register,Kind,register_tiles,register_kind,step}, Kernel | ps_register, ps_step | tier installs matching store and solver, commits once |
| Ground::{wake,reopened,pending,shapes,resolve,reserve_roots,base,root,select,parts,discover,map_rows,scratch,swept,paths,retry,logical,merge,name,depth,persistent,surface_end,discontinuous,retire,invalid}, Terrain::new | ps_ground, ps_wake, ps_invalid, ps_resolve | terrain owns solve-local frontier and invalidations |
| Candidates::{prepare,paths,retry,root,base,region,patch,logical,merge,surface_pair,keys,list} | ps_candidate, ps_region, ps_path | one solve owns candidate proxies and selected keys |
| SurfacePair::{ends,subshapes,surface}, Prescribed::{clear,part,keys,publish,native,sources} | ps_meeting, ps_prescribed | prescribed pass owns ordered meetings |

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, EXACT3_PIN and K_PIN from the pinned environment. Use ./check.sh bench
for paired release samples of the same motion windows, alternating order and
checking output digests. Measure working storage separately from process RSS.
