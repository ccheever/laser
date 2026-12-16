# Vulkan admission

This group owns the native checks between shared validation and the first
Vulkan call. No item in the three production files is exported outside the
Rust crate. The table includes scoped visibility and the test-only re-export.
It describes the intended interface. See coverage.csv for what is implemented.

| Rust item | K operation or record | Owner |
|---|---|---|
| Preflight, Preflight::new | GvPreflight, gv_preflight_begin | One frame borrows context, format snapshot, live objects, shader registry, surfaces and offscreen sizes. Its own overlays die on return. |
| Preflight::command | gv_preflight_command | Frame owns presentation set, module, sampler, buffer and minimum overlays. First error stops validation. |
| Rebound, Pass, Bound, Checked | gv_admission_rebind, GvPassBinding, GvBound, gv_admission_draw | Pass owns group generations, slices, index and held counts until reset. |
| Formats, Formats::images, Formats::features, Formats::optimal, formats | gv_admission_formats, gv_admission_lookup | Device owns snapshot. Host answers format queries synchronously. |
| check_shader_capabilities | gv_admission_shader | Borrowed SPIR-V and grants. |
| check_compute_workgroup_size | gv_admission_compute | Borrowed device limits and local size. |
| check_transient_texture | gv_admission_transient | Creation descriptor and lazy-heap flag. |
| Minimums, minimums | GvMinimum, gv_admission_minimums | Pipeline owns sorted per-slot maxima. |
| footprint, binding | gv_admission_footprint, gv_admission_binding | Command borrows limits and receives size or refusal. |
| layout_totals | gv_admission_layout | Call owns descriptor counters. |
| vertex_alignment, vertex_width | gv_admission_vertex | Pure wire-format lookup. |
| Preflight::texture, framebuffer_samples | gv_admission_image | Command reads image and framebuffer limits. |
| Preflight::pipeline, pipeline_formats, compute_pipeline | gv_admission_pipeline | Pipeline owns checked reflection and minimums. |
| Preflight::check_compute_dispatch | gv_admission_dispatch | Compute pass owns its checked bit and group slots. |
| held_to_the_whole_check, tests::keeps, tests::compare_with_the_whole_check | Rust controls | Test oracle keeps seeded stale state and whole-frame comparisons. |
| device_frames::frames, Generated, COLOR, UINT, SAMPLE, SAMPLE_DEPTH, COLOR_FORMATS, SAMPLES, VERTEX_FORMATS | Rust fixtures | Oracle owns all input frames and byte storage. |

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE pointing at the port environment and pinned reference.
The inherited oracle has 111 lines of Rust and 11 of local Python.
The selected baseline is transfer footprint on identical format and extent
tuples. Time optimized paired batches, checking results outside timing,
and record peak resident memory. No performance gate.
