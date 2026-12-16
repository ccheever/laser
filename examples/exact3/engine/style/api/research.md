# Style facts

## Update 7

K now decodes canonical tokens to imported StyleCell rows with a string
arena and writes JSON from typed rows. The adapter projects Rust fields
directly, with RawValue transporting the bytes. There are no Serde
derives in that projection. Native tests use one million generated inputs
per root, plus 4,131 prior comparisons. The 8,000,000 cases gave 5,078,588
accepted outputs with matching bytes and 2,921,412 matching refusals.
The replay also checks typed round trips where the fixed test buffers fit.
The two long positional cases use larger buffers for native row replay.
The host test exercises the selection field and a separate binding check
covers omission and fails if either call is bypassed.

The public Serde interface admits arbitrary stateful visitors. A public
function parameter for even a scalar next-key operation gives LSR0105.
Private specialization works only for a known target. JSON rejection
details and other formats remain outside this bridge. The earlier timing
samples cover the original codec.

## Audit revision

The [audit response](AUDIT-RESPONSE.md) describes an earlier revision.
See evidence.json for current counts and toolchains. The earliest
experiments below did not record the Rust compiler version.
The timing samples predate the audit fixes and do not measure them.

## Earlier experiments

The original crate has no tests. A Rust collector records each public root,
all origins, selections and default owners, unknown fields, malformed JSON,
duplicates and seeded coordinate extremes. The K token tape uses offsets
because lexical slices cannot live in records. The explicit continuation
stack follows the JSON depth limit. The local JSON reader, writer and
schema walk fill a gap in the merged base snapshot. UTF-8 and scalar
encoding use the vendored base text file unchanged. Benchmark 2,000
round trips of the omitted-origin value with a selection, comparing the
total length after full byte comparisons. Include buffer materialization.

All 47 vectors passed on three arms and Wasm. The native oracle matched
4,047 results after adding seeded single-character deletions and their
valid controls. All 18 mutations failed. Each target approved 211/387,
leaving 176 checks. The host adapter passed the existing session-host
unit and doc tests and a new nested style round trip. Invalid input is
compared as rejection, without matching serde_json's diagnostic prose.
The limited flat-record import update does not affect this tape.

Rust/K nanoseconds for 2,000 round trips, checksum 1562000, were

    7014167 18699709
    6850417 17515625
    6839291 14430833
    6915959 18449208
    7622125 18553500

Peak process RSS was 2588672/2342912 bytes. K was slower in every pair.
The timing includes conservative workspace allocation in the harness.
