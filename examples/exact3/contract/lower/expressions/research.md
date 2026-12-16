# Command ordering

The oracle parses the keyed reveal cases from llp1245_regressions and probes
each command family with missing, repeated, reordered and seeded keys. It
identifies the Rust output by reference equality within each call. K receives
explicit outer and inner IDs. The first named match wins, while reload and
popover retain the raw first argument. K borrows checked storage and preflights
capacity before writing. The destination and text remain with the caller.
No publication is possible on error. The test reruns each nonempty case with
one slot missing before the exact fit. An order swap failed the parity run.
The scope of this measurement excludes expression evaluation and plan encoding.

## Baseline and shapes

The seven alternating pairs in oracle/baseline.csv measure 100,000 playSound
calls with duplicate gain, five other fields, and complete result comparison
per process. K includes packing the borrowed arguments and rebuilding the
Rust result. Peak RSS covers the whole child. The bridge is substantially
slower here. This single workload does not establish shipping parity.
The declaration pass calls the caller's ty_id service in authored order.
The private reference module is compiled unchanged against a recorder at
that boundary. The external Rust tests exercise the actual type interner.

## Bytecode

The checked tree is a postorder projection. A smaller child ID ensures
that the explicit frame walk terminates even for an invalid cycle. A body
owns the Plan assembler, label and patch arenas. It copies bytes only after
finish and capacity checks. The assertion and route fixtures compare the
entire body including final Return and absolute jump targets. Each is
also replayed one byte short. The input string IDs for these comparisons
come from the Rust builder. The separate evaluation cursor preserves ordered
errors and suppresses the RHS after a failed LHS. A complete K entry job
still needs the type and string interners, shared expression expansion and
locale baking. The adapter exercises the crate tests in a disposable copy.
The first run with shape and command substitution passed 205 ordinary tests,
25 exact-core-eval tests and 3 width tests. Only shape registration ran in
the last group, so the width ledger remained open.

## What the tests establish

The ordinary lowering tests alone missed both evaluator cursors. A separate
Cargo example invokes the real public evaluation APIs in the adapted
workspace and compares the harvested output. The stock harvest compiles
the private shape source against a recorder. The adapted capture invokes
the K schedule through the same recorder. The stock Plan assembler also
supplies reference bytes for private checked rows where no source context
is available. These synthetic rows test instruction order and operands,
not type checking. The action, function, route, assertion and constant
fixtures additionally start with source text and the pinned front end.
Only four reveal inputs are extracted from a repository regression test.
The harness does not extract every fixture of the surrounding crate.

The value generator uses seed 1243. One eighth of its inputs enumerate
all tag bytes with varying suffixes. The others nest scalar, option,
record and list encodings and vary truncation, byte corruption, trailing
data and depth. Unmodified Plan accepted 399,236 and refused 600,764.
On accepted inputs the comparison covers both the inline operation stream
and the derive schedule, with each reservation relocated, and the text.
Number operands compare by bits except for NaNs, which compare by class.
Dedicated checks distinguish opposite signed zeros and keep integer words exact. On refusal it compares the Rust debug text
including counts and lengths. The generated comparison uses the native
release ABI. The smaller committed set also runs in the sanitizer,
interpreter and Wasm. Validated static references retain one cache entry
per declared name. No type ID enters the K cache before publication.

The command workload includes Vec allocation, projection to explicit
indices, UTF-8 range checks, ABI crossing and reconstruction of borrowed
references. Median elapsed time in the first seven pairs was 4.71 ms for
Rust and 63.07 ms for K per 100,000 calls. Median process peak RSS was
2,228,224 and 2,441,216 bytes respectively. In the final rerun recorded
in oracle/bench-current.csv the respective medians were 14.45 and 260.08
ms, and 2,228,224 and 2,506,752 bytes. Other builds were running on this
shared machine. The result measures a bridge with packing on each call,
and cannot predict the performance of a K caller retaining its rows.

## Dependencies and limitations

