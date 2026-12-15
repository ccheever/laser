# Power-cut checks

K reads the decimal edit grammar as a byte stream. Each field accepts
one optional leading plus and at least one digit. A delete uses a
single minus in place of length and word. State 12 refuses a malformed
token, a key above u32::MAX, a length above 8192 or a word above
u64::MAX. The adapter stores three running field values and returns
the Rust Edit with K's chosen shape. This interface does not depend
on the total string length fitting u32.

K selects findings for each matching prefix and compares the two
readers' verdicts. Rust supplies map equality and error classification,
matches the durable prefix, maps results to the public strings and
performs the actual guest I/O. The integration includes the pinned
guest as a test module so its original ledger and reader cases run
without a power cut. It leaves the deliberately failing ignored seed
ignored. There is no claim of hardware power-loss testing.

The remaining rows cover host measurements, profiling, SQLite sync
and benchmark drivers without an all-case replay.
