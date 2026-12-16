# Vulkan admission

This group owns the native checks between shared validation and the first
Vulkan call. No item in these three production files is exported outside
the Rust crate. This table includes scoped visibility and test support.

| Rust item | K operation or record | Owner |
|---|---|---|
| Preflight, Preflight::new | gv_preflight_begin | K creates the frame arenas. The caller lends validated device inputs and resolves live objects, shader metadata and destinations. |
| Preflight::command | gv_preflight_command, gv_admission_table, gv_admission_registry, gv_admission_destination, gv_admission_buffer | K checks presented IDs, destinations, buffer caps, sampler state, shader keys and pass slots. Rust still walks the validation view and owns live objects. |
| Preflight::other, sampling, draw minimums | gv_admission_pass, gv_admission_viewport_check, gv_admission_declaration, gv_admission_sampling, gv_admission_required | K reads ordered binding pages and a resolved mip. The caller supplies group and texture borrows. |
| Rebound, Pass, Bound, Checked | gv_admission_rebind, GvAdmissionPass, GvAdmissionEntry, gv_admission_draw | Pass owns group generations, slices, index and held counts until reset. |
| Formats, Formats::images, Formats::features, Formats::optimal, formats | gv_admission_probe, gv_admission_formats, gv_admission_property, gv_admission_snapshot | K orders host queries and owns usage selection, insertion and retrieval. The host lends storage and performs synchronous Vulkan calls. |
| check_shader_capabilities | gv_admission_scan, gv_admission_shader | K advances a 64-bit instruction cursor over borrowed SPIR-V words and checks grants. |
| check_compute_workgroup_size | gv_admission_compute | Borrowed device limits and local size. |
| check_transient_texture | gv_admission_transient | Creation descriptor and lazy-heap flag. |
| Minimums, minimums | gv_admission_reflected, gv_admission_minimums, gv_admission_runs, gv_admission_merge | K sorts and coalesces per-slot maxima. The scratch object adapter borrows K’s ordered output. |
| footprint, binding | gv_admission_footprint, gv_admission_binding | Command borrows limits and receives size or refusal. |
| layout_totals | gv_admission_reflected, gv_admission_layout, gv_admission_counts | K updates 20 counters across pages. |
| vertex_alignment, vertex_width | gv_admission_vertex | Pure wire-format lookup. |
| Preflight::texture, framebuffer_samples | gv_admission_image_key, gv_admission_image | K chooses usage and the applicable framebuffer mask, then checks the image against its snapshot. |
| Preflight::pipeline, pipeline_formats, compute_pipeline | gv_admission_pipeline, gv_admission_select, gv_admission_name | K selects entries, checks reflection, layout digest, interfaces and device limits and returns sorted minimums. Rust supplies immutable spans. |
| Preflight::check_compute_dispatch | gv_admission_dispatch | K checks the raw binding lists and publishes the checked bit. Rust retains it across callbacks. |
| Limit, image, pipeline and dispatch refusals | gv_admission_explain, gv_admission_reason | K writes UTF-8 bytes. Frame-prefix replay compares reason codes and progress. |
| held_to_the_whole_check, tests::keeps, tests::compare_with_the_whole_check | Rust controls | Test oracle keeps seeded stale state and whole-frame comparisons. |
| device_frames::frames, Generated, COLOR, UINT, SAMPLE, SAMPLE_DEPTH, COLOR_FORMATS, SAMPLES, VERTEX_FORMATS | Rust fixtures | Oracle owns all input frames and byte storage. |

## Calling convention

Read join.txt followed by owner.txt after the Vulkan root's vendor
providers and core. Stage the published sibling modules and place their
imports at the start as in oracle/program.py.
The 34 ABI entries take one mutable u64 slice and return a u32. Use the
typed fields specified at each function. These loans require valid enum
tags, descriptor lengths, inner offsets and indices from shared validation.
They are unsuitable for untrusted wire data. No pointer outlives the call.

