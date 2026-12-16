# Contract difftest port study

## Seeded streams

The stream is one editable word. The high half of the 128-bit product
uses four 32-bit limb products. No new primitive or heap is needed.
Release mode determines the arithmetic for out-of-domain integer ranges
and weight totals. The slice API requires a nonempty collection. A zero
bound consumes no word. The replay compares an additional draw after
the compound operations to catch hidden changes in progress. It covers
all default seeds from tests/gen.rs and src/gen/tests.rs at the RNG
boundary. This alone gives no coverage of generator source or scripts.

[Evidence](evidence.json) records the three execution arms and Wasm.
The first mutation sweep missed two empty-slice preconditions and one
singleton boundary. The ABI guard now checks all four cases, including
the state after rejection. A requires clause using !=0 failed the Lean
loop cutpoint. Expressing the same domain as >0 passed.

[Raw pairs](oracle/bench.txt) measure one million below calls with a
changing bound and checksum, optimized for both languages. One warmup
pair precedes nine alternating pairs. Compare median elapsed ns and
process peak RSS. Rust measured 2.11 ms, K 4.01 ms. Both reached 1536 KiB.
This includes one FFI call per K sample. Neither kernel allocates. The
shared host, active builds and range of Rust times make the magnitude
uncertain. This measures a kernel only and gives no replacement evidence.

A [repeat with 3214567e](oracle/bench7.txt) kept the same checksum in
18 measurements. Rust took 1.81 to 8.16 ms with a median of 4.83 ms.
K took 4.99 to 10.60 ms with a median of 6.42 ms. Both reached 1,536 KiB.
The ranges overlap. The machine was running other checks throughout.

No Exact3 stand-in is needed for rng.rs. Follow the frozen layout for
subsequent modules. K now plans batches and claims work in each phase.
Rust still supplies process and thread primitives. K routes the command
and parses verify arguments.

## Records and loans

Shared DtRoot, DtCursor and DtFinding now use sibling imports. The build
joins the unchanged private declarations of exact-plan and exact-core to
consume PLAN_MAX_VALUE_DEPTH and CoreSlotId. The lead files need only
these parts of the upstream ports. Base snapshot 007 supplies validation,
Unicode word boundaries, hexadecimal digits and decimal printing. Vendor
copies are checked byte for byte. Plan columns borrow the wire order of
plan/observe. The projection preserves slots with owners and keeps every
derive and resource so K decides shadowing. No local foreign function
stand-in is used. Verification also uses the unchanged Exact Num decimal writer.

The state lookup uses an explicit stack with the plan depth limit. The
census keeps sorted keys and a membership mask across observations.
A separate step function avoids a failed cutpoint proof on the combined
loop. The mirror keeps sorted slot rows, a compact byte buffer and
ordered child edges. Its property update can survive a later read error.
These modules build as one library. Its site totals include vendored
helpers once. They do not prove semantic agreement.

## Differential results

The lead accounts for 652 lines in four Rust source files and 102 in
refusal_tests.rs. The two refusal tests run against the original runner
and provide inputs at the classifier and census boundaries. lib.rs stays
with compare. The [aggregate](aggregate.csv) includes all ten groups. Its status
follows the individual ledgers.

The capture module compiles the original bodies with test-only callers.
For the embedded case modules it records arguments, calls Rust and runs
the original assertions. It collected nine item calls, 38 reasons and
three step batches. The path vectors include the pinned observation-paths
plan and real boot output. Each run compares freshly harvested bytes
with the committed vectors before replay. The supplementary generators
compare a million cases each for Lean quoting, mirror updates, census,
refusal classification, state items and state paths. Repeated
census calls compare the accumulated state. Mirror comparisons apply a
seed then the drawn packet, checking errors, preorder and IDs after each.
The generated comparisons run on the native ABI. The vectors and private
checks also run under the sanitizers, Pilot and Wasm.

| Unit | Inputs in the committed replay | Tests per arm | Selected faults refused |
|---|---|---:|---:|
| rng | 2,004 streams | 16 | 8 |
| state_path | 93 items and 41 paths | 12 | 9 |
| census | 104 reasons and 13 observations | 16 | 11 |
| mirror | 109 packets across 82 traces | 87 | 18 |

