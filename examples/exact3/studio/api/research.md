# Port study

The first differential runs Rust-generated tests on Pilot and both native
builds, then checks each export on Wasm. A single mutation checks the
initial slice. See evidence.json for counts. The oracle builds in scratch
under the original manifest. This first pass has no integrated evidence
or timing claim. The Wasm linker needed a local versioned name.

The record and variant table uses a local Applied mapping and unchanged
text, number and JSON from base 002. A 96-word stack tracks collection
positions and the next field. Fields are searched again to handle arbitrary
input order without a heap tree. The K boundary uses canonical documents,
so Rust derives in the bridge convert only the caller's public field types.
The Studio implementer still owns the result of a call. UTF-8 strings and
JSON escapes share base validation and output.

53 cases passed on three arms and Wasm. Seven mutations failed. Lean
approved 526 sites with 359 residual. No Rust tests exist for this crate.
The one exact-session-api test passed but checks only a reply limit.
An extra session client exercised an operation, an error and display.
Rebuilding all vectors over the bridge returned identical results. This
does not establish parity for other serializer formats, all malformed
inputs or diagnostic text. The first scratch build failed with
"cannot update the lock file" when adding a dev dependency. Hosting
the oracle in session/api kept its graph unchanged. A preliminary adapter
build without the generated declarations failed with E0433 and E0425.
The runner now supplies them before building.

For 50,000 serializations per pair K took 6.64–7.59 ms and Rust 2.39–3.01 ms.
The peak 2,280 KiB is joint RSS. Output equality and allocation are included,
while session traffic and double marshaling in the bridge are excluded.
See oracle/bench.csv. Keep shipping Rust. No language change proposed.
