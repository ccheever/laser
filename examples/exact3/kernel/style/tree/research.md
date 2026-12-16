# Tree observations

## Lead run before the shared import changes

The previous group evidence came from the root check
on 463ab86fdb. All 53 focused tests passed and all 222 seeded
tree changes failed. The shared replay passed 1,800 tests per
arm, including Wasm. The 741 public records and 1,114,112
session results matched. The integrated suites passed 153 style
and 30 dependent SVG tests. The combined omission check detected
317 skipped bindings, including all four calls to the shared
relative provider. That provider now supplies masked copy plans,
unit and factor comparisons, pixel spelling and resolved row
requests. It leaves typed value conversion, comparison handles
and ownership of the Rust carriers with the other providers.
The u32 graph limits and borrowed reader constraints remain.

## Graph and ownership

[observed] Replacing the HashMap with a K table let the same owner
choose slot identity, parent links and edge storage. The first child
word is a count. Replacing a nonempty list compacts later words and
fixes their offsets. This costs a pass over the nodes and the tail
of the edge array. Repeated changes near the front can be quadratic.
Recreating a parent clears its list without detaching the old
children. Explicit replacement detaches only children that still
point back to that parent.

[observed] With seed 67ab0921d51d2c19 the native generator compared
1,000,000 edits with an unmodified StyleTree. It includes unknown
roots, missing children, ID zero, u32::MAX, reuse and repeats. Rust
accepted 631,969 edits and refused 368,031. It checks the affected
view after each edit and all candidate IDs, roots and traversal
every nineteenth step. Of a million separate property comparisons
11,531 matched. The wide case uses 2,048 nodes and 65,537 children.
The generator orders edges to avoid cycles. It compares the graph
and its requests. It does not compare a million typed cascades.

[observed] A child can be missing from preorder yet still produce
a panic when the caller advances child_nodes. A subprocess records
the exact panic payload. A failed batch also leaves earlier edits
visible and skips relative resolution. A subsequent empty batch
resolves them. A prior clone keeps its own state. These probes run
on the stock crate and again after replacing the graph.

[observed] A typed slice of KsStyleNode worked across the ABI but
a local FixedArray could not lend a mutable slice of records to
the K replay. The graph now uses two words per node and projects
the shared record for readers. A one-element KsRect array also
lacked a variable-length take. The segment equality helper accepts
explicit lengths for replay, with the ABI passing the slice lengths.
The initial graph replay hit a Lean cutpoint in ks_tt_graph with
133 of 366 sites approved. Extracting ks_tt_kids for the inner
copy loop allowed the Wasm verification to finish.

[observed] The final three kmutate sweeps on 335a4d45 seeded 120
faults. The first pass refused 107 with no timeouts. Twelve more
failed on added cases for exact buffer boundaries, inconsistent
state and the relative order array's unwritten tail. Reruns covered
every matching operator where a line had several. One change to
the growth comparison only assigns a value to itself. See the
[sweeps](oracle/sweeps.tsv) and [reason](mutation-survivors.tsv).
An earlier topology sweep exposed a missing check of occupied edge
words for an empty child list. The replay now checks that count.

[limitation] At most 2,147,483,647 node slots fit in the two-word
representation. Growth past a u32 slice produces action 12. The
adapter cannot project such a graph. A length-only probe exercises
that refusal without a multi-gigabyte allocation. The generated
graph never reached this limit. A cycle reachable from a root can
make preorder nonterminating in the reference and is outside the
finite walk comparison. Debug of a tree exposes the new graph and
different private fields. Rust still owns the typed control tables,
lazy initializers, closure calls, unit evaluation and payload writes.

[observed] The first full tree check was interrupted during
the combined replay. On the restart fault_local.lsrk returned
0 with 32 passes. Changing mode < 2 to mode <= 2 is equivalent
because mode 2 already returns whenever own is true. The
deterministic fault now excludes computed local reads by using
mode < 1. It must fail a test with an authored local row.

