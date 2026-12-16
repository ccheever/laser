# Computed styles and observations

## Scope and dependencies

The reference is the test configuration of exact-layout-corpus at the
pin in [evidence.json](evidence.json). I kept both source rows partial.
The public K calls are listed in the [interface](README.md). K owns
selection, serialization, normalization, comparison, observation order,
tree construction for the controls and the decision to refuse or publish.
A loan lasts one call. The caller allocates and releases backing arrays.
A retry restarts with a new draft. The adapter retains the immutable
property names for the lifetime of the static Rust callback table.

The lead's [provider inventory](../NEEDS.md) describes the missing live
style interface. The available layout API holds IDs and byte blocks.
The typed transport in oracle/fields.rs packs the real BoxStyle and
TextStyle into a single word tape. K now resolves used line height from
a five-word field containing the presence and raw value of a fixed height,
the presence and bits of a unitless number, and the font size bits.
A number takes precedence. K widens both factors before multiplication
and uses the unmodified layout/unit types and library for saturation
with truncation. An absent value or a NaN product yields normal.

The ratio's Debug spelling is the input the reference itself uses. The adapter also reads the private percentage
words by name from Debug and uses the public parser to construct the
typed result. That dependency on the pin's Debug form is fragile. No
layout-dependent pointer casts cross the ABI.

The production join uses unmodified base snapshot 007 fields, cursor,
number, text and libm/integral. The local helpers in decimal.lsrk,
projection.lsrk and tracks.lsrk supply the subset of typed style reading
absent from the shared layout API. The remaining corpus copies are styles'
name table and engine overflow primitives. The group now imports the
lead's reader table, nodes, properties, declarations, keys, pages and session
directly. The base table supplies the shared key map. The full gate
compares vendored files with their owners by content. The original Rust tests and JSON vector recorder stay in the
harness. No production computation reads Rust sources at build time.

## How the read works

A row number identifies both a name and a reader. The two occurrences
of align-items, for example, can read different fields. The 57 box and
15 text IDs map to length-prefixed payloads. One callback can read
display in a style with an unprintable width. The whole engine call
must fail on that width. The same distinction applies to broken ratios
and nested grid lengths.

A prefix encoding and a caller-lent pending-child stack replace recursion
over minmax pairs. Explicit tracks precede repeated tracks in Rust's
evaluation order, even when the repeat is printed first. The rendering
loop defers the first repeat refusal until it has checked the explicit
list. The native test checks the panic message for two malformed lengths
in one template. The portable test checks both failing offsets. Counted
repetition emits its first body separately so the remaining count fits
u32 even at 2^32 empty bodies. For oversize data the adapter lends 1 MiB windows.
The K repeat continuation stores the absolute byte offset, mode,
nesting depth, count parser, source range and resume position in nine
u64 words. This also handles a body split across many loans. Only the
caller owns the final String. A million comparisons exercise the same
entry with tiny windows. For agreement, K finds words on UTF-8 boundaries
and reduces long decimal tokens to 800 significant digits, a sticky
digit and a decimal exponent. This retains more significant digits
than any binary64 halfway value needs. K compares suffix bytes in
parts. The host retains string slices and coordinates the two streams.

Large grids lend leaf and delimiter events to the K writer. Rust retains
the typed traversal stack and assembles the three sections around K's
insertion point. Wide disagreements similarly use K's agreement and
separator operations, with the original spans appended by Rust.

Rust searches fixed decimals from zero to 17 places and parses each
candidate. The parser normalizes trailing zeroes. This leaves one
shortest spelling for a nonzero normalized coefficient. Additional
places can only tighten the rounding interval. K compares that spelling
against the scaled binary significand with multiword integers, including
the half-unit tie and parity. It uses the base integer power operation.
The width lookup, exact and binary payloads, and both ordered diagnostic
forms are K operations. The caller invokes arbitrary test writers.

Browser batches lend spans with a sentinel length for a missing value.
K reads each companion when the corresponding border is reached. A
short batch reports the first missing index. Numeric agreement follows
the reference's lowercase exponent grammar, UTF-8 whitespace and
asymmetric tolerance. Repeat parsing distinguishes the two syntax
panics and preserves nonnumeric counts.

