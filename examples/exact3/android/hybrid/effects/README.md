# Session effects

Use the [public interface](../README.md) for all Rust and K names.
The session lends each operation its own mutable state and backing
storage. A return ends every loan. The session frees the stores after
retiring live operations. The effect boundary has four owners.

* Clipboard writes own a mount, FIFO bytes, serial and a single writer.
  Remount drops pending and active writes while preserving the serial.
* HTTP owns the exchange index, dispatch status, aborts, frame lengths,
  UTF-8 validation and ordered headers. The loader supplies resolved
  request rows. The host performs network operations.
* Local calls own serials, live sequences, continuations and the
  pending byte queue. The engine lends opaque capability identities
  and reports admission and delivery outcomes.
* Deadlines own a pauseable clock and one outstanding arm. The engine
  supplies its current deadline and verdicts. The host samples time.

These are the ownership targets. See coverage.csv for measured progress.
