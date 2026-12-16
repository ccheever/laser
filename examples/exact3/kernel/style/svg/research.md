# SVG presentation and geometry

[observed] The first build refused the reserved parameter name
out with LSR0002. Naming the slice dst worked. Grouping rows
and cmds under one edit left the second slice read-only. The
verifier reported LSR0105 at svg_parse_d and a failed Lean
cutpoint in function 623. Giving each parameter its own edit
cleared both diagnostics.

[observed] The first isolated Cargo run could not find ks_observe
in the gradient reference. The scratch driver now installs the
same observation code as the group comparison. The initial view
box example passed a slice of four-element arrays to a writer
expecting words (E0308). Borrowing the contents of the option
fixed that build.

[observed] At seed 495158 the first eleven comparisons each
ran a million inputs. The stock tree accepted 90,198 lengths,
106,343 scalar attributes, 161,493 lists, 134,596 origins,
25,452 paint orders, 79,628 dash lists, 111,166 paints,
67,729 markers, 101,765 filter lists, 16,775 view boxes and
22,476 motion paths. The run also compared a million random
shapes and normalized diagonals. All 1,338 initial fixed records
matched through the overlay. All 56 focused tests passed in
native O3, forced ASan with UBSan, Pilot and Node Wasm.
The path prefix, whole path and point readers were added next.

[observed] The length and filter sweeps initially left seven
changes. The 63-test control passed after adding the direct
probes. Reapplying each change caught the four non-equivalent
ones. In particular the malformed bytes 31 20 80 can look like
a trimmed 1 without the UTF-8 check. Changing the even dash
writer to make a second copy left the reported count alone
but overwrote the caller's untouched suffix. An unknown filter
with no argument and an invalid byte inside a local URL expose
the other two changes.

[observed] After adding the direct path APIs, the generated
run at the same seed reproduced the earlier counts. For a
million inputs each, Rust returned 46,540 nonempty prefixes,
22,476 complete paths and 81,729 nonempty point lists. The
integrated overlay matched all 1,605 fixed records, including a
manually constructed calculation origin and paint orders with
different separators. All 74 focused tests passed on native
O3, forced ASan with UBSan, Pilot and Node Wasm.

[observed] The six sweeps tried 231 changes. The first replay
caught 218. Of the 13 survivors, the new cases caught seven on
reapplication. See mutation-survivors.tsv for the remaining six.
Both occurrences of the sharp-corner guard failed individually
with a positive radius on one axis and zero on the other. The
75 focused tests including this final probe passed on native
O3, ASan with UBSan, Pilot and Node Wasm. The separate production
build without Rust produced a 963,224-byte native archive and
a 987,516-byte Wasm.

[observed] The separate run at seed 451078 compared a million
typed arrays, a million typed origins and a million filter strings.
Rust returned 545,697 nonempty patterns and accepted 535,506
filters. All coordinates, pattern values and filter arguments
matched by bits or NaN class, and the CSS comparisons matched.

[observed] The svg group check on 9d7587d8 compared
20,340 fixed records and 72,000,000 generated inputs across entries.
All 850 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 66 seeded changes
and distinguished all 172 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 4,410 approved and 1,826 residual
sites. Wasm had 4,410 approved and 1,826 residual sites.

[observed] All 19 SVG bindings were reached and individually
distinguished. The million diagonal square roots agreed with the
platform. For the arc calls, platform math differed from libm by
at most one ULP on 8,361 sines, 2,652 cosines, 21 hypotenuses,
5,634 tangents and 1,770 inverse cosines. Square roots and ceilings
agreed. Only the libm comparison supplies expected values.

[observed] The clean source-only build at 093c6e748 matched
the joined source, archive and Wasm byte for byte. The repository
checks passed including 22 issue format cases, 1,840 references
and 299 LLPs.

## Viewport projection

[observed] Using the private IntrinsicSize::ALL constant first
failed the stock harness with E0624. Naming MinContent directly
fixed the harness. The Rust output retained all 1,605 earlier
records as an exact prefix and added 368 records including all 326
PropIds. The platform and libm square roots agreed for all 38
inputs. On compiler 3214567e all 92 focused tests passed on O3,
ASan with UBSan, Pilot and Node Wasm. Lean discharged 336 sites
and retained 501 in that Wasm replay. The integrated status and
coverage promotion await a combined run.

[observed] On 3214567e the initial viewport sweep rejected 39 changes
and accepted one which evaluated every Percent as Calc. The existing
percentage projections supplied zero in the unused offset, so the two
calculations agreed. The separate mutation probe in
[percent.lsrk](oracle/percent.lsrk) supplies 9 in that field. It
expects 30 for 25% of 120 and 39 for Calc with that same offset.
All 93 tests passed in the unmodified probe. The seeded change then
failed only test_ks_svg_percentage_payload. The 92 tests in the joined
SVG check remain a separate count.

## Transform origin values

[observed] Stock Rust produced 1,982 vectors, retaining the 1,973 earlier
cases. All 93 tests passed under O3, sanitizers and Pilot. The first
sweep caught 34 of 37 changes. Two compare an already excluded tag.
The third allowed tag 10 with finite input. Added a probe for that case.
The initial focused benchmark lacked KsBlockTactic, ks_trim_start and
ks_space (LSR0102). Selecting position_try before computing its provider
dependencies resolved these errors.

## Filter serialization

[observed] The URL serializer in cssparser 0.37 uses a trailing
space on every hexadecimal escape and short escapes for parentheses,
quotes and backslash. K handles those bytes directly. Rust supplied
1,994 records including a fragment covering all ASCII bytes and
both modes of a manually constructed nonfinite list. The 95 K
tests passed in the three native and interpreter arms. The first
benchmark used wait4 from Python and inherited a 40,550,400-byte
high-water mark. Discarded that memory measurement. The replacement
uses the system time tool in a separate process.

## Paint and fallback

[observed] Stock Rust produced 2,023 records. All 97 tests passed on
the three builds. For paint and drop shadows the authored color service
supplies a ColorValue or a miss. K falls through to the colors group's
plain parser and uses the shared packed table. An absent marker and a
present empty marker differ. The appearance service is invoked only
after K selects the receiver. The filter writer sweep found a malformed
tail accepted when the six-word stride guard was removed. A new probe
checks one complete row plus a dangling word.

## Node geometry

[observed] Stock Rust produced 2,063 vectors and all 100 K tests
passed. K requests the exact source fields in evaluation order and
resolves optional radii after substitution. A literal negative radius
becomes absent. A negative calculation becomes zero. The optional K
snapshot query uses the comparison pool and existing calculation
evaluator. The overlay borrows the style owner's Dimension methods.
The SVG provider adapter files for transform and view box are copied
from the Exact3 svg-parse group. The shared provider selector pulls
whole declarations from the style vendor snapshot.

## Combined library

[observed] The lead's dependency ledger stopped the group run before
compilation with KeyError for the StyleValue cells row. The focused
driver adapts environment/oracle/standalone.py, using the same full
production build and the SVG-only Rust overlay. The first run verified
both architectures and matched 2,082 integrated records before a
KeyError for vectors. The driver had read the count before recording
the libm stock comparison. Moved that read after the harvest.
