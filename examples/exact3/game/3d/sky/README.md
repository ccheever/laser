# Sky lighting

The renderer lends each pass its view, initial light payload and
registration handles. Each hook keeps its own slot, current owner
and pending writes until release with the parent producer. Global
changes are consumed in order. The last accepted change wins.

| Rust surface | K contract |
|---|---|
| BouncePatch, DiffuseBounce, bounce_list | G3BouncePatch uses raw float words. G3DiffuseBounce names four adjacent patches. g3_bounce_encode checks dimensions and radiance before finiteness and packs four 32-byte rows. g3_bounce_sync ignores view changes, replaces the owner on a write and clears only on removal of the current owner. |
| CloudShadow, SceneLighting, cloud_shadow_list | G3CloudShadow supplies defaults and the three packed vectors. G3SceneLighting names global rows. g3_cloud_sync selects changes by view and owner. g3_cloud_until requests a wakeup for moving clouds. |
| EnvironmentMap | g3_environment_map_from_bytes validates the header, image size and finite coefficient ranges. G3EnvironmentMap borrows the validated image and harmonic spans until the caller copies or releases them. The IBL hook owns texture and payload requests at bindings 15 and 13. |
| Environment and Lighting | g3_lighting_preset selects a fixed set of environment, sun, fill, atmosphere and exposure words. g3_lighting_present orders global submissions, with optional atmosphere. Builders return a new row. |
| Shader assembly | The cloud constant and the three hook edits belong to K. The caller lends UTF-8 templates and publishes the result only on success. The baked build skips source edits. |
