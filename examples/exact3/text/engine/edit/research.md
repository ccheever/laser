# Editing study

## Receipt and replacement

At the first checkpoint 2,225 Rust vectors passed in 20 batches per arm,
including the capacity and overflow checks. The recorded inputs use little
endian u32 counts followed by that many words. Tests in oracle/reflow.rs
exercise ParagraphState::apply with seed 29. The supported byte input is
a validated Rust str. The constructor and provider supply those loans.
K checks byte edges, sizes and copies the candidate before publication.

[Initial samples](initial-bench.json) time release test processes after
warmup. The same 500 and 4,000 append test observed a maximum retained
window of 29 scalars and 2,500 and 20,000 inserted scalars. Wall times
overlap. The identical RSS high water marks may reflect the Python
launcher. Neither result establishes parity. K replacement copies all
bytes even for a short append while Rust String can reuse capacity.

## Styled source

The source session uses the lead's TeSourcePiece, first-deepest split
and atomic arenas. It holds ordered rows in two banks. Swapping the
active bank publishes a staged replacement. Popping the other bank
retains its allocation for retry. Marker definitions are immutable,
shared across generations and released with the document. The adapter
supplies Items as the destination. Text arrives as a separate borrow.
K retains the alignment words with the markers. A source comparison
with eq_at needs an equal-length guard because the operation compares
a prefix and can trap past the end.

The private probes record real constructor classifications, ordered
window calls before Items coalesces them, and splice rows including
style and marker identity. Extra tests cover malformed loans, arena
refusal and payload fields. The earlier helper's tag 3 means a generic
marker in the fixture. The test decoder maps it to Tab. In production
3 always denotes derived EmptyInline.

## Restart profile

The native profile retains per-core flow columns, scalars, levels,
run ranges, source clusters, break rows and checkpoint indices. K
searches the columns and expands the selected side to a joining run
and then a grapheme boundary. The accepted restart returns IDs into
the immutable provider, including a common box ancestor. The session
asks te_safety_at about cached run boundaries. Nine stock paragraphs check both edges of
each input character boundary and the restart at each flattened
character. They include collapsed spaces, RTL, combining sequences,
ZWJ, regional indicators and plaintext. Profile projection is extra
work until the providers can lend their own columns.

## Reflow and publication

The edit cache stores line positions, local offsets and restart keys.
Before an edit the session finds the last safe line before the change.
It advances the limit past missing restarts, charges each preparation
window, and tests a matching suffix against the saved bidi state, both
break histories, neighboring levels, script, stack and exclusion height.
K interns three-word break states and projects a seed on request.
K compares frames using the original VerticalAlign equality rule.

An initial hold protects the current preparation until settle. Each
line acquires a hold before insertion. Retry drops that window's holds.
Publication stages suffix positions, reserves displaced-core retirement
space, transfers retained loans, then emits final-drop IDs. The native
session retains closed lease slots and interned states for its lifetime.
This costs memory on long streams. No retired core is reused by ID.

Thirty observations record stock Rust entry spans, old anchors, emitted
line boundaries, repeated limits, convergence and metric counts. These
are observed at the decisions in a scratch copy. The unchanged tests
are separately linked with stock and integrated crates. The dependent
also provides a real search function in eighteen extra transactions.
Those compare public text, epoch, errors, counters and complete line
debug output for both wrap policies, changing exclusions and revisions.

The provider boundary remains substantial. Rust drives synchronous
Prepared and LineJob requests and holds typed projections, shape and
exclusion callbacks, line arrays and stack handles. This is a partial
port of edit.rs. All four inline cases also run one at a time through
the combined engine, since only one case calls ParagraphState.

## Adopting the shared owners

At integration commit 2eb275736a the exact-text join requires native.txt
to include every owner. The three edit bindings still build separately.
The joined manifest now includes the published helpers without redeclaring
their records. The stock and staged builds use the same Rust input types.

The profile imports TeRunSafety and TeSafetyWord. It stores all four
representations of safety and uses the run's logical cluster order.
The adapter no longer calls CachedRun::safe_at. A box can close between
two disjoint children. Keeping the parent links with te_box_enter and
te_box_exit handles that case and supplies IDs for the common ancestor.

A restart needs both sides of a break lookahead and the exact stack of
active decorations. Keeping the whole Vec<Option<Restart>> in Rust made
the adapter a second cache. The K session now stores both packed break
triples, the bidi fields used for compatibility, neighboring levels and
the canonical TeInlineBox prefix. The adapter reconstructs one boundary
when a window starts, rebasing its checkpoint byte to zero for the new
slice. The Prepared API requires typed BreakState and Checkpoint values.
K handles matching, invalidation and ownership. VerticalAlign equality
includes floats and private decimal words. The first integration used
adapter equality IDs. The Update 7 pass below supersedes them. The style table stores u64 values, including
usize::MAX, with a reserved local entry for the default style.

