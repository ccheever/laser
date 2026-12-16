# Model materials and passes

The model asset session owns catalogue, part and image data. Its
G3Attached holds the pipeline and geometry handles returned during
registration. A pass borrows those handles until its last command.
The renderer owns device objects and the output report.

| Rust boundary | K responsibility |
|---|---|
| register and animated::register | g3_model_draw_register requests the light and missing payloads, geometry, part records, vertex layouts, pipeline variants and motion selection. Register each catalogue once. |
| register_pools | g3_model_draw_pool uses the existing six G3Pool descriptors. Choose the white fallback, encoding, layer size and mip count before requesting samplers at bindings 8 and 9. |
| material_text and text | g3_model_draw_text constructs both vertex entries, material substitutions and sampled texture functions. The caller publishes a complete UTF-8 result or retries with more space. |
| draw and animated::draw | g3_model_draw selects stand, missing and resident batches by pass, winding, cast flag and owner counts. Motion can substitute a pipeline. G3Batch carries renderer indices, with sort ranges and base vertex supplied alongside. |
| report, animated::report and bounds_at | g3_model_draw_report determines visibility, then projects the eight corners and centre of a box. An animated or socket placement can replace the rigid result. |
| material_maps_frame and sampling_frame | The browser clients request the five-picture and sampler scenes, then recode the device frame with a little-endian length. The scene owns the frame until the output loan is complete. |

Both draw paths borrow [G3ModelWork](../shared/model_work.lsrk).
An ordinary batch contributes one draw. A stand-in contributes the
producer's returned count. g3_model_work_note accumulates both in a
private row. g3_model_work_publish applies the row to its catalogue
at the end of a development pass.