The unchanged Plan files in vendor/plan are from the lead's Plan snapshot.
The type algebra and collection files are copied from the contract types
port. The base snapshot is supplied by the lead. For picture validation
the K pass uses base_map_bytes and its own last-attribute selection.
The group-local postorder projection and service cursors are the borrowed
form of the live job. Templates use the vendored exact-num JavaScript
writer. Static strings and numbers fold together. A dynamic part requests
expression compilation and the K part rule decides conversion and concat.

A skipped-call probe returns a default result before each generated ABI
call in turn. A trace records reach but cannot by itself reject a skip.
The observed process must fail or change the Rust capture. Direct private
controls cover guards and requests that the source fixtures cannot reach.
An early run stopped at `AssertionError: cl_expr_visit`. The original
sample gave the same answer when the visit mask was zero. The probe now
checks both action mode and nested motion as well as the general examples.
The same issue affected budget, carrier, status and argument limits on
the earlier compiler. The updated controls exercise nonzero outcomes.
The three operand tests
exercise the original generated wide programs. The first refusal belongs
to the type checker, the second to the expression operand check and the
last to foundation's local cursor. They share a single sequential run.
None of their Rust test bodies is translated or edited.

## Misses found while widening

* The first adapter that reached width tests gave only a shape trace.
  Substitution now reaches ct_collections_shape, cl_expr_field_operand
  and cl_next_local. A later run failed its trace assertion because the
  binding instrumentation matched only the cl_ prefix. The collector now
  also recognizes that explicit type-checker entry.
* An in-flight fixture update produced `AssertionError: adapted harvest differs`.
  Both files for that run were identical. The adapter now compares with
  the stock harvest from the same invocation, after it matches the
  committed vectors. A subsequent unmatched adapter revision gave
  `AssertionError: {'cl_expr_code'}`. The closed evaluator now directly
  consumes the assembled bytes. The Plan projection initially failed
  with `error: missing documentation for a method`. The adapter documents
  the byte interning method.
* Early mutation output included `SURVIVED static_data.lsrk:63
  ops.len-pos<2 -> false`. An empty record with one spare word now tests
  that boundary. Other misses included an invalid shape range, inactive
  ID payloads, assignment, a missing derive load, the cross-carrier
  conversion, let cleanup and the first statement tag. The last one was
  `SURVIVED stmts.lsrk:34 < -> <=`. Exercise both a standalone let
  and a block that releases it. The latest checks include this mutation
  as a separate targeted fault as well as the deterministic sample.
* An assertion retry test initially failed to build with
  `[LSR0002] expected binding name; found \`out\``. The local now uses
  the name items. The test retries a short result buffer, commits the
  same pending left code and rejects duplicate completion.

The mutation driver joins the production dependencies with committed K
tests and generated calls to replay the fixed TSV. Every implementation
file gets four trials at seed 1243. Each private file also gets the
default seed and 40 trials against its smaller dependency closure. Each
focused run checks for its corresponding Rust vector group before starting.
Overlapping samples are trials, not unique source edits. A compiler refusal, a trap or a parity failure can
reject a kmutate sample. The additional targeted replacements require
a reported failing K test. An accepted mutation is never silently counted
as a refusal. See BLOCKERS.md for the build issues and remaining ownership
gaps.

Four changes in the wider sample survived before the boundary tests
were added. An enum stack exactly as deep as the type table was refused.
An empty package at the end of the byte plane was rejected. A comparison
unconditionally converted the right operand. An unknown template tag
was interpreted as dynamic input. The tests now pair the exact depth
with a cyclic type, the empty slice with two invalid ranges, the mixed
carriers with equal carriers and malformed template tags with dynamic
parts. The driver also checks that each targeted replacement has a
unique source site. Adding a second phase-2 branch required qualifying
the assertion replacement with the pending left operand check.

## Inventory validation

The lead's inventory normalizes trailing newlines when merging ledgers.
This group retains the brief's 2,942 physical lines. The aggregate counts
2,949 split segments. The stock oracle's tab-separated records deliberately
use an empty last column for empty text or an empty result. For example the empty evaluation in row two ends in a tab.
Removing that delimiter drops the last field. The whitespace check
outside the vector file is clean.

## Widening on the new compiler