[observed] On 3214567e the stock tree emitted 50 more records
across the web and neutral columns and the four combinations of
local and document insets. The full 470 records matched in the
runtime overlay. Skipping each of the 21 tree bindings in turn
changed the result or failed the example. The focused replay ran
35 tests on optimized native, ASan and UBSan, Pilot and Wasm.
The Wasm build reported 376 of 598 Lean sites approved. All 22 new
targeted faults were detected. The first sweep of starts.lsrk found
a missing test for a nonmatching group role. The private state test
now checks the case-sensitive RadioGroup spelling.

[observed] The first overlay replacement left a detached comment
and rustc failed with E0584, “found a documentation comment that
doesn't document anything”. Include the preceding documentation
in the replaced range. The focused test initially used the reserved
name out and unavailable as_f32. The compiler reported LSR0002 and
LSR0102. The fixture now uses a float counter and an output buffer.

[observed] The header, tab bar, segmented, web control and neutral
control templates at this pin contain constant values. K stores the
metric values, role IDs and StyleId bits in initial.lsrk. Template 4
gets the selected schema weight and the column's optional leading,
including the iOS root-size calculation from the lengths provider.
The Rust overlay materializes each requested typed field and caches
the resulting carrier. It no longer constructs the templates.

The stock example compared the complete sets of supplied IDs and
their row values for nine platform starts, plus all eleven named
styles at six columns and three root sizes. It checks the empty
written mask and empty relative table. For mask-only rows it checks
the mask, leaving values to the schema defaults. The 207 additional
records brought the focused comparison to 677. All 44 tests passed
on native O3, native ASan and UBSan, Pilot and Node. The Wasm build
reported 440 of 675 Lean sites approved. All 677 records matched the
instrumented overlay. Its 22 required bindings each changed the result
or caused a failure when skipped.
All sixteen targeted mutations of the initial templates were detected.

On the later sweep the new start-role test caught the lone surviving
change. Across topology, walk, cascade, starts and initial, 199 of 200
changes were detected. The other change is the same capacity assignment
already recorded in mutation-survivors.tsv.

A cursor using an imported record now owns front and back state
on the K side. It preserves lazy errors and repeated child IDs.
The query example added 60 records for interleaved cursor directions,
inherited color schemes and font references. Native O3, ASan and
UBSan and Pilot passed 48 tests. The instrumented adapter matched
all 737 stock records.

The query replay passed 48 Node tests, with 456 of 724 Wasm
Lean sites approved. Every one of the 25 tree binding omissions
caused a difference. All ten targeted query faults and 40 generated
query mutations were detected. The six tree sweeps total 240 seeds,
239 detections and one equivalent change. These focused results
are independent of the combined check.

## Settings and transfer

At the next step one K record owns both root and scale. The generated
ABI passes a mutable settings record and four document mask words.
The default FontSize bit is removed at 16 px. The explicit document
test sets both valid and invalid values, returns to the default,
and checks both the effective font and a resolved device pixel after
every call. Two source masks check whether an inherited color is
copied. The private test also walks all 256 mask positions, dirty
output and short and overlong buffers. Search distinguishes a hit
that continues from a hit that ends the query.

The first incremental adapter comparison printed “adapter 737 False”
because it compared the previous 737-record binary with a new 749-line
fixture. The old 737 lines matched the old reference byte for byte.
Grouping the ten settings events into one stateful trace and rebuilding
both binaries produced identical 740-record outputs. All 49 focused
tests passed on optimized native, ASan and UBSan, Pilot and Node.
Wasm Lean approved 504 of 792 sites. All 28 omitted bindings and
13 targeted mutations were detected. The document sweep refused
40 of 40. Total for seven modules is 279 detections and one equivalent
change out of 280.

## Full public projections and snapshots

