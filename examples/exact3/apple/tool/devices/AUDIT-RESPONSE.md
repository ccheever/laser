# Response to the devices audit

The audit reviewed 03cc742837. This response covers the 13 assigned
Rust files. No coverage row has been promoted. The two source files
remain partial, the three fully captured test files remain replayed and
eight files still require live observations. Each path occurs in just
one coverage table in the port.

## F1. Shown presses

Commit 6b773d4b85 added the independent examples to the Rust oracle
before the K fix. The first expanded run passed 602 of 616 checks on
each native arm. Five press and nine qualification comparisons failed.

The K helper now requires exactly the three receipt keys. A missing
field on the input side supplies null, as Rust indexing does. Extra
keys in the expected receipt fail comparison. Values are compared by
subtree shape, scalar type and content on canonical serde_json input.
Floating signed zeros compare equal here, as in serde_json.

A further case in da0b476ee4 isolated a false node following a numeric
hint. The prior run failed that case on all three arms. Only number
tokens now consult the numeric payload. The generator varies the hint.

The replay includes the five original cases, all three audit examples,
wrong numeric types, u64::MAX, malformed arrays, nested values and
missing or explicit null fields. The generator calls the original
shown_presses on each generated value. See oracle/generated_fixtures.rs.

## F2. Qualification

The K helper constructs a sorted unique set of submitted names, reports
duplicate submissions once, skips unnamed results, and records a missing
observations error before advancing to the next row. Each awaited
observation can match once per result. Diagnostic matching splits on
every lowercase 0x and strips leading ASCII hex digits from each part.
Adjacent markers and markers with no digits are covered. Missing cases
are emitted in sorted order without duplication.

The replay covers all eight original calls and the new branches,
including malformed errors and missing versus null values. Two more
vectors catch Rust unwrap panics on invalid source data. K reports the
panic class separately from ordinary failures. Generated inputs compare
the complete ordered output with qualify_with. Rust still reads the
awaited TOML file for the public fixture wrapper.

## F3. Inventory storage

K computes the framed result width in u64 after selection. Tag 3
requests the exact size when the caller's output is short. Allocation
failure and unrepresentable widths are terminal. The adapter uses
fallible reservation and retries once, only for a larger reported size.
The separate lease writer clamps growth to the u32 binding limit.

The replay checks exact and one-byte-short native buffers. The generator
injects a terminal failure and repeated size requests, asserts the call
counts, and expands one long runtime into 64 rows compared with stock.
A single field larger than the u32 slice limit remains outside this ABI.

## F4. Candidate sorting

The stable insertion sort remains a performance debt. Reverse order
can require O(n²) moves. Rust sort_by is O(n log n). The original
ordinal and runtime tie break are covered by sorting and inventory
comparisons. No throughput claim is made for large simulator lists.

## F5 and F6. Prefix equality and patch one

Inputs now include iPhon, iPhone and longer names with no matching type,
exact3 and its hyphenated forms, the exact refusal string outside an app
subsystem, and the exact filter handshake on a successful receive. The
version vectors include 17-2-0, 17-2-1 and 17-2-2. The middle case must
render iOS 17.2.1. The generated stream deliberately hits patch zero,
patch one and exact prefixes.

The explicit mutation stage rebuilds M1 and M3 through M8 and requires
a named failing assertion for each. M2 was replayed separately and
remains equivalent. The proof is in mutation-survivors.tsv. The
reviewer's extra PID whitespace, overflow and version strings are in
the Rust harvest. Their separate unbuilt generator was not available
in this checkout.

## Other checks

The sweep covers every production file and the three K fixture helper
files. The first expanded sample exposed 14 survivors and two stalled
mutants. Those runs were discarded. The final checks include short
frames, truncated reader triples, invalid UTF-8, NUL command arguments,
stale acknowledgements, JSON errors, writer stack boundaries, signed
process IDs and zero-offset matches. An empty URL session list followed
by a plausible unrelated session must still fail. Tests exercise both
sides of these guards. The sample is finite.

Every linked entry is exercised in a closed process fixture. The fault
run replays a captured ABI result and mutable outputs without the first
native call. It must match the public stock result and trace and still
fail the call check. Separate counters verify both generated ranking
paths. The two full library suites compare test names and totals with
stock, while the focused suites must pass outright. REPORT.md and
evidence.json contain the measured results and remaining failures.

A clean Git export built and replayed with RUST_TREE, EXACT3_BASE and
LANE_ROOT unset. Only the shared types, this group and the newest base
snapshot were exported. All seven vendor files match snapshot 007.
The sweep identity covers the compiler, K, tests, vectors, shared types,
vendor files and runner. No cached result from the previous compiler
is used. This run was on macOS arm64. Linux remains unverified.
