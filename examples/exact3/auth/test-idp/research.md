# Port study

The first differential runs Rust-generated tests on Pilot and both native
builds, then checks each export on Wasm. A single mutation checks the
initial slice. See evidence.json for counts. The oracle builds in scratch
under the original manifest. This first pass has no integrated evidence
or timing claim. The Wasm linker needed a local versioned name.

The second differential replays 120 provider requests in 16 traces plus
nine challenge vectors. It imports the original private protocol and wire
files in a Rust example, harvesting constants and callback lists from the
test suite. Random outputs are consistently renamed to deterministic
base64url strings before replay. K decodes the form, checks the callback
and challenge, spends grants, tracks expiry and emits chooser, redirect,
JSON and journal rows. The sorted packed arena makes insertions and
removals linear. Pruning inspects at most eight deadlines but may move
the full suffix. No claim of map or tree complexity parity.

Eleven traces initially failed because eq_at with a variable operand
compiled as a zero-length match. Using base_compare restored all cases.
Wasm reported "RuntimeError: memory access out of bounds" on the default
stack. A 1 MiB linker stack accommodates the same corpus, including
the full 16 KiB form workspace. Seven seeded changes failed. This
checkpoint covers protocol behavior before the loopback adapter.
