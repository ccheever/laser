# Component experiments

The baseline is definition_names. Alternate order for eight pairs of
100,000 calls. Sample zero warms both. Record wall nanoseconds, number
and cumulative requested bytes of Rust allocator calls and output lengths.
Both sides return owned UTF-8. The K arm includes the generated ABI,
an upper-bound buffer and output validation. It uses no internal heap.
The Rust arm uses the original ContextKey implementation compiled at -O.
Allocation instrumentation is inside both timed loops. This measures one
boundary, with no gate or claim about whole-program performance.

[Observed](oracle/bench.txt) on the lane host, K used 100,000 host
allocations and 1,500,000 requested bytes per sample. Rust used 162,500
and 1,862,500 respectively. The first warm pair was 5.12 ms versus 5.06 ms.
Shared host noise, atomic allocator counters and different reserve
strategies limit interpretation.

The first replay failed with LSR0105 and LSR1003 on a shared take at
the mutable name destination. Using take_mut fixed the loan. Initial
Wasm output on Linux was "clang: error: unable to execute command:
posix_spawn failed: No such file or directory". The scratch PATH now
supplies the versioned linker name for the pinned Rust wasm-ld.

## Graph and admission

A FIFO reserves one entry per reached vertex. One edge to an undeclared
name still contributes a count. For pruning, each layer uses only
children admitted at strictly smaller depths. A dropped non-leaf can
never be an inline helper. Refusing all vertices still unassigned after
16 layers therefore removes both cycles and their dependents. Rust
supplies the syntax walk. Generated chain, cycle and seeded graphs
compare every output ordinal. In the first projection build E0599
reported no method len on Anatomy. The adapter now borrows is_empty.

The initial overlay removed nearby helper definitions along with the
two graph functions. The build returned E0425 for extra_framed_reads,
split_action_arg, reachable_component_use_counts and collect_expr_idents.
Replacing the second function before inserting the new pair fixed the
staging bug. All 205 nonignored tests reached a build with six distinct
K calls observed across the suite. The default run ignored three tests.

One preparation call takes declaration-order candidate facts, dense
source spans and responses from the expanded style checker. K owns the
counts threshold, depth budget, lazy fold decision for the work meter,
span index, refusal mask and ranking of the two largest specializations.
The diagnostic coordinates and current file's design stay with the
provider. Syntax expansion, literals and style checks still run in Rust.
The oracle sends the full checked inputs of all five tests through their
generation-local projection. The work and design rows in vectors.tsv
retain human-readable Rust output next to the machine replay rows.

## Projection and shared bodies

The declaration projection uses sibling ordinals within an equal
(parent, component, span) group. Different multiplicities leave all
siblings unmatched. This first implementation rescans rows and has
quadratic worst-case cost. It needs a keyed index before production.
The type equality projection still relies on the checked Rust generation.

The cache and lookup use one-based links so a zeroed borrowed array
is already empty. Five key words preserve all coordinates used by Rust
Span equality. Body entry and completion are separate calls to avoid
recursion across the ABI. The test overlay retains the original test-only
bad sibling and global scan seeds and uses the actual compiler for code
and type completion. It also keeps the SVG seed and SVG path in Rust.
A counted binder search in the scope loop failed Lean cutpoint checking.
Extracting just the search kept the same event stream and passed.

The initial dependent returned 25 passes with an empty trace. The driver
rejected that result. Forwarding ordered node dispatch to K gave an
observed cl_sharing_nodes call from exact-core-eval. An overlapping
reference build caused the doctest to report “extern location for
exact_kernel_style does not exist” and the same for exact_svg_file,
status 101. The runner now stages and finishes the reference harvest
before starting the overlay. The serial run passed the doctest, 205
default lower tests and 25 dependent tests. The default tests do not
exercise every ABI function. Separate probes reject silent bypasses.

## Frame reads

