# Semantic checker

Use `./check/check.sh harvest` to record the Rust probes and
`./check/check.sh audit` for the independent K mutation sample.
The group check is under construction.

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
