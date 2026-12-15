# FX port study

Division uses the high-word remainder and consumes five more bytes. This keeps
the low quotient and phase without u128. Compare 200,000 alternating quotient
and remainder calls, varying both words and divisor. Alternate order for ten
pairs, including cold calls. Measure the whole loop with black-box inputs
and checked checksum, including the K ABI. Both kernels use scalar temporaries
and zero heap allocation. No integrated performance claim.

The 120 laws tuples plus 64 seeded inputs matched in all three arms for
both answers. Replacing hi with lo failed. All three variable-divisor
checks remain. See oracle/bench.csv for raw samples. Rustc needed Cargo's
per-package output directories here in addition to release/deps.

## Shared particle arithmetic and shaders

The full evaluator supersedes the first division kernel. Both shader text
and all 21 K functions now come from shaders/definition.def via the
unchanged game/math K expansion. The checked-in token files preserve
spacing, with typed suffixes restored once from the pin. The build needs
no Rust to emit K. The earlier baseline only describes the short kernel.
Vendor files are the math join and its data dependencies, plus the frozen
core types. Core sampling is absent from that port, so sampling.def supplies
the track definitions. The asset Picture is an opaque u64 here.

The first replay matched the scalar, crossover, division, density and
compaction vectors. The check refused 25 individual edits. Wasm produced
all three matched byte sequences. The expander needs labels for builtins
and the generated calls need trailing commas removed. A 32 KiB pair of
shader buffers returned zero on Wasm. A 16 KiB pair passed. These sizes
bound generation of the pinned shaders, not general token compaction.