The frame pass borrows syntax walks, class resolution, inferred type
completeness, statements, effects and font-use results. K consumes tag
and attribute text, chooses the view tier, collects reads and selects
result expressions. The derive queue marks names before appending so
a cycle cannot grow the queue a second time. Stage helpers still create
the borrowed tables and convert selected ordinals to Rust references.
No vendored copy was needed beyond the lead's base and frozen types.
The syntax and type generations, class rows, fonts, full expression
visitor, host Plan and sites builder remain providers. No external
crate hash or serialization API occurs in these four source files.

## Derives and overlapping runs

Derive ordering uses iterative postorder with one active slot per
declaration. Free reads drive dependency visits. All operands, including
call heads and shadowed reads, contribute to the depth pass in completed
order. Lexical IDs, an occurrence list in name order and the initial
view read set still come from the syntax projection. 54 checked examples
cover unreachable declarations, cycles, calls, lexical shadowing and
depth limits on both sides of 15. The first full integration run was
invalidated by an overlapping local ABI build. The final guard reported
`AssertionError: {'cl_components_derives'}`. Rebuild serially in one
output directory. The first generic style sweep was stopped when a
mutant disabling cycle detection ran for over three minutes. The repeat
uses kmutate's 40 second limit per mutant.

## Context and binding observations

The checked projection supplies the first class and its inherited rows.
K applies the two different precedence rules, keeps merge and taint
through descendants and resets popover at the nearest element. 66 Rust
examples include sibling restore, role, class and bare button cases.
Eight calls also compare actual lowered Plan counts for captured
derives, arguments and frame rows. These counts alone do not establish
instruction or action correctness. Separate probes exercise misses,
order, short storage and slot refusal.

An initial isolated K test used reserved name "out" and gave LSR0002.
An empty slice still held a shared loan of the declaration array at
a later edit (LSR1003). A separate empty source fixed the test. A
style mutant overriding the visited check at style.lsrk:62 exhausted
40 seconds. The queue now also enforces the bound of one pending
visit per declared name plus the root. All builds retain Lean.

## Current ownership and results

The latest overlay uses the transforms accessibility adapter for the
component call sites, the expressions first-override index for named
arguments and the shared styles condition evaluator for the SVG
callbacks. No additional dependency snapshot or external runtime was
introduced. Syntax expansion, typed requests, graphics hoisting and
Plan mutations are still supplied by the pinned lowering host. The
computational results above for the first overlay predate those changes.
See README.md for the final boundaries and NOTES.md for the missing
producer interfaces. The isolated overlay leaves some now-unused Rust
constants and helper definitions. Cargo reports unused imports and
dead code, including expanded_style_refusals and framed_placed.

Three-arm replay and Node each passed 113 tests covering 633 Rust
answers. The two discarded metadata tags describe source designs and
work counters. The K literal pass matched 45 single-attribute cases.
SVG key tests compare nine Rust diagnostics byte for byte. A separate
pass introduced one isolated source mutation per component or sharing
export. All 38 were refused. The K run including an additional prop
syntax boundary used a separate Cargo output directory. Both runs used
the same production code, Rust vectors and adapter.

The combined build used oracle/groups.py assemble and join.import_records
over 300 inputs including all 12 production files. The release static
library reported LEAN 16160/25865 on 335a4d45. This verifies symbol and
import compatibility only. It does not exercise a complete K entry.
The seven paired definition name samples after warmup had wall time
medians of 7,331,152 ns in Rust and 6,887,427 ns through K. The allocation
counts describe that one ABI and exclude the whole compiler and builder.

The default Rust run passed 205 tests, with three ignored operand-limit
tests that passed in a second explicit run. The real exact-core-eval
dependent passed 25 and reached cl_sharing_nodes. Default lower tests
observed 30 of 38 exports. The base-name, failure, instance, type
projection, purity, slot, split-action and symbol exports were covered
by direct tests and probes only. All 38 single-export bypass probes
failed as intended. These are generated-binding probes. They establish
that those calls matter to their probes. They cannot demonstrate that
every production path calls K. There is no whole-crate rung 3 claim.

