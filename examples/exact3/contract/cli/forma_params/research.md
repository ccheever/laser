# Parameter indexing study

The first comparison uses each quoted identifier found in the six test
modules, the five whole-name examples in forma_uses, all ASCII neighbours
and a repeatable sequence including non-ASCII text and empty needles.
This measures lexical behavior only. The packed replay batches 100 calls
to avoid one generated function per observation. A UTF-8 continuation byte
cannot be the start of an empty match.

For the baseline, alternate seven timed runs of both optimized implementations
on the exact spelling pairs. Require identical boolean checksums each time.
Report elapsed nanoseconds and peak process RSS separately. These are local
measurements on a shared host including FFI for K. They cannot establish
production parity.

## Levels

The Rust harness uses the original ten integration cases and the stock
executable. Only the fixture helper in the scratch harness gains a hook
before each server launch. It queries the unmodified library for every
parameter in the current directory. The 23 snapshots carry the entire
app and package token lists, axes, conditions and roles. The second run
uses the original tests including the original helper.

The K walk counts a default reference as hop one, uses declaration order
to break ties, and visits both sides when testing for a common base.
The source chain follows defaults independently of app settings. K emits
the complete sorted JSON fragments. Rust translates between the
serde_json Value type and these fragments and preserves unrelated fields.
The input lease is currently packed for each call. A linear first-match
search replaces the reference's lazy HashMaps. This preserves answers
on the observed cases but may cost more on large component tables.
The role and scale lookups use ASCII comparison and exact names respectively.
The local scale membership helper matches the nine kernel names. No
parser or checked graph producer has been replaced here.

An early lexical sweep exposed an unbounded loop after flipping the
empty needle branch. The revised counted loop always advances, and its
40 sampled mutations were refused. The first benchmark preceded this
change. The fresh pairs are in oracle/bench.json.

## App and site inputs

The published app_params operations keep failure distinct from absence.
The lowerer provides the immutable spelling index and band decoding. The
group copies the original lowerer files and stages the published consumer
with the shown routines and band functions it lacks. The Rust adapter keeps
the initialized spelling bytes and slots with the AppParams revision.
The data for an alias closure is a sequence of names and their edges. K
owns the stack, cycle checks, ordered insertion and capacity refusal. The
Rust projection returns the indices through the required BTreeSet type.
The ordered comparison in the K replay precedes that projection.

## Code provenance

The use scan stores an immutable expression graph in a local arena. A local
load borrows its previous root. Backwards marking eliminates repeated
operands in one store, while comparison marks apply to all runs. A malformed
instruction discards the complete code view. Output is a sequence of opcode
and operand pairs. Tests compare all three lists in Rust order for each
store as well as the outer read set. The Rust harness compiles the private
reads function verbatim against the unmodified plan and compiler libraries.
The opcode width constant is staged from the unchanged core-eval wire file.
The host still supplies the plan's read_code view.

## Plan reads

The bytecode decoder uses the vendored core-eval width table. Instead
of copying vectors on each local load it retains a DAG of prior stack
values and propagates comparison and store marks backwards. The bridge
lends raw code and names. K computes the least fixed point of slot and
derive reads over initializers, action stores and derive bodies, then
returns the first matching source in read order. Role matching, style
admission, binding traversal and the mapped site's JSON remain providers.
The scoped integration run passed 73 of 73 with this bridge.

## Component reads

K selects group ordinals and unique suffixes in source order. The folded
token names precede icons, so the first equal token contributes the edge
list. The breadth-first walk also follows the first authored icon alias
and the current parameter value. Each branch removes retained names from
consideration for that branch only. A name lost once is reported exactly
once, at the first loss, even when a later branch keeps it. A new test
initially expected [0,1] for the default "a/#b,c a". The first branch x
also loses c, so the correct order is [3,0,1]. Both native arms and Pilot
rejected that test expectation. The original 73 integration cases passed.

## Publication and folding

The app reader uses the lead's AppParams table to invalidate a stale
shown index when its revision changes. The Rust ABI consumes just the
status and caches the lowerer's K-built spelling table in a OnceLock.
The table operations and stale-token refusal have private replay cases.

The edit controller keeps the write ahead of publication on disk and
sends a restore request only when publication failed after the write.
The overlay path advances text only after acceptance. The host keeps
the before image, compile output and callback, invokes the compiler,
and supplies filesystem completions. K chooses the failure to publish,
including a compound restore error. The fold controller sequences parsing,
package joins, checking, package references and parameter entries.
The checked objects and errors are still provider results.

## Source locations

The path writer tries app suffixes in original and canonical order,
then a named ancestor and finally the outside basename. Backslashes
are normalized in relative suffixes only. The harness captured five
path results from the original crate. Eight style results compare
duplicate bindings and columns including values beyond u32. Element
selection is tested separately with overlapping intervals and path
priority. Source paths, JSON decoding, OS path operations, manifest
names and the live element traversal remain borrowed. The locations
group's mapped style positions do not supply this element and binding
index. Its ordinal order is the source map's order.

