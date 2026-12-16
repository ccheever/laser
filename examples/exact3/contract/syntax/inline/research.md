# Inline expansion study

## Names

The primary workload for this first boundary is 100,000 owned UTF-8
strings from lifted("viewport", i), i from 0 through 99,999. Run eight
alternating paired samples and retain all elapsed nanoseconds and byte
totals. Both drivers materialize and drop each String. K borrows a
zeroed buffer with eleven spare bytes. Include the generated binding
and Rust output validation. The allocation sizes and host conversions
differ, so these samples describe the boundary and cannot establish
shipping parity. Timing does not gate further work.

The 44 name cases passed all three test builds and Wasm. Each call
checked exact and spare capacity and an unchanged short destination.
The device fixture comes from the gated viewport test. The two
delimiter faults failed 40 and four tests respectively. The paired
samples are in oracle/bench.csv. Each side produced 1,388,890 bytes.
The K entry uses no heap and needs at most 19 caller bytes for these
inputs. Rust owns each returned allocation. The machine was shared.

## Normalized input and route expansion

The private generation borrows the landed normalize/store and objects
functions. Each object holds type, tag, length, capacity and payload
offset. Null is internal zero. The caller must discard the work slice
on a poisoned cursor. Moving the field schedule out of the iterative
shape constructor cleared a Lean cutpoint failure on cs_in_zero and
its caller. The initial failing log is recorded in the lane blockers.
The internal work-object ABI uses one edit loan and three argument IDs.
Nested expressions, lists and style children can therefore be shared
between a route use and a pending frame without aliasing two loans.

The initial native driver matched 88 AST queries. With visit selection,
outlets, gates and slots it matched 170. The tests compare logical
fields, order, type IDs, tags, spans and floating payloads across
different layouts. The initial and expanded scratch adapters each
passed all 167 syntax tests and one validation test. This does not
establish standalone expansion. Each peer call can marshal a new
document and can allocate far more memory than the Rust walk.

The full 214-case check on 5dc4938dbf also passed 214 Wasm replays
and rejected 15 chosen faults. The extra sweep found two gaps. A
command inside a match arm needed a separate search, and a literal
path segment with the same suffix as a prop could appear to be a
parameter. These get dedicated regression inputs. For the two
additional null binders the work list changes but no name can match
zero. See mutation-survivors.tsv.

## Owned requests

The expansion decides placement before issuing any substitution.
The next call consumes the replies and emits owned rows, actions,
resources, mutations and errors. The adapter sends expression and request transforms to the
substitute group's K entries. The K map and stack operations are local to the
normalizer workspace. With the new request code the 167 syntax
tests and the dependent test passed. The preliminary query driver
matched 211 cases, including early allocation cycles and message text.

The first test-only identity peer published a null result when a short
loan poisoned the cursor. The Rust driver refused it at the assertion
on words[0] with both sides equal to zero. Checking the cursor before
publication made the peer request the same retry as the real entry.
The repaired 256 test run passed optimized, checked and Pilot.
Subsequent native comparisons include action captures, transitive
clock reads, panel exclusions and free identifiers. The adapter now
sends rename jobs to renamed_locals in the substitute group.

## Continuations and frame ownership

The view pass suspends a list of siblings at a request for substitution,
a use, or a fill. Region IDs advance in preorder. The current route,
gate, tab state, depth and binder scope are local to the pending frame.
An extra visit variable is captured only for a route with data requests.
The caller answers expression jobs and resumes K with the new next-tag
value after a nested expansion. K selects props, closes action values
over hidden parameters, checks shadowing and schedules sharing. The
K stack now captures lexical environments, providers and outer fills.
Rust still marshals substitution environments to the peer, drives the
continuations and parses generated screens. The stage now stores
resolved derives and clock readers in K. Checked and mapped expansion
still depend on Rust for the outer driver.

The temporary normalizer object format let the group build against
real shared type ordinals before the result schema and substitute
environment existed. The price is repeated copying. The Rust harness
clones a projected document and backs off to larger buffers on each
retry. The process can hold several copies of a nested AST at once.
The internal entry assumes trusted object offsets. The new output
boundary uses the shared tree writer and document lease.
There is no direct exact-motion dependency. Sorted work lists replace
Rust maps and sets. The work stack, byte comparison, UTF-8 name
construction and small decimal formatting use K, including the
normalizer's landed helpers. No local external crate implementation
or shipping Rust dependency was added.

