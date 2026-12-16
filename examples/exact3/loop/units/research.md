# Unit catalog findings

## First slice

The pinned source tree does not include Git metadata. The first attempt
to run all unit tests in that tree gave the following output.

```
git ls-files -z --cached --others --exclude-standard --deduplicate: fatal: not a git repository (or any of the parent directories): .git
test result: FAILED. 28 passed; 14 failed; 1 ignored; 0 measured; 465 filtered out; finished in 16.60s
git ls-files --cached --others --exclude-standard -z -- :(glob)**/Cargo.toml :(glob)**/Cargo.lock: fatal: not a git repository (or any of the parent directories): .git
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
```

The workspace fixture copies the source into scratch and creates a Git
index there. It never writes to the original. Capture wraps the Rust
methods while retaining their bodies in that workspace and records each
distinct triple of operation, arguments and answer. The first projection
covers nine queries. It captured 4,421 triples from the three stock cases
and a boundary test. All 185 replay batches passed on native O3, sanitizers
and Pilot. The Wasm module matched every observation.

The first automated sweep exposed missing cases in the prepare check.
Two edits that removed a loop increment timed out. The initial result was
`131 seeded, 120 refused, 2 timed out, 9 SURVIVED`. A bounded byte loop
now sends each word through the prepare grammar. Added cases discriminate
the test flags from the command flag, incomplete commands from completed
ones, and extra words. The revised 4,821 observations passed 201 batches
in each arm and the Wasm comparison. Each target had 44 Lean approvals
and 13 residual sites.

Only the portable queries in coverage.csv have moved. The input is a
typed Rust string or a validated flag and price projection. Numeric
comparison distinguishes saturating multiplication and the independent
wall and CPU cutoffs. The host still loads and decodes the units, chooses
their dependencies and emits their reports. No file is complete.

## Unmodified baseline

The indexed copy ran 43 library cases. Forty passed, one already
ignored case stayed ignored and two failed. The module registry
integration test passed. The two failures were present in unmodified
Rust before inserting any wrapper. The first names apple/stamp/Cargo.toml
as a missing input of the short campaign. The second reports fixed
lookups and build-directory ownership for existing checks. The
[stock output](oracle/stock-failures.log) includes both failures. The
three original tests selected for harvest all passed in that same run.
The threshold and path work cannot establish selection or discovery
parity, and the full stock test command remains red.

## Mutations and measurement

A follow-up sweep gave `123 seeded, 117 refused, 0 timed out, 6 SURVIVED`
in table_checks.lsrk. An invalid literal followed by an operand reached
a false accepting state in one fault. Extra fixtures now catch it.
The final [ledger](oracle/kmutate.tsv) has 108 of 108 refused in catalog,
43 of 44 in game_scope and 118 of 123 in table_checks. Both sweeps with
survivors exit 1. No fault timed out in the final pass. The six remaining
changes have individual [reasons](mutation-survivors.tsv). Three include
punctuation already allowed, two change a rejecting state to another
rejecting state and one shifts a cursor inside a known root segment.

The first timing run used the pinned optimized Rust method and
the generated ABI in the same process. Each sample scans 128 prepared
rows 8,192 times with matched CPU and wall readings. After one warm-up,
11 samples gave median times of 2.27 ns per predicate for Rust, 1.72 ns
for the Rust repeat and 4.01 ns for K. The median paired K/Rust ratio
was 1.80, with a range of 1.38 to 2.35. Repeat/Rust ranged from 0.63 to
1.12. All checksums agreed. The two paths use scalar operations with no
per-query heap allocation in either body. There is no allocator trace
or peak memory reading. Call and ABI costs are part of the K sample.
This is a loss on a small predicate. Keep the shipping Rust.

## Comparison checkpoint

The [group run](evidence.json) now covers 4,897 stable rows and 4,899
fresh observations. The live two additional rows use temporary paths.
All 4,899 distinct cases passed 205 batches per arm. The Wasm runner
matched 9,796 inputs including repetitions. The seeded generator matched
the pinned Rust bodies for a million inputs per query. All eighteen
named faults built and failed a comparison. The adapter passed three
unaltered cases and the contract. Nine early returns failed the contract.
Those checks leave three source rows partial at rung 2. They give no
full-file replay or downstream claim.

The combined check on compiler update 4 reran the named faults and the
full comparison. Its 44 approved and 13 residual unit sites per target
were unchanged. The earlier raw timing and broad mutation sweep above
were collected with the preceding compiler. The joined graph uses the
same source. The root check executes the group in a disposable copy.

## State for the active budget sweep

The projection sends every unit's optional prepare, check and measured
or declared prices. Equality compares bytes at their own offsets. An
absent prepare and an empty prepare are distinct. At initialization a
stable merge sort groups equal commands. Each input keeps its group's
interval and its own position in that interval. The merge scratch then
becomes a segment tree. Each node stores one plus the greatest active
row index, or zero. A change to a command queries the old winner and
the two ranges on either side of the edited leaf, then repairs its
ancestors. Depth tracks nested entries. Only the outer close increases
coverage. K computes the new price before changing any visible state.
A checked overflow refuses the edit. The optimized path wraps as Rust
does. K borrows exactly 1 + 8n initialized u64 cells through the sweep.
The caller can drop them together. No tree reference escapes the loan.

The pinned Active::apply recorded 24 traces including one duplicate.
They contain 828 events from a real margin and command-deduplication case
and a seeded sequence of up to seventeen rows. The comparison checks
the running sum, first entry while active, depth and accumulated coverage.
The 23 distinct traces passed native O3, sanitizers, Pilot and Wasm.
The release cross-check passed 1,000,000 additional events over 10,000
catalogs. The adapter replaced Active::apply in scratch and reused
Rust's row iterator over the K state. The three original tests and
the contract passed. All eleven bypasses failed the contract test.
Prefix construction, event generation, command diagnostics and final
ranking remain Rust. Full budget coverage is still open.

A scratch benchmark launcher was edited while Bash was reading it. The
process printed its samples and then failed with the following output.