Generic sweeps encountered three harness issues before fault injection.
The first shared empty loan gave LSR1003, the field named out gave
LSR0002 and the region-only join gave "mixed indentation" on a tabbed
Plan source. The standalone join now expands those tabs as in the root
build. Each repeat checks the time of the new ledger so a previous
output cannot stand in for the failed invocation.

## Mutation audit

The 12 final kmutate tables in oracle/mutations were collected on
335a4d45 with seed 1 and up to 40 faults per file. 455 of 460 were
refused and none timed out. The five unchanged outcomes are explained
in mutation-survivors.tsv. A fresh script checks the selected source
lines, counts, results and explanations against the manifests. Repeat
the sweep after any production or test change. The final stage of
the policy audit added a test that a restricted property is refused
even when a caller supplies a numeric-sides fact intended for styles.

The repository gate passed all 22 budget regressions, issue formatting
and LLP metadata checks. Integration and differential runs used the
pinned source checkout only as read-only input to the scratch staging
driver. No Rust build step generates production K.

## Update 6, components.rs

After merging, the unchanged full check on 335a4d45 reproduced all
633 vectors and 113 test cases on all four targets. The old 12 source
sweeps remain pinned to 335a4d45. Their inputs and test bodies are
unchanged. New modules have their own raw reports. The byte generator
uses seed cb391deb, with original ContextKey and project_types::key
extracted verbatim, ordered collections and independent reference
encodings for the new boundaries. Its first million cases passed.
This is coverage of byte interfaces, not of arbitrary checked files.

The first integration failed with E0609 in class.rs after I removed
Compiled.defs. Giving the generated rows a view iterator exposed E0277
on &&String in that consumer. Its iter method now lends views with an
owned key. The styles adapter uses the separate borrowed IntoIterator
interface. The next overlay passed 205 default lower tests, all three
width tests, 25 dependent tests and binding bypasses. An early generator
import found the parent's generate.py and raised ModuleNotFoundError
for adapter.rom. The group uses component_gen.py now.

Pilot rejected as_mut_slice on a local FixedArray of imported rows,
even after joining the declarations locally. The checked library keeps
the original imported types. The K tests cover bounds and construction.
The directory mutation run additionally builds the Rust ABI, calls the
exported K tests and checks actual writes and untouched rows on errors.
This caught a surviving skip of the publication guard. The catalog
tests include a partial last merge run of five elements. The initial
catalog sweep did not exercise that shape.

A second sweep caught the unbounded loop seeded by replacing lo<n
with lo<=n after the final pair, timed out at 40 seconds. Pair
enumeration now uses the exact ceiling count computed by subtraction
and two divisions. A separate trace assertion failed on cl_sharing_region.
The old trace directory combined exact-core-eval and the later
operand_limits tests. The dependent run alone records cl_sharing_nodes.
Width now has its own trace and must demonstrate cl_sharing_region.

## Update 6, sharing.rs

The registry reads the same owner order as the thunk table for the
thunk prefix and uses a stable merge for the union of SVG tags. Plan
and syntax still supply structural comparisons and frame cuts. Type
indices refer to completed results in publication order. Re-entry,
failure and hits use the original cl_sharing_body transaction. The
test-only global bucket and wrong sibling seeds remain active.

## Update 6, components_frames.rs

Occurrence rows now carry component names and optional source spans to
the catalog. E0308 exposed an Option<Span> in the instance projection
during the initial build. Empty keys distinguish absent spans from the
sixteen bytes of four zero coordinates. CtTy cannot use operator Eq
and its child range IDs are not structural identities across tables.
The projection walks all thirteen Ty variants with ordered text IDs,
carrier tags, child counts and list bounds. K compares these runs and
publishes first representatives. Empty action signatures compare equal.
A minimal probe first used a hyphenated module name and returned
"invalid native K module name". The valid type_equality.lsrk probe
records LSR0105. K computes graph flags, use ordinals and undeclared
targets directly from the walk and eleven host counts. The old Rust
graph constructor remains exclusively in the reference harvest.

