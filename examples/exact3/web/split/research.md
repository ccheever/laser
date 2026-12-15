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

The runtime-only benchmark produced 14 pairs in baseline.json. Every K
batch was slower. K includes zeroing the output and rechecking UTF-8 on
conversion to String. Peak process RSS was 1,998,848 bytes. The host was
under heavy load and even the Rust batches differed by over 60 times.
This does not support a performance claim.
