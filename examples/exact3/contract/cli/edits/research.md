# Edits research

## Span query

The Rust oracle extracts the first nested-record fixture in
tests/it/migrate.rs. It also queries empty, ASCII, CRLF and multibyte
sources with zeros, reversed columns, the maximum u32 and seeded
coordinates. The packed caller result uses two u32 cells and a separate
presence status. This permits the last possible byte offset without
reserving a sentinel in the result. The K query validates the incoming
UTF-8 each time. Rust already holds a validated str. That extra scan and
the FFI call are included in the benchmark.

Use the same 112 inputs 500 times per arm of each pair, including one
warmup pair. Compare rolling checksums. Peak RSS covers both arms in
one process. Neither the sample size nor this shared machine supports
a replacement decision. The base text routines are from snapshot 007.

The first paired run in oracle/bench.txt gave medians of 342,500 ns
for Rust and 6,935,875 ns for K after warmup. Peak RSS was 1,703,936
bytes. K lost on this workload. No allocation occurs inside the K
query. Both the line and column calculation retain checked arithmetic.
Two sampled mutations preserve the result for valid text. The revised
countdown also makes a missing line-zero refusal observable.

## Formatter

The standalone formatter, parser, app root and source loader are provider
operations. K consumes their results, chooses standalone or scoped mode,
checks for uses or member lines, and requests the noncanonical callback
after each successful load. The Rust harness queries format_source_at on
the imported style fixture from styles_rows.rs and failure variants. It
records final bytes, error IDs and callback counts. K replay tests the
decisions at the provider boundary. Integrated Cargo tests cover the actual
formatter output. The syntax formatter still runs in Rust.

## Migration command

Rust's command binary runs from scratch with EXACT_ROOT set to the pin.
K compares both snapshots before issuing a write, advances a checked
sequence, and formats output from display completions. The adapter keeps
the argv and provider responses live through retries. Ops 23 through 26
mean read, migrate, write and display error. The oracle uses the
retired-spelling fixture and records actual file bytes and both streams.
Forcing a failed write and substituting stale completions use protocol
tests. The first sweep missed the expired sequence and malformed text
arms. New boundary tests reject these changes.