## Observation boundaries

A breadth-first list of child counts is enough for K to schedule the
preorder walk and identify each parent. The overlay supplies the
viewport and calls Node::computed for each scheduled pair. K renders
the result and compares the common prefix of observed and rendered
rows. The declaration control emits a root and empty child. The scroll
controls cover both directions, reverse flows and wraps, both overflow
policies and 44 threshold trees. The direction check accepts either a
known rule or the bits from an arbitrary writer callback.

The recorder gives a copy of the original observation functions a
deterministic reply in place of Browser. The live overlay keeps its
browser calls and test bodies. This checks normalization, tree order,
diagnostics and extent arithmetic on supplied replies. It leaves all
18 ignored browser cases unverified. The unmodified browser driver
stopped at its missing pinned Ahem font prerequisite.

## Evidence and misses

The 1,086 observations include 29 agreement pairs, 212 typed fields, 24 decimal cases,
30 percentage controls, 86 declaration trees, 76 scroll trees, three
direction rules, 144 diagnostics and the string and numeric probes.
The full run included 22 additional K tests on optimized native,
sanitizer, Pilot and Node Wasm. All 1,108 passed on each arm.
The native differential adds one million cases each for agreement,
repeat expansion, browser values, aspect ratios, used line heights, border measurements,
binary percentages and UTF-8 suffix classification. Of 20,000 authored
decimal probes, both sides refused 13,792. All 131,072 exact and
binary u16 widths agreed. Complete row lists agreed on 1,771 generated
nodes and 64 projected declaration samples.

The native check corrupts one generated binding result at a time,
requires that the changed value reach the public adapter call, then
requires failure when the call substitutes the unmodified Rust answer.
All 19 public entries and three additional page paths refused the bypass. The session probe uses the spawn
opcode as its expected value. Separate pipe comparisons check the
provider against the original Browser on three actual replies. The first control corruption changed
an unused payload and produced `assertion left != right failed: bypass
control`. Targeting the display tag exercised a real output. An earlier
declaration check stopped at `unknown fixed string` for the named grid
`[edge] 24px [middle] 60px`. The overlay now lends the original static
string and checks the published bytes before reconstructing the node.

The seeded suite requires an executed failing test for every mutation.
An empty single repetition first let a count-one error through. A
nonempty case now catches it. The additional [kmutate sample](oracle/mutation-sample.tsv)
covers four sites per implementation file, rerunning affected files
after changes. Survivors prompted checks for truncated fr payloads,
both grid separators, invalid UTF-8 labels and invalid direction bits.
The last missed capacity case has exactly 21 bytes for the prefix and
first auto track. Its rerun refused all four track mutations.
The [run index](oracle/mutation-runs.json) gives the compiler pin,
source and joined K, compressed vectors, test helper, all joined inputs,
driver hashes, sample row digest and failing test names. The full gate
checks every current input through the new page_walk.lsrk sample.
The 12 unchanged implementation files retain their earlier samples
from commit 8466ec430c. The verifier reconstructs that original
translation unit from unchanged K, excluding the new module and its
lead import. It checks the original replay and vector files and uses
the earlier hashes for three changed drivers. Their current hashes,
the page tests and the whole current join are mandatory for the
new sample. See [the audit response](AUDIT-RESPONSE.md) for the earlier
counts and exclusions. The full gate now exercises 44 targeted faults,
including page publication, link, handle and continuation changes.

The observation sweep also prompted short workspace checks, an empty
payload at the exact end of a slice and the explicit session stop case.
One out-of-range lookup mutant looped until interrupted. Filling unused
directory entries with invalid IDs exposes that access immediately.
The fresh rerun refused it. See evidence.json for the regenerated Lean counts.

The paired Cargo result in [the report](REPORT.md) blocks rung 3.
The real consumer only includes the lead's box page. Joined native
and Wasm builds used 194 distinct sources from 16 groups and imported
all 34 shared records. This proves link compatibility and record access.
It cannot validate browser I/O or live layout provider behavior.

## Authoring and performance

