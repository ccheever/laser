# Session assertions study

## Scope and ownership

The checks group contains the two input readers used by the test
driver and the fault-table tests. The other writers can start with
the fixed descriptors in types.lsrk and the boundaries in PLAN.md.
The portable declarations can now travel between K modules without
duplicating their definitions. The compiled checks API only needs
slices and scalars. A private parser cursor and its error writer share
one scratch module, with the files in [source order](checks/sources.order).
Contract syntax has private helpers, so the build appends the local
debug projections to one copy of that provider in scratch.

The original request checker treats decimal spelling, decoded
duplicate keys and failure order as observable. The K reader owns a
tape with parent, child and sibling links. It recognizes the end of
the source string before asking the shared unquoter to decode. This
preserves the error reported for an unterminated string containing a
bad escape. The shared pull reader supplies the exact error position
on an invalid escape. Member insertion checks a decoded duplicate
before the colon. The parent stack lives in the tape. A depth check
on value entry preserves the original boundary for empty containers.
Zero coefficients suppress exponent overflow. Nonzero coefficients
use a checked scale adjustment even for i64 minimum.

Each request comparison borrows its workspace independently. The
parser owns the layout and writes a canonical packet or one diagnostic.
The Rust adapter retains the public enums, projects those packets and
forwards the selected error text through Display. Its projection of a
manually constructed Scalar also preserves external number and container
tags. No JSON reader or serde derive runs in that adapter. Rust still
allocates the public tree and the loan buffers. The ABI uses u32 slice
lengths and indices. Large trees whose tape or packet cannot fit that
representation have no segmented fallback. The adapter assumes a
successful size conversion and sufficient memory. Those limits and the
Rust projection are reasons for conservative partial credit.

For faults, K uses separate byte tries for call names and fetch
prefixes. Method restrictions are subordinate to prefix length. A
selection opens one delivery. Admission alone consumes a counted
response. A refusal returns the first error without spending the
rule. Replacement and pass enqueue retired slots. The bridge takes
the diagnostic if requested, then drops the response and word. The
K counters measure actual insertions and lookups, including the extra
lookup made by the original seeded case. A table's method pool, trie
and row history grow through the run. Slot payloads can be freed early
but the table still retains offsets for retired rows. The synchronous
door runs inside the existing Rust mutex. Rust supplies backing loans,
retains opaque response, work and hit values, exposes errors and the
carrier counter and projects contract and engine tags. The remaining
driver and resident writers still consume these Rust collections.
Replacing the entire resident is outside this group's evidence.

## Reuse

The build checks text, number, radix, fields, pull and json byte for
byte against the newest base snapshot, 006 for this run. The syntax
declarations, lexical helpers, debug ranges, display and failure-line
provider are copied unchanged from contract/syntax. The check compares
every scalar alone and after an ASCII letter against the pinned Rust
debug spelling through the K answer formatter. No substitute Exact3
dependency function or private Unicode table is in use. Local K code
covers the session-specific decimal normalization, key order and
single-byte diagnostic spelling. Engine variants remain typed slots
at the boundary. See [the interface](checks/README.md) for lifetimes.

## Differential evidence

The Rust example links the stock crate. For table access it also
compiles the unchanged private source. The extractor reads the
fault-law and test-driver inputs and the Notes fixture. It records
the actual Rust reply and contract step for each failure kind.
The frozen corpus contains 152 reply and step vectors, eight law
vectors, five stateful traces, 77 parse vectors and 31 request
comparisons. The instrumented counters themselves are cfg(test)
and can only be read by the integrated tests. The K suite adds ten
checks for internal limits, ordering, malformed tags, releases,
retries, signed zero and stale completions.

The deterministic generator uses seed 0xBEEF00D. One million calls
per entry cover Body::parse, parse_expected and matches_request. The
first two take strings. The third accepts arbitrary bytes, including
invalid UTF-8. Results comprise 349,018 successful parses, 578,732
invalid inputs and 72,250 unsupported values. Request comparisons
produced 698,087 misses, 247,019 matches and 54,894 errors. The
generator compares status, bytes and error text and reports the first
difference. Its direct FFI run is native. The frozen vectors are also
exercised on the sanitizer, Pilot and wasm32 builds.

The [seed list](checks/oracle/seeds.tsv) covers concrete K branches.
The [adapter probe](checks/oracle/skip.rs) compiles a separate copy of
the bridge beside the stock crate and returns a default result before
one generated K call at a time. All 18 omissions were detected. The
normal integration uses the generated bindings unchanged.

I sampled four faults per local implementation file with kmutate,
one worker and the default seed, using `./check.sh replay` from the
copied checks directory. The [20 outcomes](checks/oracle/mutations.tsv)
include 19 refusals and [one equivalent change](checks/mutation-survivors.tsv).
The cursor returned after appending a nonempty prefix at zero is either
the prefix length or -1. Changing its negative test to include zero
has no effect. The first debug sample exposed a missing private test.
A quote always starts a JSON string, so the parser never reported
it as an unexpected byte. An explicit short and exact loan for the
byte formatter now detects that change. I reran the same sample.
This is a sample. No exhaustive mutation claim follows from it.
The single-file invocation from checks uses the following form.

```sh
kmutate body.lsrk --root . --run './check.sh replay' --max 4 --jobs 1 --out "$TMPDIR/body.tsv"
```

## Regressions and cost

The first integration attempt ran into socket path lengths and was
interrupted. Its [partial results](checks/oracle/first-run.json)
include the original failures. A shorter TMPDIR and explicit offline
CLI prebuild allowed both complete suites to run. The
[intermediate overlay](checks/oracle/short-path-run.json) and
[stock control](checks/oracle/stock.json) retain the next failures.
One Notes subprocess prints a libtest summary into its parent's
failure output. Exclude that filtered child from unfiltered totals and
record its summary separately. The [latest run](checks/evidence.json)
includes the commands, full failure lists and differences. See
[blockers](BLOCKERS.md) for integration and Lean details.

The [paired baseline](checks/bench.json) alternates two implementations
of eight owned failure messages. Each measured sample covers 160,000
replies. After two warmups, eleven triples had medians of 18.35 ms
for Rust, 25.01 ms for K and 12.99 ms for the Rust control. The median
of paired percentage differences was +54.1% for K. Each standalone
process peaked at 1,572,864 bytes RSS. This includes the FFI call,
name validation and message projection. It excludes general session
startup. The noisy Rust control and high machine load make this a
baseline for the coordinator to repeat.