The first generated client passed the stock parser a mixture including
percentages for FontSize. It stopped at “WrongKind { style: FontSize,
expected: "nonnegative number" }”. The success generator now uses em
and rem expressions accepted by the stock setter. It also supplies
named styles, masks, written bits, control kinds, roles, navigation
keys and shorthand flags. The clone and original use different roots.
Every eleventh session changes parentage and adds an absent child.
Run the same source with both libraries and compare complete streams
before retaining a digest. On both the seven-module and ten-module
adapters, 1,114,112 public queries matched 35,471,575 stock bytes.
The SHA-256 was
`57a3b9fd17f82087f920e9440a3c8c42a70f8ff194c8c746603c37c70a905912`.

The selection module searches template IDs in K. Numeric leading
and weight change values while leaving the supplied IDs invariant.
All seven targeted selection changes were detected. The 31-site
sweep detected 25, leaving six equivalent changes explained in
mutation-survivors.tsv. The cache now requests single cells from a
synchronized table. Earlier adapters materialized every schema row
on the first read. The new snapshot copies only the live prefixes
and rehashes every node ID in a fresh half-full table. The adapter
matched all 740 records and detected all 30 omitted tree bindings.
The separate shared client passed five tests on native O3, ASan
and UBSan, Pilot and Wasm with 230 of 314 Lean sites approved.

A snapshot refusal comparison first failed with LSR0010, “mixing
operator precedence classes requires explicit parentheses”. The
shift now has explicit parentheses. The replay with a conditional
clone on the last graph edit then failed the Wasm gate at 488/891.
“tree_replay.ks_tt_graph (function 59), declared on K line 785:
Lean cutpoint check failed. Function not proved. See the loop on
K line 795.” The new ks_tt_versions checks the original and clone
after every operation. All 52 focused tests passed on the three
native arms and Node, with 578 of 890 Wasm sites approved.

## Page state

The environment now lives in KsEnv with a typed segment backing
and a separate optional store for each of eight payload kinds.
The page fixture projects all 1,024 combinations of the two cell
rules and eight optional values. It supplies a control family in
UTF-8, segment counts that disagree with the shape, a page root
distinct from the document, and two zeros with opposite signs.
The clone retains the old grid and sign. Stock and the adapter
matched 741 records. All 31 required tree bindings were called.
Skipping any one changed the output or failed the example.

Two trials of an empty KsRect window failed with LSR0107 on
`take` and LSR0102 on a zero-length FixedArray. An internal helper
now accepts checked prefix lengths. The first targeted change
from 255 to 254 in the column mask survived because all previously
checked column counts were even. The grid test now also iterates
over every u8 width and complementary height. The first cache
and snapshot sweeps left two unchecked refusal fields and two
exact-length comparisons. The replay now checks every refusal
field and clones each graph from full and exact-sized buffers.

All 53 focused tests passed on native O3, ASan and UBSan, Pilot and
Wasm. The Wasm build reported 630 of 963 sites approved. The two
earlier joined runs stopped with a steering interruption during
the integrated examples and the document mutations respectively.
Neither produced a completed report.

The repeated targeted run caught all 24 changes, including every
field of an empty cache request and each of the three exact-size
snapshot bounds. The cache sweep left one equivalent high-bit
test. See mutation-survivors.tsv. The snapshot sweep has no
remaining differences. The public page adapter matched the same
35,471,575 bytes over all 4,352 sessions as the earlier versions.

The page sweep caught 39 of 40. One change made a default inset
nonzero. The replay now checks every field of the default environment.
All four single-inset changes failed and the 53 positive controls
still passed on native O3, ASan and UBSan, Pilot and Node. The Wasm
proof retained 333 sites and approved 630. Eleven production sweeps
covered 431 seeds. Eight equivalent changes are listed separately.

## Earlier joined check on 3214567e

The tree run matched 41,000 fixed records across the joined library,
including 741 for this group. All 1,764 tests passed on optimized
native, ASan and UBSan, Pilot and Wasm. Lean approved 7,178 sites
and retained 3,066 on each library target. The replay detected all
222 tree mutations. The integrated clients detected all 313 omitted
bindings and matched 1,114,112 public tree queries in 4,352 sessions.
Both stock and integrated suites passed 153 style tests and 30 tests
in exact-svg-file. The tree run only seeds this group's faults.
The whole-crate flag stays false.

