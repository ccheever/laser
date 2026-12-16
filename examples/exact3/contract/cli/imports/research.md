# Import walk experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Recovery and member admission

[observed] The path predicate uses a length guard before suffix comparison.
For recovery, the caller lends interned strings, file IDs and the six
observable fields of a diagnostic. K matches hidden names and inclusive
line ranges and hashes the ordered keys in an attempt-local arena. The
first row wins even if a later row has different notes or end column.
Rust still interns values, stores the diagnostic payloads and converts
the retained index sequence. The Rust oracle compiles the original
recovery module with the Cargo-built compiler's real public types.

[observed] The vendored Contract syntax idiom table and byte writer supply
the exact refusal strings. Only the required declarations are staged,
with indentation normalized at the join. Shared text supplies search,
comparison and UTF-8 validation. The K code keeps offsets across calls
because slices cannot live in a record. The existing APIs suffice for
these cases. No language change proposed.

[observed] [Raw timings](bench.csv) cover 2,000 joins of 96 syntax
diagnostics with 32 distinct keys per arm. The optimized driver compares
the original Rust method with the K adapter and repeats Rust as a noise
control. Both return owned vectors. The order alternates over 13 samples.
The combined process reached 3,145,728 bytes maximum RSS on macOS.
K requests 192 u32 hash cells and the adapter lends 576 key words and
96 output indices per call, in addition to Rust interning and payload
storage. This is a debug Cargo dependency graph with the measured
methods compiled by rustc -O, not a shipping build. The result cannot
establish replacement parity. Keep Rust. See the coverage ledger for
the limits of each result.

[inferred] A graph that already interned IDs could avoid rebuilding
tables on each join. Measure that only after integration. The lane
prohibits independent reviews, leaving Astra, Fable and Neon open.

## Reassessment after the graph and member joins

[observed] The loader can schedule a DAG with a color table, explicit
stack and per-unit next edge. The scope table sees all children before a
parent. A diamond visits its leaf once. A back edge is refused. A second
walk includes proposed fixes when deciding whether a new edge makes a
cycle. Keeping those edge sets separate preserves the direct shape
exception in the Rust loader. Rust still interprets the syntax leases and
owns the name maps, package views and partially accepted imports.

[observed] The root names are interned by Rust Path equality. The
package pass retains their first occurrence. The library query keeps
the last longest matching root. The component walk rejects a leading
current-directory component and any parent component. It ignores interior
current-directory components as the Rust iterator does. The recording
Directory compared child versus read order as well as the final result
on 1,000,256 inputs. The host still controls filesystem errors. This
comparison cannot establish race safety. The original Unix redirect
test remains part of the library suite.

[observed] For member sharing, the name loan excludes the file being
scoped and every prop and injection by name. A two-index output points
to the first cross-file declaration conflict. Each block is consumed
once. The syntax provider's cs_splice computes all eight permutations.
Rust transfers the nodes into those positions. The generated call trace
checks presence at the assigned cases and keeps the formatter-only gap
visible. Private byte loans for each edited line let later replacements
read the prior replacement. Separating this loop into a helper fixed a
Lean cutpoint rejection. The K editor matched Rust on one million inputs.

[observed] The native production builds report 486 approved and 252
residual sites for imports with providers and 43 approved and 24
residual for binding. The residual checks remain active. The replay
roots include tests, so their site counts differ. The initial sampled
mutation that dropped the final name extent check survived. A shorter
final extent now kills it. A second survivor rewrote true to true.
See [the ledger](mutation-survivors.tsv). The sweep samples just two
sites per implementation file. Five call probes reject substituting the
Rust answer. They cover read_relative, apply, hides, suppression and
join. The three recovery probes share a bypass build. This leaves gaps
in independent entry-by-entry negative controls.

[observed] On the first paired run the median totals in milliseconds
were 57.51 Rust, 11.97 K with the adapter and 64.77 Rust repeat.
The median paired change was −74.8% with bootstrap percentiles
−84.0% to −61.8%. In the [repeat](bench-repeat.csv) the totals were
55.03, 12.08 and 63.45, with −77.3% and percentiles −83.1% to −75.3%.
These are 10,000 resamples of the 13 paired percentage changes using
Python Random(213), median per resample and sorted indices 250 and
9749. Median absolute Rust repeat changes were 35.6% and 30.5%.
The shipping join clones diagnostics before deduplication. The adapter
clones only retained rows. This workload therefore measures an algorithm
and allocation change as well as the language boundary.

## Equivalent Rust comparison

