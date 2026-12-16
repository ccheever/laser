# Rigid obstacle sources

This experimental port covers the decisions in all twelve source files.
Five files have complete K counterparts at rung 2. They are lib.rs,
kind.rs, tier.rs, hooks.rs and windows.rs. Seven files still have
substantial Rust operations. The last column distinguishes typed
dependency effects from unported storage and callbacks. Coverage is per source file
and the rung applies only to its implemented behavior.

## Shared K for the 3D solver

[EXPORTS.md](EXPORTS.md) lists the stable modules and their loan
contracts. [SEAMS.tsv](SEAMS.tsv) records the two requests from 3D.
These exports cover the projected state of an active gather. The
original adapter still uses the private joined library. Publishing the
shared calls does not show adoption in the downstream solver or change
a coverage rung.

Run `./shared/check.sh` for the direct K checks without a Rust tree.
The normal full check runs them too. The consumer test imports unchanged
copies of the 3D lane's proxy, changed path and patch modules from the
same checkout in a temporary directory. The other tests import just the
published modules. Both checks require the pinned LASER, K_PIN,
LASER_LEAN_CHECK, LASER_CACHE_DIR and a writable CARGO_TARGET_DIR.
The sample receipts cover the four shared modules independently of
the older joined library. Use `shared/sweep.sh MODULE` only when
that module or its inputs change. Copy the reviewed sample TSV from
`$CARGO_TARGET_DIR/sources-shared/sample` to shared/sample and run
`python3 -B shared/check.py --record` after reviewing the survivors.

## Public surface and owners

The tier crates include tier, hooks, contact_world, candidates and
prescribed by path. The terrain fixtures also live in this crate and run
in the two consumers. All K functions below use the ps_ prefix. The
private records and tags live in types.lsrk. The eight public numeric
records live in rows.lsrk. owners.lsrk imports those records directly.
The generated Rust mirrors provide backing memory for K edits.

