# Native audit response

The audit reviewed five paths at 57ddbe47c. This response covers the same
paths. The implementation and regression suite are in this group.
[Evidence](evidence.json) records the commands and actual counts.

## 1. Three surviving mutations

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

## 2. Gradient rounding

Compiler 2f0700f0 fixes the literal promotion in Update 3. I kept
gradient.lsrk byte-identical to the shared schema and verified that the
three emitted divisions use a float divisor with the C suffix `f`.
The check compares sc_line directly with exact_schema::gradient::line
for subnormals, signed zeros, large values, maximum finite inputs and
both corner modes. It compares NaNs by class and other results by bits.

## 3. Child removed before parent update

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

## 4. Evidence and execution

The rerun uses compiler Update 3, rustc 1.100.1 and the lead and fields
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

## 5. Shared coverage and sources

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