## Timing and memory before the refresh

The seven alternating pairs in oracle/bench.json used 1,009 spelling pairs
repeated 500 times. Median K time was 21,862,083 ns and median Rust time
was 15,053,875 ns. Both median peak process sizes were 1,966,080 bytes
on macOS. These include process costs, and the K side crosses the ABI and
validates UTF-8 while the Rust caller already holds strings. K was slower
in this sample. The workload says little about allocation and repeated
packet packing for a complete graph. Retain the Rust path in production.

## Evidence and limits before the refresh

The Rust observations include 1,009 spelling pairs, 25 serialized design
states, 39 diagnostic records, 8 hide decisions, 80 ordered alias closures,
3 spelling rewrites, 236 bytecode bodies and 13 path and motion answers.
The harness runs 81 exported tests. The extra private state cases cover
capacity, invalid strings, comparison suppression, cyclic dependency
propagation, path precedence, rollback and the first refusal at each fold
phase. These state cases are authored expectations. The Rust vectors
and the integrated suite provide separate comparisons.

The native library build reports 858 approved sites out of 1,557. The
Wasm replay build reports 1,684 out of 2,513. The remaining 699 and 829
sites respectively are residual. A successful build does not prove every
bound statically. The full Pilot replay used the ordinary three-arm gate
with explicit fuel and no exhaustion.

Twelve independently staged mutation runs rejected 473 of 480 sampled
faults. See mutation-survivors.tsv for the seven equivalent changes.
This is sampling, so other faults can remain. Earlier sweeps found
short buffer, missing source and empty-name gaps, a queue which had
never run out of capacity, and a motion family at the end of the string.
The final runs include those cases. An early injected always-moving
loop had to be stopped. The replacement has a monotone pass bound and
the final records contain no timeout. The per-file hashes cover the
assembled tests after packing, so a transport change that leaves the
effective test bytes identical does not require another sweep.

The first paired run, before adopting the K path and motion instance
queries, reported 2,274 passes and 117 named failures on stock and
2,273 passes and 118 named failures on the adapter. Both aborted on the
small-stack case. The added failure was compile_cost. Its message was
"apps/notes/app.contract: 34761928 instructions exceed 33762858; reduce compile work".
Running that exact test alone three times on the same binary yielded
34,374,837, 34,311,069 and 33,727,184 instructions for the minimum of
five notes compiles. Two failed and one passed. None of those isolated
runs recorded a call into the K library. This is a variable gate and
the comparison still reports any added failure. The last paired run is
recorded independently in oracle/integration.json.

## Second comparison before the refresh

The second stock and adapted runs had the same counts as the first pair.
The adapter alone again failed compile_cost, with "apps/notes/app.contract:
34707512 instructions exceed 33762858; reduce compile work". The three
isolated reruns on that binary all failed, with minima of 33,834,330,
34,319,765 and 34,206,340. See oracle/cost.json for the raw lines. No
instrumented entry ran in these isolated cases. This rules out charging
the measured work directly to those K calls. It does not rule out an
effect of changing the linked binary. The cost regression remains open.
Both dependent runs passed all 19 cases. Both Cargo exits were 101 and
the comparison exits 1. The integration result earns no rung 3 credit.

## Decoder and source map migration

The earlier measurement above predates the compiler refresh. The current
adapter no longer materializes a Reads tree. It sends code bytes, strings,
synthetic names, style parts and binding origins to cli_fp_plan_sites.
CliFpEdge rows retain discoveries through store and derive dependencies.
K selects the surviving bindings, via names and state, and serializes
their site records. CliFpNode rows handle duplicate origin matches in
declaration order without narrowing JSON coordinates to 32 bits. Rust
still resolves Expr, StyleId and Value and projects the source fields.

The generated run compares the decoder with the private Rust function
extracted unchanged, including operand order, store groups and tails.
Every byte can be a tag. The f64 operands include both zeros, infinities,
a NaN and a subnormal as bytes. None of the exported K parameters are
floats. The first long run caught an error in the test transport at
case 23599. The root path was presented as a relative path. The harness
now passes the outside mode and empty basename for that input and checks
the same stock result. See evidence.json for the full run.

The source checks construct a stock-body replacement and a discard
variant per replaced Rust body and require rejection by the reviewed
adapter inventory before compilation. The binding probes separately
compile and run successful calls, skips and discarded results with the
same scalar answer. The integration trace records completed calls.
These controls do not establish ownership of the provider implementations.

## Supplemental fixture replay

The untouched Cargo runs still test the original compiler, tools and
diagnostics. Some tests do not enter this group's public operations.
A second test binary includes those case bodies and imports a shim for
their Contract calls. It runs the real Rust operation, then reads the
fixture before the next write or cleanup. Each snapshot must supply
parameters, diagnostics or strings from an in-memory plan. For package cases K groups all parameters
and computes the level and reach chains. The oracle compares those with
the first-seen groups and Designs results from the Rust fixture. For
refusals it additionally compares the complete located message, including
the resolved path, with forma_params::located. The snapshot ledger pins
parameter counts, diagnostic counts, load results and the number of
plan strings in order.
No supplemental case counts toward the integrated call trace. The check
requires direct or supplemental evidence for each case marked replayed.