This run started at eebc8a3f98. Its replay includes the tests through
e0a52301a0. The numeric provider added NumAction during the run.
K-only rebuilds on either side of the vendor update at d731e088e3
gave identical native archive and Wasm bytes. The source digest in
the report belongs to the earlier input.

The graph owns growth and live prefixes. Its u32 slice limit remains.
The adapter still holds typed properties, styles and synchronized
cache cells, calls into the relative-unit provider and lends a live
Rust row to a capturing reader. The tests check emitted values and
failure order. They do not demonstrate K ownership of those payloads,
a wider native backing or identical private Debug formatting.

## Retained row trial

[observed] The stock Rust example reproduced the earlier 741 vectors.
The joined waiting ledger failed with `KeyError: ('StyleValue',
'kernel/style/src/style/cells.rs')` before compilation. Calling the
production join and workspace helpers directly reached Rust E0061 at
env.rs:659 and cells.rs:70. The environment overlay passed two arguments
to the new single-argument calc projection. The local adapter drops the
obsolete argument only in the temporary overlay. Both calls expect the
input tree in preorder. No dependency source in the checkout changed.

[observed] An [early diagnostic](oracle/early-chain.json) before the
retained projection had a 593.93% increase in paired median chain
time. That run matched 741 examples but omitted the source digest.
It prompted a closer look at calls across the boundary. The tree
previously made a cross-language round trip for
each ancestor and then re-read properties for each candidate. The
new numeric row stores the masks, web and neutral candidates, typed
font selectors and three child or parent predicates. The graph links
stay live so reparenting, missing children and resets do not invalidate
a cached decision. The color table uses the existing shared provider.
A node mutation republishes its projection immediately. A subsequent
unknown ID cannot hide earlier successful operations. Registry holds
remain with the typed style carrier.

[observed] The 42 new color examples compare a grandparent at wire
ID zero, column changes, a late navigation key, reset and clone
restoration. All 783 stock records matched the integrated release
example. The private checks also exercise all mask bits, late child
creation, malformed storage and the second pass for bare styles.
The focused native library built with Lean. The first K test draft
had a stray colon after a renamed edit argument and failed with
“unexpected : in expression”. All five retained tests passed after
removing that colon.

[observed] The benchmark compares nine rounds of the shared CSS
fallback workload and a 32-node chain. The latter builds, clones,
walks and releases 1,000 trees per sample after 50 warmups. Each
visit reads the inherited text color, source and author flag.
[Raw timings and RSS](oracle/first-chain.json) show a paired median of −32.95%
for the chain and −15.19% for fallback. Median chain RSS was 3 MiB
for both processes. This includes the typed adapters. Scheduling
noise and the narrow tree shape preclude a general performance claim.

## Composition

[observed] The first integrated projection run passed the 153 style
and 30 SVG tests. All 30 adapter omissions and 240 targeted changes
were detected. The initial resolve sweep exposed a case missing from
the focused replay. Checking only set and written together let a
reader confuse them. The replay now follows an explicit unset to
the parent and compares the entire false result against zero.

The new composition stage computes the whole inherited source
snapshot in one K call. It uses shared/props.lsrk and clones the
staging words into the output only on success. The typed clone
retains its own written mask. The reference checks include an empty
fallback and an inherited text color. Private checks exercise
publication and rollback, all 256 requests at once, an overridden
local row and a sparse document source. The first hand-built test
file omitted the existing ks_tree_copy and got LSR0102. Including
it through the regular source selection fixed the test build.

For the second measurement the same chain also requests a computed
style snapshot at each node, comparing the returned mask and color
to the individual color read. Keep both runs separate. Neither
controls for other writers' changes or machine load.

