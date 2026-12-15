## Reader input

The oracle links the original reader module against exact_markdown built from the
pinned sources. Twenty resize transitions check zero fill, preservation, shrinking
and the 16 KiB threshold. K keeps a logical length in caller storage. Rust grows
a thread-local Vec. The input byte loan ends at return. Neither the allocator nor
the final Wasm pointer interface is compared by this experiment. The boundary
mutation accepted 16383 but incorrectly rejected 16384 and failed replay.

The baseline workload will alternate optimized Rust prepare and K prepare over
the same sizes, check retained bytes and report all paired times and capacity.
Measure resizing only after warming both buffers. Shared host timings cannot
establish a shipping performance win.