All 131 lead tests passed on each of four targets. The joined
build has 2,324 Lean-approved and 1,671 residual sites.
The 42 cross-module record tests also passed on each target, covering
all 194 fields as parameters and returned values. Totals for isolated libraries
overlap because they use some of the same dependencies. All 46 selected
faults failed a replay. The harness also exercised four slice guards and
rejected early returns in all 16 adapter entry points. The integration
build records the first completed call to each binding in a process.
No return switch is present in that build. The public stream check reaches every
RNG method through Cargo. After both generation and walk moved their
weighted decisions into K, there was no direct Rust caller left for
Rng::weighted in the default suite. The additional caller compares all
2,004 streams byte for byte with the standalone Rust reference.

The wider [fault samples](oracle/mutations.tsv) cover all 65 available
RNG changes and 40 per other file. Seed 1 was used throughout. The final
samples refused 182 out of 185 directly. Two changes make an already
redundant delimiter check or a self-copy explicit. One other change
kept the same output on Wasm but continued scanning after a truncated
column. Replacing the condition at mirror line 61 with false and running
the identical replay with laser test failed one of 87 tests in 217.4 s.
The input declares 4,294,967,295 entries and carries no first entry.
The original implementation stops at the first short read. See the
[survivor notes](mutation-survivors.tsv) for these and two equivalents
sampled before the capacity and row release changes.

Initial samples missed an equal-length but different refusal, the Z
boundary of a variant, malformed UTF-8, descending slot insertion, a
short property, a missing child followed by a larger live slot, short
diagnostic and traversal storage, and a non-number with a 16-digit hex
tail. The extra vectors and private tests now distinguish those changes.
The parser also checks the last valid and first invalid nesting depths.
A cyclic private type projection exercises the option traversal budget.

## Integration and limits

The adapter points Cargo at a sibling library and binary in scratch. The gate
hashes the complete original src tree. Replacing files there initially
failed with `gate record is stale`. Keeping the pinned tree intact
fixed that error without refreshing any digest. The unchanged recorded
gate then compared 17 programs and 24 cases successfully. The two
file-only fixture packages are copied into private projects. This avoids
running an installer and leaves package resolution and removal to the
actual consumers.

The default crate run failed the following assertion in both the stock
binary and the K adapter.

    suggest::precision_tests::caltrain_suggestions_survive_without_existing_property_suppression
    suggest_tests.rs:211:25
    not suggested without existing block: caltrain: chooseScheme writes only none

This is consistent with the earlier [observe](../../plan/observe/research.md)
and [lower](../../contract/lower/research.md) runs. The original gate exited nonzero.
The current comparison retains the failure under its test name. The dependent's 14 tests passed, including
the program ledger and actual Lean execution. No lead row claims rung 3.

In an earlier comparison both 105-test library executables ran with
`--ignored --test-threads=1`. Both passed five and failed the same five.
[The separate results](oracle/ignored.json) show the four differences
between the 61 plan opcodes and 54 Lean opcodes, plus the timer test's
two receipts where zero were expected. The opt-in state-path test passed.
The full check also runs those ten tests on the final adapter and stock
Rust. The state-path and fresh Lean gate refusal tests run individually
too. Opt-in tests are excluded from default suite totals.

The adapter converts values and owns physical Vec backing in the Rust
test process. No Rust map or set feeds the next census calculation.
K compacts retired text and dead nodes but preserves surviving property
IDs, including an ID whose record fails later. Edge lists can retain
references to missing nodes, as in Rust. Preorder rescans edges for
each visited node, and replacing text shifts the following bytes. Large
trees and repeated edits can therefore be expensive. The zero-copy
spans require the source loan to stay live. The plan projection and
Rust set reconstruction add allocations to integration. Inputs beyond
the portable u32 slice domain and cycle-producing scene graphs are
outside the measured workloads. The reference also assumes terminating
preorder. The draw benchmark gives no end-to-end speed claim.

One import file now serves the flat difftest records. Separate ownership
for private upstream fields still requires source joining. Keep the
language unchanged for this group. No independent review was performed.

