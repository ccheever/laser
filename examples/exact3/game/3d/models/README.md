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