```
check.sh: line 29: unexpected EOF while looking for matching `"'
```

The stable file passed bash -n. Those samples were discarded and a
separate run was started with the checked launcher undisturbed.

## Timing on compiler update 4

The unchanged launcher passed on rerun. [Budget samples](oracle/budget_bench.csv)
compare 128 scans per sample after a warm-up. Each scan enters 128 rows
twice and then closes them in reverse order twice, for 512 events. Its
32 commands have different prices by row so changing the last active
index matters. All paths return the same sum checksum. Each measurement
includes initialization and release. There are eleven paired samples.
The order reverses in alternate samples. The repeat gives a noise control.

| Path | Median µs per scan | Median paired ratio (range) | Heap requests | Requested bytes |
|---|---:|---:|---:|---:|
| Rust | 36.17 | 1.00 | 59 | 17,668 |
| Rust repeat | 36.34 | 1.00 (0.83–1.43) | unrecorded | unrecorded |
| K with prepared input | 48.58 | 1.41 (1.18–1.93) | 1 | 8,200 |
| Repack and K | 51.93 | 1.60 (1.27–2.03) | 18 | 28,620 |

The Rust counting allocator sees the state loan and the packing work.
K certifies allocation-free initialization and event processing within
that loan. Stack and peak resident memory were not measured. The typed
input comparison excludes projection. Both K paths include a generated
ABI call for each event. No full discovery or report time was measured.
K saved heap requests but took longer throughout this sample.

The [updated predicate run](oracle/bench.csv) gave 2.43 ns per call for
Rust, 2.48 for the repeat and 4.29 for K. The median paired K/Rust ratio
was 1.77, with range 1.58–2.33. Both timed paths ran in release with
Cargo LTO disabled. Keep Rust on both workloads.

A nested `while end<n and lo_units_command_cmp(... )==1` failed the
Lean cutpoint check. An equivalent loop with a separate guard and
break passed. The reduced example and exact diagnostic are in the
lead's friction report. The initial multiply assignment `width*=2`
also gave `invalid assignment target`. Writing `width=width*2` worked.

## Ranking and median

The [path ranking](rank.lsrk) uses an index heap in caller-lent storage.
Popping the first max(5, floor(n/2)+1) rows, bounded by n, reaches both
middle elements and the five leaders. Equal costs compare complete path
bytes, including embedded zeroes. Reversing the extracted leaders puts
the returned indices in Rust order. This takes O(n log n) in the worst
case. The Rust selection implementation has less work on long lists.
Neither timing table above measures this stage.

The median follows Rust's u64 addition before conversion. Debug overflow
refuses publication. Release overflow wraps. Above the signed range the
conversion uses the rounded half from base 006 pull.lsrk with the low bit
retained for ties. All comparisons use f64 bits. The Rust harness copies
the unmodified selection block into a scratch helper for generated
trials. Live observations also surround the original code in place.

The six capture cases include three original tests. Their combined run
passed 298 batches per arm, 9,816 query observations, 1,672 price events
and 142 ranking calls in Wasm. There were 69 distinct rankings. One
million optimized ranking comparisons passed. All seven named ranking
changes and twelve total adapter bypasses failed their oracle checks.
Native and Wasm each had 118 approved sites and 157 residual sites.
The adapter still builds the distribution from K indices and median
bits, plus a Rust command sum.

Initial automatic sweeps produced the following summaries.

```
budget.lsrk: 352 seeded, 330 refused, 6 timed out, 16 SURVIVED
rank.lsrk: 159 seeded, 147 refused, 1 timed out, 11 SURVIVED
```

A measured zero with nonzero fallback was missing. A four-member
command now covers this and a complete power-of-two tree. Added private
checks validate the initial sort, every tree node and its unused zero
slot. The Wasm replay has a five-second execution deadline for loops
that lose progress. Baseline replay finishes within that deadline.
The [ranking rerun](oracle/rank-kmutate.tsv) exited 1 with 148 refused,
zero timed out and eleven equivalent changes in mutation-survivors.tsv.
The initial K test helper used the reserved name out and reported
LSR0002. The first heap implementation retained an exclusive tail loan
at the header write. See the reduced LSR1003 probe in BLOCKERS.md.

## Reachable packages

The original Units::closure in the disposable Rust copy supplies the
ordered answer and SelectionWork supplies the edge count. Instrument
cache misses at the boundary. The harness repeats each synthetic
lookup to check the cache and asks for a missing package. Cases include
cycles, cliques, chains that end in an unresolved dependency, isolated
nodes, and seeded graphs. Slots in a scratch projection follow the
catalog's lexical order. The projection makes no reachability decisions.

A u64 word for each package marks discovery. The adjacent n words hold
a stack. The root is processed once before it can have a mark. A cycle
that discovers it then puts its name in the result and scans its edges
again. Writing output over the prefix of the marks is safe because the
number of published names never exceeds the cursor. The space bound
is 2+2n words and visits take O(n+m) for n names and m edges, excluding
projection. The remaining Rust publication cache means this is still
a partial row.

The standalone run matched 185 captured cases and 168 distinct inputs
in each arm. The [automatic sweep](oracle/graph-kmutate.tsv) exited 1
with 78 refusals in 79 trials, no timeouts and one equivalent nonzero
mark documented in mutation-survivors.tsv.

The six-file run replayed 466 batches in each of native O3, sanitizers
and Pilot. Wasm matched 370 package queries across the live and frozen
runs. One million generated queries compared the same projected
catalog with the pinned Rust closure operation. All six named changes
failed a comparison. The adapter passed the three original tests and
the contract. Thirteen early returns failed the contract.

## Price sweep rerun

The [new automatic sweep](oracle/budget-kmutate.tsv) exited 1 with the
following counts after the zero-price and private tree additions.

```
budget.lsrk: 352 seeded, 343 refused, 0 timed out, 9 SURVIVED
```

All nine have equivalence arguments in mutation-survivors.tsv. In
particular, processing an even left endpoint twice cannot change a
maximum. Changing the parity test in a sum tree would be a different
matter. The tree here only stores the greatest active index. The partial
budget source row now has differential coverage for active events,
top-five order and median. Path and copy projections, command consistency,
workspace sum and final diagnostics still run in Rust.

## Trigger validation

The input boundary is the ordered unit and path list in units.rs after
declarations and Cargo inputs are collected. The capture records each
real Path::exists call, including duplicates, and each emitted line.
Rows keep their original byte lengths, order and unit identity. The
Rust adapter performs the requested metadata call and supplies the
result. K excludes the single dot, visits all remaining paths, charges
attempts, rejects stale completions and publishes missing ordinals.
A separate K function renders the Rust refusal bytes. Rust still parses
the tables, projects the rows and joins completed lines with newlines.

The original trigger_paths_tests.rs test performs three loads. In
order these give five paths with no refusal, nine with three missing,
then nine with two missing after a directory was created. All three
cases also pass through the live K adapter in a single unmodified test.
The local Unicode helper in diagnostic.lsrk and the generated escape
ranges reproduce the Rust debug representation of paths. Snapshot 006
does not supply a string debug formatter. base_scalar comes from the
unaltered snapshot. Its import lacks an exported no_alloc guarantee.
The failing check and minimal example are in BLOCKERS.md. The renderer
has no such claim. The request loop retains its bound.

The first standalone test name trigger-replay.lsrk produced
`invalid native K module name`. The test used an underscore on retry.
The first sweeps reported

```
triggers.lsrk: 215 seeded, 200 refused, 0 timed out, 15 SURVIVED
diagnostic.lsrk: 162 seeded, 161 refused, 0 timed out, 1 SURVIVED
```

The corrected checks include a nonzero initial cursor, cancellation,
bad reply lengths, invalid operation, growth failure, truncated length
after a valid item, unpublished bytes and missing indices above 255.
The repeat refused 215 of 215 and 161 of 162, with no timeouts. The
latter command exited 1. Its one equivalent search bound has a reason
in mutation-survivors.tsv. Ten targeted changes failed comparisons.
The three-arm trigger replay alone passed 18 traces containing 394
metadata calls plus 272 distinct messages. Wasm also checks the
short-buffer and stale-completion protocol.

The full group run passed eight capture cases, 756 batches in each
arm and four adapter cases with 15 bypasses rejected. The generated
release comparison passed 1,000,000 path checks on real temporary
files. The native and Wasm builds each reported 239 approved sites
and 283 residual sites. A separate exact run of
seeded_dead_triggers_are_each_refused_and_live_ones_kept passed.
Disabling either trigger_step or trigger_message failed that same
test. All paths and results from its only case were replayed. That
is the boundary of the 36-line test claim. The loader still parses
TOML in Rust. This is separate from integrated coverage of the crate.

## Product resource checks

Validate simulator claims and cache writers in declaration order. Only
after every writer passes may a reader fail, even if a reader precedes
the writer. The K table maps interned names to publisher slots. The
second pass checks host equality after applying the platform default,
shared-read ownership and tier in order. K writes the first failure
and renders its whole line. The Rust overlay lends existing Unit
fields, a name table and the presence result of artifacts::check_key.
This last field is a dependency input until artifacts publishes its K
parser. The projection still interns resource names in Rust.

The direct comparison included all four existing schedule resource
tests and the original three table tests, plus 65 arrangements at four
slot limits. The live and committed Wasm inputs matched in 548 calls.
The three standalone arms each passed 269 cases. A million fresh
release comparisons and twelve targeted mutations passed.
The original automatic sweep recorded

```
resources.lsrk: 237 seeded, 233 refused, 0 timed out, 4 SURVIVED
resource_lines.lsrk: 38 seeded, 38 refused, 0 timed out, 0 SURVIVED
```

All four survivors changed absent-field sentinels. The strings matched
because the affected messages do not print the absent fields. Both
replays now compare the published slots as well.

The [validator rerun](oracle/resources-kmutate.tsv) refused all 237
changes. The 38 mutations in the message writer also failed. The
expanded group check passed 13 capture cases, 1,027 replay batches per
arm, seven original cases in the adapter and the contract. Disabling
each of 17 entries in turn failed that contract. The two targets each
reported 277 approvals and 336 residual sites. The stricter absent-field
assertions then passed on all 269 distinct inputs in each K arm.

## Argument grammar

The three lists of permitted switches and values in flags.lsrk are
owned by K. The Rust adapter supplies the domain and words. The packet
replay checks ordered positional values before success or error, the
status, and the original error bytes. The domain selects one of the
three original tables in the oracle. The adapter ignores those tables.
Caller-supplied callbacks in this crate always accept their positional
argument. Rust still chooses the domains, splits at the harness
separator and validates files.

The initial standalone capture uses the original Rust flags function
and constants. It exercised 1,065 lists in 67 batches per arm. The
automatic sweep exited 1 after rejecting 298 of 299 mutations with
no timeouts. Its one equivalent mutation starts the search for an
equals sign after the initial hyphen. The branch requires that hyphen.
The separate ten targeted changes all failed a comparison.

The full group recorded 1,096 distinct lists in frozen and live
replay. Each of the three execution modes passed 1,096 batches
across the entire group. Wasm passed all 2,164 argument calls.
The optimized adapter compared a million generated lists. All
seven original cases and the contract passed. Each of the 19
disabled adapter entries caused the contract to fail.

## Directory ownership and declaration reads

The stock owner method and the test counter supply both the answer and
the number of attempted prefixes. The catalog projection uses a stable
directory order to log row numbers. It copies the pre-existing Rust map
for the overlay. K handles insertion, collisions, key equality and
ancestor order. Full catalog discovery still belongs to Rust.

The six additional catalogs exercise missing and supplied roots, slash
runs, overlapping package names, Unicode paths and declaration sources.
The standalone replay passed 486 inputs in 31 batches per arm. Wasm also
checks short loans, oversized tables, duplicate keys and untouched bytes
beyond the loan. The ten named changes failed comparisons. The automatic
sweep exited 1 after rejecting 93 of 98 mutations with zero timeouts.
Four survivors changed a hash constant. The fifth skipped slot zero on
wrap. Both operations still visit the same chain for a given key and
there is room for every key even when slot zero is unused. Only the
matched index and work count are observable. The caller treats table
positions as private.

The full group replay passed 1,127 batches per arm. The 976 Wasm
lookups included four calls from the original policy test. There were
487 distinct inputs. The release driver compared one million package
lookups and one million file queries. The seven original adapter cases
and the contract passed. Each of the 22 disabled entries failed the
contract.

## Registry integration test

A separate run linked the same static archive from the directory
lookup check into a debug integration test. The original source was
byte-identical to the pinned file. Its sole case passed. Disabling
price_event in the same binary failed with the expected registry
selection assertion. The group driver now repeats both runs. The
19-line test file has rung 2 replay evidence. This case is in the
current crate. It supplies no dependent for rung 3.

## Workspace sum and conflicting prices

The Rust capture extracts the command insertion and sum sections of
budget_report_for. It also logs both results around the intervening
work in the original function, before adding any unrelated diagnostics.
The adapter removes both sections. K uses the existing command grouping
to keep the last blocking row per command. Check and optional prepare
both participate in equality. Changing a budget on a measured command
can emit an error without changing the amount charged. The output also
preserves the work counter and ordered refusal text.

The 99 generated catalogs contained 97 distinct examples, all passing
in three K modes and Wasm replay. Wasm also checks checked overflow,
wrapping addition, the maximum charge and short loans. All nine named
changes failed comparison. The automatic sweep exited 1 after rejecting
101 of 106 mutations with no timeout. The two altered base indices
still select n words in the private cleared 2n-word region. Two altered
masks expose a bit known to be zero on a blocking row. The final change
merges absent and false gates, both of which are excluded.

The full group passed 1,227 batches per arm. Wasm matched 201 wide
budget calls including repetitions and the release driver matched one
million new catalogs. The seven original adapter cases and the contract
passed. Each of the 24 disabled entries failed the contract. The registry
integration case passed separately and refused a price event bypass.

## Complete blocking command grammar

The K scanner borrows the entire command. No Rust split or assignment
parse runs in the adapter. K orders the requests to check coverage of
Bun test files. The policy still depends on the Rust checkout resolver
and the external reads projection. Scope exemptions and the other
violations in the file remain separate. The table for Unicode
whitespace comes from the unchanged shared text module. Its Wasm
predicate agreed with the pinned Rust compiler on 1,112,064 scalars.

The oracle observes file checks on the stock path. For additional
cases, it extracts the pinned Rust grammar and replaces only the last
coverage and metadata call with a callback. It checks request order,
the first rejection and the exact message. Live calls and frozen
examples include paths passed to the callback, success and failure,
u32 overflow, nested separators, ASCII token boundaries and Unicode
outer whitespace. Standalone replay passed all twelve named mutations
by failing their respective comparisons.

The first automatic sweeps exited 1 with the following results.

```
files.lsrk: 64 seeded, 61 refused, 0 timed out, 3 SURVIVED
command_lines.lsrk: 65 seeded, 62 refused, 0 timed out, 3 SURVIVED
command.lsrk: 358 seeded, 354 refused, 0 timed out, 4 SURVIVED
```

A test stem can consist of exactly .test or _spec. Adding these cases
raised detection to 63 of 64. The remaining dot comparison is equivalent
because an empty stem cannot match. A diagnostic request outside the
valid range emits no bytes. Checking that property raised detection to
64 of 65. The remaining kind change has no effect on a status 2
message. A lone trailing ampersand and numeric assignments containing
a slash or colon covered the other four changes.

## Budget warnings

The coverage predicate, the margin decisions and the three messages
now run in K. The unchanged base number module supplies decimal digits.
The same Debug string encoder used for missing trigger paths handles
each check in the list. The Rust report still sorts the path errors
and chooses the order of its phases. Capture observes each warning in
the original function and also extracts its conditional blocks into
test helpers to probe counts, missing measurements and charge limits.

The standalone run matched 636 Wasm observations with 594 distinct
cases in 38 batches in each K arm. All eight targeted mutations failed
comparison. The automatic sweep exited 1 with 105 of 108 rejected and
zero timeouts. Its three equivalent changes add one unused byte to a
twenty-digit decimal buffer. The Wasm runner checks malformed command
bytes, short output, a boundary canary and all twenty digits.

## Command and warning replay in the group

The command sweep rerun rejected 358 of 358 mutations with no timeouts.
All three K modes passed 1,293 batches. The Wasm runner compared
2,813 command calls and 1,290 warning calls across frozen and live
observations. The release comparison tested a million commands and a
million cases for each warning family. The seven original cases, unit
contract and separate registry case passed. All 28 contract bypasses
failed. Both command bypasses also failed the unmodified blocking policy
case. The earlier registry and trigger bypasses still failed as expected.

## Game and GPU command forms

The game step uses the existing literal, number and game path checks.
It allows a numeric CARGO_PROFILE_DEV_DEBUG assignment in addition to
the two names the other blocking commands accept. Cargo arguments
after a double dash still need to be literal. The short flag rule
applies only to the prefix. The oracle stops at that exact point
and records whether manifest resolution ran and how many arguments
it received. The production overlay uses the real Rust resolver.

The first sweep exited 1 with 208 refusals, three survivors and zero
timeouts. Replacing either Bun keyword test with true passed because
the negative cases also had unsuitable file paths. Two single-word
changes to a valid invocation made both faults observable. The second
sweep exited 1 with 210 refusals out of 211 and zero timeouts. Its
only survivor changes a strict bound to an inclusive one. The loop
index cannot equal the initial length or a past separator index.

## Ordered blocking refusals

Live capture records the original command result and each reason from
the unmodified decision branches of violations. The extra Rust rows
substitute that same result at the first call. The adapter sends the
message from K command validation straight to K row validation.

One targeted mutation changing the shift from 8 to 7 passed on all 216
initial examples. The runner reported an unexpected successful status.
Adding lengths on either side of 128 and 256 raised the set to 222 and
caught all eight targeted changes. Each K mode passed 14 batches and
Wasm checked each byte, including unchanged memory on a short loan.

The automatic sweep exited 1 with 65 refusals, three survivors and
zero timeouts. One writes a fifth byte inside the following nonempty
payload. The copy overwrites it. The others change unused decimal
capacity and a digit count that is overwritten before use.

## Game steps and row refusals in the group

All three K modes passed 1,332 batches. The Wasm runner compared
486 game step calls and 489 row calls across frozen and live
observations. The release comparison tested a million of each. The
seven original cases, unit contract and separate registry case passed.
All 30 contract bypasses failed. The two command bypasses and the
row bypass also failed the unmodified blocking policy case.

## Blocking row selection

The stock predicate decides which rows receive the blocking policy and
which fall under game scope. Capture records both kinds of command
callback, their order, short circuits and final membership for each
row. The standalone Rust predicate extracts the filter and substitutes
the gate and package projections and scripted callbacks. It supplies
268 rows, 264 distinct. All three K modes passed 17 batches. The
Wasm runner compared every request and final answer.

The initial targeted runner stopped at AssertionError for toolchain.
Both catalog and route contained the literal under test. Limiting the
replacement to the file under test let all nine named faults run and
all nine failed comparison. The automatic sweep detected all 89
mutations with zero timeouts.

## Row selection in the group

All three K modes passed 1,351 batches. The Wasm runner compared
586 row selections, including live calls from the Rust suite.
The optimized run passed a million generated rows, including the
callback order. Eight original cases, the contract and the registry
case passed. All 31 contract bypasses failed, including the selection
bypass, which also failed the unmodified blocking case. Disabling the
game step failed the original missing workspace and metadata case.

## Unix path resolution

The extraction keeps the pinned components iterator, CurDir filter,
join, parent rejection, strip_prefix and UTF-8 conversion. The only
substitutions supply canonical results and reads through callbacks.
The fixtures include failed lookups, an absolute argument, parent
components, a checkout at the filesystem root, prefix collisions,
an empty suffix and non-UTF-8 bytes in the root or suffix. The Wasm
comparison includes stale sequence, handle and generation replies,
cancellation and short and failed grants. K performs the join and
suffix check over Unix bytes. It asks for the lexical spelling before
checking containment of the canonical result, as the Rust body does.

The first certification attempt reported the following.

```
Lean certify gate failed on `covered` (53 residual site(s)): lo_units_covered_step failed certify no_alloc
```

As for the other text import, base_validate provides no such exported
contract. The release builds use the shared predicate without claiming
that certificate. The initial standalone run compared 71 transcripts,
57 distinct inputs in four batches in each mode. All ten targeted
changes failed comparison. A separate native Rust comparison passed
a million generated inputs including the exact arguments and order
of both callback families.

The first sweep exited 1 with 397 of 431 refused, four timeouts
and 30 survivors. All four timeouts involved non-advancing lexical
loops. The scanner now uses a bounded range. The Wasm runner checks
the refusal number, clearing old request fields, initialization,
unused spans and exact u32 capacity without allocating four GiB.

The second sweep rejected 426 of 430 changes. Four survived and none
timed out. A reply of u64::MAX now tests the length check independently
of the generation field. This caught one more mutation. The third sweep
rejected 427 of 430 with zero timeouts. The remaining three move the
u32 maximum by one. Both capacity guards yield the same error and
request no further host work. The private length cells may differ on
failure and are discarded. See mutation-survivors.tsv.

## Command chain replay

The two Rust functions use the same artifacts parser but handle
parse errors differently. Game scope rejects a malformed command.
The separate Bun walk treats it as an empty list. The Rust extraction
keeps each predicate and records whether parsing was requested, each
step or file callback and the final answer. The production overlay
performs the requested callbacks with the actual step and file.

The first automatic sweep reported 110 refusals, one timeout and no
survivors among 111 mutations. Replacing the next step increment by
zero prevented the manual loop from advancing. A bounded range keeps
iteration independent of the returned token. The revised standalone
runner compared 300 inputs, 122 distinct, and passed eight batches per
mode and all nine targeted fault checks.

A million generated command pairs matched in the standalone native
run. The second sweep rejected all 110 changes with zero timeouts.

## Cargo membership after argument splitting

The Rust extraction starts at option_values and retains the original
BTreeMap lookup and package scan. It observes the arguments to
relative_manifest and canonicalize, then the result of the original
comparison. The standalone sample uses the artifacts group's original
Rust functions for the two projections. Discovery, Cargo metadata and
construction of the scoped workspaces remain in Rust.

The first standalone Wasm probe matched 353 observations. A million
native comparisons agreed on the exact manifest spelling, request
to canonicalize and final result. Fixtures include a checkout at the
filesystem root, duplicate flags, attached short options, an empty
workspace and a member manifest that is also the manifest of another
workspace. Package queries must match the first workspace selected.

The first sweep rejected 207 of 230 changes. Twenty-three survived and
none timed out. Extra rows exercise empty, absolute, dotted and short
member paths. A private test entry checks lengths near u32::MAX without
allocating an enormous checkout path. The revised Wasm replay matched
425 observations, 394 distinct. The standalone run passed 25 batches
per mode, nine targeted checks and a further million native comparisons.

The second sweep rejected 242 of 246 with no timeouts. One survivor
continues a redundant member search after success. Three write a slash
immediately before copying the relative spelling over it for a root
of /. See mutation-survivors.tsv for the individual changes.

## Paths, chains and memberships in the group

All three K modes passed 1,391 batches. The Wasm runner compared
156 covered paths, 620 chains and 860 membership decisions on
live and frozen transcripts.
Optimized native replay passed one million cases per operation. Eight
original cases, one contract and the separate registry test passed.
All 34 contract bypasses failed, including the path and chain controls.
All six policy bypasses failed the original blocking case. Disabling the
membership check failed the unmodified game workspace case.

## Component order and package spans

K sorts source ordinals by component bytes, breaking ties by insertion
order. A bounded stack closes completed prefix intervals. The latest
package at a path wins. Declaration and package input flags propagate
independently. The owner span merges across excluded paths. A separate
counter includes intermediate trie nodes that do not name a path.
The temporary partial check in lo_units_path_ordinary mirrors the
receipt group's four exclusions. Replace it when that group publishes
its predicate. The original Paths structure still carries results to
the Rust event collector. Named timing data still bypass the tree.

The first standalone native run agreed on a million generated trees.
The first bounded variant failed with the following diagnostic.

```
probe.lo_units_index (function 15), declared on K line 148: Lean cutpoint check failed. Function not proved. See loops on K lines 159, 168, 177, 201.
```

Bounding both inner walks by the row count with explicit breaks fixed
this. The revised code again matched one million native comparisons.
A test helper using the reserved word out gave LSR0002 and was
renamed. The standalone run passed 32 batches in each mode on 251
distinct inputs, 255 Wasm comparisons and 11 targeted fault checks.

The ordering sweep rejected 112 of 116 changes without timeouts.
Two comparisons cannot see equal operands and two extra sifts affect
at most a one-element heap. The initial range sweep rejected 213 of
215 without timeouts. One survivor changed the empty predecessor
guard. If an excluded Cargo.toml sorts first but entered second,
its source ordinal equals the one-based owner of the first ordinary
name z. The mutant then overwrote the end of the excluded interval.

```
AssertionError [ERR_ASSERTION]: field 5 on [[1,6,4294967306,1],"zCargo.toml",[2,1,3,1,0,0,0,1,0,0,0,1,1,12,1]]
```

The revised corpus includes the two-row input. The first automatic
sweeps overlapped the compiler update. The group run repeats the
three test modes and the named faults on the new pin.

The second sweep rejected 213 of 215 changes, now catching the
predecessor guard. There were no timeouts. Initializing last to one
reads the first prefix start, always zero, until a real owner arrives.
The other survivor adds the declaration bit twice. The corpus now has
256 observations. See mutation-survivors.tsv.

## Stable path events

The reference uses the original path_cases tail and Cases::add. Each
harvest records the raw path pairs, actual package spans, row kinds,
two work counters and every event in the order the Rust sweep consumes
it. A counting pass and a scatter pass in K emit a flat list in that
order. The group adapter materializes Cases from this list. Rust still
assembles the initial path pools, appends the separately named timing
files and fetches package closures on request. The four timing constants
are a temporary copy of the replay and pieces groups' Rust inputs.

The standalone run matched 193 Wasm rows, 187 distinct inputs, 24
batches per mode and ten targeted mutations. One million generated
comparisons agreed on the complete native lists. The automatic sweep
rejected 189 of 194 changes with zero timeouts. Four changes count
work on the second pass instead of the first. The fifth examines an
empty list on workspace rows. All five are in mutation-survivors.tsv.

The compiler rollout interrupted an early staging check. Two launches
and a control build using the previous sources returned this diagnostic.

```
Lean certify gate failed on `number` (237 residual site(s)): base_scale10 (function 2) failed Lean cutpoint check
```

With compiler 91ed8193 and the rebuilt Lean checker the same inputs
passed, also starting with an empty cache. Neither the compiler nor
the vendored decimal code needed an edit in this lane.

## Path ranges and events through the group adapter

All three K modes passed 1,449 batches. The Wasm runner compared
515 sets of prefixes and 389 event streams including live harvest.
Both optimized native comparisons passed one million cases. Eight
original tests and one contract passed with 36 contract bypasses
refused. The separate registry integration case passed. Disabling
price application, range construction or event generation individually
failed its original assertion for the registry declaration.

## Naming the timing inputs

The scanner checks the raw command for either basename before splitting
shell words. It retains complete words before an unclosed quote, ignores
comments only at a word boundary and applies double-quote escape rules.
The K comparison treats paths as Unix components. This replaces
check_timing_inputs. The four names stand in for the replay and pieces
constants. Byte equality for declarations stands in for the receipt
helper. Replace those local definitions when their groups land.

The first native run stopped at native.rs line 156 with
`called Result::unwrap() on an Err value: BoundsTrap`. The Wasm status
assertion printed `1 !== 0`. Slice.eq_at traps on a short suffix. Checking
the remaining length before testing each candidate fixed both runs.
The standalone run matched one million native comparisons against the
Rust implementation using shlex, 513 Wasm observations and 499 distinct
inputs in 32 batches per mode. It refused all ten targeted changes.

The first reader control left the pooled-input audit green. The runner
reported `unexpected status 0` for the unmodified
blocking_rows_retain_their_inputs_from_the_pooled_selection test when
closure returned an empty set. This audit can still find unrelated
retirements. The separate closure contract remains in place. The new
control disables the gate that selects rows for the pool audit.

The first two sweeps returned the following results.

```
timing_paths.lsrk 198 seeded, 164 refused, 0 timed out, 34 SURVIVED
timing_words.lsrk 210 seeded, 185 refused, 0 timed out, 25 SURVIVED
```

Adding 58 paths and commands exercised ASCII class boundaries, long
runs of leading ./, quoted separators and partial component matches.
The expanded standalone replay passed 571 Wasm observations with 557
distinct inputs in 35 batches per mode. The same ten changes failed.

The second sweeps reported the following outcomes.

```
timing_paths.lsrk 198 seeded, 185 refused, 0 timed out, 13 SURVIVED
timing_words.lsrk 210 seeded, 196 refused, 0 timed out, 14 SURVIVED
```

Two survivors needed more evidence. A same-width misspelling in
an intermediate path component and an escaped trailing underscore
in double quotes exercise them directly. The updated Rust harvest
includes both misspellings and that command. Keep the sweeps above
as historical counts and record the targeted refusals separately.

All 574 observations passed the Wasm comparison. The 560 distinct
inputs passed 35 batches per mode. All 12 targeted mutations failed,
including component and underscore.

## Workspace acquisition

The reference retains the manifest loop in Scope::new, substituting
recording callbacks for canonicalization and metadata acquisition.
The driver keeps the existing root canonicalization and metadata
decoder, including package and target validation. K chooses the next
manifest, issues the command, checks the canonical answer and decides
whether to wrap a refusal. The actual dependency on the process module
tests the same stop prefixes in the standalone and combined graphs.

The first standalone build reported LSR0202 for base_find and
base_whitespace. Both functions are used in later process fragments.
Omitting only that unused import while staging the single policy file
fixed the build. The generated replay initially passed the mask and
error arguments in reverse order and reported LSR0109. The corrected
runner passed 13 batches per mode with 100 distinct transcripts,
324 Wasm observations and ten targeted mutations. The native run
agreed on a million pairs of resolution and metadata outcomes.

The first sweep returned `401 seeded, 366 refused, 0 timed out,
35 SURVIVED`. Added initial and terminal envelope assertions, checked
invalid roots and cancellations, and supplied synthetic lengths at
and beyond the 32-bit limit. The final sweep returned `401 seeded,
394 refused, 0 timed out, 7 SURVIVED`. The two length substitutions
affect the byte comparison only after the lengths agree. Other
survivors write already-zero offsets or change a word outside the
published span after completion. See mutation-survivors.tsv.

## Ordering the budget diagnostics

The original path_errors sort uses byte order and preserves ties.
K uses a stable merge of source indices. The reference keeps the
original sort and error extension statements, with source ordinals
as diagnostic strings so equal keys remain distinguishable. Paths
with an embedded zero, multibyte names and punctuation demonstrate
the difference from component order. The standalone run matched
132 Wasm inputs, 131 distinct and 17 batches per mode. A million
native comparisons agreed on the complete ordered output.

The ordering sweep returned `58 seeded, 47 refused, 2 timed out,
9 SURVIVED`. Both timed-out variants compiled on a separate run and
failed the Wasm assertion. Run `python3 -B oracle/retry.py warning_order`
to reproduce those failures. The original TSV retains the timeouts.
The separate warning_order-retries.json has the changed source digests
and output. The extra pass and empty range cases, the end clamps and
the final copy have explanations in mutation-survivors.tsv.

## Copied declaration pricing

The two K indexes store reader signatures and declaration locations.
Each hash hit checks the original bytes. Reverse insertion and forward
chain traversal preserve the Rust order of duplicate matches. A lookup
visits the full dotted suffix first, then its prefixes in order, then
the empty suffix for nonempty input. A leading dot can therefore visit
the root twice. K uses the existing active interval tree to charge a
command only once even when several rows read it. Both work counts
and visit order are observable.

Rust still reads the parsed TOML string fields into the input table.
The extraction keeps the pinned copy_costs and Active implementation.
The first standalone build reported LSR0105 and LSR0107 because I
marked only the first of two mutable parameters edit. Giving each
one its own edit annotation fixed the build. The native comparison
passed one million cases and Wasm replay matched 216 observations.
Additional Wasm guards check a short state, a short output, a missing
unit, a bad source and an overflowing whole-table sum in checked and
wrapping modes.

The new dotted overflow guard initially asserted `14n !== 12n`.
The original Rust loop increments work for each ancestor on both
passes, including an ancestor without a matching reader. The added
prefix contributes two visits to the lookup counter. Counting those
two steps corrected the synthetic expectation. The unmodified Rust
observations are unchanged.

The original full sweeps retained these outcomes.

```
copy_keys.lsrk 164 seeded, 142 refused, 0 timed out, 22 SURVIVED
copies.lsrk 207 seeded, 198 refused, 2 timed out, 7 SURVIVED
```

The two timed-out builds retained the changed source. It matched
the file comparison on line 13 and the work counter on line 49
byte for byte. `python3 -B oracle/retry.py copies` compiled both
and recorded both Wasm assertion failures in copies-retries.json.
The initial sweep lacked a nested checked overflow and a source
exactly as long as its id. The updated guard includes both, and
also exercises overflow at the prefix of a dotted suffix. Keep
the initial failure counts separate from the targeted results.

## Adapter probe before the complete replay

Eleven original cases and the contract passed through the unit
adapter. It refused 40 contract bypasses. The separate registry
case passed. Gate, timing and host overrides failed the intended
pooled-input, timing declaration and census tests. The original
workspace failure test also failed with the manifest loop disabled.
This probe preceded the last extra timing inputs and copy overflow
guards. The previous evidence file describes the earlier group.

## Scaling the live directory replay

The reader and census harvest produced 32,853 live lookup observations.
The original file repeated its directory tables and occupied 435,618,795
bytes. After the K runs the Wasm comparison terminated at lookup.js
line 61 with the following output.

```
Error: Script execution timed out after 5000ms
code: 'ERR_SCRIPT_EXECUTION_TIMEOUT'
```

With a tag for consecutive uses of a table, the same observations took
1,786,924 bytes. Decoding the two formats and comparing every distinct
table, path, result and visit count produced identical sets. Keeping
486 fixed observations as well gave 15,430 distinct inputs. The Wasm
harness matched all 33,339 calls with five seconds per 256 records.

The first compact generator let a K test visit up to 2,048 paths.
The native runs agreed. Pilot returned `Trap(FuelExhausted)` in seven
of 28 tests. Sharing the table literal through a helper instead puts
the original bound of 16 paths on each test. The Pilot fuel limit
remains 5,000,000. Each path still builds the short and full indexes.
The compact lookup replay passed all 967 tests in all three modes.

## A longer workspace member trapped the path comparison

A member component longer than the rest of the manifest path made
`path.eq_at` in lo_units_member_path read past the path and trap.
Rust's Path equality returns false there and goes on to the next
member. The Wasm replay of a 23-byte member reported `1 !== 0` from
membership.js. lo_units_member_path now refuses a component longer
than the remaining path before comparing. The Rust sampler gained two
layouts, a 13-byte member followed by the matching one and a lone
21-byte member, for both packages. The targeted Rust harvest added
four rows to oracle/membership.jsonl (429 lines, 398 distinct). The
committed K before the fix fails that file. The fixed K passes all
429 calls, and the named sweep refuses all 11 changes, including
`too_long` and `suffix`, which only the new rows distinguish.

## Declaration decoding in K

lo_units_decode in decode.lsrk replaces `toml::from_str::<Unit>` and
the `requires` key probe in parse_unit. It reads the file with the
vendored base TOML reader (../vendor/toml, 16-word events), projects
it with base_toml_project schema 4 and maps the rows into 26 header
words plus list words. Refusals are the Rust table_error bytes,
including the extension advice after an unknown field or variant.
The caller lends events, text, rows, dst and unit words. A zero
result asks for larger loans and publishes nothing.

One Rust case differed from the vendored projection: an `awaited`
array. serde's derived Awaited visitor accepts a sequence of reason,
until and diagnostic, ignores extra elements, and reports a short
sequence as `invalid length N, expected struct Awaited with 3
elements`. The projection reports `invalid type: sequence, expected
struct Awaited`. decode.lsrk recognizes that refusal, applies the
sequence rules itself, removes the key with base_toml_remove when the
sequence is accepted and projects again. Projection order is sorted,
so an earlier refusal still wins, as in Rust. 28 targeted Rust
samples pin this down. The difference belongs to base/toml and is
reported there; no vendored file was changed.

The Rust harvest (units::lo_decode_cases plus every units:: test)
gave 1,484 distinct observations: all 786 declarations in the pinned
tree, 670 fixture and sample tables and 28 sequence cases. The Wasm
replay matched all of them and 5,879 short-loan retries. 1,373 cases
with at most 1,024 source bytes run as 344 K tests in all three modes.
All 16 named changes are refused.

The vendored modules certify no_alloc on functions that call text and
number. Imported from separate modules they fail the Lean gate under
335a4d45 (`base_toml_sorted failed certify no_alloc`). The unit build
and the combined driver therefore stage one base.lsrk joining fields,
number, text and the six TOML modules, and rewrite those imports.

## Mutation triage of the validation, settings and selection slices

The first kmutate sweeps of the twelve new slices left 56 survivors.
Retesting each one against the strengthened harness refused 23. The
harness had four real gaps:

* No test called the message functions with a code outside their table.
  definition.js, settings.js and limits.js now require 0 and an
  untouched buffer for codes such as 0, 8, 23 and 4.
* A path or command that is not UTF-8 has no Rust debug spelling.
  definition.js and settings.js now require the refusal word for one.
* The reply-3 owner loop in declared.lsrk ran even without an owner. A
  Rust row with an empty package name and no owner now distinguishes it.
* Selection used exact timing names, but no changed path was spelled
  with a leading `./`. 32 harvested rows add that spelling.

Five more definition rows and one settings row (a blank build reason
after a valid one) came from the pinned Rust. After fresh sweeps, 33
survivors remain over 1,538 seeded faults. Each has a reason in
mutation-survivors.tsv. Gate tags never take the value 3, and bit 0 is
clear under a true gate. A binary search tolerates any midpoint. Some
fixed buffers are larger than their contents. The reply-0 reset makes
some stores redundant. A missing budget is projected as 0. The two
Awaited words are absent together. The pinned browser limit and early
target count are both 4. Two mutants turn a binary search into an
endless loop, and one moves a span start out of range so the scan never
ends. oracle/retry.py reruns these three. Each was stopped after 120 s,
while the unchanged check finished in about one second.

## Decoding under one million mutated declarations

The first decode sweep refused 397 of 500 seeded faults. Most of the
102 survivors were capacity guards. A precheck that reserved
`2*s.len+512` bytes of dst made those guards unreachable. The precheck
now reserves only the refusal prefix. The Wasm replay searches each
row's least events, text, rows, dst and unit loans. It requires the
full answer at that size and a retry request one below. A refusal must
not need unit words. Two samples that set every Unit field, in both
orders, make sure a defaulted row no longer ends every projection.

oracle/decode_compare.rs takes the 786 pinned declarations and the
samples and applies one to three edits at character boundaries:
deleted ranges, inserted TOML tokens, and repeated or dropped lines.
It then compares parse_unit with the K decoder on one million inputs.
The first runs found three behaviors of the vendored TOML modules that
differ from serde:

* A unit variant given as a table, such as `platform.linux = "p"`, was
  accepted. serde wants an empty table or array and otherwise reports
  `expected table, found string` or `expected empty table`. decode.lsrk
  now retags such a platform table as an integer before projecting, so
  the projection refuses it exactly where serde visits it in sorted
  key order. It then writes serde's message for the value.
* An unknown variant given as a table was located at its value. serde
  names the key. The reader keeps each key's source span in event
  words 2 and 3, so decode.lsrk moves the excerpt there. Mutations
  found dotted keys, headers, arrays, quoted keys with `]`, newlines
  before `=` and comments. An earlier byte scanner missed several of
  them. The event span handles all of them.
* The reader converts integers and floats while reading. toml 1.x
  converts them only when a field is deserialized, so an unknown or
  missing field can win. 172 of the million inputs are refusals of
  this kind. Fixing it needs scalar text in the events, which belongs
  to base/toml (BLOCKERS.md). The comparison counts these refusals
  separately and fails on any other difference. lo_decode_numbers
  keeps 28 Rust cases, and the replay lists the 14 that differ.

The final comparison found no other difference in one million
inputs. 67 new Rust rows from these classes are in oracle/decode.jsonl
(1,551 lines).

## The budget report on the shared catalog

On 2026-12-16 the whole body of Units::budget_report_for moved into K
(report.lsrk). It is the first consumer of the published unit catalog
(shared/unit_catalog.lsrk). The Rust adapter converts Units to catalog
words, lends ten loans and builds BudgetDistribution, the errors and
the priced rows from K's result words. Before this step, Rust called
the K pieces (pricing, path ranges, endpoints, the projection, the
workspace sum, margins, warning order, copies) one at a time and glued
their answers together. K now does that orchestration as well: the path
cases, the prefix table, the owner ranges, the closures, the sweep,
the every-path refusals, the error order, the copied declarations and
the ranking.

Correctness evidence:

* 1,000,000 native comparisons of the stock report and the K report on
  sampled catalogs, alternating with and without priced rows. Medians
  compare as bits. The sampler covers packages with non-ASCII names, a
  nested and an empty directory, the recorded timing file as a package
  directory, dependency names with no package, copied units and a twin
  unit that differs only in budget presence (None or Some(0)).
* 600 frozen harvested stock reports, plus a live harvest in the full
  check, replayed on wasm32 from empty loans. Every result word, the
  five work counters, leader names and prices, error text and priced
  rows must match. Each vector is also replayed with a refused catalog
  and with too many or too few input flags.
* 75 K tests over the same 600 vectors in native-o3, native-asan-ubsan
  and the Pilot.
* 16 named faults, each refused by the Wasm replay.
* The adapter contract and the unmodified registry integration test
  pass through K and fail with `LOOP_UNIT_BYPASS=report`.
* kmutate tried 500 of 1,501 possible faults: 412 refused and 88
  explained in mutation-survivors.tsv. Two of the 88 were test gaps
  (a refused catalog and mismatched input flags). The replay now refuses
  both, checked by a single-mutant rerun. The rest are storage failures
  of unbounded arenas, consistency checks on sibling K answers, and
  equivalent forms.

Ownership and failure: within one call K owns the five catalog arenas
and every scratch arena. A short loan names the loan and its need
and publishes nothing. A refused catalog names its word. A failed
consistency check names its step. The host owns Units, the conversion
and the final Rust values.

A difference that the comparison controls rather than removes: Rust
caches each package closure in a OnceLock and counts closures and
dependency edges only when it fills one. K computes the closures the
report needs on every call. The counters agree on a fresh Units, which
is how both the harvest and the comparison run. After an earlier
selection or report on the same Units, Rust counts fewer.

Authoring friction (also in BLOCKERS.md): the entry has 21 stages over
ten loans. Loops in the entry failed the Lean cutpoint gate until each
moved into a small helper. A depth-first walk that popped a moved stack
inside a `while` was refused, and now keeps an explicit size. An arena
cannot be lent as a slice, so every invocation reloads the catalog
from words.

Weak evidence: the catalogs are sampled, not the 786 pinned
declarations. The mutation sweep sampled a third of the possible
faults. Outside the check, the whole adapter test binary (509 tests,
two threads) ran once with the report, load and owner adapters in
place: 489 passed, 8 failed and 12 were ignored. The same 8 fail in the
harvest build of the same tree, which keeps the stock bodies and only
adds logging, so none is attributed to K. Two name their cause: the
copied tree has no main branch, and the receipt digest covers source
the adapters change. None of the 8 is among the tests the check
selects. A whole-binary run under LOOP_UNIT_BYPASS=report was stopped
after 201 tests to free a process slot and is not counted.

## Tight loans in the decode replay

The decode sweep on 2026-12-16 seeded 500 of 965 possible faults in
decode.lsrk. 427 were refused, none timed out and 73 survived. It ran
from 00:06 to 01:20 CET. The pinned compiler changed from 335a4d45 to
3214567e at 00:26, so about a quarter of the mutants were built by the
earlier compiler. Every retest below ran on 3214567e.

Most survivors pointed to one gap. The replay found each loan's least
size, required the full answer there and a retry one below, but did not
require the call to use the least loan. A guard that asked for one more
byte than the decoder writes passed. The replay now fills each least
loan with a marker and requires the call to write its last element. It
allows three documented floors where the contract permits slack:

* a rows loan of exactly 10 words, the entry precheck (line 273);
* a dst of 16 plus the file name length, the refusal prefix;
* the dst of a declaration whose awaited is an array (line 293, below).

It also scans every dst and rows size below the least one for each
declaration with platform or awaited and for every fourth other vector.
20 Rust samples (awaited arrays with numbers, infinities, NaN and
trailing comments, platform tables and arrays, check as a number) and
three long file names add 23 rows to oracle/decode.jsonl (1,574 lines).

one_mutant.py rebuilt each surviving mutant, one occurrence at a time,
and reran `bash check.sh decode`. 28 of the 73 now fail. One of
them, the second `and` of line 295, needed four more Rust rows: a key
that sorts before `awaited` and is refused first, beside an awaited
array that is refused or accepted. Those rows bring oracle/decode.jsonl
to 1,578 lines. mutation-survivors.tsv explains the other 45. 37 are
equivalent or unreachable, from the code and a probe of the projection
rows. Eight are not refused because of the over-ask at line 293 or the
reader's event layout (line 326). The decode mode of check.sh replays
1,564 of the 1,578 vectors and lists the other 14, whose numbers the
vendored reader converts early (BLOCKERS.md). It made 6,134 short-loan
retries, found 7,698 least loans and scanned 418,917 smaller loans. Of
the least loans it checks for use, 6,096 were tight and 38 sat at a
documented floor.

Line 293 over-asks. When the projection refuses an awaited array with
`invalid type: sequence, expected struct Awaited`, line 293 requires
room for that refusal and the prefix before the decoder knows whether
serde accepts the sequence. When it does, the published bytes are the
other fields plus the three strings, which can be fewer. On that path
the least dst is set by line 293 and not by the bytes written, so the
replay allows slack there. That hides off-by-one changes to the later
guards (lines 298 and 344) and to the end lo_units_decode_used finds.
Moving the check after the sequence decision would make the path
tight, but any edit to decode.lsrk needs a fresh sweep, so it waits for
the optimization pass. The over-ask changes no answer: the caller
retries with the larger dst.


## Requirements through the output table

`Unit::missing_requirements` now answers through units/output.lsrk and
the published ../shared/process_output.lsrk (see ../research.md, "The
process output table"). Rust still runs each requirement through the
caller's closure and returns its first error unchanged; the adapter
projects each command and Output, and K decides which runs failed,
trims and cuts each log and writes the message.

Evidence, from a dry run of the adapter tree outside the check
(2026-12-16, compiler 3214567e): the contract, which compares the K
message with the stock body over 604 fixed and seeded runs, and the
unmodified test
tests::followup::requirements_resolve_the_configured_executable_in_the_working_tree
both pass, and both fail with LOOP_UNIT_BYPASS=requirements. The
unmodified hourly_records_keep_generated_reasons_with_large_logs (five
failed requirements, each 2,001 scalars of log) passes through K and
fails under the bypass when its temporary files are on the root
volume. It stays out of the units check, whose temporary files are on
the shared build volume where the hourly dispatch refuses to start with
less than 32 GiB free.

What Rust still owns here: running each command, the first-error
return, and the Output values themselves. Cost: one projection and one
K call per Unit::missing_requirements, plus a second call when the
first message loan is short. No timing was taken; requirement commands
are shell processes, which dominate the call.
