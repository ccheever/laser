# Resource maps and indexed indirect passes

| Rust | K owner | Loan |
|---|---|---|
| FxHasher::write, write_u32 and finish | gm_resources_bytes and gm_resources_word | K rotates and mixes the retained word. K also stores the keys of both maps in gm_directory.lsrk. |
| Map and Resources accessors | gm_directory_edit, gm_directory_next, gm_object_resolve | K owns probes, rebuilds, occupancy, traversal and staged precedence. Rust retains the corresponding native objects. |
| TextureData | gm_texture_open and gm_texture_end | K records the level count and bounds each mip range. |
| finish_pipelines | gm_resources_batch | K selects serial or parallel creation, stops preparation on failure, drains all issued requests and retains the earliest error. Rust lends descriptors and delivers completions. |
| IndirectClamp::acquire and recycle | gm_resources_pool | K sizes new buffers, selects the first adequate loan and replaces the first smallest buffer when worthwhile. |
| prepare_pass | gm_resources_reserve and gm_resources_limit | K decides checked reservation, append versus reuse and the current maximum index count. |

Run ./check.sh for the differential and the parent check for integrated
Metal and painter tests. Pipeline and resource object creation, descriptor
translation, command visitation, encoder dispatch and GPU buffer lifetime
still run through Rust.

Scaffolding includes 329 Rust oracle lines and 93 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
