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

## Wider mutation checks

Run `tags/oracle/mutate.sh` at the crate root with the same environment
as check.sh. The first five files use the full three-arm driver. For
the three visitor files an additional Wasm driver runs all six families
that consume the attribute stream and syntax topology plus boundary
tests. Each copy compiles with Lean. The main check still requires
three-arm refusal of its seeded mutations and replays the entire suite
in optimized Wasm.

The lookup audit found a real prefix collision. At the pin the shortened
tag feMorpholo hashes into the probe chain for feMorphology. Requiring
both family and length prevents a false match. A separate capacity
case checks that a short style descriptor leaves the lent byte unchanged.
Spelling probes include the nonletter state separator, a last-byte
mismatch, the short-name filter and ambiguity inherited from an earlier
token. The length prefilter in the style loop duplicates the first guard
in the edit test. See [equivalent mutations](../mutation-survivors.tsv).

The validation audit found four omissions in 40 trials. Added a
minimum-size opaque row, duplicate scroll starts at different offsets,
the column fixed styles in every wrap case and separate invalid tag and
row streams. Each change also has a dedicated mutation in check.sh.
One extra tree mutation changed the binary search from lo < hi to
lo <= hi and stalled in Node for 169 seconds. The process was stopped
and logged separately in scratch/tree-m19-timeout.log. This was a
timeout, even if kmutate classifies the process exit as refusal.
The portable visitor driver now bounds the Node child to 30 seconds.

Tree trials added duplicate IDs, a one-slot output buffer and a check
that a refused output does not corrupt the first result. The fixed
position survivor is equivalent across all 31 fixed styles in the
pinned ROM. A use without children distinguishes an opaque use from
a transparent region in links. Separate invalid parent and child names
test both UTF-8 guards. The visitor subset passed all 23 portable tests.
The valued audit also prompted a four-byte non-reset and an invalid
expression kind. The two equivalent guards are in the aggregate TSV.

Do not use the first roles sample. The shared invalid-kind test changed
during that pass and the new alias conflict made mutated copies fail at
compile time. The next unchanged tables control also failed. A dedicated
three-word invalid triple avoids holding a read loan on the mutable
test array. The rerun uses portable replay of the full suite for tables
and the role cases plus private boundaries for roles. The ordinary
group check continues to use all three arms.

## Base 005 and syntax state lookup

The first tables pass found 30 survivors in 39 mutations, all changes
to descriptor range endpoints. A private invariant now checks every
ordinal against its stored family and all eight half-open intervals.
The role rerun found five survivors. Four have boundary probes covering
an overlength word, the unobserved offset in a non-string leaf and
a valid left arm before an invalid right arm. The remaining change skips
exactly 64 bytes. All 144 role keys have at most 19 bytes. Three role
mutations took at least 30 seconds and are excluded from the count of
ordinary refusals because they can stall the scan.

The syntax dependency has now landed. The cl_tags_state_offset helper
asks cs_state_of for the separator and returns the next index. No local
list of prefixes remains. The first control passed 227 three-arm tests
after the update. The original tag data and spelling tables are unchanged.

The base 005 rerun of the amended suite passed all 228 tests on
optimized native, sanitized native, Pilot and Wasm with 2,600 Rust
vectors. All 76 seeded mutations failed their replay. The aggregate
literal_sides_integration run includes these tag bodies in its 74 files.

## Generated comparisons on 2f0700f0

The fixed harvest passed 228 three-arm and 228 Wasm tests. Each of
the 76 edits failed a test. With the same release archive the seeded
driver compared a million cases per text entry in these families.

* Tag, attribute, rename and HTML payloads, paragraph and style tests
* Value admission, authored-value requirement, valued target and ordered rows
* Tag spelling and both attribute suggestion modes
* Role acceptance, failing expression location and message
* List and exclusion validation, flex container and multicolumn checks

The seed 0x5eed10812f07 generates spelling changes, whitespace, states,
nested conditional results, role lists and repeated attributes. The
length cases include 63, 64, 65, 255, 256 and 65,535 bytes. A separate
million invalid slices force the final byte to 255 and vary all leading
bytes. Eight raw calls rejected these, including role and row projection
with a malformed string. The generator prints the iteration and PRNG
state on a mismatch. The tree and link protocols still have fixed
fixtures and integration tests only.

The aggregate's base 006 tag check regenerated identical Rust answers.
Lean certified 877 of 1,507 sites. The default driver completed the
six generated families, 228 native three-arm tests, 228 portable
tests and all 76 targeted faults. The source hash in evidence.json
includes the changed base prefix.

The next generator uses a separate 0x7eef10812f07 stream to preserve
the six previous sequences. On one million generated class-free trees
it compares host recipient order and identities, the full link expression
and its span, and the binding request and result. The pinned link_color
method runs with recording services for fixed and compiled code. An
expression request can fail. The declarations of all prop types are
also checked exhaustively. The original captured vectors are unchanged.

Each of 22 scratch FFI bindings returned early in a separate run. All
22 runs failed a differential assertion after reaching their named bypass.
The check requires that every direct adapter call is in that set.
