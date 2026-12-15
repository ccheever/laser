# Rigid models

The lead owns the sixteen files in [coverage.csv](coverage.csv). These
are the entry points for callers. The ledger shows which ones have
implementation evidence. All public records come from [types.lsrk](../types.lsrk).

| Rust surface | K interface and ownership |
|---|---|
| ModelLook::of, material, stand_in | g3_model_look_of, g3_model_look_material and g3_model_look_stand_in return a scope-owned G3ModelLook. Its three row indices address the scope's override, fallback solid and effect stores. |
| base, emissive, metallic, roughness | g3_model_look_factor returns a G3Override with the corresponding presence bit and exact f32 words. |
| grow, sway, surface_fx, opacity, clearcoat, rim, distance_range, translucency, all_materials, cast_shadows | g3_model_look_grow and g3_model_look_effect update the G3ModelFx row by value. g3_model_look_query reads cast, deadline, animated and active flags. g3_model_look_pack writes one 32-word override shared by an instance's parts. |
| ModelAssets::new, with_capabilities, work, ready, group | g3_model_assets_new and g3_model_assets_group reserve fixed session places. g3_model_assets_work and g3_model_assets_ready read session counters and residency. |
| ModelArrival::bound, inject, wanted, written, record, step and ArrivalFault | g3_model_arrival_* holds the checked asset queue, staged bytes, materials and model indices until release. Each step requests whole vertex, triangle pair, material or picture block writes within budget. Only finish publishes readiness and bound edits. |
| Solids::models, anisotropy and attached state | g3_solids_models retains the session for the producer. g3_solids_anisotropy selects sampler state. g3_models_sync requests record, payload, waiting and stand-in edits. The renderer owns resource IDs. |
| Mode, Moving, Animated, Motion and Waiting | G3Animated, G3Waiting and the attached motion slot select the animation owner for admission, open, material binding, pipeline, row, retry, timing, report, lamp and lifetime callbacks. Rigid producers have no motion slot. |

The renderer consumes one request before the caller re-enters K. Borrowed
lookup and upload slices expire at that boundary. A model's fixed places
stay alive while any arrival, motion or solids handle retains the session.

## Batch and visit counts

The catalogue retains a [G3ModelWork](../shared/model_work.lsrk)
value. Rigid and moving syncs each count visits in a private K delta.
Draws count ordinary batches and stand-in runs. K publishes both
counters only after the pass and only for development builds.
ModelAssets::work returns the two fields in their original order.

## Record updates

For each changed owner the renderer supplies its previous first part,
stand-in presence, new look and pose ordering callback. The lookup checks
the catalogue, material slot and enabled factors before the first write.
The result of `g3_models_sync` selects removal, stand-in replacement,
payload allocation, update or release and the draw class. For each
selected part, `g3_model_part` gives the payload words and the sort key
before pose ordering. The renderer owns the typed payload ID. Only the
first part remembers the winding. `g3_model_drawn` and
`g3_model_stand_count` update the borrowed count and sorted stand rows.
The latter refuses short storage before shifting anything.

The provider supplies validated 80-byte node records to
`g3_model_assets_socket`. K hashes the name, finds the first match,
checks parent order and multiplies each ancestor into the column-major
matrix. `g3_model_bounds` requests initial or replacement bounds by
part index. The renderer owns the allocated IDs. `g3_model_layer`
maps a texture binding and layer to fixed storage. The generic animation
callbacks, recorder IDs and lifetimes in the test overlay are host types.

## Browser transport and test inputs

`g3_model_bundle` reads the catalogue and then the digest and size
of every record without retaining the input. `g3_model_frames` uses
the vendored GPU device decoder and encoder on both frames and writes
each size and the outer length. Applications retain the resulting
bytes until the browser has consumed them. `g3_model_parts` checks
the reserved owner slots. `g3_model_picture_bytes` checks mip storage
for the exact compressed records used in sampling tests.

The extra native target is generated only in scratch. It reads the
suite's original input builders, the browser bundle reader and the
frame exporter. The corpus test receives three models baked by the
suite, all in one group. Its outputs must include a PNG and a nonempty
manifest. The census test sees the release file as soon as it reaches
the wait. This exercises the test inputs without measuring a heap.
