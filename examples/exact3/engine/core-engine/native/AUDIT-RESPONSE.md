# Native audit response

## Round 2 at 3b5476346

The second review confirmed the three complete and two replayed files at
rung 2. It reported eleven gaps and no wrong K answer on its inputs.
The corrections keep the same five rows and the same shared layouts.

### Findings 1 to 4. Eight surviving changes

The following tests run as part of the native and Wasm replay.
`oracle/audit.py` also changes one expression at a time in a scratch
copy, follows the named test's calls and requires that particular test
to fail. The mutation sweep independently replays the affected tests
and vectors for five samples in each implementation file.

| Finding | Mutation | K test suffix | Inputs and expected results |
| --- | --- | --- | --- |
| 1 | X2 | carry | The integer below the midpoint rounds to 0x5dffffff. The midpoint and 2^61 minus one round to 0x5e000000. Tests also cover the negative value and powers 41, 43, 47 and 53. |
| 2 | X4 | scroll_names | A named descendant without scrolling returns 11 and the selector handle. Making it scrollable returns the node. |
| 2 | X12 | scroll_names | Two live matches return 10 and the selector handle. Hiding the second from the reader leaves one match. |
| 3 | X5 | last_stop | With 15 stops both final words are zero. With 16 the light and dark ramps preserve distinct final words. |
| 3 | X6 | arabic_mark | U+061C survives while the leading space collapses. U+061D preserves the following space. |
| 3 | X7 | password | Mixed-case Password gives content 11 and secure 1. A textarea suppresses both. |
| 3 | X10 | section | Bare section- before email returns 6. A one-character suffix admits content 37. |
| 4 | X3 | key_order | A key with unequal high and low halves matches only in its original order. |

### Finding 5. Differential inputs and refusals

The original six comparisons run alongside eight new ones. The check
constructs real retained columns in a scratch copy of exact-core.
It runs the original drop and drag publishers and the adapter on the
same values. Cases include a missing policy, type mismatch, a non-text
rejection list, URI-encoded payloads on separate lines, drag leave,
file/name pairs, picture presence, ground and lifted dimensions.
The additional valid drop wires keep these paths reachable even when
the random number parser rejects the first wire.

Integer pixels are compared directly with Rust's i64 to f32 cast.
Float pixels compare NaNs by class and other results by bits.
The two Rust length-prefixed encoders and K receive the same triples.
Whitespace comparisons use exact_text's collapse_normal with bidi
controls, zero-width spaces, line breaks and embedded zeroes.
The field comparison calls the adapter's field_result and compares
the entire public error against autocomplete and the scene token readers.

Navigation and tab comparisons run in the reader epoch of the tab
fixture. Generated sibling names, selector matches, mode and pushed
keys exercise both scroll refusals and successful chrome publication.
The tab publisher varies titles, outlet values and the cover policy.
The check compares the emitted maps including strings, counts both
presence and omission, and requires a million iterations of each loop.
The reference keeps its original publisher bodies.

### Finding 6. Colour scopes

The generated comparison uses the pin's admission scene table and
enables its two additional fields in the scratch scene visitor. It takes the original and adapter record_colour_scope
functions without the outer build gate. It compares the actual scope
maps for absent paint, inherited and unknown schemes, light and dark
schemes, automatic colours and independent light/dark pairs for accent
and caret. The check restores the scene and property sources before
running the stock package and integrated adapter.

### Findings 7 and 8. Vendored sources

All four base files match snapshot 006. The inventory prints the latest
matching snapshot of each file and requires equality with the newest
snapshot and the published module. The Unicode regeneration still runs.
I refreshed common and rom from kernel/schema. The row helper already
matches kernel/schema/build/rows.lsrk. The check compares all eleven
schema files and both location files byte for byte.

### Finding 9. Evidence

Commit f0a9df6bc records the full rerun with compiler Update 4.
Update 5 then arrived during integration. The full check collects its
own verification counts, compiler digest, test totals, generated cases,
mutation results and integrated failures. The lead assembly uses the
sibling sources available at verification time. [REPORT.md](REPORT.md)
records the merge, host differences and gates that remain blocked.

### Finding 10. Capacity

The adapter checks both the four-byte length header and cumulative pool
size before appending text. It checks node and edge counts before
narrowing. Drag publication propagates the public error
`link transfer exceeds scene capacity`. The void drop publisher stops
on a packing or ABI failure. The unit test `packet_capacity` exercises
the exact limit, one past the limit and machine-size overflow using the
same reservation check without allocating four GiB. The K representation
still requires its framed pool and each loan to fit a u32 length.

### Finding 11. Consumer copies

At 49a000de2 each of host/linux, engine/origin and explore-engine has
nine matching modules and three older ones. [NOTES.md](NOTES.md)
requests a coordinated refresh of navigation, packet and payload.
These other directories are outside the assigned write scope. The
removed-child reference, K test and adapter regression exercise the
current producer. At 0b618a2e6 host/linux includes the fix. Only the
export of ce_native_collapse differs there. The two other consumers
still need all three files.

## Round 1 at 57ddbe47c