Both dynamic byte comparisons are now bounded cl_same calls. The new
command and shape cases compare equal-length distractors at nonzero
offsets. The joined library checks declaration uniqueness. No private
arithmetic f32 literals, Slice[i64] or unresolved functions were needed.
The new Wasm test hit a cutpoint limit on the malformed picture loops.
BLOCKERS.md records that output and the slice split that cleared it.

* Static data uses its own stack and job-local derive cache. A first
  implementation collected type requests after the shape walk and could
  hide the earlier type error. The ordered tape now retains the prefix
  through the failing row, including the type reservation. The adapter
  maps Ty references to a finite graph and services the resulting requests.
  Serialized values carry u32 lengths. The oversized list diagnostic is
  tested separately because that size cannot appear in this encoding.
* Evaluation uses a disposable job. The adapter materializes the Rust
  service objects referenced by a K job and borrows Checked. K requests
  sharing, declaration, both expression sides, locale bake, and finish.
  Refusals retain the original error order and no partial plan escapes.
* Tagged enum constructors zip the active payload and emit typed zeros
  for all other variants. A postorder work stack visits recursive fields.
  Match arms consume the binding count returned by match_view. A stale
  count used to survive mutation. The tests now refuse it explicitly.
* Statements retain source IDs as well as line and columns. K scans the
  projected forest for reads, schedules temporary locals and rebases retry
  branches and action PCs. Projecting names, children and type handles can
  cost more than the original short-circuit lookup. The final statement
  changes exposed three surviving edits, `not cl_text(tag) -> false` and
  disabled comparisons for share and scrollIntoView. Test both valid and
  malformed tag bytes and verify the precise order of validation requests.
* The general expression adapter still borrows the reference visitor.
  A resolved K occurrence cannot recover a checked scope from an integer
  in isolation. See the reduced example and line ranges in BLOCKERS.md.
  The direct ABI assertions complement the stock comparison. They do not
  establish that every service can be supplied by the current K entry.


## Clean checkout audit

A review of refusals found that the adapter omitted the backticks around
the two quoted sortBy directions. The reference capture now takes that
message from the original expression source and compares it byte for
byte. K writes the public messages, including field names and counts
above u32::MAX. The eight diagnostic vectors cover all five kinds.
Additional tests cover short buffers, malformed UTF-8, missing targets
in four tables, and the precedence of an oversized table over a missing
index. Transport counters use checked conversion. Packed IDs, opcode
ordinals and the two halves of an f64 still use explicit bit extraction.

The first wider default sample reported eight survivors in expr, fourteen
in callbacks and one in commands. Stock Plan bytes now cover the last
item index and the no-op string formatId path. Direct tests exercise
status opcodes, carrier and call precedence, an empty range at the end
of the command text, scope and depth transitions, exhausted locals,
unplaced labels and a full output arena. For the limits file, four edits
are equivalent. The ledger identifies the effects of decimal formatting
and the propagation of the failed append sentinel.

The first new K tests failed on a reserved binding name and field
order. The messages included `[LSR0002] expected binding name` and
`[LSR0109] expected constructor field`. Renaming fail to refusal and
listing expansions before steps fixed the tests. A standalone mutation
trial outside the driver also reported "the command does not pass on
the unchanged copy". With the same SDK discovery as the driver the
unchanged program passed and all four seed-1243 edits were refused.

## Independent review and compiler update 6

The earlier 60 probes measured a combined executable. Removing all
example-side calls left 46 reached bindings, 11 of which could return
defaults without affecting those cases. The live fixtures now exercise
effects receivers, typed activity sends, canvas messaging, shared
expressions, origin writes, argument ordering, nonzero slot and field
indices, inferred carriers and repeated function calls. They compare
plan bytes with the unmodified crate. The initial action fixture failed
analysis with `analyze-read-after-assign`. The observe call now uses a
different slot. The shared expression case uses expanded checking and
inline lowering so shared reads are materialized in the compared plan.
See AUDIT-RESPONSE.md for the fallback experiment and the two static
data mutations.

The combined inventory command at integration b6a8643bd failed with
`AssertionError: contract/lower/src/termination.rs`. GROUPS.tsv marked
term done while its own ledger marked that path partial. The expression
group owns neither file. The group checks the seven assigned physical
counts and its own inventory separately.

