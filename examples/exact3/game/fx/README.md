# exact-game-fx

Experimental hostless particle and trail library. The interface below fixes
the ownership boundary before implementation. See coverage.csv for what
has evidence. The unmodified Rust library supplies answers. Lantern Field
is the dependent for integration.

| Rust interface (including re-exports) | K counterpart and owner |
|---|---|
| definition::{fx_sub, fx_mul, fx_mix, fx_draw, fx_fraction, fx_admit, fx_div, fx_offset, fx_slot} | Same names, pure addressed draws and nine-byte clock. No mutable generator. |
| definition::{fx_a, fx_b, fx_motion, fx_velocity, fx_life, fx_origin, fx_direction, fx_frame, fx_initial, fx_place, fx_tint_channel, fx_tint} | Same names, scalar calculations with game/math. |
| definition::TEXT, WGSL, LOCAL_WGSL, CheckedConstants | fx_shader and checked constants, immutable UTF-8. The adapter exposes constants and the compile-fail marker. |
| minify::{compact,text} | fx_compact and fx_text validate bytes and publish only a successful prefix. Caller owns destination. |
| Tick, Curve, Picture, Id | u64 tick, u32 curve tag, asset handle and u32 row index borrowed by value. |
| Shape, Effect::{burst,rate,life_ticks,jitter,spread,gravity,drag,spin,stretch,size_curve,colour_curve,life,speed,size,colour,sphere,cone,box_shape,picture,frames,additive,world,definition} | fx_effect and field edits on a value. Shape kind and extents travel together. |
| TrailEffect::{points,life,width,colour,curve,picture,additive,spacing,definition} | fx_trail_effect and edits to style, spacing, point count and repeat. |
| Frame::{Cell,Rect,Picture}, FramedEffect::definition, REGION_VERTEX, REGION_PICTURE | Tagged frame run in caller content, immutable region shader bytes. |
| Definition::{Particle,Trail,Framed}, Named::{new,checked}, effects! | Tagged named rows, fx_compile. The declaration site owns names, stable indices and frame references. |
| Refusal | Status selects code, field and remedy. Caller supplies row name, declared and installation rates. |
| Compiled::{reach,payload} | fx_reach, fx_payload. Compiled row owns q, m, slots, period, hz, longest and drawn rate. |
| Build::default, Table::{build,build_with,rows,effect,trail,ring,trail_points} | fx_compile, fx_lookup and history constructors. Publish the ordered table only after every row succeeds. Restore depth belongs to the table. |
| Table::pack_regions | fx_region, relative record offset and frame sequence. Renderer supplies resolved records. |
| Constants::{new,deref}, Content::{regions,compile} for arrays, slices and constants, Prepared::into_parts | fx_compile, fx_install and fx_payload. Validated rows and matching bytes transfer together. Constant declarations need Rust const evaluation. |
| Generation::{density_word,seed_word,payload,deadline} | fx_density, fx_seed, fx_look, fx_deadline. Owner address and ring locations are borrowed. |
| Emit::{stream,burst,at,since,until,seed,earlier,phase,density,extent,scale,tint,layer,key,order_y}, Trail::{of,payload}, list | fx_emit and edits on the current and optional earlier generation, fx_trail. Host registers the two look types with game/core. |
| Entry::payload, Restored::{Retained,Reset} | fx_entry and restore status. Each history controls validity, sample and break flags. |
| Ring::{new,with_depth,capacity,earliest_restore,base,payload,entry,sample,sample_density,restore,birth,writes,visits,markers,reset_work} | fx_ring, fx_sample, fx_restore, fx_birth, fx_pack and accessors. One history owns entries, markers, anchor, base, horizon, initialization and work counters. |
| TrailPoints::{new,with_depth,sample,points,payload,earliest_restore,base,restore,deadline} | fx_points, fx_append, fx_restore, fx_pack and views. One bounded queue owns visible and restorable points. |
| Candidate, admit | fx_admission orders by owner and part, charges both budgets and refuses the suffix. Caller keeps all rows. |
| Particle, Time, Particles::at | fx_particle borrows compiled content, look, owner, pose and history. Returns absence, refusal or all sixteen report words. |
| reading::main, reading_wasm::{fx_digest,fx_frame} | fx_frame_report and digest over derived words. Host owns timer, printing and export names. |

Portable indices are u32 and byte counts u64. Float payloads travel as raw
words. A trap discards unpublished work. The boundary never retries a trap.