[observed] In the [second benchmark](oracle/pre-shared-chain.json) the chain took
107.19 ms in stock Rust and 102.05 ms integrated, measured as separate
medians. Median paired change was −0.86%. The second through eighth
ordered changes spanned −14.91% to +2.68%. Repeating the stock binary
as a control gave −0.75%, spanning −7.01% to +15.87% on the same rule.
With nine independent continuous pairs those order statistics would
give 96.1% coverage for a median. Shared load may correlate samples.
Peak RSS medians were 3 MiB each. For CSS fallback the paired change
was −13.01% (−41.14% to −11.00%), with peak RSS rising from 1.5 to
2.25 MiB. That workload measures the joined library and exercises no
tree traversal. The chain result leaves performance parity unresolved.

[observed] The projection adds a fixed row, color tag and payload per
node alongside the typed carriers. The plan uses 520 u64 words on
each side of the ABI plus 256 local ID bytes in K. The output holds
handles into live stores. It does not extend their lifetimes. Whole
process RSS cannot isolate the cost of those arrays or count drops.

[observed] The first composition sweep missed three meaningful changes.
With an empty request the loop did no work, so a bad origin or truncated
node buffer could pass unchecked. The new private test verifies refusal
and an unchanged sentinel. A document source with no corresponding local
row distinguishes the node-only mask guard. The final [sampled changes](oracle/pre-shared-results.tsv)
on the three new modules caught 115 of 120 with no timeouts. The five
remaining changes have [equivalence arguments](mutation-survivors.tsv).
The earlier eleven modules retain their [historical counts](oracle/sweeps.tsv).
These samples cover at most 40 changes per module. They are separate
from the targeted negative tests.

## Remaining ownership

[observed] No private dependency copy was needed. The tree uses the
joined color, property snapshot, environment and relative providers
and the existing numeric and base snapshots. The local ID table and
compacted child storage replace the original map and lists. The
adapter owns backing allocations, constructs public choices, holds
typed properties and optional payloads, and borrows StyleProps for
the caller. It still calls the typed unit provider, synchronizes
OnceLock cells, clones or drops registry holders and invokes the
capturing reader. The private Debug output changes. A portable
Slice has u32 length, bounding the two-word node store to at most
2,147,483,647 nodes and the combined child store to u32::MAX words.
No paging or larger-input equivalence has been demonstrated.

## Replay verification

[observed] The first combined composition check passed 63 native tests
and then stopped with this output from the Wasm test build.

```
error: wasm32 Lean certify gate failed (795/1239 sites Lean-certified)
tree_tests.test_ks_tree_compose_edges (function 170), declared on K line 2333: Lean cutpoint check failed. Function not proved. See loops on K lines 2344, 2345, 2349, 2382.
```

Moving the inner ordered scan into ks_tt_plan_rows kept both boundary
checks and every ID assertion. The focused Wasm proof then approved
819 of 1,240 sites. The production library was unchanged. The public
session comparison also emits each value from the complete computed
snapshot alongside the individually resolved row. This distinguishes
two transfers that set the same mask but copy different values.

## Joining the shared types at 2eb275736a

[observed] The lead's join_cell_tree samples the environment for
comparison cells. The earlier local adapter dropped the second
argument in both places. That could turn defined insets into zero
leaves. The current join removes that argument only from the
dependency reader and sends cells to the sampled provider. The
group no longer carries an environment compatibility script.

[observed] The first benchmark after the merge stopped at
`oracle/groups.py:25 AssertionError: storage`. The storage writer
moved its twelve coverage rows to the aggregate file. The group
driver supplies just those rows to the unmodified validator in a
temporary copy while that group's ledger is header-only. Compilation
then exposed E0308 at style_tree.rs lines 491 and 839. The bindings
expect &KsPropValue and &KsRequest. Borrowing those two arguments
fixed the type errors.

[observed] The public property list now comes from the sorted keys
and value slots in [attributes.lsrk](attributes.lsrk). A string
replacement retires the old string in the selected slot. Scalar
replacements preserve all integer and IEEE bits. A bare boolean
is distinct from a string. The public projection lives in a OnceLock
invalidated on the next change to that node. Clones have independent
keys, values, slot holds and public caches. Repeated reads can keep
both the numeric and public forms resident. A list can hold one spare
slot after a replacement. Search and insertion are linear in the
number of distinct keys on one node. The original PropList searches
by binary search.