## Parameter projection

The adapter no longer constructs a Spelling object, resolver map, token
and icon maps or nested member vectors. The K call uses scratch slots and
lengths for the vendored lowerer. It rebuilds the table per call. This
assumes immutable AppParams tokens for the lifetime of a load and trades
the old first-use cache for repeated work. The projection returns first
matching line, token and icon indices per declaration, an ordered list of
members and group end offsets. K renders short names, package diagnostics,
and complete or relocated diagnostics. The raw projection vectors include
repeated folded names and two parameter rows with the same spelling and
distinct token IDs. An empty message and an empty resolved file distinguish
zero bytes written from an error. Rust still builds JSON from the returned
ordinals, calls the providers and renders numeric and CSS values.

The scope replay includes strings from successful in-memory plans. This
covers the URL fixture, which has no parameter declarations or diagnostic.
Every parameter is checked for its group. For the three large range tests
the replay also checks hiding for all 8,000 tokens and the complete failure
messages. It skips per-token walk reconstruction on those three fixtures.
The timer stops before any supplemental replay begins.

The scope comparison added compile_cost on the adapted build. Stock
reported 2,274 passes and 117 failures. The Notes app took 34,361,342
instructions against a ceiling of 33,762,858. Running the adapted test
again with FP_TRACE enabled yielded 34,025,145 and no completed call
into this group's K bindings. This does not establish the cause.
The failure stays in the evidence for that commit.

## Typed expression visitors

The syntax provider supplies all operands in preorder. The generated
CliFpOperand ABI carries the tag, child count and template parts. K uses
a stack of frames to skip conditions, match subjects and nonliteral
templates when selecting image names. The motion visitor preserves
literal spans in all operands. The generated tests call the two original
private Rust visitors on the same expressions. They include interpolation
and templates made of several text pieces. Rust supplies source paths
and digests. The K table probes to the next free slot, overwrites earlier
values for a repeated path and compares in the order the loader supplies.
Probes are bounded even in a full table.

The last native case contains seven separate refusals. Four loads yield
a parameter row and three fail before publishing any. All seven compare
the rendered diagnostic using the stock source coordinates.

Four tool cases supply five more snapshots. For the separately named
design, the replay loads bad.forma explicitly, independently of app.forma.
The CLI still checks the original diagnostic and exit status. The other
cases cover an earlier lint refusal, an icon source and two image plans.

In the tools comparison the Notes fixture again exceeded its budget on
the adapter only. The recorded failure was “33854782 instructions exceed
33762858”. No threshold or comparison rule changed.

## Indexed walk

The private maps of Names have been removed from the rendered Rust.
Designs still has its public OnceCell fields for compatibility. Neither
is populated. A walk keeps four stable sections of CliFpName rows with
offsets in CliNames. The search locates the first candidate length, then
compares complete keys. The tag and UTF-8 spelling cross the ABI directly.
The JSON writer retains its separate scans. Building the index per walk
does not give the reuse of a persistent design generation.

The wide walk extracts each mixed-radix digit using u64. Tests compare
both sides of every tuple in the 25 design vectors and each corresponding
index above 2^32. A generated Rust comparison includes usize::MAX. The
small arena test forces the allocation refusal. The controls run each
altered adapter through the same build entry used for the paired check.

## Library and graph providers

The library reader borrows Described rows, folded token names, edges
and base lists. K emits the whole library JSON array. It treats an exact
token differently from an expression, follows token dependencies with
a stack, and deduplicates each chain node's ordered answer. Its tests
cover cycles, an overriding token with the spelling of a base, a failed
fold, quotes, control characters, UTF-8 and a one-row arena. The generated
comparison runs the public Rust library function on every case. Every
101st input includes a checked design with two linked tokens.

Integration revision 9103dc16d5 supplied the graph path policy.
The group check joins ../graph/sources.lsrk intact and replays all 54
path decisions in the graph owner's beside.tsv plus overlay and missing
parent cases. The edit adapter supplies manifest and file completions to
cli_design_path_in. Graph still needs live providers for a GraphBase.

The final three cases use sixteen inputs. For the two formatter calls
the supplemental runner saves the exact source argument to an isolated
app.contract before calling the original formatter. It compares parameter
groups and level answers for those sources. Formatting itself still
comes from contract_syntax. The in-memory compilation case compares the
resulting plan strings too. The refusal case uses the path snapshot hook.

## Final comparison after the refresh

Only the adapted build failed compile_cost in the final pair. The
Notes fixture reported “apps/notes/app.contract: 33814419 instructions
exceed 33762858; reduce compile work”. Three isolated runs of the same
adapted binary had minima of 33,831,146, 33,800,298 and 33,813,885.
None recorded a completed K binding. The cause is unresolved. See
oracle/cost.json for the measurements and oracle/integration.json for
both suites.