[observed] The [matched run](paired.csv) and [repeat](paired-repeat.csv)
each rotate six positions in forward and reverse order across 18 samples.
Each position runs 2,000 joins of the same input as above. The Rust
control in [paired.rs](oracle/paired.rs) uses the same six-word keys,
hash, linear probing, first occurrence and table size. The two packed
arms share a preallocated output and return an ordered prefix. The two
adapter arms include allocation, interning, path lookup, validation and
survivor cloning. The Rust control is specific to this input, with no
hidden names or later errors. It asserts these preconditions. Before
timing, the driver compares complete debug output for all three owned
results and the two packed permutations.

Median totals in milliseconds follow. Changes and bootstrap intervals
use paired observations and the same resampling method as above, with
18 samples. Positive means K took longer.

| Run | Rust original | Rust matched | K adapter | Adapter change vs matched | Rust packed | K packed | Packed change |
|---|---:|---:|---:|---|---:|---:|---|
| First | 45.032 | 12.497 | 12.815 | +5.6% [−23.0%, +38.5%] | 0.657 | 1.314 | +99.8% [+98.2%, +160.8%] |
| Repeat | 45.929 | 11.984 | 12.848 | +7.1% [+6.2%, +13.0%] | 0.672 | 1.328 | +97.0% [+94.0%, +104.4%] |

[observed] The median absolute matched Rust repeat change was 25.1%
then 0.9%. The K adapter took 70.8% then 69.9% less time than the
original method in these pairs. Matching the algorithm removed that
advantage. K lost both packed comparisons and the second adapter
comparison. The first adapter interval spans parity.

Peak resident bytes from separate invocations of the same binary under
macOS time -l include startup. These values cannot isolate heap cost.

| Run | Rust original | K adapter | Rust matched | Rust packed | K packed |
|---|---:|---:|---:|---:|---:|
| First | 2,818,048 | 3,014,656 | 2,998,272 | 2,703,360 | 2,703,360 |
| Repeat | 2,850,816 | 2,998,272 | 3,014,656 | 2,736,128 | 2,703,360 |

[inferred] The first places to profile after integration are table
initialization and equality of six-word keys. Rust allocates a zeroed
vector at once. K pushes one zero per slot and compares each word.
No attribution follows from the times alone. The integrated compiler
and shipping release comparison remain open. Keep Rust in place.
The explicit loops, initialized loans and existing syntax operations
were sufficient for the measured portions. No language change proposed.

## Integrated control

[observed] The fresh scratch checkout and the adapter each passed
2,275 Contract cases. They failed the same 116, ignored two and
aborted in stack_depth::deep_whens_fit_a_small_stack. Both returned
101 from Cargo. Both passed 19 exact-agent-mcp cases. The isolated
trace passed all 38 assigned cases. It recorded 24 distinct entries
in 37 cases. The remaining test used only the syntax formatter.

[observed] The notes app compile_cost limit is 33,762,858 instructions.
Stock recorded 34,895,257 and the adapter 35,427,829. The adapter used
532,572 more instructions in this one pair. A shared failure identity
therefore hides a possible increase in cost. The test profile and one
pair cannot establish the change in a shipping build.

## Update 7 and the fix walk

[observed] The initial whole rerun on 3214567e reproduced the preceding
counts and both failure sets. The full CLI tests still needed the
isolated stack-depth runs. Retained mutations came from this same pin.
The newest base text matched snapshot 007 byte for byte.

[observed] Loader::reached_with_fixes formerly built a Rust HashSet
and a worklist and rescanned the fixes for each file. The K walk owns
the adjacency heads, a typed arena of CliFixEdges with nested CliRange,
a discovery queue and the two result prefixes. Each eligible fix adds
one link. Each unit enters the queue once. Written edges always count.
A proposal contributes only when it has a line, belongs to the app,
is inside the root and its unit has been reached. Rust passes the
source columns and copies results onto its UseFix payloads. The
original method and Unit::loads compile unchanged except for the
comparison method name against a narrow loader fixture.

[observed] The million generated graphs yielded 567,937 writable and
3,924,748 excluded fixes. They include cycles, shared endpoints, several
proposals at one unit, empty paths, leading dots, non-UTF-8 paths,
absolute and relative roots. The source uses the paths group's
cli_under with an explicit rule for a leading CurDir and an empty
prefix. Twenty-four captured Rust vectors plus four boundary cases
run on the three native arms and Wasm. The native library reported
155 approved and 95 residual checks with providers. One combined
walk failed Lean at the loop cutpoint. Moving the bounded edge scan
into cli_fix_visit with explicit bounds allowed the nested row and
arena loans to verify. No language change proposed.