[observed] The first test used `out` as a binding and hit LSR0002.
K also rejected a shared read of an editable record slice (LSR0105)
and prefix windows on the fixed record arrays (LSR0107). The writer
now searches the editable keys directly. The refusal cases use
different capacity arrays and declared counts. The lookup shares
no live edit with the writer.

[observed] [measure.lsrk](measure.lsrk) converts the eight Unit
ordinals into the evaluator's wire order. The viewport and comparison
providers still lend samples. K computes the device pixel, multiplies
or caps the factor and leaves the authored unit in place. Named font
weight and leading come from the schema image at the requested column
and root. The [shared projection](../shared/linked/projection.lsrk)
lends the supplying handle when reading an inherited transfer.
[The lead requests](NOTES.md#shared-providers-still-needed-for-style_treers)
describe the remaining public references and provider lifetimes.

[observed] The [merged benchmark](baseline.json) matched all 785
records and every timed checksum. The chain had stock and integrated
medians of 178.93 and 126.51 ms, respectively. The paired median was
−31.34% with second to eighth ordered changes of −49.52% to −1.55%.
The same stock executable as a control measured −23.43% with a range
of −48.48% to +50.59% by that rule. Both chain runs had 3 MiB median
peak RSS. The fallback paired median was −6.75% (−52.07% to +20.26%),
with 1.5 MiB stock and 2.25 MiB integrated. Concurrent checks and
machine load leave the timing evidence inconclusive. The chain has
no authored properties and cannot quantify the lazy projection cost.

[observed] The [new sweep](oracle/sweep-results.tsv) covers just
the three edited implementation files. It detected 40 of 40 property
changes, 15 of 16 measure changes and 39 of 40 composition changes.
The extra scratch cell in measure is never read. The boundary change
in compose reaches an empty scan returning the same end record.
[The earlier sweeps](oracle/pre-shared-results.tsv) for projection
and resolution are retained separately. The cumulative ledger has
607 seeds, 588 immediate refusals, five caught by added tests,
14 equivalent changes and no timeouts. Its first eleven files have
historical counts only. The first run of the separate targeted
driver reported FileNotFoundError for tree-retained/tree/oracle.
It now creates both parent directories. The original 222 generated
negative programs and their positive control were compared byte for
byte with the earlier run before reusing those results. The launcher,
test report validator and refusal predicate were unchanged.

[observed] The merged [tree check](evidence.json) compared 785
records from the unmodified stock and integrated crates. All 68
replays passed native O3, native ASan and UBSan, Pilot and Node.
Lean approved 9,309 sites and retained 4,204 on each production
target. The separate replay proof approved 1,015 and retained 564
on Wasm. All 272 targeted changes were detected. Omitting each of
41 K bindings in a separate process either changed a record or
failed the integrated client. The omitted calls include the shared
patch, row-copy, set_resolved and label providers.

[observed] The graph seed repeated its 631,969 accepted and 368,031
rejected edits, with 11,531 property matches and the 65,537-child
case. The new property generator (seed 746eb2134623aa97) compared
1,000,000 writes including 308,249 replacements and 1,000,000
lookups including 345,000 misses. It periodically compares every
borrowed property with the unmodified PropList. The tree comparison
matched 1,114,112 field queries over 4,352 sessions with individual
and snapshot values included. Those comparisons exercise valid
Rust strings and finite floats. They do not model an arbitrary
byte decoder or cyclic graph construction.

[observed] Stock and integrated builds each passed 153 tests in
exact-kernel-style and 30 in exact-svg-file. The original tree test
module matched byte for byte. Of its three individual runs, skipping
ks_tree_cache failed the UIKit case and skipping ks_tree_project
failed the viewport and inheritance cases. The full style suite
called 20 distinct ks_tree functions. The SVG dependent called the
shared library and failed on five separate binding omissions.
It made no direct ks_tree calls. The row stays partial at rung 3
and the whole-crate flag stays false.