The reference stage used to borrow the tree projection from the adapter.
It now takes its original body from oracle/style_tree.rs to preserve
the old ordering and vectors when the adapter switches to K name IDs.
The new graph sweep tests maximum ordinal arithmetic through a helper
without allocating four billion event cells. Check the actual zipped
type prefix length in the adapter, including checked tables with
unused trailing types.

### Joined build

On origin/port/exact3 at 549c1a092f, oracle/groups.py::assemble
reported ValueError on groups/vendor/color/common.lsrk and
warnings_content/vendor/color/common.lsrk. The files differ in the
COLOR_RIGHT_TIE handling. This group has no authority to align the
vendor snapshots. An initial scratch archive made from the nested
directory omitted oracle/join.py and failed with ModuleNotFoundError.
Using git archive from the repository root at b6a8643bd7 with only
the current component sources overlaid produced 305 input files.
The release Lean build approved 16,439 of 26,258 sites. This compatibility
result is specific to that parent revision.

### Verification on 335a4d45

All 633 answer cases across 15 categories were regenerated byte-for-byte.
The frozen file also includes the 14 work and design observations that
are excluded from the answer count. Across 17 production fragments the
sweep ledger reports 660 mutations, 640 refused and 20 equivalent.
All 200 trials in the five new reports have a final decision. There are
no final timeouts. The 15 new equivalent cases and the five carried
from the baseline have individual explanations in mutation-survivors.tsv.
The registry sweep initially missed malformed owners, asymmetric bounds
and an early maximum. New guard cases rejected those changes. The
graph sweep now reaches the u32 length boundary through the same
origin-space predicate used in production.

The first repository check timed out at the 60-second gate in ref-check.
An unchanged npm run check retry passed in 40.86 seconds, including
22 regression tests and 2,233 references in 54,251 files.

The final unmodified group check passed after the frame change. The
fresh reference files and oracle/vectors.tsv have SHA-256
80b57b95ec363b97505c08d85a1f5cfc7fb41fb3afd43a2246053239d0f2e9d3.
The replay passed 130 tests on native optimized, native sanitizers,
Pilot and Wasm. All 56 K seeds and 56 binding skips failed as intended.
The generator completed 1,000,000 cases. The lower suite passed 205
default and three explicit width tests. exact-core-eval passed 25.
Separate traces contain 43, five and three distinct exports respectively.
The entry points without a default-suite trace remain covered by the
direct probes. These counts establish the tested boundaries only.

## Shared services and compiler update 7

The three changes landed in descending source size. Commit 41693ad845
replaces copied lexical scopes in the view and derive walks with edge
binders and parent links. Calls and hidden names still contribute to
derive depth. Repeated places retain all their contexts before selection.
Commit 82070f53e7 builds per-owner syntax equality requests followed by
ordered per-instance thunk insertions. It also emits and commits checked
reference and literal region subjects. Commit e29380213c reads the
current class declaration by one-based handle and preserves the
attribute order. Frame reads with the same span and name in different
origins stay distinct. None of these records produces the missing
checked expansion, expression traversal or provider callbacks listed
in NOTES.md. All three production rows therefore remain partial.

### Integration observations

Flattening the base table twice produced LSR0203 on its exports. Once
the typed service was imported, separate joins for expressions and
style folds then conflicted on base_Decimal. The standalone build
now imports the table once and shares a single set of Num, Plan and
expression definitions with the typed service, as the parent does.
The first Rust smoke check hit E0425 on cl_styles_fold_next and the
sibling's crate::tags::record instrumentation. Including fold_requests
and adapting both fold helpers fixed it. The 109 library cases passed.

