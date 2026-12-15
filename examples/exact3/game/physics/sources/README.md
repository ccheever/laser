# Rigid obstacle sources

This experimental port covers the decisions in all twelve source files.
Only windows.rs has moved completely into K. The remaining modules still
need the Rust operations in the last column. Coverage is per source file
and the rung applies only to its implemented behavior.

## Public surface and owners

The tier crates include tier, hooks, contact_world, candidates and
prescribed by path. The terrain fixtures also live in this crate and run
in the two consumers. All K functions below use the ps_ prefix. The two
private records live in types.lsrk.

| Rust surface | K function or representation | Remaining owner |
|---|---|---|
| rigid, tiles, Binding, Budget, Heights, SourceError, SourceMotion, TileEdits, TileWatch | Vendor declarations and packed input words | Rust reexports the producer types. The producer owns terrain, shared writes and credit. |
| Input::{TileSource,HeightSource,Tiles,Heights}, binding, motion | Tags 0–3, ps_kind and PsMotion | Rust lends a dyn source or mutable edits. The driver reads binding and motion once. |
| Refusal::{Source,Physics,Binding,Domain,PatchSlots,Embedded}, From<SourceError>, From<StepError> | Status values from ps_revise, ps_check_binding, ps_domain, ps_assign, ps_step | Rust owns error objects, messages and the embedded-body check. |
| Receipt::{Tiles,Heights}, Accepted::{extent,owner,planar,cells,list,part} | ps_kind, ps_provenance, ps_domain | The accepted producer owns geometry and forwards these calls in Rust. |
| LastBinding::{collider,root,on,touches,friction,restitution}, From<Binding> | ps_check_binding, ps_root, ps_ancestor, ps_agrees | Rust copies the saved fields and borrows the root and target from World. |
| Kept::{receipt,binding,motion,slots}, Data::{shape,encode,decode} | ps_saved, ps_valid | Rust owns schema functions, generic receipt codecs and saved rows. |
| Records::{new,entries,register}, Obstacles, TileObstacles, HeightObstacles, each receipt and iter | ps_lookup, ps_saved | The registered Rust resource owns the ordered generation, iteration and storage. |
| SourceKind::{Store,TILES,HEIGHTS,revise_input,settle_input} for all three receipts | ps_kind, ps_provenance, ps_settle | Rust dispatches borrowed reads and settles concrete writes. |
| Slots::{default,rows,get,patches,valid,retire_contact,contact} | ps_rows, ps_get, ps_patches, ps_valid, ps_contact, ps_replace, ps_refs | Rust stores three PagedMaps and applies the K edit sequence. |
| Names::{default,after_patches,patch,feature} | ps_after, ps_assign, ps_feature, ps_remember | Rust holds provisional and reverse buffers for one solve. |
| check_binding (revise::binding) | ps_check_binding, ps_root, ps_ancestor, ps_agrees | The Rust driver supplies liveness, kind callbacks and links. |
| Changed::{wake,bounds}, Revision::{kept,previous,changes,replaced,material_changed,names} | ps_stale, ps_revision, ps_continuous | Rust stages receipt clones, geometry loans and owning vectors. |
| Attempt::{revisions,removed,budget,dirty,revise,commit} | ps_order, ps_begin, ps_revise, ps_change, ps_stage, ps_finish, ps_commit | Rust applies provider effects to a temporary budget, swaps the store and returns credit on success. |
| union, windows, at_end, private section | ps_bounds dispatches to ps_union, ps_windows and ps_at_end. ps_project uses ps_section. | The bridge marshals words and calls the visitor once per emitted window. |
| Scratch::{default,reset,used,add} | ps_scratch, pc_limits_scratch_bytes | The driver stores the limit and running charge and resets at gather boundaries. |
| Triangle::{points,features,neighbors,fans}, Faces::{platform,patch,segments,triangles}, group | ps_tile, ps_fan, ps_fan_action, ps_group | Rust reads vertices and holds variable-size grouped geometry. |
| MaterialShape::{Box,Line,Facet}, MaterialPiece::{solid,gate}, Kept::materials | ps_material, ps_tile | Rust enumerates accepted parts and retains the chosen pieces. |
| FaceQuery::{bounds,lowest,slop,solid_volumes}, Revision::query_faces | ps_query_window, ps_query, ps_surface, ps_lowest | Rust supplies support planes, geometry visitors, held and closed callbacks. |
| tier::{register,Kind,register_tiles,register_kind,step}, Kernel | ps_register, ps_step | Rust installs a capability and invokes the matching solver. |
| Ground::{pending,depth,persistent,wake,resolve,map_rows,invalid}, Terrain::{new,attempt,error} | ps_ground, ps_depth, ps_persistent, ps_wake, ps_mark, ps_resolve, ps_map, ps_invalid | Rust holds World loans, invalidations, terrain lifetimes and errors. |
| Ground::{reopened,shapes,reserve_roots,base,root,select,parts,discover,scratch,swept,paths,retry,logical,merge,name,surface_end,discontinuous,retire} | ps_path, ps_resolve, ps_peer, ps_moving, ps_unique for the terrain decisions | Rust owns trait defaults, iterators, proxy references and solver operations. |
| Candidates::{prepare,paths,retry,root,base,region,patch,logical,merge,surface_pair,keys,list} | ps_candidate, ps_region, ps_path, ps_peer, ps_unique, ps_lowest, ps_resolve | Rust walks the spatial index, keeps proxies and key lists, and runs narrow geometry. |
| SurfacePair::{ends,subshapes,surface}, Prescribed::{clear,part,keys,publish,native,sources} | ps_meeting, ps_prescribed, ps_closed, ps_moving | Rust holds cloned proxies and publishes the ordered meetings. |

