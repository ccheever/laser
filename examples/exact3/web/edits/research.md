# Paint edit study

## Representation and ownership

The reference retains one CSS record per site or an
ambiguity marker, a set of readers per binding, and a dial-to-token map.
The K version stores ordered sparse pairs of site and payload handle.
It uses zero for ambiguity, keeps equal observations unique and never
resolves a conflict by taking the last value. K binary search returns
either a present offset or a complemented insertion point. Only the
preparation may grow this index. A paint patch replaces existing payloads.
K writes the complete text and range buffers. The adapter reserves
storage for each slot and drops displaced buffers. The design owner still pins the accepted Arc. Finishing an
insertion retires that baseline because binding numbers have moved.

For readers, rows arrive ordered by site. An arena indexed by binding
stores the last site seen, which deduplicates repeated declarations at
one site. K intersects this edge list with the proof bitmap and refuses
any unaccounted change. It compares raw code operands when string IDs are
stable. With different pools, it reads the plan owner's opcode layout
and compares string operands by content. It compares numbers by bytes,
including the sign bit of zero. K sorts string spans for the common
universe and charges each binding once against code-use counts. Repeated
uses left over must compare equal at their old offsets.

For the omitted foreground path, K checks source coordinates, declaration
and alias provenance, filters readers by dial, masks literal theme entries
and walks each node's two binding lists. It remembers the following old
binding for insertion before the next declaration. The serializer for a
range shift emits ordered text and numeric map events. The host passes
those events to the serializer building the containing design object.

## Plan requests and external owners

The plan loan contains the code, strings, binding shape, node ranges,
themes, slices, interactive looks, code uses and mode facts. K requests
operations over two fresh scratch drafts. It clears both code pools,
removes masked themes in descending order for an insertion, restores
node ranges and bindings or resets changed theme values and expressions.
The final operation selects encode or structure. Rust dispatches those
row writes to the borrowed plan representations and supplies the plan
codec outputs. K selects additional strings for the common universe
and compares the images. The proof checks the remaining code only after
table equality. An insertion maps either kind of failure to the same
public refusal.

The caller already has structured JSON. K supplies key names and parent
indices and receives value kinds, numbers and borrowed strings. This
preserves the difference between a missing selection and an explicit
null. No serde derive or second JSON parser runs in the adapter.
The omitted-color machine asks for a retained record, then a declaration.
The ordinary path checks the retained bytes and policy before asking for
a replacement. Returned flags carry presence, theming, root height and
pairing. The control path commits the paired flag before checking the
declaration wrapper, even when the second leaf must be skipped.

Design owns acceptance, reference counts and revision selection.
The adapter keeps the external Rust types used by the rest of web,
allocates backing slices, invokes sibling functions and translates
statuses to the original result types. Edit timing uses the existing
session owner for its clock and output. K provides stage labels, work
fields and counts. The test-only Seed hooks and assert_same remain
Rust test infrastructure. None of these scaffolding lines count as
ported source. No all-K end-to-end publication claim follows from the
native consumer tests.

## Dependencies and assembly

The order file lists the base text, radix, number and table units,
Contract syntax lexer, number and color modules, plan opcode layout and
motion transition parser. The two vendored base directories are checked
against the latest published snapshot, including all libm siblings.
The release join uses the same color source on every host. Its observable
result here is color admission. The run was on arm64 macOS.

The motion files are verbatim copies. oracle/motion.py checks that
vendor/motion/linked.lsrk contains the exact declarations reachable
from motion_transitions_parse. This avoids pulling in unrelated color
conversion bodies from a different snapshot. A single transition fits
eleven header numbers and up to 64 stop pairs. A second transition or
a parser refusal cannot qualify for the slider rule.

Local dependencies include the Contract lower part table and component
splitter, the trimmed slider stylesheet, the kernel shadow admission
grammar, a UTF-8 trim, checked append and a merge sort on string spans.
The shadow parser checks unitless zero before rounding, negative blur
after rounding and the eight-shadow limit. It requests unresolved color
spans from the enclosing style registry. The plan store, style registry,
mode evaluation and census remain sibling responsibilities.

## Authoring and validation

The sibling import check uses the frozen WebSpan and WebPaintUpdate.
The lead now assembles the Contract lexer from its original paths
and normalizes indentation. Removing the earlier tab-indented copies
left both the production source and the replay source byte-identical.
The original lexer inputs are listed in order. The lead's unmodified
build of embed and edits verified 2,491 sites with 1,558 residual checks
per target. Both builds exposed all 46 public edits functions and ten
embed functions. The lead wasm probe made 189 calls. The assembler at 7ed7c602a
handles the duplicate exact-num declarations. Its CSS dependency still
pulls the held styles printer into the wider join. See NOTES.md.