The aggregate at 6c8b588dd5 and the earlier 3dfd1fda9d stop at the
controls color alias before compilation. For a separate compatibility
check, the lead's a74ebc4b9a lacked ClExpansionOwner and gave LSR0101.
The lead's 0d7ce79bf2 adds the missing expansion service. With the
present components group staged over that snapshot, 458 source paths
built together as a release static library with 26,492 of 41,517 Lean
sites approved. This is a compatibility result only.

### Checks on the added boundaries

The generator checks bit-for-bit literal serialization, lexical
shadowing and sibling scope exit, stable span ranks, thunk chains,
frame origin distinctions and class replacement. In the broad sweep
we retained the 660 earlier trials and ran 40 each for visits, thunks,
subjects and class_rows. The first two files each had three 40-second
timeouts under contention. Independent unchanged copies passed and
the same six changes failed on rerun. The ledger counts 796 refused
and 24 equivalent out of 820. The four new equivalents are redundant
checks of the expansion head, tail capacity and typed projection length.
The compiler changed from 335a4d45 to 3214567e during the three early
sweeps. The archived results record both versions. The class run and
the final group check use 3214567e.

The repository reference check exceeded its 60-second budget on the
first run. The unchanged retry passed 22 regression cases and checked
2,288 references in 58,253 files.

The standalone K pass ran 136 tests on Native -O3, ASan/UBSan,
Pilot and Wasm. It rejected all 62 injected decisions. The native
library approved 3,317 of 5,398 Lean sites and the Wasm suite
approved 5,207 of 7,448. The updated integration pass ran 205
default lower tests, all three explicitly selected operand limits
and 25 exact-core-eval tests. They reached 48, seven and five
distinct exports respectively. The dependent reached the thunk
chain producer. All six added functions participated in the
million-case generator and binding probes. The default lower
tests reached five of the six. The class source enumeration
is covered directly by the generator, K cases and bypass probe.
Each of the 62 skipped bindings failed its probe.

## Shared type consumers at 03cc742837

The next handoff covered thirteen shared interfaces. The unexpanded
view now has a root list and a separate list for every arm, including
empty arms. The scoped read walk borrows the Each source before its
new binders and borrows the key on the body list. A frame opens with
cl_locals_push and cl_checked_enter. A completed list unwinds exactly
the regions whose limits coincide. The ordinary graph, display,
anchoring and style loops use the same K-provided node order. The
producer still supplies operand and child edge arrays, including
attribute_values. A published file indexes visits by use ordinal.
Live leaf fragments keep spans in a host loan, since syntax does not
export the full file buffers or the private expression_id coordinate.

For a checked argument or curried parameter, the adapter lends both
constructor trees in one postorder batch. K interns children before
their parent. Nested completeness is independent of whether a prop
accepts an action of unknown arity. A singleton checked lease stores
the actual result, visit, scope and expansion. The caller keeps the
original Code on either valid carrier answer, following the pinned
component builder. The checked producer still owns the complete
original file and live expansion. The temporary lease cannot replace
that ownership. The admission type tests exercise empty tables, self
references with existing scratch data and actions whose children
are all complete as well as those with an unknown child.

Sharing reads use one spelling catalog across both scopes. The
published lexical directory freezes a parent at the first child.
Populate each level in order, retaining empty region levels between
the terminal binding and the use. Nonregional references preserve
their indices. The checked walk enters and leaves operand-local
bindings and excludes hidden occurrences before comparing the
reader and owner. The comparison rebases Item, Index and Bound at
the original region cut. The public Rust Scope cannot enumerate the
frames, so its lookup still lends each terminal per spelling. A
checked job now controls typed leaf emission, byte comparison,
admission and publication. The job on the size and byte path is
discarded before the builder loan returns. The commit path rebuilds
the projection and requires identical published bytes.

