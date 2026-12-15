# Style programs and drafts

Run `./style/check.sh` with the environment in the [core
README](../README.md). The optional `mutate` argument runs kmutate.
The implementation imports the schema and typography work from fonts
and the integer encoders from storage.

## Ownership

The session holds rule and subscription arenas. A CoreStyleIr names
two immutable spans. Compilation validates first, sorts stable indices
by specificity and order, and builds the inverse index in input order.
The ordinal in a subscription is relative to that program. Decode and
compile rewind both arena tails on failure. The caller publishes the
program only on success and keeps its backing storage alive for all
sites that name it. The wire reader checks the inverse in both
directions before allocating a decoded record.

Selector flags and attribute rows belong to an instance. A selector
update compares only the affected conjunctions and delays publication
until the edit succeeds. Inline declarations are sorted by property.
The cascade reads rules before inline declarations. Custom property
edges walk a private stack with a path index per live winner. A cycle
invalidates each of its own winners before any outer fallback runs.

A style draft uses 232 words plus a token arena. The first 24 words
include the text start, author and inheritance bits. The rest are four
words per ordinary box property through the last margin side. This
direct indexing costs more space than the packed Rust box. The caller
must discard a refused draft and its tokens. Extension ids set the high
bit of the 16-bit token key. Only the low half inherits wholesale.
Font-relative lengths are deferred until the winning font is known.
A host can supply a calculated font as an environment triple. The
adapter asks the product evaluator for a missing winner and retries
with its binary32 answer and dependency bits.

## Evidence boundaries

The harness builds the pristine release crate for public methods.
A private probe adds observation code to a scratch copy of its source.
It calls the original selector, inline, paint and compute methods
with the Cargo-generated font schema. K compares field words, token
order, inheritance changes, paint and refusals on all three native
builds. Portable tests run again on Wasm. They exclude arena operations.

The Rust overlay replaces the style program, admission, length, border,
token resolution and computation paths. Rust retains the live session,
site sharing and storage of materialized results, event delivery,
the product font evaluator and the allocator used to test Rust
allocation refusal. Its layout driver still schedules remounts and
restyles. The K event and inheritance tests therefore have separate
differential evidence. The two full table seeds and descriptor vectors
in shipped_ir.rs are also exercised by the storage group.

The native generator uses seed 0x75eeb04b and composes one to four
rules from the Rust corpus with regenerated order and inverse entries.
It changes tags, flags, lengths, properties, subscription bytes and
ceilings. Each public decode mode sees 1,048,576 arguments. For each
successful input K must reconstruct exactly the bytes from the Rust
encoder. Float payloads are wire words. A NaN used as a scale is
tested for rejection, with no expectation about arithmetic NaN bits.
