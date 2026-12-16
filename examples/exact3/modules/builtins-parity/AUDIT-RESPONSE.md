# Independent audit response

## X-1 — returning Rust's answer after calling K

The old call counter accepted a discarded return. Each of the 11 operation probes now runs once normally and once with a single changed result in a test copy of the generated bindings. The watch is local to the thread and starts after setup. It changes a value, output or state only after ABI success. The public result or effect must change. Each probe also runs against plain Rust and must report a missing K call.

For the discard control, oracle/run.py inserts a real call to bi_share in the original Rust validate_share_payload body and discards its answer. The check requires calls::share to report `ignored K result bi_share`. A missed call, compile failure or unrelated panic fails the control. The evidence records the seeded source digest and the probe results. The ordinary crate and registry tests run without the watch. These probes establish dependence for the tested operations and inputs.

## E-1 — native link on the audit host

The auditor's linker rejected an SDK target in a macOS 27 text stub. Both native arms linked and passed here on macOS arm64 with Homebrew LLD 22.1.8. The driver still requires both native arms. We could not verify the auditor's toolchain here.

## Ownership and replay on compiler 3214567e (Update 7)

The row stays partial. K now supplies the names and identifier lookup used by both generic visitors and tracks seen fields for SharePayload maps. The public payload comparison initially disagreed on the message for a three-element sequence. The visitor now reports the missing fourth element with the same expectation as Rust. Each generated payload checks the public result including diagnostics and the separate K codec. Generic Serde calls and the caller's closure still require Rust.

All vendored base files match snapshot 007. The per-file sweep records in mutation-sweep.tsv account for 90 seeded edits, 72 refused immediately, 16 refused by additional tests and 2 equivalent edits. See mutation-survivors.tsv for the reasons. Unchanged files retain their previous compiler pins.

## Earlier findings and results at the time

### B1 and B2 — wake backend JSON

Before the change, the new comparison in `oracle/wake.rs` showed that the adapter refused `{"apple-idle-timer":null}` and replaced Serde's unknown-variant message with a custom error. The adapter now requests an enum from the deserializer, resolves each identifier through K and consumes a unit variant. Serialization uses the K labels in declaration order.

The full check runs the same 30 probes against the unmodified Rust crate and against the native adapter. It compares each result with `oracle/wake.txt`, including the serialized success value or the entire error and position. The cases include both representations of all five variants, case changes, numbers, null, booleans, arrays, empty and multi-key maps and invalid payloads. All 30 agree. The evidence records the comparison count and transcript digest.

### B3 — ownership

The source row is partial at rung 3. Rust still derives Serialize and Deserialize for SharePayload. The public WakeLockBackend Serde visitor, representation and diagnostics also use Rust. The separate K JSON codec runs in the vector replay and supplemental adapter tests. Neither check establishes that generic Serde calls on SharePayload run K.

### B4 — boundary tests

The Rust oracle includes seven and eight PNG signature bytes and a granted scheme ending in digit 9. The K test `test_bi_backend_capacity` checks the exact output loan and its short neighbor. All three reported edits are mandatory refusals in `oracle/mutations`. The full check rejects 19 edits. The default kmutate sample over both local implementations refused 77 of 80. The three equivalent changes in the codec are explained in `mutation-survivors.tsv`.

### B-R2-1 and B-R2-2

The reference vector comparison alone could pass when dispatch used Rust throughout. The full check now installs the same eight operation tests on the original crate and on the scratch adapter. Each original body must fail with a missing-call assertion. Each adapter operation must reach its named successful ABI return. Setup calls are excluded from the watched interval. The instrumented copy runs separately from the unchanged crate and registry tests.

The old release operation scanned every outstanding token. K now uses open addressing, backward shift deletion and a load threshold of one half. K rehashes into a new loan on growth. The K tests cover wraparound, deletion, repeated release, growth and a denied short loan. The seeded Rust comparison acquires 50,000 tokens and releases them in FIFO order before mixing new, stale and random tokens.

The generator also found that Rust ignores an unpaired surrogate in a skipped JSON value. The scanner now checks escape syntax there and requires paired surrogates for decoded strings. Both inputs are in the committed vectors. Generic SharePayload Serde traits and the WakeLockBackend visitor and diagnostics remain Rust. The source row stays partial.
