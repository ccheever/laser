# Split study

The first slice compares every loader byte, the absent vs empty library
distinction, and exact and short output limits. It uses unmodified private
Rust runtime source in an isolated harness. This is weaker than fixture
harvest through the crate. K owns validation, loader choice and emission.
The host lends storage. Scratch is invalid on refusal. Base snapshot 006
supplies UTF-8 checks. No language change is needed for this writer.

Benchmark rule set before measuring: alternate order on paired batches of
10,000 runtime assemblies. Include allocation and comparison against the
same expected bytes, measure elapsed ns and process peak RSS, and keep the
raw pairs. The host and allocator overlap, so RSS is a baseline only.
