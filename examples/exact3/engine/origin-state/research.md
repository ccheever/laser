# Origin state observations

The first pass uses the unmodified crate via a standalone manifest. Cargo
at workspace root failed with `can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The harness avoids that unrelated workspace member. The 25 tests pass.
Wall validation uses raw double payloads, including negative zero, nonfinite
values and the exact offset endpoints. A strict upper bound lost a valid
offset in all three arms. This checks answers, with no allocation or
runtime bounds sites. Benchmark the same 72 inputs in alternating order
through the generated binding, including status and count checks.

[Observed](oracle/bench.csv) on the shared Linux host, the wall validation
kernel took 2.91–3.47 ms in K and 2.12–2.30 ms in Rust per 720,000 calls.
Both use scalar temporaries, zero heap per call. Process high water was
2,092 KiB including both implementations and the input vector. This is
a boundary baseline. No integrated performance or replacement claim.

The fold uses K arena indices as identities. The arena frees as a unit.
It can retain dead versions for a session, a memory regression versus
reference-counted Rust. Snapshot 002 supplies UTF-8 validation. The
vendor copies of plan and core-eval types are frozen. Their private
value comparison and collection semantics are missing at this pin.
heap.lsrk implements bitwise field equivalence, including nested values,
and window.lsrk uses an arena-local two-part index with tombstones.
The base table snapshot takes scalar keys or borrowed bytes, neither
of which represents these compound row handles. Scope the shared types
to one joined unit because calls take editable arenas.