| Rust surface | K function or representation | Remaining owner |
|---|---|---|
| rigid, tiles, Binding, Budget, Heights, SourceError, SourceMotion, TileEdits, TileWatch | Vendor declarations and packed input words | Rust reexports the producer types. The producer owns terrain, shared writes and credit. |
| Input::{TileSource,HeightSource,Tiles,Heights}, binding, motion | PsInput, ps_handle, ps_tag and PsMotion | Rust lends a dyn source or mutable edits. The driver reads binding and motion once. |
| Refusal::{Source,Physics,Binding,Domain,PatchSlots,Embedded}, From<SourceError>, From<StepError> | PsRefusal, ps_failure, owner and body keys and a payload index | The driver projects a tagged result and resolves foreign errors and reason strings by index. |
| Receipt::{Tiles,Heights}, Accepted::{extent,owner,planar,cells,list,part} | ps_kind, ps_provenance, ps_domain | The accepted producer owns geometry and forwards these calls in Rust. |
| LastBinding::{collider,root,on,touches,friction,restitution}, From<Binding> | ps_check_binding, ps_root, ps_ancestor, ps_agrees | Rust copies the saved fields and borrows the root and target from World. |
| Kept::{receipt,binding,motion,slots}, Data::{shape,encode,decode} | ps_seek, ps_field, ps_saved_step, ps_validate, ps_saved, ps_valid | Rust owns schema functions, generic receipt codecs and saved rows. |
| Records::{new,entries,register}, Obstacles, TileObstacles, HeightObstacles, each receipt and iter | ps_lookup, ps_saved | The registered Rust resource owns the ordered generation, iteration and storage. |
| SourceKind::{Store,TILES,HEIGHTS,revise_input,settle_input} for all three receipts | ps_kind, ps_open, ps_answer, ps_provenance, ps_settle | The driver performs the requested dependency call on the selected loan. |
| Slots::{default,rows,get,patches,valid,retire_contact,contact} | ps_rows, ps_get, ps_patches, ps_valid, ps_reverse_picks, ps_replace, ps_refs, ps_update | Rust stores three PagedMaps and applies the K edit sequence. |
| Names::{default,after_patches,patch,feature} | ps_high, ps_intern, ps_feature, ps_reverse | The driver lends space for the live projection, added rows and growing directory. K inserts and searches the reverse names. |
| check_binding (revise::binding) | ps_check_binding, ps_root, ps_ancestor, ps_agrees | The Rust driver supplies liveness, kind callbacks and links. |
| Changed::{wake,bounds}, Revision::{kept,previous,changes,replaced,material_changed,names} | ps_change_slots, ps_stale, ps_revision, ps_continuous | Rust stages receipt clones, geometry loans and owning vectors. |
| Attempt::{revisions,removed,budget,dirty,revise,commit} | ps_sort, ps_order, ps_begin, ps_revise, ps_change, ps_stage, ps_finish, ps_omitted, ps_publish, ps_commit | Rust applies provider effects to a temporary budget, swaps the store and returns credit on success. |
| union, windows, at_end, private section | ps_bounds dispatches to ps_union, ps_windows and ps_at_end. ps_project uses ps_section. | The bridge marshals words and calls the visitor once per emitted window. |
| Scratch::{default,reset,used,add} | ps_scratch, pc_limits_scratch_bytes | The driver stores the limit and running charge and resets at gather boundaries. |
| Triangle::{points,features,neighbors,fans}, Faces::{platform,patch,segments,triangles}, group | ps_tile, ps_facet, ps_walk_fan, ps_fan, ps_fan_action, ps_group | Rust reads vertices and holds variable-size grouped geometry. |
| MaterialShape::{Box,Line,Facet}, MaterialPiece::{solid,gate}, Kept::materials | ps_material, ps_tile | Rust enumerates accepted parts and retains the chosen pieces. |
| FaceQuery::{bounds,lowest,slop,solid_volumes}, Revision::query_faces | ps_query_window, ps_visit, ps_query, ps_surface, ps_face_platform, ps_lowest, ps_release | Rust supplies support planes, geometry visitors, held and closed callbacks. |
| tier::{register,Kind,register_tiles,register_kind,step}, Kernel | ps_register, ps_install, ps_kernel, ps_tick, ps_step | The driver installs the selected typed capability and performs World and solver requests. |
| Ground::{pending,depth,persistent,wake,resolve,map_rows,invalid}, Terrain::{new,attempt,error} | ps_ground, ps_depth, ps_persistent, ps_wake, ps_mark, ps_resolve, ps_map, ps_invalidate, ps_invalid_order, ps_invalid_hit | Rust holds World loans, terrain lifetimes and errors. |
| Ground::{reopened,shapes,reserve_roots,base,root,select,parts,discover,scratch,swept,paths,retry,logical,merge,name,surface_end,discontinuous,retire} | ps_empty, ps_ends, ps_reopen, ps_retire, ps_path, ps_resolve, ps_peer, ps_moving, ps_unique | The driver projects selected iterator and proxy loans. The terrain override still owns the live solver walk. |
| Candidates::{prepare,paths,retry,root,base,region,patch,logical,merge,surface_pair,keys,list} | ps_prepare_one, ps_prepared, ps_candidate, ps_region, ps_travel, ps_travel_bound, ps_sweep_span, ps_frontier, ps_path, ps_retry, ps_first, ps_peer, ps_unique, ps_pair_index, ps_pair_swaps, ps_lowest, ps_resolve | Rust walks the spatial index, keeps proxies and key lists, and runs narrow geometry. |
| SurfacePair::{ends,subshapes,surface}, Prescribed::{clear,part,keys,publish,native,sources} | ps_add_polygon, ps_directions, ps_meeting, ps_polygon, ps_supports, ps_prescribed, ps_closed, ps_moving | Rust holds cloned proxies and publishes the ordered meetings. |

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
  It requires identical per-case results and assertion operands. Both
  suites must execute and report their actual statuses. The two source
  tests and wide cases must pass. The separate rung3_passed field also
  requires both complete consumer runs to be green. Use
  `./check.sh strict` to require that stronger condition at the shell.
  Use
  `./check.sh --evidence path/to/result.json` to choose an output file.
  Relative paths start at the calling directory. The default is
  `$CARGO_TARGET_DIR/target/ps_audit/evidence.json`. Set `EVIDENCE_PATH`
  to choose a default outside that directory. Only an explicit request
  to write to the tracked file replaces it.
  Look under target/ps_audit for stock.log, adapter.log, sources.log and wide.log.
