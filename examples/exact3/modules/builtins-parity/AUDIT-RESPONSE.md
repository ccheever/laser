# Independent audit response

## B1 and B2 — wake backend JSON

Before the change, the new comparison in `oracle/wake.rs` showed that the adapter refused `{"apple-idle-timer":null}` and replaced Serde's unknown-variant message with a custom error. The adapter now requests an enum from the deserializer, resolves each identifier through K and consumes a unit variant. Serialization uses the K labels in declaration order.

The full check runs the same 30 probes against the unmodified Rust crate and against the native adapter. It compares each result with `oracle/wake.txt`, including the serialized success value or the entire error and position. The cases include both representations of all five variants, case changes, numbers, null, booleans, arrays, empty and multi-key maps and invalid payloads. All 30 agree. The evidence records the comparison count and transcript digest.

## B3 — ownership

The source row is partial at rung 3. Rust still derives Serialize and Deserialize for SharePayload. The public WakeLockBackend Serde visitor, representation and diagnostics also use Rust. The separate K JSON codec runs in the vector replay and supplemental adapter tests. Neither check establishes that generic Serde calls on SharePayload run K.

## B4 — boundary tests

The Rust oracle includes seven and eight PNG signature bytes and a granted scheme ending in digit 9. The K test `test_bi_backend_capacity` checks the exact output loan and its short neighbor. All three reported edits are mandatory refusals in `oracle/mutations`. The full check rejects 19 edits. The default kmutate sample over both local implementations refused 77 of 80. The three equivalent changes in the codec are explained in `mutation-survivors.tsv`.