The named-class case uses raw pre-bind rows. Explicit attributes
hide all rows with that name, and repeated unsuppressed rows retain
their original ordinal. Family tokens expose a trimmed spelling,
Forma tag 8 and ordered CSS IDs. Only the first appearance of a CSS
value survives in a measure. This preserves the existential bundled
family query. The folded font namespace contains declarations only,
since no installed face or cache has been published during this
analysis. The new comparison stages a separate test after the
unmodified suites, on a disposable copy. It passes parsed elements
and the same token table through the original Rust function and
the K-backed adapter and requires traces for all three operations.

The standalone loader selects whole declarations from the lead's
files using the parent join machinery. The shared expression and
typed providers share one dependency closure. Fault drivers select
the dependencies of the same tests. No shared declarations are
reimplemented. A separate release Lean build of the parent assembly
with 559 paths passed at 03cc742837 with 31,919 of 50,298 approved
sites. The old controls vendor conflict no longer occurs.

### Mutation review for these consumers

The six changed production files were providers, documents,
checked_types, subjects, scope_reads and families. Only those six
sweeps were run again, with forty trials each. Updated tests cover
an outer list binder still visible after entering a nested list,
a rejected frame, forward type edges with stale scratch IDs, a
complete action, the minimum empty type table, a literal low word
equal to the absent ID, reader and owner distances at both regional
tag boundaries, and an empty class. The count of refused mutations
for these files in that order is 36, 39, 37, 37, 38 and 40.
The other twelve are equivalent under the call and storage
invariants documented individually in mutation-survivors.tsv.
No mutation timed out in the final runs. The unchanged twenty files
retain their archived trials. The ledger checks 1,020 trials, with
984 refused changes and 36 documented equivalents.

The standalone K run passed 147 tests on each of optimized native,
ASan/UBSan, Pilot and Wasm. All 71 injected implementations failed
their designated case. The independent parsed-family comparison
passed ten variants, including direct overrides of an unknown class,
fallback and declared stacks, case folding and trimmed lookup.
The group had no test that depended on elapsed duration. Two runs
of the repository check reported a 60-second metadata timeout.
The unchanged retry passed 22 regression cases and validated
2,305 references in 60,886 files.

### Full run on Laser 3214567e and Exact3 fa6a2bcc

The three Rust harvest tests reproduced 633 answers in 15 categories
plus 14 work and design records byte for byte. The full replay passed
147 cases per target. Native Lean approved 3,740 sites with 2,438
residual. Wasm approved 6,324 with 2,640 residual. The 71 injected K
changes and 71 skipped bindings all failed their respective checks.
The generator ran 1,000,000 cases per entry with seed cb391deb.

The unmodified default lower suite passed 205 tests and reached 53
bindings. The explicit operand-width run passed its three ignored
tests and reached seven. All 25 exact-core-eval tests passed and
reached five. The separate parsed family comparison exercised all
three new family exports, which were not reached on the default
lower run. Diagnostic publication is covered by the K suite, the
generator and the binding probe. A record of the actual calls is in
evidence.json. The temporary checked and syntax loans and remaining
Rust operations described in NOTES.md keep all three production
rows partial. No inference about complete replacement follows from
the integration totals.

After tracking the last ledger, the first repository check exceeded
the reference time limit again. Its unchanged retry passed all 22
cases and verified 2,305 references in 60,888 files with none unchecked.

## Shared Design, Folding, Plan, code and publication

components.rs now uses the shared Forma and theme records for lazy
lint selection and the typed Plan definition, argument and use rows
for publication. A mapped use retains the two original span handles.
The SVG call joins the graphics group's traversal with the complete
owner registry. A specialized body lends its own definition and
instance pair. The template caller retains the original registry.