* `./check.sh k-only` runs Lean, native, sanitizer, Pilot and WebAssembly
  using the committed inputs. It does not need RUST_TREE.
* `./check.sh differential` also regenerates Rust answers and checks
  injected faults. `oracle/audit.sh windows frontier` repeats the two
  current mutation samples. Name only the module whose inputs changed.
  A file-specific Wasm replay runs first. A surviving edit gets the full
  three-arm replay. The ordinary check verifies hashes in oracle/km/audit8.
  Earlier samples in oracle/km are historical and retain their old pins.
* `./check.sh bench` prints paired release samples and process peak RSS
  for motion windows. The recorded initial run is in oracle/baseline.txt.

The stock tree is read-only. The replay harvests calls in a copy of the
consumers, then adds private test modules in scratch. The integrated tree
gets the generated bindings and explicit replacements. The bridge permits
unsafe only for generated FFI in that tree. Its unused Rust bodies and
typed storage are excluded from K ownership. See research.md for the
limitations and the observed test failures.

## Size and evidence

The fifteen top-level K files contain 1,672 physical lines, excluding
vendor. Under oracle/ the Rust adapter snippets account for 896 lines.
The other 5,081 lines of scaffolding include the Python overlays, Rust
harness, K vectors and assertions, JavaScript and shell drivers. The Python overlay and Rust adapter hold typed storage and carry
out callbacks. Their code and generated bindings are excluded from the
implementation count. The slot replacement still relies on three typed
PagedMaps and the Rust Data derives.

The complete private suite also runs in Node. Compiler and reference pins,
commands, approved and residual sites, outcomes and operand fingerprints
live in evidence.json. The current compiler's benchmark samples are in
oracle/baseline-current.txt.

Use `./check.sh mutations` for the complete portable suite and named
faults without Rust. Both this and differential mode accept the same
evidence option. The default command also replays one million generated
ordered-index cases against the original Rust decoder. K validates
decoded fields. The Data byte codec and schema remain Rust.
The standalone examples under repro/ deliberately fail verification
and are excluded from the production join.

## Failure injection

The check discovers K calls in the generated adapter sources. It tests
each entry separately with a forced early return after a passing control.
The terrain binaries first run a single known witness, then the full
suites on a miss. Two ordinary hook methods have a separate driver.
Removing a call with a recorded witness fails the inventory check.

The public binding and scratch example runs on stock Rust and on the
bridge. It compares live and stale owners, a stale root, exact refusals,
byte counts and remaining charge. The window probe compares the three
bounds operations and planar projection to the original crate. Each
comparison must change when the corresponding K call is skipped.

The generated ABI probe covers every export of owners.lsrk and
frontier.lsrk, the underlying ps_validate function and the additional
calls in entry_probe.rs. Some calls only have direct checks because
the regular terrain cases can return the same result after a bypass.
See adapter_entries and adapter_bypasses.direct_only in evidence.json.
The direct checks establish individual operations. They do not establish
full ownership of any partial file.

## Floating-point inputs

The join selects the shared math port's GM_RIGHT_TIE bit from the
compiler target. Both tiers call unmodified Rust union on the same
inputs in their own test profile. The full check verifies these streams
against each other and the target projection of oracle/zero.bin. It
uses the new observations in both native and Wasm replay. A separate
optimized Rust probe records profile differences. Without the Rust
tree the same inputs use the archived arm64 words, with only mixed
zero lanes projected for the x86-64 right-operand rule. Both rules
run in the K tests. Input bits are preserved. NaN results compare by
class. All other results compare bit for bit, including signed zero.