## Joined build and comparison work

The record import experiment covers every frozen type, all 194 fields
and all four targets. The private declarations in the two upstream
type files still require a join. The root check also builds every
landed writer in GROUPS.tsv order. The initial lead and compare build through
record.lsrk had 1,336 approved sites and 1,082 residual checks. The number of sites changes with staged
dependencies. Keep residual checks enabled.

The [comparison study](compare/research.md) records each isolated
oracle, the controlled responses for missing providers, the per-file
mutation samples and integrated fixture calls. The gate uses the
vendored digest, codec and JSON writer. The scheduler uses the vendored
radix functions. The Unix component encoding for PathBuf ordering is local.
The gate also uses its index heap. No test provider supplies answers
to the integrated suite. In the actual crate, the still-unported
compiler, runner, evaluator, scripts and Lean driver are Rust.

## Extending the port across all groups

The last eight groups share an oracle driver. It builds the production
sources and generated ABI first. A group-specific probe calls the pinned
private routines and the same adapter used in the overlay. Private Rust
bodies are extracted at named boundaries or instrumented in a disposable
copy. Probes compare fresh answers before checking the saved vector bytes.
The million-input comparisons run on native code. Only selected vectors
and private guards go through all four execution arms. Replaying a group
does not establish equivalence of the enclosing Rust jobs.

The [generation probe](generate/research.md) records each actual choice
and the post-draw stream, with isolated event storage. The [driver
probe](driver/research.md) uses the real plan Value representation.
The [script probe](scripts/research.md) supplies a clock request trace
and deterministic launch replies. The [property probe](properties/research.md)
records the selected frame indices in a sink. [Semantics](semantics/research.md)
uses real syntax nodes but supplies chunks and output lines independently
of Lake. [Validation](validation/research.md) starts at the expansion
and lowering output boundary. [Verification](verification/research.md)
substitutes directory completions and the random fallback marker.
[Commands](commands/research.md) substitutes existence replies and labels
for dispatch calls in its private comparison. It uses a fixed project
root to test the default expansion directory. These stand-ins are confined
to the probes. The integrated binary executes the actual providers and
uses the real filesystem. The fixture package helper remains in use for
the dependent as described in README.md.

The eight groups sampled 309 additional faults. The first pass rejected
301. Extra vectors and selected faults now reject the two malformed
script offset changes, an exact-fit lowering output refusal and a change
that treats file extensions as words. The four equivalent changes are
listed in [generate](generate/mutation-survivors.tsv),
[driver](driver/mutation-survivors.tsv) and
[commands](commands/mutation-survivors.tsv). Each group retains the
original sample, including the survivors. The selections are samples
of the available mutations.

The integration branch still lacks the proposed Contract frontend
entries and the Core Plan due-work session. These are execution gaps.
Other partial rows also represent work left in this crate, including
recursive emission, retained runner data, property evaluation, JSON
and host operations. The ledgers name those parts explicitly. The
reported source lines are physical file sizes and cannot measure the
proportion of logic migrated inside a partial file.

## Compiler change during the full check

A focused build during the compiler rollout failed Lean cutpoint
checks in the unchanged base number and Exact Num code. After the
checker updated, the same base module passed with both empty and warm
caches (145 sites approved of 285). The joined build gained one
approval and lost one residual. The full and K-only runs that had
spanned the rollout were stopped and restarted. The samples from
kmutate describe the source-level fault search. The selected faults
and adapter bypasses run again as part of the full check.

## Contract provider refresh

Merge 513a16a27 supplied the compiler sources and a new Contract
[Lean literal writer](vendor/contract/cli/proof/literal.lsrk). The copy
matches upstream and builds with the base_validate import on both native
and Wasm. It is staged for the remaining module emitters and event
rendering. There was no private K stand-in for that writer to replace.
This was the pre-Update 6 boundary. The newer integration described
below links the vendor writer. Literal escaping alone cannot emit a
checked program or compile a mapped path.

## Update 6 shared storage

