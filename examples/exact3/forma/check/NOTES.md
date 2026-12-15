# Semantic checker

Use `./check/check.sh harvest` to record the Rust probes and
`./check/check.sh audit` for the independent K mutation sample.
Use ./check/check.sh for the complete build, replay and adapter suites.

The design packet carries every field of Design and Vocab. Objects
are addressed by byte offset, with zero for absent optional fields.
Each vector has a count followed by offsets in source order. Every
string has a u32 byte count. The packet carries no inferred kinds,
resolved aliases or precomputed lookup results.

Preflight visits the input in declaration-family order. The depth
loan stores the count and the first failed token on kind walks.
The trace owner returns its old bit for restoration by a callback
guard. The cache owner matches the full key and trace bit and
chooses the oldest slot for eviction. Rust supplies a mutex and
typed storage for four opaque answers. No check runs with that
mutex held.

The axes stage counts tuples with saturating multiplication. K
retains the last index for duplicate definitions, computes digits
in mixed radix and selects the most specific matching line. The
second selection excludes dark-only axes. The reference probe
runs the source checker methods and records every choice and
diagnostic before final sorting.

The registry keeps each exact or normalized spelling once, with independent
token, dial, icon and refusal fields. A name may also resolve through
a role's prefixed spelling. Numeric dials use the existing CSS item
reader and preserve the input bits. K requests literal color folds,
validates replies, retains the endpoints and distinguishes inherited
from authored dials.

Kind inference keeps a CSS stream for unwritten kinds and memoizes each
result. The token row stores its caller, suspended operand offset and
saved reference depth while active. The probes include cycles and 32
tokens with nested functions reaching 510, 511 and 512 frames before
a final token. The last case reports the first excess token. Pair
metadata resolves to unique row spellings in first-use order. Scheme
checks compare unquantized alpha and linear sRGB, including values at
the exact tolerance.
The checker schedules a declaration, each of its tuple values, hidden
lines and the metadata pass in that order. The token graph owns a cell
per token and tuple, with separate handles for a refusal, a miss and a
typed value. A value loan lives until the checker publishes its output
or releases the probe that created it. Scope requests record a direct
edge before looking up that operand. A hidden line contributes edges
to the token and leaves the visible tuple reading alone. Alias walks
use a K frame for each level. The host holds each requested guard until
K unwinds the entire chain.

A successful baseline freezes the reverse edges. K traces the readers
of each dial, sorts the reached subset and schedules a refold of that
subset in source order. It discards refusals for the purpose of movement.
The original values are restored at the end of every dial. The reference
probe logs each trial, visited cell and typed operand reply inside the
stock influence loop. The replay takes the initial reads and the reply
stream as inputs and compares trial bytes, visits, movement and inert
dial diagnostics. The Rust suite also switches to every-token scans
with its original test hook. Numeric comparison for movement follows
PartialEq, so opposite zero signs agree and NaN never agrees. Numeric
vector payloads themselves preserve the original bits.

The integration replaces the implementation of all eight source files
in a scratch crate. The Rust boundary holds typed values and storage
for the packet, graph and work buffers, forwards callbacks into the
earlier K providers and converts the requested fields back to Rust.
The projection of a structured value carries all of its discriminants,
strings, integer fields and floating fields. K compares both loans.
The replay example exposes private methods and records calls only in
its own copy. The integrated crate retains the original test modules.
The unchanged tests remain the end-to-end comparison for complete
designs, including the count and depth limits.

The update 4 check recorded 168 vectors, 41 three-arm tests and the
same 41 tests in Node, with 157 targeted mutations refused. Both
targets certify 4,009 sites with 3,545 residual checks. The independent
sample covers 600 mutations, 40 per file. Of those, 583 failed the
replay and the 17 others have an equivalence argument in
mutation-survivors.tsv. Stock and integrated suites both passed 279
Forma tests, 205 dependent tests and the three explicitly enabled
operand limit tests. See [evidence.json](evidence.json).
