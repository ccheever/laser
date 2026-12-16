# Vulkan command recording

This group owns the eleven paths in [coverage.csv](coverage.csv). The table
gives the target interface, including restricted Rust exports. The ledger
tracks which parts have executable evidence. The driver owns execution.
Handles cross the boundary as opaque u64 values. The queue retains backing
objects and lends admitted command data through recording.

| Rust module and items | K counterpart | State and lifetime |
|---|---|---|
| encode · Work, classify, records_after_skipped_acquires | GvWork, gv_classify, gv_commands_classify | A caller lends one command at a time for lazy classification or the complete span for classification plus skipped acquire and target checks |
| encode · UPLOAD_RUN, Recording, new, run, access, transfers, present_held | GvRecording, gv_record_step, gv_commands_upload | One private recording owns ordered effects, upload regions and leases until abort or transfer to flight. Access owns hazards, belt and query storage |
| encode · zero_compressed_block | gv_commands_zero | Two immutable little-endian words per format |
| render · pass | gv_commands_render, gv_commands_viewport | A pass owns changed bindings, layout, dynamic constants, draws and counters. Objects lends attachment and pipeline data |
| compute · pass | gv_commands_compute | One pass owns descriptor and pipeline state and requests hazard operations from access before each dispatch |
| ffi/commands · SharedPool, new, handle, PoolCache, InFlight, (), DedicatedPools, take, hold, recycle, destroy_cached | gv_commands_pool, GvEncoderLease | Context keeps shared cache, paced queue keeps dedicated pairs. Each encoder takes one loan until drop |
| ffi/commands · Context::command_pool_info, begin, destroy_cached_commands, Encoder, cmd, cx, OwnedEncoder, commands, Drop | gv_commands_encoder | K requests creation, allocation, reset, begin and release. A flight holds a submitted encoder through completion |
| ffi/compute · Context::compute_pipeline, Encoder::bind_compute_pipeline, bind_compute_group, dispatch, dispatch_indirect | gv_commands_pipeline, gv_commands_compute | Publish success or destroy failed non-null pipeline. Dispatch borrows bound sets and native buffers |
| ffi/encode · Encoder::barrier, zero_buffer, zero_image, start_pass, start_legacy_pass, end_pass, viewport, blend_constants, scissor, bind_pipeline, bind_set, bind_vertex, bind_index | gv_commands_native, gv_commands_render | K selects call and arguments from profile and pass. Host dispatch borrows the encoder |
| ffi/copies · Encoder::copy_buffer, write_image, read_image, blit_window, copy_image, draw, draw_indexed, draw_indirect | gv_commands_native, gv_commands_render | K owns lowering and range arithmetic. Vulkan borrows region and draw arguments synchronously |
| ffi/borrowed · VulkanDevice::submit_to_image, drain_images, Target, draw | gv_commands_borrowed, gv_commands_classify | Queue keeps the destination view through retirement. Lender retains the image even on failure |
| tests/support/draw_states · SHADER, WIDTH, DENSE, SPARSE, GROUPS, SMALL, launch_in, pipeline, group, vertices, instances, narrow, wide, draw, indexed, indirect, start, frame, launch, changes, Change, Invalid, name, change, pass, refusal, invalid | Rust fixture → gv_commands_render | Test owns the generated frames. Admission owns validation of invalid draws |
| tests/support/tests · clear, ffi/borrowed/tests · source | Rust fixtures → gv_record_step | Oracle owns the frame and the driver pixel check |

Run `./check.sh` with the port environment and RUST_TREE pointing to
the pinned Rust checkout. `./check.sh bench` measures alternating pairs
of optimized viewport conversions with identical six-word inputs and
outputs. Report raw samples and process peak resident size. No parity
claim follows from this microbenchmark.