The initial [inventory](SEAMS.tsv) counts the 29 partial rows at the pin.
The 27 users of ordered strings overlap 13,431 lines. The first caller
is the 117-line generator read tracker. The K table replaces an existing
key only after collecting its closure from the prior view. Ordered
membership, direct and indirect stale queries, branch joins, path
rewrites and destructive binding emission all use the same cursor.
The new [adapter](generate/oracle/reads.rs) only translates arguments,
loans memory and publishes the returned prefix. The generator still
uses Rust for control flow and its separate action-to-writes map.

At 335a4d45 the final joined library built on native and wasm32 with 1,996
approved and 1,558 residual sites per target. The generator passed 43
tests on each of four arms, rejected 20 selected faults and detected
eight adapter bypasses. Its 466 vectors include 12 state traces. Splitting
the short-buffer loops and dot scan into private replay helpers addressed
the Lean cutpoint refusal described by workaround 49. The test still
checks every insufficient length before trying exact capacity.

Provider probes read the original CliSourceMap, CtChecked and
CpSessionRoot layouts. Origin-state time calls its private os_bit
and Num decimal helpers. Stage those unmodified bodies together and
import os_wall and os_place from the result. No new provider type or
local replacement implementation is involved.

## Publishing the remaining interfaces

Every entry in [the inventory](SEAMS.tsv) has a public K surface or an
adopting group. Each sequence uses an arena loan, first-match lookup
from a starting index, budgeted append and in-place replacement.
Ordered maps take numeric tuple keys. For string keys these are ranks
in byte order. The name interner and the rank mapping are caller work
until the corresponding rows adopt them. Insertion can shift rows.
The sorted string set instead stores the original bytes. Predicates
sort by variant, then fields, with absent action before a named one.
A test lends a one-byte arena for every insertion operation and checks
that a failed first allocation leaves an empty store.

Named K operations cover the observation sink, predicate tests, trace
recording, list element requests, the two AST visitor passes, memo
selection and three command jobs. Stored choices are interpreted by
tag and match. The jobs carry handles for downstream operations. They
do not by themselves compile an expression, run a process, evaluate a
property or traverse a foreign syntax tree. The 92 published entries
still need adoption by their production callers. Their tests exercise
the interface, with no additional complete source credit.

The [publication log](shared/checks.tsv) records module tests on native
optimized, native sanitizer, Pilot and wasm32. The two adopted entries
share the final strings probe. Their full behavioral replays are in
[generator evidence](generate/evidence.json). Subsequent lines show
the cumulative probe for the named module at each commit. Source hashes
refer to that publication. Later entries can add functions and tests to
a module without changing earlier declarations. The current declaration
order is checked against [the stable interface](shared/interface.tsv).
The focused check reuses an unchanged joined source closure. Full
checks always recompile the joined graph.

The Update 6 mutation [sample](oracle/update6-mutations.tsv) used
compiler 335a4d45, seed 1 and one worker per command. It covers every
candidate in strings (121) and generator reads (221), plus up to 40
per additional implementation file. It rejected 844 of 882, with
[37 survivors](mutation-survivors.tsv) and one timeout. The timeout
changes the dot scan from `dot+=1` to `dot+=0`. It stalls on the first
non-dot byte. Both the initial 60-second run and the final 20-second
run timed out. Neither counts as a rejection. Added tests cover invalid
cursors, empty final frames, nonzero offsets, exact capacity, malformed
spans, allocation failure and both sort directions for a second launch
key. The remaining precondition changes only relax the domain. The
other survivors have individual explanations. Earlier mutation evidence
retains its original pins and source versions.

## Contract proof provider at 549c1a092f

Copy the writer in the order specified by its owner. Stage the CLI
schema, proof store, parent path module and snapshot 007 text as
siblings. [The probe](oracle/proof.py) checks five unmodified fixture
rows against the provider ledger before testing normal, plain,
component, sharing and refusal outputs. It also checks ordered path
requests and early termination on a failed or out-of-sequence completion.
The provider's Wasm arena growth exposed a stale DataView in the host
test harness. Reacquire the view after growth before reading the result.