K drives the synchronous shape count through TeShapeWait. A second
request while busy, a stale ticket, a second reply and an unmatched
cancellation are refused. The shaper still runs in the caller. The line
adapter supplies ranges for te_edit_place. K seals a TePlacementSpan
and maps the line, selection extension, discretionary, text ranges,
atomics and glyph clusters. The adapter copies results to the Rust
Line projection. Signed block placement uses layout's lu_add.

Selection controls the pair and band loops. No candidate pair, force
counts or tab probe cross into edit at the current Rust API. Importing
a helper without its caller would give no runtime evidence. See
[the handoff](NOTES.md) for the exact producer changes. No local
layout, Unicode or math fork is used. The base, layout and table inputs
are the lead's unchanged vendor sources. Local K code supplies checked
signed shifts, UTF-8 edge and scalar operations on validated str loans,
and the two-bank source splice.

## Differential boundaries

The harness records probes in a disposable copy using observation
hooks. UTF-8 admission, splice classifications and computed answers
come from pinned Rust. The private span and inside probes reuse the
corresponding stock expressions. A separate comparison records the
receipts, pre-edit sizes, complete result or error, accepted epochs,
post-edit sizes and line counts for the original streaming and inline
tests. The three inline fixtures with no receipt use the lead's combined
providers. The extra transaction suite compares the actual public line
payloads in addition to the counts.

Seed 29 produces a million valid UTF-8 documents plus invalid receipt
ranges, stale epochs, empty edits, marker runs, CSS alignments, bidi
controls and high style values. The deepest input has 512 nested boxes.
The generated Rust test compares both the complete paragraph and a
clipped window with stock StyledSource after every splice. It checks
admission with str::get and replacement with String::replace_range.
The source constructor accepts str. Invalid byte strings cannot enter
that interface. The generator enumerates single bytes at the Rust str
boundary. The 128 rejected bytes give no K UTF-8 decoder coverage.

The signed length guard was found in the generated owner binding. Full
native offsets do survive the scalar shift checks. That evidence does
not extend to multi-gigabyte text. The initial source status was reduced
to partial when the merged lead's length probe confirmed this limit.
A separate limitation is that no release build of a single generated
Rust wrapper proves native pointer lifetimes. Those are tested through
the integrated calls and refusals.

## Fault observations

The instrumented releases record successful native returns. A separate
test build selects one entry and a test that actually called it, then
runs that test twice. One control returns an error before K runs and
one replaces the answer with an error after K succeeds. Each must fail
at the selected entry. These controls check that Rust consumes the
Result. They cannot establish that every field of a successful result
matters. Seeded K faults and the stock result comparisons test the data.

The first exploratory profile sweep produced a nonterminating search
after changing a loop comparison. Its Node process was stopped by PID.
The recorded sweep runs Node with a timeout. The first index sweep
tried to join the same declaration twice and refused the unchanged copy.
index.lsrk only declares TeEditIndex. The check verifies the declaration
directly and includes it in the users' hashes. It contributes no faults.
An early supplemental fixture generator truncated a function at a blank
line. Taking the entire function resolved LSR0105. The next run missed
the left-hand invalid parent and passed 16 of 17 fault checks. Testing
both orders rejects all 17. The raw sweep rows stay unchanged.

Seed 29 with a ceiling of 40 mutations per executable file produced
384 changes across ten files. The first run rejected 346, accepted 37
and timed out once. The raw rows and hashes are in oracle/sweeps.
Seventeen portable faults and fifteen owner faults failed the focused
tests. These counts refer to operator positions. Some raw lines name
the same operator more than once. [The dispositions](mutation-survivors.tsv)
explain every survivor. The first operator at driver.lsrk line 247 is
redundant when lengths match. The others on that line fail the tests.
The timeout at profile_owner.lsrk line 102 changed lo < hi to lo <= hi.
With empty offsets it fails deterministically. Small arenas in the
supplementary owner builds force the otherwise rare allocation failures.

## Costs and build friction

