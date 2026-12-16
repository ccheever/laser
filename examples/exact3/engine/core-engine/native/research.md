# Native projection study

## Spec encoding

The workload is 50,000 encodes of the same title, symbol and label with
embedded UTF-8 and delimiters. Compare optimized Rust format! with the
release K ABI. Alternate order over seven pairs after a warmup, check
the result bytes, print nanoseconds and buffer capacities. K reuses a
caller buffer. Rust returns a fresh String. Capacities are payload storage
only and exclude stack, allocation overhead and generated code. This is
a descriptive baseline on a shared host, with no parity claim.

Base snapshot 004 supplies byte validation and decimal prefix writing.
A single K encoder serves both private Rust formatters. A short output
leaves only unpublished scratch. A new call restarts at offset zero.

[Observed](baseline.txt) capacities were 64 Rust bytes and 36 K bytes.
The seven paired elapsed times varied enough that a full scene comparison
with allocation accounted for remains necessary. The [32 vectors](oracle/spec.txt)
include empty, multibyte and embedded NUL cases. The standalone Rust probe
extracts the two private functions verbatim and checks agreement.

## Dialog and tab publication

The first joined native and Wasm builds approved 973 sites each and
kept 747 runtime checks. Eight tests including six from unchanged schema
dependencies ran on all arms. The new checks exercise bad offsets and a
short buffer followed by retry. The projection owner loans 128 bytes per
input and result row plus child order, string bytes and explicit stacks.
These simple layouts trade space for visible order. We have no integrated
memory comparison. Source joins strip sibling imports in scratch because
the same loan crosses private functions and Wasm requires one source.
The schema snapshots provide trimming, ASCII role matching, symbol lookup,
header and gradient math. The dialog title selection keeps only the title
from the confirmation rule. Core-plan popover tests, alert parts and scene
command IDs are local because their runtime interfaces were absent.

## Navigation and native side rows

The first differential replay captured 17 dialog calls (including two
distinct bad positions and three UIKit refusals), 23 tab passes and 23
navigation passes from the pinned Rust bodies. It compares raw header
fields and exact variable bytes. Identical nav and tab packets share one
replay. On the first adapter run all 81 library tests and all 41 worker
tests passed when K supplied chrome, dialogs, menus and tabs. Rust still
owned retained node maps in that run.

The navigation shape walks a preorder copy using schema bars. Back selection
skips a hidden branch and any nested navigation entry. The collapse helper
implements the portion of exact-text whitespace needed here, including bidi
controls and zero-width spaces across segment breaks. Transfer borrows the
escape predicate and hex nibble from exact-location and compares directly
to the reject list. Decimal reading uses base snapshot 004. Field tokens,
dialog link facts and gesture decoding are local. The presentation selectors
delegate effects owned by the fields group. Their own row implementations
are outside this group. No host callback runs during traversal.

The first two mutation survivors exposed untested AppKit invocation and
descriptor alignment paths. Both now fail their focused tests. A bounded
sample of mutations leaves substantial uncertainty about unexercised paths.

## Differential coverage and retained state

The final harness copies the pinned source into scratch, wraps the
original publication bodies there to log borrowed input rows and calls
the original bodies for expected output. The three native test cases
remain verbatim. The harness adds six versions of a two-route Contract
and a private side probe. The second harvest matched all four JSONL
files byte for byte. It recorded 23 navigation and 23 tab calls
(8 and 9 distinct packets), 17 dialog calls, 8 gestures and 57 drops.
The drop probe includes negative zero, decimal overflow, subnormals,
nonfinite values, malformed coordinates and a seeded coordinate. It
compares the four raw number fields and refusal. Other checks cover
policy, item count and rejection. It does not compare the whole
foreign Value allocation. The gesture probe includes escaped quotes,
UTF-8 and an incomplete escape.

The initial adapter kept payloads in typed Rust cells. In K,
ce_native_retain and ce_native_find implement a sorted vector with
stable slots and a free suffix. Each mutation validates the inverse
permutation. It can replace a row at capacity and reject insertion
without modifying state. Edits are linear in table size. The live Rust
index uses balanced trees. Reverse lookups for the first matching ID
also scan the rows. A long list or dense menu with repeated lookups
could regress substantially. The encoding benchmark does not time
these choices.