The joined library now includes the literal writer itself. Script event
terms, oracle text, expansion modules and lowering strings call the
owner through generated bindings. The direct generator compares a
million strings, with control characters, empty strings and multibyte
text. The adapter only converts and retries a short loan. The checked
emitter requires a typed document and selector results. Building those
documents from real programs still requires the live Rust frontend.

## Update 7 and generator navigation

At 3214567e the test report records a status per file and per test.
The six runners use [the same checks](oracle/test_report.py) for one
complete file per invocation. Both native mutation paths also require
a complete entry with a failed test. A bad file, missing name or
invalidated run cannot count as a caught fault.

Core moved CoreStyleValue into its own shared style file. Joining the
owner's unmodified [style module](vendor/engine/core/shared/style.lsrk)
before the new type file restores the mirror's dependency order. The
first joined build had 2,063 approved and 1,571 residual sites on each
target before adding navigation. The final library added 92 approved
sites and 39 residual checks on each target.

The [navigation probe](generate/research.md) compares a million live
statements plus complete generated programs. In the focused Cargo run,
both original generator tests passed and reached all twelve generator
bindings. Each skipped call failed its own comparison. The first
mutation sample exposed insufficient coverage of the short-buffer
branches in the string argument writer and the inclusive capacity
guard in the parameter helper. A new private replay covers every
insufficient length, exact fit, a full buffer with no further arguments
and a full buffer with an outstanding argument.

The same sample then rejected 40 of 40 changes. This sample is separate
from the 28 fixed generator faults verified on every full run.

### Checking adapter results

The direct harnesses now exercise two ways to break an entry. One
skips it. The other alters the completed binding reply, or the field
read from that reply for the property input accessor. The selected
entry scopes the change. Batch workers receive the caller's flag when
they start. A witness from the changed path and a failed comparison
or a violated batch completion invariant are required. Generated code
lives in scratch. The Cargo runs use the ordinary adapters.

The first action probe forged a span starting at 4294967295. The first
type probe forged an impossible tag, and the verify probe tried to
execute an incomplete success result. Those failed before the expected
comparison. Returning no action, another valid literal or a file error
now takes each probe to the original equality check. The first batch
probe failed to propagate its flag to a worker and missed a skipped
ticket. The test now checks the worker's completed claim.

For the 16 lead entries a third control executes the selected adapter
and substitutes the original Rust answer. Independent copies of
the RNG, mirror and census preserve the stock state. The original
answer masks the altered K result. The harness detects a substitution
because it requires the altered result to cause a mismatch. The validation
group also tests replacement at each of its five entries. See the
later sections for the other groups and the distinction between
direct Rust calls and results observed through their callers.

### Limits and suite results

The Lean writer now partitions at Unicode boundaries before the
maximum escaped output could exceed a K slice. The probe forces short
loans and checks the joined result against Contract. Lowering hex
uses a separate two-byte output bound. The [gate encoder](compare/record.lsrk) now streams strings
through 1,024-byte loans. The adapter no longer packs input fields
or caps a record at the length of one K slice. The packed comparison tables and single-call API retain
single-loan limits. Replay module hashing now uses multiple loans. The [live renderer](driver/printer.lsrk) now borrows a node
at a time. Its child and text cursors are u64. It no longer packs
a whole Value or reserves output by multiplying the tape length by
six. The adapter also feeds the source hash in 4,096-byte loans. The [counter tests](compare/oracle/record_replay.lsrk)
cross 2^32 by setting intermediate state. No multi-gigabyte allocation
is part of the proof.

The [suite reader](oracle/parity.py) checks complete libtest counts,
sorted case names, the failure and ignored lists and the process exit.
The negative controls change completeness, names, failures and exit
independently. The raw results remain available even when both builds
show the same failure. The dependent and both individual live Lean
tests must pass. Matching failures leave rung 3 blocked.

### Refresh at aa4e82d684

The merge added the six-line NumAction declaration to the Exact Num
record file. The consumer imports the owner's copy verbatim for number
formatting and the Origin State provider probe. With that file refreshed,
the initial joined build had 2,155 approved and 1,610 residual sites.
The category parser added one approval and 22 residual sites. Both
initial root runs were interrupted before validation so the complete
runs could start with the revised parser already in the joined library.

