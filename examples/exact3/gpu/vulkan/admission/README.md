# Vulkan admission

This group owns the native checks between shared validation and the first
Vulkan call. No item in these three production files is exported outside
the Rust crate. This table includes scoped visibility and test support.

| Rust item | K operation or record | Owner |
|---|---|---|
| Preflight, Preflight::new | gv_preflight_begin | K creates the frame arenas. The caller lends validated device inputs and resolves live objects, shader metadata and destinations. |
| Preflight::command | gv_preflight_command, gv_admission_table, gv_admission_registry, gv_admission_destination, gv_admission_buffer | K checks presented IDs, destinations, buffer caps, sampler state, shader keys and pass slots. Rust still walks the validation view and owns live objects. |
| Rebound, Pass, Bound, Checked | gv_admission_rebind, GvAdmissionPass, GvAdmissionEntry, gv_admission_draw | Pass owns group generations, slices, index and held counts until reset. |
| Formats, Formats::images, Formats::features, Formats::optimal, formats | gv_admission_probe, gv_admission_formats, gv_admission_property, gv_admission_snapshot | K orders host queries and owns usage selection, insertion and retrieval. The host lends storage and performs synchronous Vulkan calls. |
| check_shader_capabilities | gv_admission_scan, gv_admission_shader | K advances a 64-bit instruction cursor over borrowed SPIR-V words and checks grants. |
| check_compute_workgroup_size | gv_admission_compute | Borrowed device limits and local size. |
| check_transient_texture | gv_admission_transient | Creation descriptor and lazy-heap flag. |
| Minimums, minimums | gv_admission_minimums | K sorts and coalesces per-slot maxima. The scratch object adapter borrows K’s ordered output. |
| footprint, binding | gv_admission_footprint, gv_admission_binding | Command borrows limits and receives size or refusal. |
| layout_totals | gv_admission_layout | Call owns descriptor counters. |
| vertex_alignment, vertex_width | gv_admission_vertex | Pure wire-format lookup. |
| Preflight::texture, framebuffer_samples | gv_admission_image_key, gv_admission_image | K chooses usage and the applicable framebuffer mask, then checks the image against its snapshot. |
| Preflight::pipeline, pipeline_formats, compute_pipeline | gv_admission_pipeline, gv_admission_select | K selects entries, checks reflection, layout digest, interfaces and device limits and returns sorted minimums. Rust supplies immutable spans. |
| Preflight::check_compute_dispatch | gv_admission_dispatch | K checks the raw binding lists and publishes the checked bit. Rust retains it across callbacks. |
| Limit, image, pipeline and dispatch refusals | gv_admission_explain, gv_admission_reason | K writes UTF-8 bytes. Frame-prefix replay compares reason codes and progress. |
| held_to_the_whole_check, tests::keeps, tests::compare_with_the_whole_check | Rust controls | Test oracle keeps seeded stale state and whole-frame comparisons. |
| device_frames::frames, Generated, COLOR, UINT, SAMPLE, SAMPLE_DEPTH, COLOR_FORMATS, SAMPLES, VERTEX_FORMATS | Rust fixtures | Oracle owns all input frames and byte storage. |

## Calling convention

Read join.txt followed by owner.txt after the Vulkan root's vendor
providers and core. Stage the published sibling modules and place their
imports at the start as in oracle/program.py.
The 24 ABI entries take one mutable u64 slice and return a u32. Use the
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
binding, format, shader, surface and offscreen modules. The shared
minimum record holds the selected binding requirements. K holds its
arenas for the duration of a call. Storage lent by Rust holds the
initialized state between calls. Shared handles are opaque. The
registry and payload indices are borrowed only during one observation
of the immutable queue. See NOTES.md for the missing connections.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, K_PIN,
EXACT3_PIN, CARGO_TARGET_DIR and RUST_TREE set for the port. The lane
environment supplies the Rust path by default. Keep kmutate, Node, Python,
cc and the pinned Rust toolchain on PATH. The default compares the pinned
oracle against oracle/expanded, runs all three K arms, Wasm32, both Rust
workspaces on Linux and the mutation campaign, then writes evidence.json.
Integration records failures even when both sets of outcomes agree.
The fixed cases in oracle/refusals come from the live adapter comparison.
The mutation driver tests them in addition to oracle/expanded. The
generator runs the one-million-name Rust test separately and explicitly.
Unchanged sweeps are retained with the tested compiler and digests.
A change to the relevant source, shared modules, provider, vectors
or guards invalidates the corresponding result.
`./check.sh record` refreshes expanded from Rust. The inherited oracle/vectors
remains the five-entry baseline. `./check.sh bench` prints raw paired samples.
Run `./check.sh joined` separately to rebuild the lead's aggregate and replay
the same vectors against both the linked native library and Wasm32 with
Node 24. This uses the lead's aggregate staging area.

Production K totals 1,198 lines. Local scaffolding includes 1,434 lines
of Rust oracle and benchmark fragments, 412 lines of adapter fragments
including the shared reflection and draw marshalling, 590 lines of
Python including scratch patches and the C driver template, 422 lines
of K guards, 20 JavaScript lines and 23 shell lines. These counts
exclude shared lead tools, generated bindings, the extracted Rust
source and data. See coverage.csv for status and research.md for
limits of the evidence.