New tests check deleting node zero, duplicate replacement, a full
table, reuse, corruption, command and ID deltas, and a retained dialog
ancestor. After adding delta support the seeded mutation in entries
changed. It replaced a guard's disjunction with a conjunction and
survived. The tests now pass short and misaligned edit loans, a
mismatched node and a sentinel slot. The seeded audit samples one
fault per local implementation file, plus two independent encoder
faults. This gives no exhaustive mutation guarantee.

## Completion on K 378c10b8

Retained state now consists of a slot index and the K payload format
in NOTES.md. The adapter lends contiguous buffers. K owns the byte
offsets, child IDs, entry liveness and allocation within the buffers.
It preserves child order across partial edits and distinguishes a
replacement with zero children. Publication resolves child IDs against
the final sorted rows. This permits a parent edit before the child
exists. The replay packs and reattaches each captured navigation and
dialog row, compares relocated strings by bytes and checks child order.
Reader-only columns stay outside the retained row.

Integer lift pixels round directly to f32. Dividing the magnitude into
a retained significand, first discarded bit and a flag for any further
ones avoids double rounding through f64. The tests include a midpoint
plus one, both directions of ties to even, the minimum i64, signed zero
and NaN by class. The presentation row orders nine actions. A second
join checks this sequence with K implementations from fields.

The silent-result audit found a dynamic byte comparison. The packet
reader now checks the length and compares each byte. Tests include a
mismatch in the last byte, short descriptors and a truncated body.
The encoder replay emits literal needles. The join rejects duplicate
declarations. The group has no arena or i64 slice. The arithmetic
scale is a typed f32 local. The only engine entry in SILENT-FINDINGS
was paint/inset.lsrk, already using a typed local at this merge.

One sampled transfer fault allowed an empty suffix after x-exact/.
The new Rust probe adds seven wires times three events. They include
the exact prefix, a one-byte suffix, a shorter prefix, a wrong prefix
and missing or empty fields. In total the Rust harness yields 128
calls. After deduplicating navigation and tabs only, the 99 replay
cases, 18 private tests and six vendor
tests run together. A separate 33 tests cover the two encoders and
invalid input. The Wasm build initially failed its Lean gate on the
nested child lookup despite all 123 three-arm tests passing. Binding
the length alone did not fix it. Passing the length and start to two
separate checked loops allowed certification.

## Integration limits

The reference fails to compile the contract target with E0063. The
fixture includes a Links initializer older than the clipboard field.
The ordinary adapter package test reports the same failure. The lead's
fixture generator is copied unchanged for a separate scratch run.
An unmodified full package pass remains unavailable. The code used
here targets exact_native and exact_typography. It does not establish
coverage of every product, AppKit, image or scene admission configuration.
A private test covers the AppKit popover branch. Foreign property
lifetimes, allocation faults when copying Text and actual scene table
writes require the shared reader and projection owners. The subsequent independent review covered only these five files.

## Shared assembly at 95645d51d

The lead's assembler deduplicates exact source bytes. Its schema common
and base snapshot 002 differ from this group's snapshots. The join list
uses the lead's base text, number, types and common declarations once,
plus the newer radix writer and the schema modules that are missing.
Location files have two-space indentation. Mixing those directly with
tabbed sources failed at K line 3481. The lead join includes the five
required functions with indentation normalized. Standalone builds keep
the original dependencies and normalize only the scratch join.

The older common helpers use the absence sentinel for a short copy.
Native now checks the gesture byte capacity directly and maps a short
photo or symbol write to a capacity refusal. The standalone and lead
joins exercise short and exact writes. The 42-file lead join with
paint, engine and native passed verification and release compilation.
It approved 1,902 sites, retained 1,417 runtime checks and passed 17
tests on all three builds. The full integration manifest had the same
32 distinct verification diagnostics with native removed. These include
missing EaReplyEpoch, CeWriter and route_hinge and a ce_valid slice
type mismatch. The other groups are outside this lane's edit scope.

At d45a2a5d3 the paint and engine join passed 21 tests and the fields
join passed nine. The full assembly and the assembly without native
both yielded the same 41 distinct messages. This was a historical failure.