See [the validation study](validation/research.md) for the new split
input comparison and the control that exposed a changed Rust slice.
The live compiler and session requirements remain. The upstream
`cp_live_times_due` selects a deadline from prepared clock rows.
It cannot produce session events or execute the due work.

### Detecting substituted answers

The [probe generator](oracle/substitute.py) now checks 43 more entries
in driver, scripts, properties, semantics, verification and commands.
It wraps the same entry list used for early returns. The normal probe
compares Rust with K. Poisoning the selected reply must break that
comparison. A second run keeps the poison and returns the original
Rust answer after the adapter finishes. The comparison must then
succeed, with a witness inside the selected call. A real substitution
in the adapter would make the first poisoned comparison pass and
fail the gate. The second run keeps fixed cases and uses the first
256 generated iterations. It has no effect on harvested vectors.

Mutable state needs the input to the call. The control saves the
original RNG or digest limbs and restores the corresponding Rust
transition. For the mutation clock it copies the pending driver
and cursor. For property frames it rebuilds steps from the original
lines. These controls live only in the probe, outside the installed
adapter. The verification input drawer uses the same fixed fixture
as the two callers in its probe.

For the other 62 entries see the [generator](generate/research.md)
and [comparison](compare/research.md) controls. They check the effect
of each changed reply at the Rust operation that consumes it. Internal
loan counts and offsets need not exist in Rust. For those helpers the
control uses the corresponding Rust expressions or restores the enclosing
operation's answer. The evidence counts selected entries. It does not
count 126 independent implementations of the underlying ABI in Rust.

### Repeating the mutation checks

The [runner](oracle/sweeps.py) stores a [receipt](oracle/seeded)
for each fixed replay. It checks the SHA-256 hashes of the actual
assembled test and every transitive K import, the scripts and the
Rust vectors. The record includes both pins, every replacement and
the first failing Wasm test with its status and result. The ordinary
unmodified replay must still pass all four builds before any reuse.
A changed input runs the faults again. A build error, signal or
unrecognized Node error cannot provide a rejection witness.

Use `DT_REFRESH_SWEEPS=1 ./check.sh k` to replace all the records at
freeze. The validation sample runs a separate fast stage and compares
its survivor list to the explanations in mutation-survivors.tsv.
The ordinary root check also regenerates the Rust answers. Earlier
exploratory sweeps remain tied to their original source revisions.
To check that changed inputs and corrupt results invalidate reuse, run
`TMPDIR="$CARGO_TARGET_DIR/dt/tmp" python3 -B oracle/test_sweeps.py`
after creating that scratch directory.

### Production build and module imports at 3214567e

The earlier launcher treated `build` as a group. The new branch
dispatches before the Rust tree lookup and skips both test probes.
The joined build still runs those probes. Both paths use the same
assembler and require a successful Lean report and a nonempty file
for each target. The [driver regression tests](oracle/test_build.py)
substitute a compiler only to inspect command dispatch and failure
propagation. Run them with
`TMPDIR="$CARGO_TARGET_DIR/dt/tmp" python3 -B oracle/test_build.py`.

I verified the real compiler in two clean local sparse clones, each
with only this crate checked out and a separate empty Laser cache.
The first clone used aa4e82d684f plus only the build driver change
from 3fa04f96f6. The second used the lane at 3fa04f96f6. Neither had
RUST_TREE, EXACT3_BASE, LANE_ROOT, CARGO_TARGET_DIR or either pin
variable set. A recording launcher forwarded only Laser builds to
the compiler. Cargo, rustc and Node were set to fail if invoked.
Both clones stayed clean. The source hash in each pair of commands
matched that checkout's joined.json.

| Tree | Elapsed for both builds | Approved per target | Residual per target |
|---|---:|---:|---:|
| Integration with the driver patch | 12 s | 2,155 | 1,610 |
| Lane with streaming categories | 12 s | 2,156 | 1,632 |

No implementation or vector changed for this mode. The four lead
sweep receipts included the root launcher in their input list. The
only edit to that launcher inserted the early build branch. Removing
it reproduced the previous bytes exactly. I checked the old receipt
hashes and the remaining inputs, retained the old launcher and receipt
hashes under `launcher_update` and updated the launcher fingerprint.
The recorded failures are unchanged. Neither check re-seeded them.