## Evidence and limits

The unchanged Rust test suite passed with the route, owned-request
and vNext bodies replaced. The scratch adapter also replaces the
implemented portions of inline.rs and use_node.rs. The Rust crate
still owns the rest. Bypassing the K outlet operation alone made
route_screens_and_their_subsections_refuse_visit_owned_pages fail.
The source assertion then passed in the ordinary integrated run.
Tracing the joined substitute entry in addition to inline recorded a
successful K call from all 17 inline tests. A passing dependent test is evidence about
linkage and compatibility. It does not establish that the dependent
calls every helper.

The driver links the unchanged crate, reads the gated viewport fixture
from the test source and compares its pinned copy. For private helpers
it also compiles unedited reference functions from the same checkout.
The larger view probes issue identity replies only on values with no
references to replace. The direct request tests also compare real
expansion results. The trace checks object shape, ordinal and primitive
values independently of allocation order. Only the public part of
Span can be round-tripped by the external Rust driver. The in-crate
adapter preserves expression IDs. The vector inventory is a sample.
It does not cover arbitrary input files or every cross-group refusal.

A missing thunk import caused E0425 and E0277 in the first scratch
codec for captures. An invalid slotless test fixture first produced
syntax-children-without-slot. The corrected fixture declares a slot
and renders children. The later navigation cases separately assert
missing slots and distinct errors at one span. An initial view build
passed an extra workspace argument to cs_in_site (LSR0106). A probe
used the reserved word out (LSR0002). Splitting the probe dispatch
also cleared a second Lean cutpoint failure. See the lane friction log.

## Faults

The normal check builds each of the deliberately changed Wasm modules
and requires an assertion failure on its own replay. The additional
[bounded kmutate sweep](oracle/sweep.tsv) records the final sample
per implementation file. It spans several iterations as the suite
grew. The counts per file are the sample limits. The original name
pass used 40. Other samples use three to six. Rerun a file using the
recipe in README.md with the indicated limit. Unchanged baselines
passed before seeding. Every file had at least one rejected mutation.

Of 112 sampled changes, 106 were refused, five preserved the logical
results for the reasons in mutation-survivors.tsv, and one hung.
Changing the nonempty work-list check in cs_mounts to allow zero
causes repeated pops from an empty list. It reached the 300-second
timeout. No successful execution or assertion rejection is credited
for that change. Extra absent binders in the two owned.rs survivors
can change scratch demand. Their equivalence is for successful
answers after retry, excluding the temporary allocation count.

Earlier survivors led to regression inputs for match commands, suffix
path literals, virtualized panels, constructor and component indexes,
action-prop exclusions, mutation callbacks, transfer fields, section
conditions, optional enums, a unary none, forwarded values, nested
visits and same-span refusals. Replaying through the exported graph
entry exposed dispatch changes which direct helper calls missed.
One early sweep used moving inputs from a different graph and failed
the unchanged-copy check. Its results were discarded. Subsequent
sweeps used a frozen graph and comparison file for each run.

## Performance baseline

Across the eight samples in oracle/bench.csv, median elapsed time
per 100,000 lifted names was 3.647 ms in Rust and 1.696 ms through
the generated K binding. The largest name required 14 output bytes
and the driver lent 19 bytes. This measures one name operation on
a shared machine. It cannot predict full-view performance or peak
resident memory.

## Shared expansion handoff

The integrated adapter now builds the combined graph with substitute.
The shared reader opens every emitted expansion. The standalone replay
also reconstructs the expansion from ordered events, verifies every
field against Rust and refuses short output loans. Initial faults in
the cursor and root guards survived. Adding invalid cursor, short counts,
out-of-range root and wrong-kind cases rejected both. The Wasm probe
first failed with "stack frame size (88352) exceeds limit (65536)".
Halving its fixed test loans retained all cases. The production writer
borrows caller-sized slices.

The frame probe reads the wrapper and injected child source from the
unchanged Rust test. It compares both instance parents and evaluated
argument thunks. A mutation allowed popping the last frame. The probe
now requests one more pop after the wrapper exits and verifies the
same root is still active. The repeated sweep refused that mutation.


## Limits and recovery

