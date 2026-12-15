# Typed doubles and replay

A seeded comparison exposed a rounding change for a Float minimum with bit pattern 15270209699236307230. A serde_json parse changed -1.781071205013527e96 to -1.7810712050135269e96. The K walker now emits a stream of object boundaries, keys and typed scalars. The adapter builds the public JSON values iteratively. The original JSON mode and typed mode share declaration lookup, traversal order and cycle checks. The signed slot index avoids an encode and decode cycle for nested overrides and samples. Generation includes 136 levels of nesting, duplicate names, mixed override variants and arbitrary f64 bits.

Rust still supplies arbitrary L1Reducer implementations and the mutable host collections. K requests the next step and controls effect order. The adapter also converts typed reducer values for equality, formats errors and projects JSON for snapshots and web output. Public collections can change between calls. The current interface does not provide a shared K and Rust representation for them.

## Verification

The runner verifies base snapshot 006, records the current compiler hash and Rust version and reruns all three native and Pilot arms plus Wasm. Compiler 91ed8193 and Rust 1.100.1 were used for this pass. The full measurements and vector counts live in evidence.json and oracle/baseline.json. The benchmark measures only the workload named there. The reported memory is peak process RSS.