[observed] In the first sweep, removing the visited check timed out
on cyclic input. An acyclic pair of identical edges now exposes that
mutation before any cyclic test runs. The second sweep refused all
40 changes, 35 in the fast stage. All nine unchanged modules retain
their initial samples under the recorded pin. This leaves those
older samples small. A measured count of bindings comes from the
installed calls. Isolated scalar probes also exercise bindings outside
the assigned test trace. Neither a binding probe nor a generated
graph supplies a complete parser, package view or live loader.

## Shared name and path table

[observed] Members used a BTreeMap for listing order, HashMaps for
names and the listing component, and HashSets for actions. K now sorts
indices in two alternating buffers, walking a typed arena of CliRange
rows. It emits both an ordered sequence and the first occurrence of
each key. Encoding the two host indices big endian preserves tuple
order. The Rust adapter groups payload references by those IDs.
A deferred lookup has one loan per namespace. Definitions precede
queries, so the returned index falls inside the definition prefix
exactly for a hit. Unique listing is checked before these lookups.
The adapter still collects typed declarations, constructs messages
and moves syntax nodes. The loaded-unit syntax lease remains missing.

[observed] The first name-table sweep had 11 timeouts during a host
stall. After adding offset and stride boundaries, 34 of 40 changes
were refused and six preserved results under the loop invariants.
The ledger records each. The K table uses a bounded merge loop, with
a separate saturating stride to avoid wrap at u32::MAX. Unix path
ordering distinguishes an initial dot and preserves non-UTF-8 bytes.
There are no float parameters.

[observed] Both modes matched the Rust BTreeMap on 1,000,000 tables,
2,000,000 comparisons in total. All 27 table tests passed on native
and Wasm. The trace observed cli_import_ids in 34 assigned cases.
[Whole-check totals](checks.csv) give per-arm results after each
source change. Both suites had the same failures. No row advanced.

## packages.rs on Update 7

[observed] The Rust host still issues read_for_diagnostics and resolves
directory identities. K decodes name and version with base_pull and
base_unquote. Repeated keys replace earlier values even when the last
value has the wrong type. Reading completes through EOF before any
result is published. The paths group's cli_inspect_manifest selects
the named or inferred design and cli_namespace selects the suffix.
The adapter no longer carries a serde_json::Value or a root map here.
It passes all candidates to the table and keeps the first occurrence
of each path, preserving link order separately from read order.

[observed] The live source table, digest, watcher and probe callback
still belong to Rust. JSON and path loans are synchronous and must
fit a u32, including the seven words per potential manifest node.
Large manifests requiring segmented loans remain unresolved. No
claim covers unsupported sizes. The metadata sample refused 36
changes. Four preserve results for a validated token or persistent
EOF or error state. The ledger gives their individual arguments.

## The members formatter case

[observed] The integration merge brought the syntax formatter, closing
the previously missing interface. The test never calls the CLI. The
same Rust test body, including both assertions, compiles against the
original library and against a separate copy with the formatter group's
adapter. Both the members block and the component exercise cs_format
and cs_fmt_layout. A source identity shortcut would also satisfy these
two assertions. A third source with missing spaces changes under the
stock formatter. The check compares this output, then requires failure
on bypass of format, drive, layout and token comparison. The Rust
parser remains a provider. This closes the test-input replay row
without claiming a complete import operation or a clean crate suite.

## library.rs on Update 7

[observed] The adapter lends the manifest text directly to the paths
group's cli_package_json for the entry and subpath. K selects the
private flag and package name. First-equivalent path indices address
the cache and visited sequence. K also selects component and alias
matches, then returns the sorted distinct component and file indices.
The adapter keeps the parsed Arc payloads and the recursive Rust call
stack. Rebuilding a sorted table for each lookup is a performance
risk, particularly for many re-exports. There is no evidence of
parity for that workload.

## refused.rs on Update 7

[observed] The adapter lends two string fields per error and two per
hidden declaration plus a separate Unix path loan. The K table assigns
IDs. A missing path uses the absent sentinel, so an empty path with
a real ID stays distinct. The first 225 generated trials enumerate
all pairs from 14 path spellings and absence. The comparison checks
raw OsStr spelling as well as equality and order. The original
Refused::join runs directly from the Rust checkout. The matched
benchmark now uses Rust stable sorting for both tables and retains
the packed hash join. Earlier interning measurements describe the
old implementation.

