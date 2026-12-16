# Admission experiment

The primary microbenchmark will decode mixed six-byte bodies with valid and malformed shapes. Use identical inputs for release Rust and K, black-box the inputs, compare checksums, alternate execution order and retain raw elapsed nanoseconds and process peak RSS. Neither decoder should allocate. This experiment cannot establish performance for full plan inspection.

## Direct operand

Two LoadDerive literals were harvested from tests/regions.rs. Rust and K matched on 1,000,000 generated bodies including 414,045 successes. All 74 replay vectors passed on the three test builds and wasm32. The initial 20 mutations were refused. The direct call borrows one slice, allocates nothing and needs no retained state. On this shared host elapsed times overlap widely. Peak process RSS in baseline.json includes the harness, with a minimum of 1,622,016 bytes in both arms. No speed claim.

## Selection and links

The layout cursor records adoption or factory, shaper, grid, math, optional measurement and typography in order. The reference includes the pinned private module under exact_tier2_text with recording providers. Its traces include all 256 presence combinations, successful dispatch and refusal at each fallible link. The Rust adapter moves the box through requested calls and returns the original provider error. The usage cursor requests an opcode name only after checking both prefix and exemption in K. Zero-valued entries participate. Public predicates were also compared to the unmodified release rlib on a million generated UTF-8 inputs. Rust owns the borrowed BTreeMap and the iterator. No speed inference extends from the decoder benchmark to the callback path.

The K mask query returns the low u64. The high word is zero for every mask at the pin. Rust const callers in core-products/tests/selection.rs and core-link/tests/unread.rs need compile-time evaluation, so ordinary FFI cannot replace those callers.