For gv_preflight_begin, start with two words. Set word 1 to the occupied
length including the header. Each command adds its tag, payload length and
payload, as in oracle/frames.in and oracle/adapter/pipeline.in. Word 0
receives the number of successful commands. The first refusal stops the
scan. Zero means success, 254 a bad outer frame and 255 exhausted arena
space. Discard scratch on trap. The K helper processes one command inside
that call. No command changes live resources. No asynchronous host opcode
is issued. A snapshot loan lives until device close, with 14 header words
and up to 22 + 16 × 34 rows of 12 words. Use operation 1 to publish a query
and 0 to look up its format and usage. Word 1 starts at zero.

The runtime owner reads the published context, adapter, object, pass
binding, format, shader, validation view, surface and offscreen modules. The shared
minimum record holds the selected binding requirements. K holds its
arenas for the duration of a call. Storage lent by Rust holds the
initialized state between calls. Shared handles are opaque. The
registry and payload indices are borrowed only during one observation
of the immutable queue. See NOTES.md for the missing connections.

For the persistent table, operation 4 chooses a page by the top byte of the
ID. Each page has a nine-word header followed by six-word rows sorted by
ID. Operation 0 reads an existing ID. Operation 1 inserts or replaces a
row and indicates whether the binding changed. The frame reader uses a
separate arena indexed by handle and namespace bits.

The limits adapter lends at most 4,096 binding pairs at a time. The 20
running counters occupy words 13 through 32 and word 33 carries final
and overflow notification flags. The minimum reducer orders runs of up
to 1,024 triples. Its merge operation writes the smaller head or the
larger size at an equal key and returns which heads to consume. Names
can be compared in 4,096-byte windows. Dispatch opens the shared minimum cursor
with status 30. The cursor requests a group with 1 and a binding page
with 2, retaining the group across consecutive minima. Its first failed
read returns 255 with the owner's token.

Pipeline selection requests the layout with 258 and a group with 259
and the index in word 6. The caller supplies the requested declarations
or returns the original lookup error. The name spans can also carry a
deferred arena error, requested with 261 or 262. Status 260 indicates
invalid component spans in the loan. The adapter can ask K to notify it of addition
or multiplication overflow before writing output. Codes 256 and 257
respectively trigger the caller's Rust overflow behavior. A wrapping
caller retries without notifications.

## Reproduction

Run `./check.sh check` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
K_PIN, EXACT3_PIN, CARGO_TARGET_DIR and RUST_TREE in the environment.
Keep kmutate, Node, Python, cc and the pinned Rust toolchain on PATH.
A full checkout supplies the published base snapshots. Set
EXACT3_SNAPSHOTS to that directory when staging only the Vulkan subtree.

* `./check.sh k` builds the committed K as a static library without Rust.
* `./check.sh test` rebuilds the native oracle and runs both per-entry
  controls. The default check also runs the three K test arms, Wasm32,
  the generators, both exception modes, the live wrappers and the Linux
  stock and overlay suites. It verifies saved sweep inputs and compares
  the resulting evidence without changing the saved files.
* `./check.sh record` refreshes oracle/expanded, runs changed sweeps and
  writes evidence.json and its checksum. The older oracle/vectors holds
  the inherited five-entry baseline. The sweep driver also uses the three
  Rust refusal buffers in oracle/refusals.
* `./check.sh audit` builds the unchanged library and the 17 specific
  reviewer edits separately. Each edit must compile, then fail fixed
  vector replay. No Rust answers are recomputed by this step.
* `./check.sh bench` prints paired transfer times and table growth samples.
* `./check.sh joined` runs the lead's aggregate and checks each owner
  unit was included. `./check.sh joined owner-paths` applies the
  manifest and import path repairs in NOTES.md in a scratch copy.
  Each path replays the expanded vectors on the generated native and
  Wasm32 libraries if the aggregate builds.

See coverage.csv for ownership and research.md for the evidence limits.

## Size

The 14 production K files contain 1,616 lines. Scaffolding includes
2,077 Rust oracle and benchmark lines, 744 lines in the adapter fragments,
854 Python lines including the scratch patch scripts, 808 lines of K
guards, 20 C driver lines, 20 JavaScript lines and 24 shell lines.
These figures exclude data, generated bindings, extracted Rust and shared
lead tools.