## Running the audit

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE,
RUSTUP_TOOLCHAIN, EXACT3_PIN and K_PIN from the pinned build environment.
RUST_TREE names the Exact3 root containing game. Use a dedicated writable
target directory. The harness builds under target, integrate and control
within it. Cargo runs offline with its lockfile. Node runs the wasm check.
On macOS the launcher selects the SDK linker for native tests.

* `./check.sh` builds K, replays committed vectors, regenerates them from
  Rust, checks the named mutations, probes the adapter and runs the
  full stock and adapted dependent suites plus the wide terrain cases.
  It writes evidence.json and propagates failures even if both runs agree.
  Look under target/ps_audit for stock.log, adapter.log, sources.log and wide.log.
* `./check.sh k-only` runs Lean, native, sanitizer, Pilot and WebAssembly
  using the committed inputs. It does not need RUST_TREE.
* `./check.sh differential` also regenerates Rust answers and checks
  injected faults. `oracle/audit.sh` runs kmutate on each implementation
  file with the three-arm replay in an isolated copy.
* `./check.sh bench` prints paired release samples and process peak RSS
  for motion windows. The recorded initial run is in oracle/baseline.txt.

The stock tree is read-only. The replay harvests calls in a copy of the
consumers, then adds private test modules in scratch. The integrated tree
gets the generated bindings and explicit replacements. The bridge permits
unsafe only for generated FFI in that tree. Its unused Rust bodies and
typed storage are excluded from K ownership. See research.md for the
limitations and the observed test failures.

## Size and evidence

The six implementation files have 793 physical lines, excluding vendor.
The oracle has 620 lines of Rust including the benchmark and probe, 1,411
lines of K checks and generated vectors, 590 lines of Python including the
overlay installers and their embedded Rust, and 25 lines of JavaScript.
The five Rust adapter fragments add 480 lines. The slot replacement is
substantial scaffolding. No harness, adapter, original Rust, or generated
binding lines count toward the K implementation.

The complete private suite also runs in Node. Compiler and reference pins,
commands, approved and residual sites, outcomes and operand fingerprints
live in evidence.json. The current compiler's benchmark samples are in
oracle/baseline-current.txt.

Use `./check.sh mutations` for the complete portable suite and named
faults without Rust. This and the differential mode write replay.json
in target/ps_audit. The committed evidence preserves the integrated
run and a subsequent portable replay after adding two regression tests.
The default command combines these checks in one fresh run.