Update 5 compiled the joined code without unknown or duplicate symbols.
All dynamic byte comparisons go through checked windows. Tests cover
a nonzero UTF-8 offset, different contents of equal length, a short
window and an empty suffix. The i64 serialization checks keep both
signs of 4294967295, and exercise insufficient key and event buffers.
Private loan tests independently corrupt one bound at a time. Residual
Lean checks stay enabled. No fixed local needs an enlarged wasm stack.

The private capture module is added to a scratch copy. It calls the
unchanged Rust bodies and records rule sets, components, mode facts,
literal and provenance answers and plan projections. Range capture
includes replacements from the integration tests. Exact set membership
and cardinality are checked, while the parent set owns sort order.
The plan replay observes masks and binding IDs at the proof boundary.
The actual publication comparison, the entire app corpus and the edit
sequence are native integration evidence only. They are not represented
as full state traces under Pilot. This is why the test files carry no
rung credit. Native generation supplements those vectors with one million
cases each for shifts, literals, component splits, shadows and part admission.
The generator compares admissions for part values, not all generated CSS
bytes. The generated comparisons call the K shadow and transition parsers.
Only unresolved color names use the style registry.

The original mutation sample missed adjacent insertion, leading spaces
between colors, malformed reader IDs, equal theme values, slice mismatch
and missing mode reads. Additional oracle rows and private tests exercise
these cases. A later sample also missed insertion on an empty first line.
The added Contract and Forma cases distinguish refusal and a one-byte
shift. Sampling is limited. A kmutate refusal can include a compilation
failure. The additional semantic seeds separately require failing tests.

Each sample joins the copied sources with the committed vectors. The
range suite runs in full. For other files, declaration hashes locate the
changed function. The driver follows calls back to tests, then includes
their full dependencies. A baseline checks the unchanged copy first.
The previous compiler run encountered a test loan error during a sweep.
The corrected suite now includes a direct guard for token render policy.
The full check also seeds the exact token fault from the audit.
New cases cover missing source coordinates, a different applying file,
a short output buffer and independent corruption of three proof inputs.
Removing the decoder's zero-progress check at bytes.lsrk line 20 caused
a loop on malformed UTF-8. The mutation driver caps native CPU time at
60 seconds per process. That refusal took 229 seconds of wall time on Update 5.
The two equivalent mutations are explained in mutation-survivors.tsv.

## Failed checks and limitations

The reference and adapter disagree with the full-preparation assertion
at accepted.rs line 207. The observed CSS is `opacity:0;` and the
assertion expects `opacity:-0;`. The isolated changed-binding proof
does keep the sign bit. The full writer is outside this group.
Other web and routes failures include stale publication records, browser
tests and local socket use under the offline runner. The failure directory
contains the linked and stock output. Equal panic locations do not prove
that the two implementations share every internal cause.

During the bitmap rewrite the private proof test saw six slots where it
expected two changes. The adapter now reports the count of marked slots.
An intermediate corpus run also reported `node-style records differ`
on the feed fixed-shadow candidate at corpus.rs line 403. The final run
passed, as did 20 repeated trials of that input. The cause of the
intermediate mismatch remains uncertain. Earlier doctest linking lacked
the rustdoc --extern flag. Two routes fixtures assume the workspace target
directory exists even with an external Cargo target. The final runner
creates it under each scratch mirror.

No rung 3 claim follows from these runs. The signed-zero assertion remains
unchanged. The larger publication traces still have only native evidence.

## Baseline

Nine alternating pairs of 10,000 equivalent opacity edits gave a median
of 6,546,875 ns for Rust and 11,356,167 ns for K on this arm64 host. The
K path took 1.73 times as long. Both ran in one process with a peak
resident size of 2,441,216 bytes. This measures the native ABI and fresh
lexer scratch allocation on every K call. It does not isolate either
implementation's memory or predict end-to-end publication time. See
baseline.json for the individual pairs. The shared host was under load.
Rust batches ranged from 4.62 to 15.54 ms and K from 10.50 to 17.33 ms.

The intermediate failures and the lead join diagnostic are preserved
in oracle/failures/intermediate.txt. The integration negative control
deliberately disables K shifts. An original test observes eleven retained
style rows instead of one. Restoring the K library restores the expected
one row. The separate bypass build switches off one Rust-facing entry at a
time. The controls compare the captured rows with the stock harvest or
run original paint consumer tests. A bypass must change a row or fail
a test. Compilation failure is never accepted as a bypass detection.
