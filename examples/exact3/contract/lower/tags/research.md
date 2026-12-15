# Literal dispatch and spelling

At fa6a2bcc the original build script lists 96 tag keys, 380 ordinary
attributes, 170 old names and 30 HTML spellings. The separate Rust capture
found the same keys. Three old names intentionally produce no replacement.
The committed K ROM contains literal payloads, offsets and a 2,048-slot
open-addressed index. It needs no Rust code generation. The hash alone
cannot select a key. K compares family, length and bytes. The table includes
the eight extra image hint and active-state keys and shares the plain
style table with foundation.

The spelling search traverses admitted keys. For each it tests one
insertion, deletion, replacement or adjacent transposition at the first
mismatch. This keeps the inserted alphabet constraint, ASCII guard and
ambiguity across tokens without allocating every rejected string.
Roles scan ASCII whitespace twice only when a suggestion matters.
The literal result visitor flattens ternary and match arms and let
bodies in a slice. The caller owns allocation of the ABI representation,
original expression identities and return buffers. K owns traversal,
target selection, text, byte publication, order and capacity refusal.

Local projections pending dependency APIs include state_of's five prefixes,
the active and image hint target literals, prop kinds, concrete ARIA
vocabulary, shorthand row lists and the result-literal classification.
The production modules contain no Rust calls. Tests cover the literal
tables exhaustively and sample edited spellings. This leaves risk for
new syntax variants, schema changes and combinations of malformed inputs.
The first mutation driver selected a repeated substring in foundation.
Scoping replacement to the tag source fixed the selector.

The timing workload is tag lookup on every admitted tag and a miss per
tag. Alternate Rust and K first across twelve pairs, compare full payload
checksums and include a Rust control. Report peak process RSS. The ratio
of median paired times is descriptive only. Shipping stays on Rust.

## Validation and traversal

The attribute stream preserves duplicates. A first match decides wrap
and list refusals. A last match decides display, effective position and
href. The Rust oracle runs the original private visitors. Class-free
transform fixtures use a receiver that asserts the input has no class.
They use Rust's real overflow implementation. The adapter calls the real
class and overflow dependencies and passes the resulting projections.
K derives effective position and scrolling, follows parent links through
regions, stops at a definite panel, resolves literal and dynamic IDs,
and emits unique recipient keys. It checks link descendants and requests
the fixed or conditional binding. The caller still owns code generation,
physical storage and Rust AST reconstruction.

The initial tree replay failed host case 17. An unrelated scroller and
a selected sibling had the same span and instance. Rust publishes that
key once. The replay had demanded the first node with the key, even if
unselected. It now compares every published key field in order, preserves
the count and checks that only elements are returned. The duplicate-key
case remains in the fixture. The full tree run passed all 224 tests on
three arms and Wasm. Lean retained 455 of 1,075 checks. Splitting the
preview traversal from sibling marking resolved the failed cutpoint.

In [24 paired samples](oracle/bench.csv), each arm handled 196,608
matched names and misses per pair with identical checksums over complete
descriptors. The median K/Rust time ratio was 2.97 and Rust/Rust was
1.00. Peak process RSS was 1,536 KiB. Both used one reusable output
array. This includes two ABI crossings for a K hit and Rust conversion
to the same bytes. It excludes plan assembly, contention control and any
measurement of the independent memory footprint. Mutation jobs ran
during sampling. The shared host and small sample limit inference.
Reproduce with `./tags/check.sh bench` at the crate root.
