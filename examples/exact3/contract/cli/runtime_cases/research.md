# Runtime replay observations

The first revision contains eight rows. Node IDs differ from row offsets.
A second-child lookup over these immutable views needs no heap. Rust still
produces the plan and full revision. K selects the list, resolves its
second child and publishes three raw float words on success.

The benchmark workload is this same list query over identical compact
columns. Compare seven alternating pairs of optimized Rust and K calls,
including the checked native boundary and excluding setup. Record raw
elapsed nanoseconds per batch. Neither query grows a container. Count
input words and output storage separately. This cannot measure the engine
or establish speed parity. Wasm build JSON omits native lsri_hash, so
the check reads the verification counts common to both reports.
