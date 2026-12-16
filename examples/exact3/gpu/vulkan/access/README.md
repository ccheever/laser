# Vulkan access

This group owns the six source files and three test files in coverage.csv.
The table specifies the target interface. The ledger distinguishes the
implemented portions from the remaining host work. All native identities,
byte offsets, masks and timestamps use u64. The queue retains the backing
loans and native objects across calls. It may discard an unpublished
recording, and only queue acceptance publishes changes or quota.

| Rust module and items | K counterpart | Owner and lifetime |
|---|---|---|
| hazards Stage, Access, Layout, Scope, shader_stages | u64, u64, i32, GvScope, gv_access_scope | Recorder borrows the admitted device stage tag |
| TRANSFER_WRITE, TRANSFER_READ, HOST_READ, SHADER_STAGES, SAMPLED, COMPUTE_SAMPLED, COMPUTE_STORAGE_WRITE, COMPUTE_STORAGE_RW, COLOR, DEPTH | gv_access_scope | Immutable native masks |
| Hazards, commit, remove_image, remove_surface, remove_buffer | gv_access_table | Queue holds committed subresources until removal or replacement |
| Accesses, new, changes, initialize_transient_image, initialize_image, swap_image, image, define, stored, buffer | gv_access_table, gv_access_enter | Recording shadows only touched keys and owns their eleven visibility masks |
| buffer_barrier, host_reads, flush | gv_access_flush, GvBarrier | Pending barriers live until dispatch on the borrowed encoder |
| ffi/legacy_barriers Encoder::legacy_barriers | gv_access_lower, gv_access_batches | K groups by lowered stage pair, host encodes each group |
| transfer Belt, quota, accepted, finish, abort | gv_transfer_accepted, gv_transfer_finish, gv_transfer_abort | Queue holds idle buffers and accepted per-size quotas. Completion releases the flight after ordered replies |
| Transfers, reads, Span, Read::Texture, Read::Buffer | GvTransfers, GvRead, GvTransfer | Recording hands chunks and ordered read descriptions to flight |
| reserve, prepare, read_chunks, buffer, write | gv_access_reserve, gv_transfer_reserve, gv_transfer_prepare, gv_transfer_reads, gv_access_window | K selects and prepares chunks. Host lends mapped bytes |
| ffi/buffer Buffer, size, raw, read, write | gv_access_window plus native buffer | Allocation, mapping lifetime and raw handle belong to host |
| timestamps MAX_TIMESTAMP_PASSES, Timestamps, begin, finish, clear | gv_timestamp_begin, gv_timestamp_finish, gv_timestamp_clear | Queue keeps up to three free pools. Each loan stays with one submission |
| Submission, begin_pass, end_pass, convert_ticks | gv_timestamp_pass, gv_access_ticks | Submission owns ordered pass and overflow lists |
| ffi/timestamps QueryPool, capacity, Context::query_pool, read_timestamps, Encoder::reset_query_pool, write_timestamp, Drop | gv_timestamp_query plus native pool | K supplies query parameters. Host dispatches Vulkan and holds the device reference |
| tests/support/hazard_tests | oracle/enter.in | Pinned Rust tests drive K state |
| tests/support/trace Seed, Delay, Late, Threads, Trace, injected and methods | Rust test instrumentation | Faults, observations, thread scheduling and recorded effects stay in tests |
| tests/support/indirect_readback draws_indirect, inline, draw and comparison | Rust fixtures | Needs both native and wgpu executors on the same adapter |

Run `./check.sh` with the port environment sourced and RUST_TREE pointing
at Exact3. The starting oracle has 128 handwritten Rust lines and 14 Python
staging lines, excluding generated bindings and the lead's common harness.
