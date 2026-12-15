# Apple Swift fault seeds

Scope is apple/tool/src/build/seed_patches.rs and its three test rows.
The two wave suites also inject their own Swift mutations. The simulator,
Swift compiler and UIKit remain external. The Rust tests remain the oracle.

| Rust item | K interface | State owner |
| --- | --- | --- |
| SeedRegistry, schema_version, retired_seeds, patches | AtSeedRegistry, at_registry | K owns immutable table data and ordered string and patch spans. Caller retains a published registry snapshot. |
| SeedPatch, file, seeds, infrastructure, find, replace | AtSeedPatch | Registry owns all five columns in declaration order. |
| SeedSelection, All, Only | AtSeedSelection | Caller lends one optional seed until the job returns. |
| SeedRegistry::contains_seed, files | at_seed_registry_contains_seed, at_seed_registry_files | K scans names and publishes sorted distinct file indices. |
| SeedRegistry::apply_to_source, apply_to_source | at_seed_registry_apply_to_source, at_apply_to_source | K selects hunks and owns evolving text and first diagnostic. Caller adopts the final bytes. |
| stage_file, stage_file_with | at_stage_file | K validates path, chooses I/O, patches and publishes a changed path only after write success. |
| stage_sources, stage_development_sources | at_stage_sources, at_stage_development_sources | Build retains the list. Each completed entry commits in order. K owns filtering, directory names, cursor and stop decisions. |
| emit_release_session_stubs, emit_release_image_stub | at_emit_release_session_stubs, at_emit_release_image_stub | K owns Swift literals and checks room before writing into the build's append window. |

Run ./check.sh with the port environment and RUST_TREE set. The benchmark
will time matched batches of ordered patch replacements, alternating Rust
and K, checking the same bytes and reporting raw elapsed time and memory.

The benchmark uses Head.swift with All, 40 full owned results per
sample, two warmups and eleven rotated pairs. Compare median paired
K/Rust ratios and bootstrap intervals with repeated Rust as a noise
control. Compare both a prepared Rust registry and the original free
function including JSON loading. The interval must lie below one on
every primary workload before claiming a win. Retain shipping Rust.
