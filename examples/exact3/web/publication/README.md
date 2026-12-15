# Web publication

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE (the pinned Exact3 workspace). Run `./check.sh bench` for paired
release timings. The table is the interface plan. See coverage.csv for what
has evidence. Prefix function names below with web_.

| Rust surface | K counterpart | State and transfer |
|---|---|---|
| Build {app, out, development, fragment} | WebBuild {app, destination, development, fragment} | Publication retains input identities for one attempt |
| ColdEntries {Automatic, Full, CompareDeferred} | WebColdEntries tags 0, 1, 2 | Immutable selection per attempt |
| check, build | check, build | Publication collects errors, only build may request output |
| build_unmeasured, build_with_cold_entries, build_with_page_drawer_for_lab | build_unmeasured, build_with_cold_entries, build_with_page_drawer_for_lab | Publication selects raw sizes, cold mode or page transport |
| build_recorded, build_recorded_with_measure | build_recorded, build_recorded_with_measure | Borrow WebRecording, consume WebPrepared once for publication |
| DevSession, Default, build_observed, build_dev | WebDevSession, dev_session, build_observed, build_dev | Session retains compiler and generation, restores assets only after success, reports lookups on refusal |
| build_in_session | build_in_session | Borrow compiler and start with fresh assets |
| valid_custom_element_tag | valid_custom_element_tag | Borrow UTF-8 tag, no retained data |
| build_embed, build_recorded_embed | build_embed, build_recorded_embed | Validate before compilation, force full mode, publish one module |
| Prepared, prepare_recorded, prepare_checked, build_for | WebPrepared, prepare_recorded, prepare_checked, build_for | Publication discards failed trial, reuses router cache, transfers accepted draft to output |
| fragment_document, bundle_module | fragment_document, bundle_module | Publication writes scoped HTML or JS into caller buffers |

Public module declarations and forwarding exports in lib.rs keep their defining owners.

| Rust exports | K owner |
|---|---|
| build_with_agent_manifest, build_recorded_with_agent_manifest, Measure | output, WebMeasure |
| RustBakeEntry, RustBakeRefusal | data |
| build_record, usage, why | records |
| chunk_api, drawing_layout, edit_timing | chunks, draw, session host |
| route_embed, EmbedBuild | embed, WebEmbedBuild |
| sanitize, sdui, witness | sanitize, surfaces, lower |
| check_session, check_source | census |
| Design, SourceEdit, TokenEdit | design |

Projection owns draft pages. Census owns ordered emissions and refusals.
Output owns filesystem staging and the rename. The compiler and sibling
owners must supply real results before a whole build can cross the adapter.

## Publication boundaries

The publication group owns the selection of entry policy, mode and fallback.
The local names below describe the remaining private boundaries.

| Rust item | K interface | State |
|---|---|---|
| unwrap_script, unwrap_shape_json, sanitize_embed_body | web_publication_unwrap, web_publication_shape, web_publication_script | Temporary UTF-8 windows and two private arenas, released on every return |
| prepare_for, prepare_inner | web_publication_finish, web_publication_regions | Publication decides retry and region policy from sibling facts |
| build_cached, build_for_checked | web_publication_open, web_publication_publish | One session generation lends the cache, publication commits or drops it |
| compile_publication, compile_publication_warned | web_publication_layout_warning | Compiler supplies source spans, publication filters and formats warnings |
| ResolveInput, Compiled | WebRequest, WebCompletion and plan and source map handles | Session owns lookups and compiled data |

This is the interface plan. A name in the table does not imply integrated coverage.