## Callbacks in the open visitor

The Rust adapter used to emit Map, Filter and the entire sortBy wrapper
while the K postorder visitor already had a callback assembler. The live
visitor now reuses that assembler through cl_expr_callback_scope. The
first step borrows the local cursor, frame and patch arenas. The patch
offset identifies the opcode and splits the bytes before and after the
typed child. The builder still supplies the absolute end label because
the child can emit an arbitrary number of instructions.

The reference reserves an optional list local before validating the
arrow, then two locals even for a zero-parameter arrow. A failed second
reservation retains the first. A failed nested body releases only this
frame’s reservations. The result distinguishes each failure, preserves
the local count and leaves any unpublished bytecode private. Checks
cover the last successful counts, both reservation failures, invalid
projections, short output, nested maps and a filter inside sortBy.
The first K helper mixed a shift and comparison without parentheses
and got LSR0010. Writing `(result>>32)!=1` made the intended comparison
explicit. See BLOCKERS.md for the remaining generation dependency.

As an additional scratch experiment I enumerated each starting u16
local count, Map, Filter and both sort directions, arrow present or
absent and argument counts zero through three. I used next_local from
the pinned error.rs in reservation order and exact_plan::asm::Asm for
the wrapper bytes. All 786,402 layouts and 1,310,750 refusals matched,
including the local count on error and unchanged output buffers. This
isolated experiment does not test typed inference. It is separate from
the automatic clean run and its counts in evidence.json.

## Failure injection for the shared services

The first clean run at bcacc72a15 stopped with five unaccounted edits
in visits.lsrk. Removing the root parent guard is equivalent because
cl_occ_add refuses every present parent for the first row. The other
four concerned failed admission, a missing lookup and a broken or
incomplete cleanup. The mutation workspace now injects these replies
only for generations 990 through 993, with 994 as a positive control.
The production checks still import the unchanged lead modules. The
occurrence snapshot is private and the caller discards it on refusal.

## Using the three published services

The seven-module build uses the lead's occurrences, typed and functions
files directly. The assembler imports the same base byte map as the
function service. Joining a second copy failed with LSR0203. The lead's
services stay outside the private source count. The function lookup now
uses the returned pair for both the parameters and the expression. A
duplicate name replaces the last paired declaration. An unpaired tail
cannot replace it. A miss reaches cl_fn_select, preserving builtin order.

The entry lends declaration and rewritten-body arrays. K fills the index
and serializes its rows into caller-provided buffers. Each lookup restores
the row arena, so the current native adapter pays linear conversion work
per lookup. The closed-body path also emits twice. The first invocation
lends bytes to the builder. The second reconstructs the private range,
checks every admitted byte and commits the builder's offset. A fragment
never gets a code handle. A single resident K job could retain the arenas.

The reference FnBudget map used expression addresses. The scratch driver
instruments the pinned type checker's recursion to emit ordered parent
and child events and typed results. It leaves condition checking,
unification, short circuits and errors in contract-types. K assigns the
occurrences, splits new lexical scopes, stores missing and failed results
separately and links the children. Each invocation has its own handle
space. No identity passes between independent invocations. The producer
trace is dropped before lowering the arms. On success or either refusal
the adapter passes just the K snapshot to cl_expr_clear_visits. K checks
the generation, restores and drains the chain, and invalidates the snapshot.
Typed references outside that trace borrow one scope and one checked type
per fragment. A job-wide checked visitor is still needed.

The first adapter smoke test used a library that predated the new clear
entry and stopped at the expected-entry assertion for cl_expr_clear_visits.
The original TSV also lacked an open ternary in the mixed executable.
Both programs now run the live fixtures, including malformed left, right
and nested arms and two calls to the same function with a nested ternary.
The mixed comparison checks these fixtures followed by every TSV row.
The public executable has no example-side FFI controls. Its name map and
type trace are independently required by the per-entry bypass checks.

An exploratory mutation run crossed the compiler switch and was stopped
after the snapshot layout changed. It is excluded from the counts. The
fresh run used the committed consumer. The separate Update 7 JSON batch
reported complete entries for both parity.lsrk and visit_tests.lsrk and
zero entry errors. The driver also runs each file separately, requiring
an exit code of zero and a complete passing count.

