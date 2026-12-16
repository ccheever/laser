# Swift generation in K

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

The scope is seven rows under LLP 0042, following LLP 0041#parallel-handoff
and LLP 0041.004#conversions. The borrowed writer follows LLP 0037's
direct output comparison. Neither a completed proof nor a length match
establishes the content or order of emitted Swift.

## Timing rule

Compare all 32 catalogue choices in repeated batches with optimized Rust
and optimized native K on this host. Alternate order, retain paired times,
measure repeated Rust as a noise control, verify output before timing and
record resident memory. Report a median paired ratio and bootstrap interval.
Treat overlap with 1 as unresolved. The section and integrated cost both
need evidence before any adoption. Keep Rust in place.

## Catalogue

[observed] The standalone pinned function and K agreed on all 32 inputs,
including a one-byte-short retry request. K writes parts through an
exclusive loan. The benchmark includes constructing, validating and
dropping the returned String. In [21 pairs](oracle/pairs.csv) K/Rust
was 0.825 (95% paired median bootstrap 0.758–0.889, seed 10), repeated
Rust/Rust 1.026 (0.968–1.080). The sum of returned capacities for 32
choices was 1024 bytes for the K adapter and 677 for Rust. This excludes
allocator overhead and temporary buffers. No integrated parity claim.
The simple wide counter works without a language change.

## Archive and source selection

[observed] The build uses base snapshot 007 unchanged for UTF-8, numeric
decoding, JSON events, decoded keys and the controls cursor. K reads
environment before the manifest, declines incompatible worker handles
before either read, and serializes paths as length-delimited OS bytes.
Only display paths undergo lossy conversion. SDUI requests the first
matching archive. The session builder needs the last match. The local
core artifact reader implements the latter until core lands.

The command and output windows live with the parent. Wide counters
separate required capacity from the u32 indices. Short buffers can hold
private partial bytes. Callers discard them. The spelling of grouped
edit parameters cost a rebuild. Prefer explicit modes on each parameter.