Both targets still reject private records, constants and functions,
public sums and owners at module boundaries. The previous nested
numeric record and borrowed arena examples now build. An additional
round trip preserved all 32 bits of a nested field. A borrowed
arena reported lengths zero and one across a push. Both examples
passed the native, sanitizer, Pilot and Wasm replays. The 42 existing
record names and their 194 fields remain unchanged.

## Driver integration at 9103dc16d5

The [observation adapter](driver/oracle/observe.rs) now borrows nodes.
See the [boundary experiments](driver/research.md) for the 64-bit
cursor tests, the incomplete closing write and the equivalent high
hex digit. The source hash resumes from the previous K state. The
full integration requires a call to dt_observe_next in the unmodified
default suite. Its adapter control changes the returned byte count
and leaves the K job untouched.

Core moved CoreDedupStamp and CoreTouchStamp from its type file into
[the journal](vendor/engine/core/shared/journal.lsrk). Stage that
file and style before types. The printer change added 30 approvals
and three residual sites to each joined build. The new journal
added another 57 approvals and three residual sites. The updated
[assembler](oracle/assemble.py) is part of every lead sweep receipt.
All four lead receipts were regenerated, along with the two
samples whose inputs include the complete Base inventory.

The new [provider check](oracle/contract_driver.py) uses unchanged
Contract CLI, syntax and Core Plan sources. The staging step follows
the upstream CLI driver's Wasm join. It makes the helper taking an
arena private in the generated root. The stored owner files stay
byte-identical. Directly importing the Core Plan run functions
requires the same CpRunLink from run_types. Without it the compiler
reported LSR0203. The data join also needs Base's UTF-8 validator.
A retained history slice in the test blocked the next write with
LSR1003. Lending a prefix at each call ends it before the edit.

[Four CLI traces and three due probes](oracle/contract_driver_tests.lsrk)
passed on four builds with 509 approved and 355 residual sites in
Wasm. The probes cover text stages, mapped plan and map publication,
refusal before publication, property and suggestion request order,
signed-zero ordering, timer credit and dispatch. The replies and
identifiers are test inputs. The producer still has to parse and
lower source, obtain real candidate times, fire operations and
commit the session. These probes receive no source-file coverage.

## Command integration at 31a620780c

The [eight additional parsers](commands/research.md) added 69
production K lines. The default tests then called 83 distinct K bindings,
including dt_cli_trial. Fourteen comparisons on the actual binary
checked both streams and exits with only the recorded wall times
separated. The new cases exercise all eight error paths and the source
and event labels for a valid show invocation. The private probe also
covers valid trial defaults, repetitions and expansion path order
without starting the generators or changing the checkout.

The full and portable checks passed all 15 stages with the same joined
source hash. Their [command sample](commands/oracle/trials-stream.tsv)
caught all 40 mutations after strengthening the narrow replay. At that revision there
were 361 fixed fault witnesses and 121 selected adapter entries across
the ten groups. The stock and adapted default suites both failed the
same Caltrain assertion. Their opt-in suites also shared four opcode
failures and the due-work failure. The [report](REPORT.md) lists the
counts and remaining live providers.

## Streaming digest integration at 31a620780c

The [gate](compare/research.md) now passes file and replay bytes
in bounded slices. The local companion uses the unchanged Base 007
compression, initialization and final length functions. We still
need a packed u32 path list for sorting and Rust for file I/O and
JSON reading. The native oracle compared 4,295,032,832 bytes with
Rust sha2. The ordinary suite called 85 distinct bindings. Both the
ordinary and fresh Lean gate paths reached dt_gate_piece and
dt_gate_header. The committed expectations and gate inputs are
unchanged.

Both full and portable checks passed 16 stages with identical joined
source hashes. The five bounded samples and 19 sets of fixed changes
are checked separately. There are now 371 fixed failures and 126
selected adapter entries. The original Caltrain, opcode and due-work
failures still occur in both implementations. The evidence records
the failing suites alongside their successful comparison.
