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

## Slate and record copies

The unmodified syntax shared declarations and lex/grammar_table, text
and lex_raw are joined in scratch with a one-token accessor. The editor
streams suffix tokens, tracks delimiter depth, and retains trivia between
field separators. List-index number grouping cannot change a constructor
delimiter or field name. The oracle uses fixes_for_error and checks the
title, range and replacement even when the resulting source would fail
later checking. The first absent-line mutation also returned no edit on a
constructor beginning with its name. Starting the negative input with
an opening parenthesis made the erroneous zero-offset retry observable.
The K writer can request more backing before publishing metadata.

## Batches and revisions

The Rust harness materializes complete reports and observes the resulting
files, replacement counts, severity counts and revisions. K validates
ranges, sorts a permutation, deduplicates adjacent equal edits, skips
overlaps and writes the accepted prefix. The fixed-size hash scratch
and base 007 SHA-256 and hex routines replace sha2. Stable insertion
sort can be quadratic for descending batches, unlike Rust's adaptive
sort. No speed claim is made. The adapter still flattens the reports and
Rust owns the per-file grouping and disk loop.

## CSS values

The private Rust resolver is included from the pin for direct comparison.
Its declaration values, changes, unresolved read order, boundary token
classes, exact errors and remaining substitution credit are compared.
The tokenizer oracle queries cssparser 0.37 for the complete 23 by 23
separator matrix after merging categories with identical transitions.
K scans CSS with a bounded delimiter stack, checks discarded fallbacks,
compares escaped identifiers by decoded scalar, and maintains a sorted
set of reads and the scoped substitution budget. The caller retains
table bytes and offsets across each attempt. Native and Wasm repeat
the same tests. Scope construction still lives in the parent editor.
The adapter translates the ordered reads back to Rust's BTreeSet.
The sampling set cannot establish full cssparser lexical equivalence.
In particular the standalone tokenizer is deliberately limited to
the distinctions needed by migration, including one whitespace byte
per token. The reader never exposes standalone CSS tokens to clients.
