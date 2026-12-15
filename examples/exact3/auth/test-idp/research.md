# Port study

The first differential runs Rust-generated tests on Pilot and both native
builds, then checks each export on Wasm. A single mutation checks the
initial slice. See evidence.json for counts. The oracle builds in scratch
under the original manifest. This first pass has no integrated evidence
or timing claim. The Wasm linker needed a local versioned name.