### Recovery after moving identity into K

[observed] The [18 new pairs](paired-table.csv) used the same 96
diagnostics and 2,000 joins per arm. The matched Rust control stably
sorts both identity tables and clones the same retained payloads as
the adapter. Its sort uses the Rust standard library. The packed
comparison isolates the precomputed six-word join. The medians
and 95% paired bootstrap intervals use the method above.

| Original ms | Matched ms | K adapter ms | K vs original | K vs matched | Packed Rust ms | Packed K ms | K vs Rust packed | Absolute repeat |
|---|---|---|---|---|---|---|---|---|
| 42.755 | 16.048 | 37.462 | -12.7% [-13.8%, -9.9%] | +134.0% [+131.1%, +140.5%] | 0.664 | 1.381 | +140.4% [+101.0%, +157.5%] | 2.5% |

[observed] Peak resident bytes in separate processes in order of
shipping Rust, K adapter, matched Rust, packed Rust and packed K were
2,850,816, 3,293,184, 3,276,800, 2,719,744, 2,719,744.
These include startup. The shared machine and the synthetic input do
not establish integrated parity. Keep Rust in production.

## entry_file.rs on Update 7

[observed] The caller borrows the session's overlay keys and text
references in one iteration. First-occurrence IDs from K select the
canonical and written positions, including a repeated query for a
missing path. Only indices within the original table can borrow
text. cli_read_entry_source dispatches the selected read. The
missing-leaf join uses cli_path_join. The exact_filesystem Directory
and error conversion still cross a Rust-only boundary.

[observed] The separate, unmodified library test for alias and
directory replacement is outside the 38 assigned cases. It exercised
four containment checks, three identity lookups, three dispatches,
five relative read operations and two name errors in K. The test
requires the original capture to survive alias replacement and
refuses a swapped parent symlink.

## helpers.rs on Update 7

[observed] K sorts quoted names within namespace, emits the labels
in declaration-kind order, checks capacity and writes the complete
unknown-name diagnostic. A closing backtick changes ordering for
prefixes such as a and a0. The Rust comparison compiles unknown
from the pinned file with a narrow Scope fixture. It checks the ID,
message and span. The original single loop nest failed Lean. Separate
row construction, sizing and writing passed. Static label offsets
avoid returning a borrowed slice without a project root. The plan
and type rosters still come from the Rust producers.

[observed] One million generated scopes matched the original function.
The first sweep missed three cases. The revised test exhausts a
one-byte arena, combines a short output loan with an invalid path and
passes the ordering refusal into the final rendering step. This
exposes the error priority and failure paths even when a normal
allocation succeeds. All 40 repeated faults were refused, 39 by the
fast stage. Both native and Wasm tests passed.

## home.rs on Update 7

[observed] Home selection now reads the same K package field projection
as packages. cli_path_join joins the given parent and leaf without
following a linked leaf. Both linked and ordinary displays normalize
slashes through cli_home. The host still canonicalizes directories
and converts paths to lossy display text. The shared origin and
canonical spelling are required together on every lookup.

## Update 7 outcome

[observed] The full run recorded 178 three-arm tests and 148 Wasm
tests. Of 178 mutation trials, 167 were refused and 11 survived
with explanations. The scalar skip and discard controls each
refused 39 cases. The assigned CLI trace covered 37 of 38 tests and
32 distinct calls. The separate formatter run covered the last
case. Both arms passed all 38 assigned cases and 19 dependent tests.
Each full Contract run passed 2,275, failed 116, ignored two and
aborted on the same stack-depth test. Neither arm returned success.
The integration and ownership gaps preclude a higher rung.

[observed] On the notes app the instruction budget was 33,762,858. The last
stock run used 35,193,902 instructions and the adapter used 34,581,654.
Both failed the budget. A single debug-profile pair cannot establish
shipping performance.

[observed] The npm wrapper reached its 60-second limit in LLP reference
validation and returned 1. All four direct commands passed. The
budget check inspected seven categories, the cap suite passed 22/22,
issue validation passed and ref-check reported 2,477 references in
337 LLP documents with zero errors or unchecked entries.

[inferred] The graph and package producers now have partial K
implementations. Their published interfaces still lack live syntax,
declaration and rollback state for this loader. See [NOTES](NOTES.md)
and [the consumer probes](repro/README.md). Runtime allocation and
single-loan bounds also remain open. No language change is proposed
from these missing producer interfaces. No panel was convened under
the lane restrictions.