Each editable slice needs its own edit marker. Grouping stack and ends
after one marker left ends read-only. A nested signed-to-unsigned cast
of the literal -20 was rejected, so the boundary test uses its raw word
0xffffffec. See the [blocker log](BLOCKERS.md) for reproductions.

The workload takes seven agreement pairs from the reference test after
repeat expansion. Each process warms up on 35,000 calls, then times the
same count and checks 15,000 agreements. The [seven alternating pairs](bench.json)
had medians of 10,836,046 ns for K and 15,629,271 ns for Rust. Both
median peak resident sizes were 11,796,480 bytes. This includes process
startup memory and the Rust caller. The shared machine produced a wide
timing spread. This is a baseline for agreement only. I made no claim
of allocation parity, end-to-end speed or readiness to replace Rust.


## Shared observation modules

The merged standalone library first failed with LSR0102 for
`base_map_bytes`. The lead's new keys dependency required the unmodified
snapshot 007 table module in the group manifest. For a copied mutation
tree the driver resolves the same shared modules relative to the corpus
root so that internal arena calls stay private on Wasm.

The page adapter serializes child counts and typed property kinds
from borrowed Rust nodes in breadth-first order. The default loan
holds 64 nodes. The new K module calls the lead's lc_prop_set and
lc_page_properties, then reserves the node and child range with
lc_page_node. IDs and spans are global row counts. The page retains
local handles into the typed provider. Repeated kinds have one sorted
index entry. Direct Node literals can present repetitions or an
unsorted list, so K preserves the original application order as well.

K freezes the directory in caller storage, reopens the parent row
and links its edges with lc_page_link after all node pages have been
published. Requests for style computation carry node and parent IDs
and the property loan range. Parent and slot fields persist across
calls. Rust holds the directory and resolves each request through
Node::computed. That function reads the element and properties only.
Neither text nor child contents are inputs to this style computation.
The earlier packed count and text interface still checks UTF-8 spans.
A K continuation with u64 cursors takes over beyond shared row limits.

The native generator checks one million small directories against
a Rust preorder traversal. It checks the requested property positions,
parent and row IDs and completion. The typed differential covers 1,771
generated nodes, 64 declaration samples and a branching 166-node tree
with page sizes from one to 167. The 32 adapter cases include raw
duplicate kinds, inherited text and the wide path. The K replay tests
global bases near u32::MAX and child and parent IDs above it with
small page storage. No test allocates billions of rows.

The declaration index groups 256 keys at a time. Stable bottom-up
merges give O(n log n) key comparisons after local replacement.
Equal runs publish the last input. Above 4,096 entries or 1 MiB of
keys Rust retains the sorted runs and merges according to segmented
key decisions in K. The index was compared with Rust BTreeMap on one million generated inputs,
including last-write replacement. The original collector lives in an
ignored test whose body stays unchanged. Inputs are supplied spellings
and full six-word payload descriptors from the styles transport.

A scratch Browser overlay sends real spawn, write, line, close and wait
results back through the shared session. A child process supplied a
valid reply, invalid JSON and EOF. All three outcomes matched Rust.
The first mock exited before the last request and could race a broken
pipe against EOF. It now reads that request before exiting. None of
these checks depends on Chrome. Pinned rendering still needs the font.


## Shared computed readers

The adapter packs raw fields in provider order. K derives both index
banks, validates the requested input and delegates column assignment
and border companion lookup to the shared readers. The Rust constant
ROWS is a table of forwarding closures whose bodies always invoke K.
The immutable labels come from names.lsrk. K verifies the backing bytes
and produces their end offsets on each call to names. This removes
both host caches. A complete default style and all 76 label offsets are
checked against recorded Rust values. A truncated input ending just
before the last length word now rejects the surviving guard mutation.

The width writer inserts an LcProperty into the shared table, looks
up its published value and computes the normalized decimal. Rust
passes K's spelling to the public constructor and supplies defaults.
The probes compare the raw bits of every binary result for all u16
inputs. Additional style probes cover both zeros, subnormals,
the largest positive finite value, infinities and NaN, including either
term of a ratio. Rust and K compare rendered bytes or the original panic
for these fields.