sharing.rs uses checked body admission in the active region and
copies its interned code into the Rust Asm bridge. Plan frame cuts
use the vendor implementation directly. The adapter lends append-only
region-parent and arm-region columns, extending the loan as new rows
appear. Rebuilding the entire Plan on every read would make an
otherwise local bucket walk proportional to Plan size. The thunk
ledger likewise lends just the selected slot. A hit returns the
derive and checked type together. Commit follows code, derive,
unsettled owner and optional site acceptance. Cancellation restores
the suspended arm and instance. A region takes at most eight provider
actions. Replaying its bounded replies keeps K responsible for
ordering and receipt construction across the flat ABI.

The initial sweeps exposed missing empty-tuple, mapped-handle,
malformed cache and match-dispatch coverage. The revised tests check
all four. For SVG a three-node example could not distinguish integer
division by five from division by six. A five-node case puts a
conditional after its sibling to exercise both division and stride.
No changes were needed to the harvested Rust answers.

The standalone release library and 109 lower library tests passed.
The aggregate build on aa4e82d684 passed with 595 paths and 33,131
Lean approvals in 52,585 sites. This aggregate includes the Plan
unsettled module through base.txt. See NOTES.md for the builder and
checked producer contracts that still prevent complete replacement.

### Verification of the five edited K sources

The final sweeps of design_cache, plan_rows, svg_calls, subjects and
publication_calls refused 38, 36, 40, 37 and 38 mutations respectively.
The eleven survivors are explained by slot identity, capacity or
preceding validation in mutation-survivors.tsv. No fault timed out.
The 25 other files retain their existing sweeps. The ledger totals
1,180 trials with 1,136 refusals and 44 equivalents.

The full check regenerated 633 answers and 14 auxiliary records.
All 155 cases passed on native, ASan/UBSan, Pilot and Wasm. Native
Lean reported 4,046 approved and 2,645 residual. Wasm reported
7,043 approved and 2,876 residual. The driver rejected all 78 seeded
implementations and all 78 skipped bindings. The generated run
covered one million inputs per entry with seed cb391deb.

The 205 default lower tests exercised 58 exports including all seven
new ones. The three explicit width tests reached 8 exports and the
25 dependent tests reached 6, including SVG. The parsed family
comparison passed separately. The first repository check hit its
60-second metadata limit. Its unchanged retry passed all 22 tests
and checked 2,371 references in 66,356 files.

## Checked component names and structural equality

The first convergence that would publish Prepared now has both the
checked file and requested contexts. This is where the shared naming
pass runs. It receives a canonical table with source-order package
and export IDs, checked component names and identities, and the slot
and part indicators. K retains the last non-root ordinal, prefixes
private package identities and spells the contextual name. The
declaration loop consumes the stored ordinal and returned text.

Frame signatures use the shared shape service on runs of canonical
checked roots. The constructor store interns all children before
their parents, including bounded-list sizes, ordered enum members
and action parameters. The dedicated Rust comparison supplies 44
signatures including empty runs, both Id carriers, wildcard and
known empty actions, tagged and plain records, nested lists and
repeated non-adjacent types. It compares 1,936 pairs for projection
acceptance and first-row selection using native Ty equality.

Only native Expr references are available at Sharing::new. The
shared job requests comparisons and follows one-based prior links.
The adapter supplies the original syntax comparison and echoes the
pair with the same document and revision. The generated oracle
checks the requested pair sequence, representative of each class
and final insertion chain independently. A native expression has
no sealed CsExpandedView. The sealed path needs the original
document buffers described in NOTES.md.

The parent at 9103dc16d5 assembled 639 paths. Its release build failed
with LSR0102 on seven missing Plan and kernel-style functions used by
collections. In scratch, adding just the selected dependencies from
shared Plan records, builder and tables and the linked kernel source
with three local symbol renames produced a successful release build
with 37,364 Lean approvals in 59,368 sites. No parent source changed.

### Verification of checked names and equality