The first flat native build reported `imports require a native K project
or a script entry`. Applying the engine fragment loader to the owner
body resolved it. The first combined build reported `production sources
missing from joined program: ['itemize/buffer.lsrk']`. The group check
adds that actual file to the native list only when missing. A benchmark
import collided with the engine's bench.py and raised `ImportError:
cannot import name 'prepare_benchmark' from 'bench'`. Loading the local
path explicitly fixed the collision.

[First integrated release samples](cache-baseline.json) use a fresh build, one warmup pair and
five alternating measured pairs. GNU time measured each test process
on Linux. Median elapsed time was 186.9 ms stock and 457.6 ms integrated.
Median peak RSS was 11.25 MiB stock and 38.25 MiB integrated. The shared
host had substantial timing variation. The maximum existing window
was 29 scalars on both paths. Each edit still copies a full candidate
and projects line and preparation data. Closed lease slots and interned
states persist. A profile would be needed to separate these costs.

## Second pass on Update 7

The merge at 6af607bf61 left the compiler on 3214567e. The full baseline
was byte-identical to the previous evidence. The first focused staging
command used a relative script name and raised IndexError when the
collector looked for its sibling. Passing its absolute path resolved it.

The alignment equality table was still a Rust Vec. An equality ID
can discard the sign of a later zero on readback. The cache now stores
the exact LaVerticalAlign, LaLengthValue and LaAuthoredPercentage rows
from the layout schema with the u64 style. It interns exact bit patterns.
The convergence walk compares decimal words, treats the two binary zeros
as equal and rejects NaNs even with identical payloads. The owner probe
checks all 98 pairs of seven binary32 cases across Px and Percent. A
scratch-only layout conversion exposes the three private words without
rounding them through fraction(). It changes no method of the oracle.

The begin operation returns the checked replacement size. Publication
materializes the public str view from a K snapshot. There is no lazy
OnceCell or host alignment search. Prepared and LineJob still control
the external payloads and polling. No closed set of function bodies
exists for the supplied shaper, exclusions or selector. The source of
these callbacks is the layout caller.

The baseline and the new check both rebuilt the positive suites. The
new check compares every vendored base file with the latest snapshot
and tests each return requirement against the corresponding successful
stock test. The stock path replaces the public operation. The private
K handles have no stock Rust counterpart. The other controls operate
on individual binding calls and force errors before and after K.

The changed cache sweep initially appeared to catch every change.
A manual negative control exposed a link error in the precompiled
observer. See BLOCKERS.md. With a matching binding the development
stage caught 35 of 40 faults and the other five survived release.
The added revision case first filled a constrained release queue and
failed at commit. Draining the final-drop IDs between edits restored
the positive control. The original capacity refusal remains covered.

Eleven supplementary cache controls, including each ambiguous position,
failed with the selected change and passed on the unchanged owner. No
K file outside cache_owner.lsrk changed in this pass. The native cache
build recorded 258 approvals and 89 residual sites, up from 246 and 84.
The other owner and portable counts were unchanged.

## Styled source after Update 7

The source adapter held a Vec of private AuthoredPercentage values.
It now passes the original coefficient halves and signed exponent with
the payload, and decodes the returned words. The source bank retains
the layout schema's actual LaVerticalAlign rows. The generator compares
Px and Percent by bits before comparing the rest of each item. It uses
both zeros, a subnormal, both infinities, finite values and a NaN with
a nonzero payload. Decimal cases include negative high words and a very
small exponent. There is no min or max operation on these floats.

Lending the whole paragraph for each item hit a signed limit even when
the item had one byte. Now the adapter lends at most 1 MiB per array
and the byte immediately following the source range. K checks the wide
endpoints, inspects the actual UTF-8 boundaries and requests another
page only after the current bytes match. It accepts a continuation
inside a scalar. The test cuts a four-byte scalar after its first byte,
then changes only the final page. The two constructors raise the same
public panic message for that mismatch.

TeSourcePiece covers the normal case directly. If an endpoint crosses
u32::MAX, K attaches a dense TeEditExtent table to that bank. It projects
equality to the requested point before calling te_source_split, so a
low-word collision cannot manufacture a box edge. It uses the original
u64 piece classifier and clipping operations. A compact result drops
the need for a wide table on the next publication. Reused arena storage
can still cost memory. The extra preflight scan of a growing compact
splice detects a suffix that crosses the limit.

A second generator creates sparse ordered piece inputs near 4 GiB.
The original Rust StyledSource::apply consumes positions without
reading an entire document. The test compares every resulting source
span, style, marker and terminator with the K window. These cases
exercise wide offsets without proving that a single allocation can
reach that size. The source owner still needs a paged row arena.
The direct cases also cover an insertion ending at isize::MAX,
a retry after a staged shift overflow, and an insertion at a run of
closing and opening markers. Unstyled paragraph admission, preparation
and publication still require a bounded text loan.

The first focused run compared 5,000 documents. A second run added
5,000 sparse splices. The development mutation stage caught 33 of 40
source faults. Seven got through the release observer as well. The
additional source cases catch changes to ordering, equality, rollback
and both affected marker decisions. Three changes preserve behavior
for admissible inputs. See mutation-survivors.tsv. The combined samples
retain the original timeout on profile_owner.lsrk and its focused result.

[Updated release samples](bench.json) use the same test and measurement
protocol. The median wall times across five pairs were 89.5 ms stock and 177.8 ms
integrated, with median maximum RSS of 11.25 and 37.50 MiB respectively.
Both paths reported 29 maximum retained scalars. The shared machine's
timing changed considerably even for stock, so differences between runs
cannot be attributed to the new code.
