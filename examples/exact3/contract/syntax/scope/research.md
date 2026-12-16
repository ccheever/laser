# Contract syntax scope study

The observed first slice uses clock.rs inline test sources and additional
keyword spellings. Rust supplies the changed value or quoted refusal.
The K decision passed 16 comparisons on all three arms. Removing the
local-shadow check failed. The enclosing walk and text edits were still
outside the slice. See evidence.json and oracle/clock.txt.

For the baseline use repeated resolution of the same declared clock in
a component. Measure optimized Rust and the full K adapter alternately
after warmup, including projection and output. Record raw elapsed times
and process peak RSS separately. This establishes no replacement claim.

The staged clock walk uses the walk group's child cursor and binding IDs.
An initial combined attribute loop failed Lean cutpoint checking. Moving
the single attribute decision to a helper retained its checks and passed.
With only clock replaced, the scratch Rust adapter passed 167 syntax and
78 contract-types tests. This run does not exercise all public paths.

K now uses one ordered row agenda for summary and the older collecting
walk. The summary keeps members separate and omits synthetic locals.
Reversing only the newly appended range preserves callback order.
Replacing summary in addition to the clock passed the same 245 tests.
The unchanged motion dependencies are in vendor/motion. oracle/vendor.py
selects the private definitions needed by Slots::take, fill and is_easing.
The syntax join cannot include the other motion operations because they
depend on the motion engine, its ABI exports and its own module graph.

The first differential of 13,086 File values disagreed on two inputs.
At input 11548, offset 1359, Rust summary.called started with "Note"
and the K result also included "FolderItem". Input 11549 had the same
difference. The legacy call collector includes inline data initializers
but summary.rs omits them. The K agenda now skips DataDecl only in
summary mode. Both cases stay in the harvested comparison.

The corrected native differential matched the original crate on the 13,086
trees yielded by 13,142 lexer inputs. In the first automated replay the
summary fixture differed by one line in three vectors. The initial text
extraction had removed the leading newline of Rust's raw string. The
final generator retains it. Before replacing those vectors, I checked
that incrementing just the line cell of each Span reproduced the entire
difference.

After the integration merge the pin changed to 3214567e. All 184 initial
replays passed in the three-arm runner. The mutation control then hit
"Lean cutpoint check failed" in the replay's two decoding loops under
a checked library build. Separate byte and cell readers now build.
The first 20-fault sample refused 12 and accepted eight. Added a long
quoted name, the original clock cases through rescope, unknown attributes,
conditional nesting and direct checks for binding capacity, refusal logs,
ordered map collisions and roster suppression. The same 20 were then
refused. See oracle/mutations.tsv. This is a sample from the full fault
space. No exhaustive mutation result is claimed.

## Evidence and limits

The audit replay contains 17 clock decisions, 82 packed document
cases, 88 role cases and 12 private checks. Optimized
native, ASan/UBSan with forced checks and Pilot passed the same 199
tests. Node replayed the 170 document and role cases through wasm32.
The standalone library has 1,263 Lean-approved and 532 residual sites.
The lex, tree, members, walk and scope graph has 2,726 approved and
1,522 residual on each target. The remaining sites keep their checks.
A separate full syntax join checked 136 sources with zero diagnostics.

The seeded generator compared one million role sequences natively
against the unchanged Rust motion module. For the native File comparison
the harness instruments the lexer boundary in a disposable copy, then
uses stock raw partial parsing on each distinct captured input and
source ID. It does not reconstruct the caller's line and column offset.
Of 13,142 inputs, 56 yielded no File and therefore no scope probe.
The two 205,132,385-byte outputs matched. Sets are sorted before
comparison. Command visits, errors, edits, missing names and refusal
logs keep their order. The 139 extra result lines cover loader queries,
caller predicates, templates, route screens and other constructed cases.

Each of the ten generated runtime entry points was bypassed separately
in scratch. Each bypass failed a probe or changed output. The clean
wrapper then passed 167 syntax tests and 78 contract-types tests.
This exercises the assigned group only. The decoder still relies on
the existing Rust tree containers, caller callbacks and sibling parser.
The packed replay checks selected fields. The larger native comparison
also checks the full Rust debug representation of the edited files.
It does not prove equivalence for all constructed syntax values.

The K traversal uses arena stacks. The adapter projects recursively and
therefore still depends on Rust stack depth. The loader lends a flat
table. K uses linear equality searches on UTF-8 bytes for names and
set membership and insertion order when rebuilding sorted maps. Large
sets and reversed maps can cost quadratic time. A roster query replays
the traversal with the saved answer prefix. Capacity refusal discards
an unpublished attempt. Replaying a fresh attempt keeps the callback
history and avoids duplicate calls. The test decoder uses a fixed array
because the compiler lacks mutable slice loans from Arena[u32].

## Pre-audit changes

Compiler update 7 selected 3214567e. The syntax group had no entry in
the shared silent findings. The selected numeric code converts its
operands to f32 before arithmetic and contains no untyped f32 literal
operations. The four files vendored by the lead match snapshot 007.
The standalone join requires no Rust source. The check writes evidence
only into the scratch directory. The checked-in copy is published
separately. The checks use Cargo JSON artifact paths and no lane path.
The archive test ran on Linux x86-64. macOS arm64 remains untested.
A second cold build with RUST_TREE unset used fresh output and cache
directories. Its native library, standalone wasm32 and graph wasm32
were byte-identical to those built for the full check.

The adapter previously attempted to convert a Rust loader unit index
directly to u32. A legal index above that limit would panic. A per-loan
handle map now preserves identity across the whole usize range. K
continues to choose the matching owner. The probes include 2^32 - 2,
2^32 - 1, 2^32 and usize::MAX. Rust wire growth checks use both
endpoints, with exact-limit, past-limit and overflowing addition cases.
K tests exercise absent text, exhausted output and internal work
storage, retries, ordered composite map keys, binding frame closure,
and scheduler branches for atom, type, app and enum rows. The first
version of the dispatch and frame tests failed on all three builds
because I gave arena_new an element count. Its budget is in bytes.
Correcting the two budgets made both tests pass.

The wider sweep tried five faults in each production file. The first
run refused 32 of 50. The 18 survivors included an early style return,
unclosed bindings, omitted work, a dropped rekey, unchecked capacity,
a missing child in a template clock and a rejected screen request.
The added tests refused those same edits, including three in private
motion helpers. The TSV records the actual final faults. This sample
leaves untested mutations, including other errors in the vendored
number conversion. The vendored dependencies receive no coverage rows.

In addition to the million grammar-generated motion inputs, a second
million cases compared raw role loans, status names and clock
decisions. They included 417,171 invalid UTF-8 inputs and 186,459
quoted-clock errors. A third million compared stock and adapted
rescope and clock resolution on changing attributes in a File. The
182,172,768 bytes agreed and included 4,228 ambiguous animations and
12,435 quoted-clock errors. The generator varies text, control bytes,
computed values, names, delimiters and whitespace within one component.
It does not generate arbitrary File graphs or exercise all map sizes.

## Baseline

bench.json records five alternating pairs after one warm-up pair. Each
process clones a parsed component and resolves its local timeline P
10,000 times. It excludes parsing from elapsed time and includes Rust
projection, copying and conversion in the adapted samples. Median
elapsed times were 15.67 ms for stock and 56.97 ms for adapted. The
median paired time ratio was 3.59. Peak process RSS was 3,932,160 bytes
on both sides in every recorded pair, measured with GNU time on Linux.
That does not distinguish allocator costs. The host was shared and
sample times varied substantially. These results apply to this single
workload. No speed or memory advantage was observed.
