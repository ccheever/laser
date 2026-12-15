# Session effects

The reference clipboard tests and extra mount changes produced 87
operations. The native and Wasm release builds use the clipboard
writer and size limit unchanged. K clears the FIFO and retires the
single outstanding writer on a mount change. It preserves the ticket
counter. Nine of the first 32 mechanical edits survived on capacities,
queue compaction, writer refusal and counter exhaustion. The extra
K-only loan tests refused those nine, including the exact fit where
the head must stay put.

The HTTP check initially had 11 survivors in 32 trials. Descriptor
lengths at and above u32::MAX now exercise all eight overflow messages
without creating multi-gigabyte inputs. The one equivalent edit is
in mutation-survivors.tsv. The K-only admission error -2 for inconsistent
loans is separate from the public Rust error strings. Public frame errors
take precedence over missing output storage. The replay's combined
codec dispatcher failed the Lean cutpoint check even with a named loop
bound. A separate decoding check passed.

The seeded Rust differential compared a million calls each to request
and header encoders, response decoding and preload eligibility. Of the
million decodes, 510,797 succeeded and 489,203 produced the same error.
The sample includes all byte values, empty values, UTF-8, cuts, unknown
counts, duplicate headers, GET case changes and requests with bodies.

[Timing](oracle/bench.tsv) alternates 100,000 three-pair decodes in each
direction after one warm-up. The two columns after the round give Rust
and K ns. Both materialize an owned Rust vector. The K adapter additionally
lends 4,096 stack bytes for offsets and 128 for the error. This deliberately
measures the cost of the boundary. It was slower in every pair.