These entries consume typed syntax values, normalized work objects
or checked document handles. They have no source-language or binary
parser entry. Text names are already valid UTF-8. Generated fallback
source is parsed by the sibling parser in the integrated test. The
inline results do not establish R11 for that parser.

For each native expansion probe the driver measures a successful
publication. It then retries with rows, cells, range endpoints,
range kinds, edges and bytes independently one element short and
with no spare workspace. Nonempty columns must all refuse with
the count canaries intact. The probe also tests a short count
slice, an invalid cursor and a component passed as an expansion.
These checks apply to trusted inputs with valid child offsets.

During integration the first adapter build reported E0277 for
`(u32, u32)` after treating 176 only as a map entry. The tuple
now works both alone and in the region map. Rust also reported
E0463 when the generated crate filename differed from its metadata.
The bridge now uses libinline_ffi.rlib. The first frame build still
referenced a removed Rust region table (E0609). The unused Rust
arm methods were removed. One trial omitted scope from the scratch
join (E0425 for cs_implicit_notfound). check.sh includes scope.

## Audit corrections

A missing mutable context initially stopped the cache adapter at E0596.
The scratch sharing call now borrows the expansion workspace for edits.
The cache stores successful empty lists and separates component names,
including distinct handles with identical text. A failed resolution
leaves no entry. The clock reader list is computed only on first use.
A large test dispatcher failed Lean cutpoint checking. Moving the
cache branch to cs_in_cache_probe preserved the comparisons and allowed
verification to finish.

The first bypass pass accepted skipping operation 58. A compiled child
with a retained use of a second compiled component and a none argument
now tests the last typing pass. The first publication retry change
timed out on a bypass of operation 44. The adapter now checks the
returned root before publication. Valid short output loans can retry
even when the workspace cursor is still live. Each loan grows up to
u32::MAX. Packed row ends and counts are checked before conversion.
The native driver tests arithmetic near that limit without allocating
a multi-gigabyte document. It tests truncated and malformed cursors,
an unknown operation and a valid minimal loan. Six Rust expansions at
depths 32 and 33 check successful lookup, missing names and cycles,
including the precedence of the depth diagnostic.

The first mutation pass accepted disabling operation 42. The helper
already ran through the compiled-body planner. Its direct entry now
has separate cases for an accepted reply, an extra declaration and
an error. Three more cases cover operation 41. The six cases extend
the previous corpus without changing its prefix. The manifest hashes
both versions. Only entry.lsrk needed another sweep. The unchanged
base, shared join, scripts and earlier sample pin are recorded in the
sweep manifests. Historical samples are distinct from this pass.

A reference scan found that rename jobs still wrote the peer reply in
the adapter. Operation 96 now applies that reply through the existing
K helper and returns the installed handle. The new action case found
two diagnostics in the full Rust result. Preparation reports the bad
argument and the subsequent resolve call reports the unknown action
placeholder. The probe compares both diagnostics in order, as well as
the lifted actions. Each diagnostic code emitted by this group now
appears in the stock answer inventory. The separate depth probe checks
both sides of 256 view sites directly and across a use.

After adding the rename operation, the new dispatch sample accepted
disabling operation 57. The existing integration control caught that
change but the standalone replay called the helper directly. An extra
case now passes a completed child reply to that operation. The same
seed failed on the new vector. The two earlier corpora remain recorded
by their original digests.

## Final check

The 94-source joined graph certified 7,758 of 10,800 sites with
Lean. The smaller replay graph certified 3,332 of 3,748 with 416
residual. The integrated graph including the document reader certified
7,925 of 11,141. The exact compiler, Rust version and graph digests
are recorded in evidence.json.

All 369 structural queries and 44 name cases passed native O3,
ASan/UBSan, Pilot and Wasm. The native driver tested 21 expansion
publications with short loans. All 167 syntax tests and one dependent
validation test passed. Nine intentional bypasses each failed the
selected unchanged test. Separate negative controls rejected all 73
installed entries across 70 operations. Each name function matched a
million generated inputs. All 36 targeted Wasm faults were rejected.
The bounded sweep sampled three faults per file in staging.lsrk,
entry.lsrk, prepare.lsrk, selective.lsrk and rename.lsrk across the
two passes. All 15 final samples were rejected. The other 17 files
retain their earlier samples.
