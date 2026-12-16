# Expansion study

The first slice used the four action names from the numbering regression,
seven boundaries and 24 seeded names. The 35 prefix lengths agree on
three builds. Flipping the separator test failed the replay. A zero-residual
native build omits the residual field entirely. The first harness also
searched for the Wasm LEAN spelling in the native log and exited early.
The corrected check reads the native CheckIr line.

[Paired samples](oracle/bench.csv) include a repeated Rust control.
Both paths borrow the same 321 bytes and allocate no per-call heap
storage by inspection. Median elapsed times for 350,000 calls were
934458 ns in Rust and 687042 ns in K. The control varies widely on
this shared machine. No shipping or parity conclusion follows.
