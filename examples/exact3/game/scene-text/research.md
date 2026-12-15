# Scene text study

## Canonical paths

The first slice scans three kinds of step in one pass and writes only into
a window no larger than the input. The returned length publishes the prefix.
Every allowed character is ASCII. The decimal index ceiling is the 64-bit
Rust host's usize maximum even when the kernel runs in Wasm. A 32-bit
native tool would need a different bound. The emitter preserves a single
zero after discarding leading zeros. Rust still owns file search and editing.

The oracle extracts paths from edit_tests.rs and adds byte, length and
overflow boundaries. Three-arm replay checks length and every successful
byte. The native comparison includes the full path refusal and one million
seeded paths. The baseline in oracle/bench.csv alternates two processes per
pair for seven pairs, each doing 100,000 passes over four paths, one refused.
The median was 17.91 ms for K and 55.00 ms for Rust, including allocation and
the native wrapper. Median process peaks were 2,244,608 and 2,310,144 bytes.
Rust builds a vector of owned strings. K writes a single buffer. This is a
small workload on a shared machine with no separate noise control. It gives
no evidence of whole-tool speed or suitability for shipping.

## Lexing

K advances by a validated UTF-8 scalar, tracks byte spans separately from
columns, and keeps an explicit signed delimiter depth. Every valid indentation
adds two spaces, making a single top width sufficient for dedent. A local arena
keeps faults ordered until the final token is written. The caller retries on
short destination. Vendored base snapshot 006 supplies scalar decoding,
encoding, hexadecimal digits and decimal padding. The unchanged private Rust
lexer is compiled with the matching reference types for differential testing.
Fixtures, generated lexical fragments and both development seeds compare
token order, positions, spans, string contents, fault positions and text.

## Comparison budgets and numbers

The near-name interface is incremental. K charges the candidate even if the
remaining budget is insufficient. The adapter stops pulling when K refuses
and holds the last winning string by reference. This matters for path
iterators that can contain a million entries. Rust still supplies the
iterator and the Cell containing the six state words between calls. The
distance row lives in a K arena. The Rust oracle exposes the remaining
credit for comparison after each query.

The number reader uses four u32 limbs. A later syntax error overrides an
earlier overflow. Decimal syntax accepts an arbitrarily large valid digit
sequence without converting its magnitude. These two helpers are local
because base_integer has a different width and separator grammar.

## Host and bake boundaries

The native tool's game build dependent is Lantern Isle. It reaches text
checking and baking in build/records.rs. The normal-edge test correctly
finds no runtime dependent. In the first overlay rustc could not find the
transitive bindings. With the dependency path present, all 211 tests ran
but rustdoc still failed to resolve the rlib. Passing the same encoded
flags to rustdoc fixed that failure. The overlay modifies only implementation
files in a scratch copy, retaining the original tests and Cargo manifests.

The K publication step issues lock, stage, assets, scene, Rust constants and
look output requests in order. The adapter still handles I/O errors, staging
details and the early publication development seed. The resident interface
returns cumulative frame ends after validating the entire header. Payload UTF-8
is checked independently for each field. The description envelope and look
digest use the game data port and the core content digest. The emission walk
uses K arenas for its explicit stack and child cursors. Rust resolves the
include names to indices before that walk. K receives encoded look rows and
does not yet own their transport encoding.
