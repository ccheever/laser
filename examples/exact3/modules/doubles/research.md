# Typed doubles and replay

A seeded comparison exposed a rounding change for a Float minimum with bit pattern 15270209699236307230. A serde_json parse changed -1.781071205013527e96 to -1.7810712050135269e96. The K walker now emits a stream of object boundaries, keys and typed scalars. The adapter builds the public JSON values iteratively. The original JSON mode and typed mode share declaration lookup, traversal order and cycle checks. The signed slot index avoids an encode and decode cycle for nested overrides and samples. Generation includes 136 levels of nesting, duplicate names, mixed override variants and arbitrary f64 bits.

Rust still supplies arbitrary L1Reducer implementations and the mutable host collections. K requests the next step and controls effect order. The adapter also converts typed reducer values for equality, formats errors and projects JSON for snapshots and web output. Public collections can change between calls. The current interface does not provide a shared K and Rust representation for them.

## Verification

The runner verifies base snapshot 007, records the current compiler hash and Rust version and reruns all three native and Pilot arms plus Wasm. Compiler 3214567e and Rust 1.100.1 were used for this pass. The full measurements and vector counts live in evidence.json and oracle/baseline.json. The benchmark measures only the workload named there. The reported memory is peak process RSS.

## Boundary checks

The adapter calls db_values for runtime defaults. The compact JSON rendering through db_default_value_for_type exercises the same traversal at rung 2. db_case is a private test helper. Checked addition failures in schedules, gap totals and callback deadlines are reported by K. Release calls use wrapping results. db_reducer_equal handles signed floating zero in compact reducer values without changing quoted bytes, integer tokens or snapshot hashes. The comparison checks finite floating defaults by bits, and non-finite defaults by their Rust JSON null result.

## Update 6

Each db_due call takes a frozen view of the live timer map and builds a typed heap in K. The private db_sift takes db_before as a named function parameter. This closes the timer-ordering cost identified in the audit. An open Rust L1Reducer and its mutable caller-owned state still require the original host interface.

## Second audit

The reviewer verified both rows and rejected Dd1–Dd3 in the timer heap. This pass moved L0 outcome tags, error code and message bytes, and sample timestamps into K table images. db_table replaces and orders records. db_slot identifies the opaque payload loan. Rust retains arbitrary JSON, the caller-visible mutable L1SessionHost maps, live reducer dispatch and typed projections. ordered_loan_replacement checks replacement in reverse insertion order, embedded NUL, Unicode, an exact u64 payload and the maximum timestamp. The original tests and the seeded Rust comparison run against this adapter. The implementation stays partial.
