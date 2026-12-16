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

## Update 7

The public K record DbBinding stores key and metadata spans and a dense payload slot. db_lookup searches sorted rows. db_bind inserts, replaces or removes a binding into disjoint row and byte buffers. It compacts the slots in the same operation. Rust lends JSON at the returned slot and no longer sorts payloads or searches again after writing. The same K files serve the notification adapter.

Generated Float bounds include positive and negative zero, both infinities, NaN, a subnormal and arbitrary bit patterns. For finite minima the generator checks the bits against the Rust result. For nonfinite minima both JSON results must be null. The caller can still mutate the L1 host and supply an arbitrary L1Reducer.

## Third audit

The reviewer ran out of time during the doubles rerun. I rebuilt both targets and reran the complete adapter, dependent, generated and bypass suites. K now renders the operation, parity and purity diagnostics, including decimal step numbers. Rust supplies Debug fragments and continues to dispatch the open reducer and to expose mutable host state. The source row remains partial.

The adapter uses the build’s arithmetic behavior after a checked K refusal. Both combinations of overflow checks and opposing debug assertions pass. Buffer growth saturates at u32::MAX. The open host values and calls named in coverage.csv still cross the Rust boundary.

For N2 I refreshed schema/validate, door/owner, door/storage and the engine API copies and compared the vendored files to their upstream sources. These unused copies are outside oracle/order. The base refresh reported snapshot 007.

The inventory checks 25 adapter call sites. In scratch, deleting each call separately failed the inventory. Keeping the call and substituting a default answer failed the input hash check before compilation. The live bypass trial separately forces an early default return at each K binding or dispatch code. Each directed K fault failed a named Wasm test. The full control still runs all three laser test arms, both Lean targets and Wasm.