The file_names, shape_runs and equality_calls sweeps rejected 120
of 120 mutations. The unchanged thirty fragments retain their
archived runs. In all, 1,256 of 1,300 mutations were refused and
44 are documented equivalents. The new cases distinguish an empty
projection from a missing type header, validate short finalization
buffers and reject a forged comparison outside the document.

The complete check matched 633 harvested answers and 14 auxiliary
records, passed 158 tests per target and rejected all 81 seeded
changes and all 81 skipped bindings. Native Lean had 4,129 approved and 2,704 residual.
Wasm had 7,395 approved and 2,966 residual. The generator compared
1,000,000 inputs per entry with seed cb391deb. The 205 default lower
tests reached 60 exports, including all three new entries. The explicit
width run passed three tests and reached 8. The dependent passed
25 tests and reached 6. Both isolated family and shape comparisons
passed.

The first repository check reported a 60-second timeout in reference
validation. The unchanged retry passed 22 tests, checked 2,475
references in 74,383 files and finished in 57.59 seconds.

## Component declaration scopes and style inference

component_scope.lsrk imports the contract types owner's component
directory and checked occurrence service. Scratch buffers reserve
space for both synthetic declarations even when a spelling is already
visible. K emits the visible bindings in order. The native declaration
and action consumers receive the frame contents returned by K.
Parameter widths use the same u16 boundary as the reference.

The expanded style walk gives each non-shorthand occurrence a distinct
ordinal. K returns literal and lexical types directly. For computed
operands and unresolved names the overlay requests a result from the
native checker in the projected scope. Interned roots keep the original
type prefix. The checked occurrence service rejects a different visit
or scope and returns failure separately from a missing result.
Native consumers still depend on private action and pagination metadata,
collection reads and type limits. The scratch copy exposes the native
metadata without calling Types::component_scope in the lowered body.

The first mutation run rejected 33 of 40. The survivors exposed missing
exact capacity cases, a parameter count boundary and no check of the
borrowed parameter words after an invalid parent. The revised tests
exercise empty type tables, exact frame sizes, malformed rows, invalid
parents and both sides of the 65,536 limit. An early minimal frame
fixture advertised three frames in space for two and failed on all
three arms. Correcting its header made it a valid minimal loan.
Only component_scope.lsrk was swept again. The final run rejected
40 of 40 without timeouts. The other 33 reports remain unchanged.

The first scratch overlay build failed the missing_docs lint on its
two private metadata accessors. The next failed with E0451 on the
private ComponentTypes.surfaces field. Documenting the accessors and
setting public fields on a default value fixed those builds. The
comparison covers three router spellings including two collisions,
injected and ordinary props, two sibling actions, a shadowed property,
eleven visits at one span and a computed option. It requires all three
bindings and independently runs with each skipped or its payload
changed. The changed payloads alter an operand or a returned type while
retaining the successful status.

On the 720-source aggregate, LSR0102 still reports plan_bindings_of and
four kernel style functions. A diagnostic build in scratch added the
reachable dependencies and isolated five conflicting helpers. It built
with 43,773 of 71,266 Lean sites approved. See NOTES.md for the symbols.

### Scope verification

The full group check reproduced the 633 answers and 14 auxiliary
records, passed 160 tests per target and rejected 84 injected changes
and 84 binding bypasses. The generated driver ran 1,000,000 cases
per entry with seed cb391deb. Native Lean had 4,219 approved and
2,754 residual. Wasm had 7,769 approved and 3,064 residual.
Across the 34 modules, 1,296 mutations were refused and 44 were
documented equivalents. All six scope comparison controls failed
as required. The family and shape comparisons also passed.

The 205 default lower cases reached 62 bindings and the three
explicit operand cases reached 8. The 25 exact-core-eval cases
reached 6. The first npm run check timed out after 60 seconds
in the metadata check. The unchanged retry passed 22 cases and
validated 2,549 references across 83,008 files in 56.08 seconds.
