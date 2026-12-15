# Render and compute passes

| Rust | K | Ownership |
|---|---|---|
| compute and render | gm_passes_event | K caches the pipeline and last group, determines lookups, marks changed groups and vertex spans, and drains the dirty masks on draw or dispatch. |
| prepare_compute_pipeline | gm_passes_threads | K saturates the three-dimensional product and decides admission against the compiled pipeline. |

Rust keeps borrowed objects, resolves pointer equality and binding names,
issues SDK calls and packs the sizes buffers. The isolated ./check.sh
compares transition traces with the original pass visitors. Run the
parent check to compare actual rendered pixels and compute readbacks.

Scaffolding includes 138 Rust oracle lines and 22 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
