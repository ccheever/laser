# World port observations

The inherited interface and incomplete harness had no committed vectors.
The first replay compares verifier success, bundle framing and target tags
with the pinned world_audit.rs. It records the original error strings,
but the first K functions only return decisions. The 50 vectors passed
all three native builds and Wasm. The threshold, verifier and Darwin target
mutations each changed a checked answer. No integrated claim yet.

## Audit replay

All seven original cases run through an observation module, including
the real header and manifest bytes. The replay also checks empty and
truncated bundles, all WGSL patterns, overlap edges, mangled guards,
whitespace, invalid metadata, escapes and ordering. 151 cases passed
on three native arms and Wasm. Eleven individual substitutions failed.
K owns sorted sets in per-call arenas, the symbol and object scans, and
renderer choice. The adapter still traverses directories and supplies
manifest data. Base 006 supplies Unicode primitives. The newer TOML
provider uses 16-word rows and supports diagnostics and inline rendering.
The older 13-word snapshot reader is incompatible with those operations.

A first Wasm run failed on large local test arrays and a second hit a
stale JS memory view after arena growth. See the lane friction notes.
The first reference test link also needed panic=unwind for test crates.
The initial asset-admission benchmark includes the Rust error allocation
and a second conversion to a String, while K writes to a borrowed buffer.
It is a boundary baseline only. No adoption inference.

## Build and target

The next slice uses the same 16-word TOML provider to search dependencies
and rebase patches. The manifest projection retains the last decoded key
before filtering non-string values. The renderer, world-table, hook,
header and Darwin argument writers compare complete output bytes. The
target job retains debug and snapshot bits across a short-buffer retry.
The first private test incorrectly expected a growth refusal to consume
its completion. The corrected test requires the identity to remain live
only for that retry. The first integrated overlay passed all 23 original
world tests and both nested generated-table mount tests. That overlay
used Rust stage control. The new archive job and source walk need a
fresh run. The first macOS dependent pass counted 128 passed and 77
ignored. These are interim observations only.