The first two repository checks reached the LLP step and reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` The standalone reference check
passed. After the clean run, the unchanged `npm run check` command
passed in 28.77 seconds with zero errors and zero unchecked references.

## Consuming the checked and syntax interfaces

At 03cc742837 the lead supplied eight services used here. The compiler
builds 18 modules including the consumer, assembler, declarations, base
table, five contract-types modules and the syntax document. The six
type and syntax siblings are byte-compared with their upstream paths
before staging. The group also uses the syntax tree's codec generator
in the scratch Rust checkout. No generated syntax is needed for K-only
replay. The flat group join, including the shared modules, passed release
Lean with 2,599 of 4,147 sites certified. The parent inventory accounted
for all 186 paths. Its source assembler collected 553 files, clearing
the earlier color mismatch. It did not include visits.lsrk. See NOTES.md
for the separate consumer and assembler inputs.

K now selects the closed subtree path and builds its postorder edges
from cs_expr_children. The caller interns only the strings of an
accepted projection. An unsupported tag requests the general visitor.
A broken document or failed emission never does. The file loan is the
original list of function declarations, including parameters, types
and bodies. K reads and checks the authored body and returns the name
range for each declaration. The rewritten body for the inline call is
the corresponding entry of the shared list and can be a different tree.

The lowering overlay lends frame contents, preserving empty regions.
It no longer calls Scope.lookup in expr.rs. K constructs the lexical
directory and determines the nearest spelling, region depth, target
and checked type. The Rust spelling table encodes equal strings with
equal IDs. Type IDs come from ct_ty_intern, including real Unknown,
nominal carriers, list bounds and action parameters. Field overflow
uses the wide checked position so the author sees the actual index.
The isolated function, arrow, option arm and let bindings take their
slots from cl_locals_push and cl_locals_resolve. A Rust Scope is still
needed by the unported checker. Each query rebuilds its temporary
directory, so this boundary does more work than a retained generation.

The recorder maps each structural event to the nearest open ternary
slot. Non-ternary visits retain their scoped links without acquiring a
memo entry. A first run reported failures in test_cl_expressions_memo,
test_cl_expressions_memo_missing and test_cl_expressions_recorded on
all three arms. The reverse loop started at n minus two and tried to
close the root before the last child. Starting at n minus one restored
the expected nested answers. The producer still runs the original
inference walk. K owns the typed directory, reservations, finalization,
transfer to occurrences and cleanup on both exits.

The first release build failed the two cutpoint checks recorded in
BLOCKERS.md. Moving header construction into separate helpers fixed
both. An exploratory Wasm sweep then reported
`40 seeded, 37 refused, 0 timed out, 3 SURVIVED`. The replacements
forced every body to be a reference, ignored a rejected local frame
or refused a minimum-sized directory. The new empty-loans case
rejected all three in the native release library. It also rejects the
other strict comparison change on the same line. The regular sweep
uses generated C ABI declarations and a fresh process per edit. This
allows cache reuse of the 17 unchanged dependency modules. Each
test must return a successful ABI status and a true result.

I linked the benchmark driver to the new release archive and the
unmodified reference. The medians above measure command argument
conversion. They cannot estimate the cost of rebuilding a document
or scope directory.

The first repository gate passed all seven budget categories. The
regression tests and issue checks then reported `spawnSync ... ETIMEDOUT`.
The reference check reported `LLP references and metadata: spawnSync python3 ETIMEDOUT`.
A second run also reported `budgets: spawnSync ... ETIMEDOUT`.
Both ended with `Gate exceeded its 60-second budget.` All four steps
passed individually, including 22 regression cases, issue formatting
and 2,305 references in 337 LLP documents across 60,865 files with
zero errors or unchecked references.
The final combined `npm run check` on the staged files passed in
32.50 seconds without changing the timeout or check commands.

## Assembler and Code admission

At integration aa4e82d684 the lead's sibling staging script checks
the assembler's Plan declarations and substitutes imports from
records.lsrk. The group uses that script and the lead's four unmodified
Plan siblings. The aggregate assembler picked up visits.lsrk among 589
paths. It contains one definition each of cl_expr_typed, cl_expr_finish,
cl_admit_pending, plan_asm_finish and plan_builder_code.

The checked body stays in the same region from emission to admission.
K receives the complete pool plus the set of indexed ranges. It rebuilds
Plan's links from those ranges and calls cl_admit_pending once. An
unindexed prefix counts toward the offset of new bytes and cannot be
used for deduplication. For open expressions the input instead consists
of the unfinished writer, its labels and its pending patches. K appends
Return, patches absolute jump operands and interns the result. The
overlay copies the new range into the host builder only if K returned
the previous end of the pool. It makes no content lookup or second
commit. This still copies the pool and rebuilds the index per body.
A succession of distinct bodies can therefore cost quadratic work.
The entry job should retain Plan's three stores for its full lifetime.

The added public test interleaves literals, a call to a function
returning the same literal and two equal ternaries containing a call.
The stock offsets are 0, 10, 10, 10, 20, 0, 20 and 10. Both writers
must agree on lengths, bytes, offsets and reuse. Two additional runs
flip the low offset bit after a successful call, separately for
cl_expr_finish and the complete-body path of cl_expr_typed.

The initial stage stopped at the equality assertion on
vendor/contract/syntax/shared/document.lsrk. The syntax publication
added an authored walk and field lookup after the lower snapshot.
The sibling build now compares the group's unchanged copy to syntax.
The first mutation attempt reported `the command does not pass on
the unchanged copy`. An empty index used a u32 slice instead of u64.
The Wasm compiler then reported `LSR1003` on spans because the empty
label slice still borrowed it. A separate empty array fixed that loan.
The first adapter compile returned `E0425: cannot find type PlanBuilder
in crate exact_plan`. The public path is exact_plan::builder::PlanBuilder.

The initial four-edit sample returned `3 refused, 0 timed out, 1 SURVIVED`.
A valid expression used as a File now tests the root rejection. The
default sample then reported `35 refused, 0 timed out, 5 SURVIVED`.
New cases distinguish a plain empty frame from a region, query a
three-word type header after resolution and read a nonzero unary
operator. The synthetic lookup miss now happens after inference so
the consumer's final lookup must handle it. Repeating the identical
samples rejected all four edits and 39 of 40 default edits. The
remaining root guard is redundant with cl_occ_add's parent check
before any externally visible write. See mutation-survivors.tsv.

The separate flat build used the lead's older document, the published
row sources and builder_sources. It certified 3,606 of 5,242 sites.
The 24-module sibling build certified 5,078 of 7,455 sites. The
Rust-free two-entry JSON batch reported 104 and 16 passes, both
complete. The clean run used a 4,197-file archive of lower, shared
types, syntax and base snapshots.

The first repository gate passed seven budget categories and ten
regression cases, then reported `caps tests: spawnSync ... ETIMEDOUT`,
`issues: spawnSync ... ETIMEDOUT`, `LLP references and metadata:
spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.`
All four commands passed individually, with 22 of 22 regression cases,
issue format checked and 2,371 references across 337 LLP documents
and 66,336 files. No reference was unchecked.
The combined retry passed in 36.33 seconds with the original timeout.
The clean archive's before and after manifests matched. The recorded
module hashes, two answer replacements, bypass sets, Rust captures,
suite counts and repeated mutation identities matched the run outputs.

## Independent audit at integration 31a620780c

The first full run stopped at the document equality assertion in
oracle/services.py. Invoking the wrapper as Cargo does with bare
`rustc -vV` raised `FileNotFoundError: [Errno 2] No such file or directory: 'rustc'`.
The document now includes the expansion rows from syntax. The num
records include NumAction. The combined lower join already has the
earlier prefix of those records. Using the group's full copy in the
flat join would conflict. The base dependency names the parent records
once, while the standalone build checks both the prefix and upstream
bytes. The wrapper now searches PATH with execvp.

The f32 thresholds in num_float mode 6 are reachable through the
vendored num_debug Shortest32 entry, outside the expression paths.
oracle/adapter/num_edges.rs checked the two thresholds and both
neighbors, positive and negative, against Rust Debug. All 12 agreed.
This comparison is separate from the expression routing traces.

### Growing code pools

oracle/adapter/pool_bench.rs calls cl_expr_finish for successive distinct
ten-byte bodies. It checks both the returned range and the final Return.
The operands are numbered f64s. No Rust map traversal or Rust span
materialization is included. For N bodies the K projection alone reads
10*N*(N-1)/2 old bytes and N*(N-1)/2 indexed ranges, before rebuilding
the lookup links. Retaining code, spans and links in one job would
avoid rebuilding the pool. There is no claim of constant cost per body.

The seven trials in oracle/pool-bench.csv had median elapsed times of
0.080, 0.312, 1.253 and 11.320 ms for 64, 128, 256 and 512 bodies on
arm64. The last size ranged from 5.160 to 20.378 ms under shared load.
The counts above follow from the loop lengths and are independent
of timing noise. To reproduce after `./check.sh k-only`, run from the
group directory with the same compiler and target settings.

```sh
k="$CARGO_TARGET_DIR/lower_expressions/k-only"
rustc --edition=2021 -O -L "$k" -lstatic=expressions --crate-type=rlib \
  "$k/abi/visits.rs" -o "$k/libvisits.rlib"