The independent Rust oracle target failed on the unmodified reference
and in the scratch diagnostic. Three tests panic in mirror.rs:176 with
an empty root vector. Two need lake, which is absent. The Laser Lean
checker is a separate executable and verified both K targets. The
diagnostic runs all integration test targets using the generated
external fixture. The native views count is included in that total.

## Independent audit and compiler Update 3

The reviewer confirmed all five files on 57ddbe47c and found three
surviving mutations and one adapter panic. A missing child was treated
like an invalid node index even in a subtree never visited by the
original publisher. The fixed K resolver preserves the child order and
places the absent offset in the gap. A live node numbered zero has a
nonzero offset. Malformed row order is still an error.

The wider first pass accepted 24 of 60 mutations. Two were equivalent.
In the menu check a missing part and an invalid submenu each gave the
same error. Only the valid flat menu made success depend on the part
guard. The audit response identifies the other inputs and results.
Mutation sampling cannot establish correctness of every branch.

The native join uses text from base 006, including Unicode 18, and
keeps the earlier field, decimal and radix dependencies. Updating
compiler literal rounding removed the old gradient promotion. The
generated native C uses 2.00000000000000000e0f in all three divisions.
The check uses Rust gradient outputs for corners, zeros, subnormals
and overflow, with NaN equality by class.

The generated input probe runs against original Rust functions and
generated ABI bindings in the same scratch package. It compares
numeric fields of accepted drops, extracted gesture bytes, parsed
route keys, autofill traits, dialog choices and alert parts. It
does not compare the allocation layout of foreign scene tables.
The fixed packets still run independently on every K target.

## Second independent audit and compiler Update 4

The second review found no different answer on its own inputs. Its
eight surviving changes exposed a gap between replaying many scenes
and reaching a particular branch. For example, random 64-bit pixels
almost never round up to a new exponent. The tests now step across
the midpoint before 2^61. A bitwise OR loses a carry when the old
exponent already has its low bit set. An asymmetric pushed key also
makes the word order visible. The eight deliberately changed programs
all failed their own named tests on the first rerun.

The generated publication probes use a reader held by a real tab
application. The navigation inputs name children of the same live
parent. A duplicate, a single non-scroll node and a valid scroll node
exercise three different outcomes with the same selector. The adapter
formats the text using the detail handle from K. Comparing the entire
Rust result checks both the tag and the handle. Tab cases change the
scene texts and the presented outlet and compare published rows.

The ordinary typography scene has no colour scope columns. Selecting
scene-admission.rs also requires selecting its two extra fields in the
generated exhaustive visitor. The first compile reported E0027 for
titles and scopes. The generated run now selects both in scratch.
The source and adapter colour routines run with the same PaintInputs.
Direct constructors in the scratch column module build retained values
for the real drop-policy reader. The suite restores all these inputs
before harvesting and running the original Rust tests. A lock protects
the edited tree if a diagnostic and the default runner overlap.

The carrier checks the framed input size before allocating text. Its
limit counts the length words and pool prefix. The Rust transfer output
limit counts only concatenated bytes. The check proves the adapter
reports the transfer error at its capacity boundary with synthetic
lengths. It does not allocate multi-gigabyte strings or establish
equivalence for a payload fitting u32 whose framed inputs exceed it.

The combined K assembly changes as the lead adds providers. Its report
now includes a hash of the joined source so a count difference can be
traced to a changed input. The standalone counts changed on both targets
with the base and schema refresh. The native group has nine additional
approved checks and two additional residual checks. The encoder gained
three approvals. The new shared schema capacity guard checks the
destination range before copying. Runtime bounds checks stay enabled.

## Compiler Update 5

The supplied compiler changed to 91ed8193 while the update 4 Rust
integration was running. Both standalone libraries were byte-identical
between these builds. Native64 and Wasm had unchanged verification
counts on these modules. The compiler source tree matched the new pin
after the integration branch reached 513a16a27.

The measured paint, engine and native source changed during this run.
The assembly grew from 70 files at 0b618a2e6 to 72 at 513a16a27 with
image and plan providers. That 72-file assembly had 5,204 approved and
2,393 residual checks. At 7ed7c602af the engine image and dependency
sources changed again. The new 72-file assembly had 5,334 approved and
2,427 residual checks. All three assemblies passed 44 tests each and
the fields comparison passed all 13 tests each time. The join evidence
includes the assembled source digest to distinguish these revisions.
