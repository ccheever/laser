# Web binding experiments

Draft local research for LLP 0042, Language and Interop, 2026-12-15.
Author assessment only. The lane brief disallows independent reviewers,
so the Astra 6.3, Fable and Neon seats remain open.

## Rollback protocol

Primary baseline before measurement is a batch of four rollback calls,
including warm and cold success, missing and duplicate hooks. Compile
both at O3, consume every output byte, drop each result and alternate
order after a warm pair. Use the median of nine paired K/Rust ratios,
the second through eighth ratios for uncertainty and nine Rust/Rust
controls. Report peak process RSS and result capacity separately. The
decision requires the upper ratio below one and integrated evidence on
all primary paths. Shared-host observations can be correlated.

The Rust comparison uses the two original bodies directly. K includes
UTF-8 validation, the safe generated ABI, a private arena and a copy to
an owned result. The comparison includes those costs. Neither process
peak nor result capacity measures transient allocator traffic.

[observed] The first rollback run in rollback-baseline.json had a median paired
ratio of 0.542 with a central range of 0.172 to 2.362. Peak RSS medians
were 2,588,672 K and 2,670,592 Rust bytes. The small batches and large
Rust control spread leave parity unresolved. A private in-place shift
keeps repeated hooks ordered. Moving loop bodies to separate functions
allowed Lean certification. Keep this K syntax and revisit allocation
costs after integration. No language change proposed.

## Cache and scope hooks

[observed] 164 Rust answers including all five membership tests' input
families passed in three builds and 326 Wasm calls. Fourteen mutations
changed the output or status. A host reservation at __heap_base caused
a Wasm bounds failure at the 10,186-byte mutation template after smaller
arena calls. Reserving fresh host pages with memory.grow before the first
K call isolated them. The runtime scripts are committed byte literals.
An arena draft avoids a fixed template size and is dropped on every exit.
The existing rollback benchmark samples the same splicer, with no evidence
of parity for the larger templates. No language change proposed.