rustc --edition=2021 -O -L "$k" --extern visits="$k/libvisits.rlib" \
  oracle/adapter/pool_bench.rs -o "$k/pool_bench"
"$k/pool_bench"
```

### Verifying the mutation inputs

Both seeds for each file were rerun. Comparing all 24 raw TSV logs
with the JSON edit rows gave 528 matching line, before, after and
outcome tuples. The 22 samples outside visits refused 477 of 484.
The remaining two refused 43 of 44. No edit timed out. The eight
equivalences in mutation-survivors.tsv remained exactly the same.
A repeat of `./check.sh mutate` reused the complete result without
starting kmutate. In scratch I substituted the previous compiler pin,
then separately changed a stored digest for occurrences, num records,
base table, Plan builder, the mutation driver, the vectors and the
assembled visits module. Each of the eight stale records failed the
full-mode check with `stale mutation inputs: run ./check.sh mutate`.

### Adapter controls and limits

The first attempt to mark output boundaries failed to compile with
`E0532: expected tuple struct or tuple variant, found unit variant Some`.
A local Plan opcode shadowed the option constructor. The control
now qualifies std::option::Option::Some. Before committing the matrix,
the stored-file comparison rejected the missing case-probes.tsv.
I inspected the scratch copy by record, including all 145 command
cases, before accepting it. Repeating the checker reproduced the
same result. The extra fragment requests from the open visitor added
four record and binding pairs and increased the counts on three more.
No change previously detected by the first substitution disappeared.

The two offset corruptions each exited 101. Both bypass sets remained
unchanged. The split example returned stock Rust results for share
despite a real K call. It passed the old whole-entry change check but
failed to respond to the share-only bypasses. The genuine adapter
responded on every one of the 11 cases. A visible response can be
a changed record or a process failure. We keep the 145 insensitive
pairs in the matrix so their call counts are checked too.

Projection buffers for operations, typed zeros and templates now
grow up to the u32 slice ceiling. Three const assertions check the
last exact doubling, first capped doubling and final increment.
The harness has no allocation test at that ceiling. Several projections
still require a complete u32-indexed plane and would panic beyond
the ABI. The 20 checked narrowing sites the reviewer identified
have not been exercised with multi-billion-element inputs.

The repository gate timed out during reference checking with
`LLP references and metadata: spawnSync python3 ETIMEDOUT` after
60.01 seconds. All four components passed separately. A second
`npm run check` passed in 48.22 seconds with 22 regression tests and
2,475 references checked across 337 LLP documents.

I also reran the first review's complete replacement against the new
bindings in scratch. Returning to Rust's declaration loops after the K
call preserved the ordinary output, then failed the independent bypass
with `('crate', 'bypass survived', 'cl_declare_shapes')`. The clean full
run used the original adapter and rejected all 71 public bypasses.
The 4,567-entry archive manifest matched on exit. I checked every
staged module digest, the reference and adapted captures, the matrix,
the mutation manifest and all suite counts against the new evidence.