The audit reviewed five paths at 57ddbe47c. This response covers the same
paths. The implementation and regression suite are in this group.
[Evidence](evidence.json) records the commands and actual counts.

### 1. Three surviving mutations

The default check and `./check.sh mutations` now inject the three
reported changes separately. Each must fail its named test under
`laser test`. A build error or an unrelated failure cannot satisfy
this check.

| Audit fault | Input and result | Test |
| --- | --- | --- |
| M1 | A live draggable item accepts both signs of zero and the smallest positive radius. A negative subnormal and infinity suppress the lift shape. | test_ce_native_lift_limits |
| M3 | A mounted child accepts `title`. The same row with `Title` returns tag 9 and the offending property handle. | test_ce_native_alert_part |
| M7 | The smallest negative z flips a nonzero angle. Both signed zeros and the smallest positive z preserve the original angle. | test_ce_native_axis_sign |

The original sample covered one fault per file. I ran five in each of
12 implementation files. The first pass accepted 24. The table shows
the gaps that led to new tests. Each mutation worker joins declarations
from its own copy and follows calls to the affected vector replays and
private tests. The encoder uses the committed Rust formatter vectors.
The separate full replay also exercises the unchanged group together.

| Implementation | Additional checks |
| --- | --- |
| dialogs | Pressed, ordinary and destructive button styles. Traversal at and beyond the visit budget. |
| entries | Linked and unlinked dialog properties, with and without context. A complete one-row packet and a truncated packet. |
| field | Accepted capitalization, keyboard, return key and autofill tokens, invalid token errors and offending span. |
| native_menus | A pressed submenu opener, absent and present bar openers and the part flag on a valid flat menu. A nested menu originally hid the last fault behind a second refusal. |
| navigation | First possible role or href handle, omitted and replaced child lists and segment breaks beside a zero-width space. |
| payload | Held and excluded columns, each short output loan, mismatched key, tag and row length. |
| presentation | A nonplanar axis and zero width or height versus a positive subnormal. |
| retained | Duplicate keys on an otherwise valid slot permutation. |
| tab_bar | A visible child supplies badge and title. Hiding it drops the badge and selects the fallback title. |
| transfer | Files separated by LF, with and without a terminal LF, and bare CR. |

Two changes preserve the result. The [ledger](mutation-survivors.tsv)
identifies them by file, line and operator. The byte writer returns
SC_SHORT at the exact end of the destination. The digit writer cannot
return zero. The runner rejects an unlisted survivor, an unused ledger
entry, a timeout or a failed unmutated copy. This remains a sample.

### 2. Gradient rounding

Compiler 2f0700f0 fixes the literal promotion in Update 3. I kept
gradient.lsrk byte-identical to the shared schema and verified that the
three emitted divisions use a float divisor with the C suffix `f`.
The check compares sc_line directly with exact_schema::gradient::line
for subnormals, signed zeros, large values, maximum finite inputs and
both corner modes. It compares NaNs by class and other results by bits.

### 3. Child removed before parent update

I first added the audit packet with node 10 and child 99. Before the fix
test_ce_native_removed_child failed on all three arms, with Pilot returning
Ok(0) and both native runs returning zero. K now maps unresolved child
IDs to the reserved zero row. Navigation skips those positions. It still
resolves later siblings, and the other projections reject zero child
offsets. Unsorted node rows still fail. The adapter propagates malformed
packet errors to its caller instead of asserting.

The tests cover IDs below and above the live range and a live sibling
between them. The Rust probe publishes after removing 99 from an
unrelated subtree in the original implementation. The adapter probe
repeats that edit against K. Both require successful publication and
empty chrome tables. Neither probe edits the assigned Rust tests.

### 4. Evidence and execution

The first round used compiler Update 3, rustc 1.100.1 and the lead and fields
sources at aa1a78cb3. The runner measures the join sizes, Lean sites,
Rust results and K test counts. [REPORT.md](REPORT.md) gives the
results for this host and distinguishes the stock and diagnostic runs.
The lead now provides SC_SHORT, so the temporary declaration and its
join entry are gone.

The skip control temporarily returns default values from every generated
native ABI entry in scratch. All three assigned Rust cases must run
against the restored library in the regular suite. Skipping K must
produce actual test failures. The comparison harness also runs one
million seeded inputs per entry for drop wires, gesture datasets,
autocomplete, navigation keys, dialog settings and alert parts. It
compares results and refusals, with separate long-input and invalid-byte
checks. The adapter uses no serde decoder. The K stage reads committed
K and vectors without requiring the Rust checkout.

### 5. Shared coverage and sources

The lead removed the five duplicate rows before this merge. I recorded
the original overlap and the resolution in [NOTES.md](NOTES.md). The
inventory check reads the lead and sibling ledgers and rejects any new
overlap. The three complete and two replayed rows retain rung 2. No
partial or untouched path remains in this assignment.

I refreshed vendor/base/text.lsrk from base snapshot 006. The check
compares its bytes with the snapshot and the canonical file, then
regenerates the four Unicode tables with the pinned Rust toolchain and
checks the committed constants. Vendor files are dependencies and do
not add Rust coverage. The lead selects shared providers for its join.
