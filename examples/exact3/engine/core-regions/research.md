# Core regions experiment

**Type:** Research  
**Status:** Draft  
**Systems:** Language, Exact3, Interop  
**Author:** Codex  
**Date:** 2026-12-15

Local extension of [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
BRIEF.md restricts this lane to one author and local commands. Astra 6.3,
Fable and Neon seats remain open. No adoption decision.

The following sections record the first pass chronologically. For the
current result see [update 6](#compiler-update-6) and the
[coverage inventory](coverage.csv).

## Address round trip

[observed] The Rust address test has three examples and seven additional
counts, including usize::MAX. The first replay added malformed addresses,
UTF-8 boundaries, seeded lengths and short-buffer retry. All 83 comparisons
passed on three arms and Wasm. Two mutants failed. Lean approved 25 sites
and left 37 checked. See [evidence](evidence.json). The fixed-width count
uses base snapshot 002 digits and plan_utf8. K owns offsets and formatting.
The caller owns the byte allocation, publishes the prefix and drops it.
No new syntax needed for borrowed byte spans.

[inferred] Measure address creation and scanning together on 100,000
calls per sample. Compare shipping release Rust, a second identical Rust
run for noise, Rust validating the same UTF-8 boundaries and K via its
safe bindings. Require identical sums and compare paired medians and
middle halves over 15 alternating rounds. Include allocation in both
paths. Treat these as baselines only. Retain Rust pending integrated
timings and memory evidence.

[observed] [First timings](oracle/address.csv) include one 47-byte
destination per iteration in both paths. K uses a 20-byte decimal array. This count excludes
compiler spill slots and the ABI frame. K also zeroes the output and converts the checked
result to a Rust String. Median elapsed times for 100,000 round trips
were about 6.2 ms K, 3.6 ms validating Rust and 2.0 ms shipping Rust.
The adapter crosses the ABI four times. No parity. The Rust comparison
does not duplicate K's zero fill or every check.

## Delivered keys

[observed] The test generator extracts the original body constructor
and runs it over every opcode and library index. The Rust crate supplies
the resource and independence verdicts. The 519 comparisons include
truncated operands and random trailing instructions. Six tests passed
all three arms and Wasm, five mutations failed. The wire decoder comes
unchanged from core-eval. Its four-word temporary holds an opcode and
three operands. No heap or escaping views. See the address baseline for
the shared benchmark. No standalone bytecode speed claim.

[inferred] A positive wire list plus exhaustive replay makes additions
fail closed. Keep the present syntax. Avoid calling an item-only key
index independent solely because the caller happened to pass zero.

## Component scopes

[observed] A first-frame scan feeds a reachability search through caller
fills. An outlet can enable a previously unreachable parent. Eight
combinations cover reverse dependencies, duplicate frames, inherited
capture and blocked fills. The caller lends one u32 per use and
one per definition plus two per arm for the search. The old Rust
worklist stores waiting lists instead. The K fixed point can revisit
the graph and may be slower. Binding the half-length to a local
resolved a Lean cutpoint failure. See the lane friction log.
No new language proposal beyond [LLP 0037.001](../../../../llp/0037.001-lean-feedback.rfc.md).
The K path stops at scope selection. Retained arguments, slot initialization
and caller context still require the missing Core instance store.

## Mounted sites

[observed] The K table stores two u64 words per site, sorted by packed
generation and slot. Rust supplies backing storage and calls Names.show
before insertion. The K table controls insert, replacement, search and
capacity refusal. It does more work than a tree for reverse insertion.
The adapter materializes one byte per handler before a query. K decides
which event matches and when to ask the evaluator, reject a control
payload, dispatch a typed event or append the payload. Rust retains
the lowered steps and Value objects. The initial measurement excluded typed JSON events under app-modules.
See the follow-up below. The js/value port reports incomplete
direct visitors and shape diagnostics. A foreign Value graph is not
interchangeable with its arena representation.

[observed] Restricting each mutant to its relevant test initially let
the reversed reachability condition through on case 3. The blocked
outlet in case 1 detects this mutation. The full positive replay still
covers all eight combinations. Keep the open and closed cases.

## Key identity

[observed] Rust Forest::occurrences generated mixed number, UTF-8,
boolean, signed zero, repeated and extreme inputs. Rust appended
decided the exact byte limit. K owns finite checks and formatting
via exact-num, occurrence counts via snapshot 002 base_map_bytes
and the dN prefix. Refusing output space leaves the count untouched.
The adapter allocates four u64 words per possible row and an append-only
UTF-8 pool for the walk. This can exceed the original tree's storage
on a repeated key. Rust still owns evaluated items and the choice of
which prefix to replay. For real numbered identities ordinal fits u32.
The K counter refuses a malformed external ordinal at or above u32::MAX.
Retain Rust until these ownership and performance gaps close.

[observed] The first integrated run with K keys failed two allocation
tests. At 10,000 rows reverse allocated 12,707,740 bytes against
11,288,576 allowed. Replace allocated 12,823,420 against 10,764,288.
At a million rows replace allocated 1,152,006,547 against 1,024,524,288.
The adapter had reserved 340 heap bytes for every numeric key. Using
a 340-byte stack buffer, copying only the written text and allowing
long string keys their own storage passed all 195 core-plan unit tests
including both limits. No changes to the test budgets. This fixes an
adapter regression and does not establish allocation parity.

## Gated walk and topology

[observed] The gate oracle records the visits made by Rust gated::render
across 27 stand patterns. It uses When and Match for branch and mismatch
checks. K controls held suppression, keep requests and parent context.
A flattened node walk borrows u32 end offsets and writes four bytes per
visit. The adapter calls the same decision function as each real gate
answers. Rust still owns recursion and callback objects. The common
interval query uses 12 temporary bytes per node. The adapter currently
projects plan tables anew, so repeated layout-parent calls may be
expensive. The first nested interval scan failed Lean cutpoint checking.
A per-ancestor count, minimum and maximum passed.
The two private code predicates are extracted verbatim from the Rust
source for the oracle. Test their early Return separately from own.

## Delivered runs and typed messages

[observed] The K path now validates run triples and coverage before key
evaluation. It preserves Rust's count-based acceptance of overlapping or
reordered runs. Two u32 words retain the cursor and pending action.
A failed key, absent kept identity, survivor collision or duplicate
fresh key abandons the staged result. The adapter lends four u64 words
per fresh place, a byte pool, u32 run and place projections and the
foreign values. The K table checks fresh keys by bytes. Survivor lookup
still scans each run. Eleven generated cases cover acceptance, fallback
and order. The request tests also check that failure leaves the cursor
on the offending place. Rust still calls `Items::ptr_eq`, retrieves the
resource, runs the key and answers questions about previous occurrences.
Rebuilding the list from bytes would change the pointer comparison.

[observed] With app-modules enabled the Rust generator exercises twelve
named event envelopes. K uses base snapshot 002 to validate JSON and
read Unicode scalars. It resolves escaped member names and duplicate
fields, then selects the first handler and checks arity. The adapter
reserves one u32 per input byte for argument boundaries and three u32
words per handler plus the name pool. It publishes spans only after
success. Matching Rust cases use zero-parameter handlers. The nested
nonempty pair and insufficient capacity are K tests. Individual argument
deserialization and shape conversion remain Rust. No equivalence claim
for all serde_json numeric or nesting limits.

## Dependency snapshot and local replacements

[observed] All 17 vendor files matched their sources byte for byte at
coordinator commit 4c2a6677. Base files come from snapshot 002. The
runner selects whole declarations from the Core, plan, core-eval, num
and base copies. The js/value types, plan and decoder are comparison
material only. They expose a different value and storage contract.
Neither the vendored sources nor the K implementations are transcribed
from Rust at build time. Native plain integer record imports do not
cover record parameters and results or the Wasm build. The same joined
unit supplies both builds. Check unresolved call names independently
before handing the unit to the pinned compiler.

[inferred] Replace the following local pieces when compatible APIs land.

| Local implementation | Missing or foreign API |
|---|---|
| `cr_reaches` and the parent projection in `cr_tables` | The relevant reachability query from Plan::frame_cut plus fill propagation |
| `cr_carrier` over projected definition and fill arms | Plan::is_component_region |
| `cr_ascend` and `cr_interval` | Core schedule Interval::common. Rust still constructs the private Interval result from the two endpoints. |
| `cr_find_site` and the insertion search | Ordered slot lookup formerly provided by BTreeMap. Only packed SlotId bits come from Core. |
| `cr_same_ascii`, `cr_json_end` and `cr_name` | ASCII control comparison and envelope span selection. Base supplies UTF-8, JSON validity and scalar decoding. |

[observed] Core's plan assigns Names to K, keyed text, Instances,
Context and scheduling to L and Turn to M. Only the lead is present in
this snapshot. Core-eval now has checked lexical cuts. Its coverage
still lists nested trap reporting and shared value identity as incomplete.
The js/value coverage retains Rust for native containers, Rc identity
and the direct visitor. See the [module handoff](README.md#implemented-ownership)
for each boundary. In particular the two walkers borrow the same active
scope and can reenter through a gate, fill or window. Storing a slice in
a closure record fails LSR1001 and a function-typed argument fails
LSR0005. Even a decreasing direct recursion probe failed Lean cutpoint
checking. See the [scoped call proposal](scoped-calls.rfc.md). No
compiler change or loosening of checks is assumed.

## Integrated evidence and misses

[observed] The aggregate covers six partial source rows and the three
inline Rust tests. There are no separate Rust test files. The generator
links unmodified Rust for public behavior. It extracts the original
instruction builder and private predicates for cases unavailable through
the public API. It runs again against the overlay and the two streams
must match byte for byte. That second comparison exercises the adapter
where the public APIs cross it. It does not independently validate a
private predicate extracted from Rust twice. The K replay supplies that
comparison. Mutation rejection is evidence for the named cases only.

[observed] On the original pin, running both exact-core-regions and
exact-core-plan with `cargo test --offline --locked` reached 195 passing
core-plan unit tests and then failed in its integration census.

    app_and_declared_fixture_plans ... FAILED
    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out

The integrated gate runs all of exact-core-products as the dependent
plus core-plan's library tests. The census fixture and test are unchanged.
The complete crate is blocked on the remaining owners above. Keep
shipping Rust for all six files.

## First pass checks and performance

[observed] [Evidence](evidence.json) records 861 generated checks in
33 tests plus 10 private tests. All 43 passed on native O3, native
ASan/UBSan, Pilot and Wasm. All 34 seeded changes failed their selected
test. Lean approved 607 sites and left 656 checked at runtime. Native
integration passed 3 crate, 21 core-products and 195 core-plan library
tests. Both Rust harnesses emitted the same vector bytes. The coverage
line counts follow the brief's split on newline, including each last
empty field. The six files have 3,758 newline characters and 3,764
entries by that convention. No file has complete K ownership.

[observed] [Final release samples](oracle/address-final.csv) measure a
single address round trip repeated 100,000 times in each arm. After
two warmups, alternating order for 15 paired rounds gave these results.
Ratios use each pair before taking quartiles. IQR describes the middle
half of samples on this shared host.

| Arm | Median ms per round | Median K time / arm time | Ratio IQR |
|---|---:|---:|---:|
| Shipping Rust | 2.602 | 9.55 | 8.77–12.17 |
| Rust with three UTF-8 checks | 4.011 | 6.24 | 5.62–7.29 |
| K via safe bindings | 25.138 | 1 | — |

Rust's repeat control had a median time ratio of 1.000 against shipping
Rust. All sums were 8,100,000, including capacity. Both measured paths
reserve 47 bytes of output per iteration. The adapter used in the wider
tests reserves six more bytes here for general lengths. No allocator
metadata, whole-process peak or retained forest footprint was measured.
The Rust validation arm still omits the K ABI and zero initialization.
K lost all 15 pairs against both baselines. This one workload cannot
establish integrated performance or production readiness.

[inferred] The original 3.10× shipping ratio increased after the join
grew and plan_utf8 switched from an inline ASCII path to base_validate
and base_scalar. This is a lead for a separate profiling pass. The
timings do not isolate that change. Compare checked ASCII blocks against
the current scalar loop and measure verified bulk address iteration to
reduce ABI crossings. Include mixed scripts, invalid boundaries, live
renders, retained frames and the shipping and equivalent Rust paths.
Keep the allocation gates and differential checks in force.

[observed] The repository whitespace check across all changes reports
`vendor/js-value/types.lsrk:103: new blank line at EOF.` That line
is present upstream. The vendor copies must remain unchanged. The same
check excluding vendor files passes.

## Second pass after STEER

[observed] The local coordinator merge brought the lane to a4758abd.
The compiler stayed at dc92ac9b. The native public integer record
import still cannot carry a record parameter or a Wasm build. Use the
same joined unit for the three replay arms and both target builds.
The lane excludes reviewers and remote commands. The three design
seats remain open. These observations supersede earlier ownership
notes and measurements for the first pass.

### Silent error audit

[observed] The initial joined replay had 167 top-level names and nine
distinct method names. None were duplicated or unresolved. No dynamic
`eq_at`, signed i64 slice, exported arena, arena budget or arithmetic
on an unbound f32 literal was present. Both f32 literals in the numeric
writer were typed locals. Maximum total fixed-array storage declared
in one function was 1,940 bytes. The final replay has 229 names with
the same maximum and nine method names. This measures source arrays,
not whole-stack high water. The Wasm test run checks the linked image.

[observed] The [guard](oracle/audit.py) checks declarations, callees
including conditions, methods, signed slices, f32 usage and local array
sizes before replay. In a separate check it rejected six synthetic
examples covering each requested hazard. On the snapshot 003 refresh,
the guard caught `base_Width`, `base_Decimal`, `BaseJsonStep` and
`base_hex4` missing from the join. Copying fields and radix from the
same snapshot fixed all four. `test_cr_joined_json` checks an escaped
name at index one and overflow in another member. Nineteen vendored
files now match their upstream copies byte for byte.

### What moved to K

[observed] **Delivered.** Landing admission uses explicit requests for
the mutation, product link, resource, key, shape, prior length, list
identity, purity and run validation. Field tags distinguish the exact
five-element form from the shorter pattern. K also converts numeric
places, computes key charges, orders probes and publishes or falls
back. A content-equal list still needs a positive identity reply from
the caller. The borrowed list is never reconstructed. The admission
and place machines retain only scalar positions and tags.

[observed] **Components.** A five-word descriptor retains the property
base, program span, capture flag and optional fill arm. Calls request
lowering in order, capture props before slot entry, and resume after
the instance service. The service can reuse an existing instance.
New instances run a two-word initializer cursor, with separate steps
for evaluation, type checking and installation. Failure preserves the
first error. Lazy frame choice and link flags are independent of the
foreign address of a program. Each retained call keeps its program
handles in its caller-provided backing store. The evaluator's live read
cache is the separate lib.rs boundary below.

[observed] **Mounted.** The site owner now requests Names.show and
checks completion before admitting the insert. An explicit occurrence
wins even if its wrapper has no declaration. K orders lowering, detects
control payloads, selects the named action and decodes typed arguments.
The adapter makes no serde_json call. Base 003 validates and normalizes
the argument, including duplicate members. K emits postfix Value
constructor requests and record members in declaration order. It uses
261 u32s for the type stack, one u32 per source byte for the JSON tape,
a byte buffer the input size and a normalization capacity of eight
times the argument length plus 32. Scratch is released after conversion.
PlanShapes still validates the dependent type graph. Eleven new Rust
comparisons exercise scalar values, signed zero, escapes and errors.
Nested list, record and option coverage is K-only. The native envelope
and constructors cross the ABI and have no separate speed claim.

[observed] **Matching.** The end probe stores five u32s and a u64
charge. It checks prefix before suffix, postpones a prepend's retained
charge until keys succeed and probes duplicates using base_map_bytes.
The general cursor stops using direct identities after the first miss,
replays the prefix and numbers the rest. The visit cursor validates all
keys before any row emission. Seven new Rust cases cover both trims,
append, prepend, equal length, empty and mixed edits. K also selects
lexical cuts, forwarded payloads, owned slots, captured or cached props,
call depth and text refusal. Scope storage remains in Rust.

[observed] **Gates and templates.** The live node walk uses four u32s
per depth plus a two-word header. A grow request changes no word.
The caller starts with 34 words and lends a larger slice on demand.
A held node is published without entering children and popping restores
the prior open depth. Both renderers use this stack. Arm initializer
order is shared with components. The template path also checks settled
subjects, arm shape, fill callers, leaf eligibility, nested declaration
search and immediate expression reuse. Leaf search borrows three
u32s per arm plus projected edges. Projecting the whole arm table for
each search can be costly. Rust still bridges live lexical transitions.

### Remaining ownership

[observed] Source ranges are inclusive. Counts cover the entire affected
spans, including K decisions within them. They are upper bounds on the
blocked share, not an estimate of lines translated. The three probes
are intentionally outside `order`. Each is a rejected representation.
The workaround eliminates stored loans from the K side. The remaining
requirement is the shared owner behind the index in the dependent
subsystem. A compiler change alone would not implement that owner.

| File | Affected source spans | Single dependency and minimal probe |
|---|---|---|
| lib.rs | 30–38, 45–359, 813–928. At most 440/989 (44.5%) | A live evaluator scope owner for isolating, merging and returning active subscriptions and publishing through Turn. [read_set](repro/reads.lsrk) fails LSR1002 when the returned view may come from either root. |
| gated.rs | 62–160, 224–239, 251–286, 348–388, 397–524. At most 320/524 (61.1%) | A single writer for Instances and suspended hook state across a child call. [invoke](repro/gate.lsrk) fails LSR1003 for two edit loans into one owner despite different indices. |
| template.rs | 20–48, 111–401, 449–518, 568–679, 760–872, 1024–1043, 1098–1160, 1241–1269, 1290–1351. At most 789/1,428 (55.3%) | A retained frame owner spanning the compiled Core tree, window replay and evaluator. [Frame](repro/enclosing.lsrk) fails LSR1001 if a foreign caller view is retained with the program and parent offsets. |

[inferred] The next integration should expose a single indexed context
store to Core and the evaluator. Keep gate state and the candidate in
one writer and use scoped read checkpoints. Test repeated entry with
a cached prop and a failing initializer before removing the Rust owners.
The current local probes do not establish a need for new syntax.

### Checks and misses

[observed] During harness development an incremental trial read a
binding with the previous file stem. Rust reported `E0425: cannot find
function cr_place in module ffi`. A second trial attempted `as_str()`
on a string slice and got `E0658: use of unstable library feature
str_as_str`. Correcting the stem and using the projected string slice
fixed both. The first combined run passed all three unit tests and
failed while Rustdoc loaded the new bindings.

    error[E0432]: unresolved import `regions_k`
    error: doctest failed, to rerun pass `-p exact-core-regions --doc`

Rustdoc now receives the same explicit rlib as rustc. The suite still
runs documentation tests and leaves the original Rust test bodies
unchanged. The independent stock census failure recorded above remains.

[observed] The corrected run of `./check.sh` approved 834 sites in Lean
and kept 783 runtime checks. Native O3, ASan/UBSan, Pilot and Wasm
each passed 58/58 tests. The 35 generated tests made 879 comparisons.
The other 23 exercise private K paths. The suite rejected all 66 seeded
mutations. The adapter passed 3 regions tests, 21 products tests and
195 plan library tests. Its app-modules replay reproduced the reference
vectors byte for byte. The saved hashes match the tested source and
vectors.

### Release rerun after the ownership changes

[observed] [Raw timings](oracle/address-steer.csv) cover 15 paired
rounds in alternating order after two warmups. Each arm made 100,000
address round trips per round and returned 8,100,000. The table gives
quartiles of within-round ratios. K lost all 15 pairs to both baselines.

| Arm | Median ms per round | Median K time / arm time | Ratio IQR |
|---|---:|---:|---:|
| Shipping Rust | 2.554 | 11.304 | 10.385–12.109 |
| Rust with three UTF-8 checks | 3.979 | 6.941 | 6.064–7.493 |
| K via safe bindings | 27.635 | 1 | — |

[observed] The Rust repeat control had a median ratio of 1.001 to
shipping Rust (IQR 0.999–1.004, range 0.496–1.377). Each arm reserved
47 output bytes. K also uses a 20-byte decimal array and crosses the
checked ABI. The validating Rust arm omits that boundary and the K
buffer zeroing. Peak process memory, retained state and end-to-end
render costs remain unmeasured.

[inferred] Keep shipping Rust. The samples establish a gap in this
address workload. They do not isolate the cause of the change from
9.55× in the previous run. Profile the integrated path before attributing
the gap to validation, bindings or changes in generated code.

## Compiler update 2 and mutation audit

[observed] The checkout merged e1c90be60. The coordinator's scan marked
all ten hits for this crate as false alarms. Before changing the port,
the original join passed its silent-result audit and 58 tests on the
new compiler. All six synthetic hazards were rejected. The updated
join has no unresolved calls, duplicate names, dynamic needles, f32
arithmetic, signed 64-bit slices or oversized local arrays. The largest
per-function sum of fixed arrays is 1,940 bytes. The audit measures
source arrays only. Wasm execution checks the actual tested paths.

[observed] The lane environment's K_PIN still read dc92ac9b. The driver
reads the rollout file and hashes the executable at entry and exit. The
observed pin is 378c10b8. It also runs rustc in both disposable trees
and checks their versions agree. Both used Rust 1.100.1. The driver no
longer puts an LLVM archiver ahead of the system tool. Snapshot 004's
JSON code now needs base_pull and base_read_number. The join audit
caught both before building, so the port includes pull.lsrk unchanged.
All 20 vendor files match their current providers, including the three
updated JS value files. The earlier whitespace finding is gone.

### Ownership after the second refresh

[observed] K now merges sorted u64 cell ids, including overlap between a
suspended caller and a nested evaluation. It requests restoration on
both success and trap. It publishes a lazy cache entry only on success.
A hit reuses an immutable list of dependencies. The active Scope contract
still hands out a mutable Rust BTreeSet. For P prior reads and M child
reads the bridge projects 8(P+M) bytes and reserves another 8(P+M) for
the union. It materializes a new live set and stores 8M payload bytes
per cached read list. This can cost more than extending the tree in
place. Node allocation, capacities and temporary copies are additional.

[observed] A gated arm stores its pending operation as a u32. K sequences
the prefix charge, optional entry into Instances and linked or unlinked
descent. Returning a trap cannot resume a child. Initialization and
the child walk still use the earlier checked continuations. The writer
that a gate, component or kept render receives is a live Core object.

[observed] Fill lookup now searches pairs of definition and arm ids
nearest first. An empty nearer fill shadows an older one. For each
retained frame, K writes a source index and a kind in outermost-first
order. The projection adds one byte and two u32s per frame plus the
adapter's temporary reference list. K checks exact style subscriptions
before requesting value equivalence. The window still keeps the actual
caller context. Replaying numeric ids requires their original owner to
outlive the callback.

[observed] The three bounded spans in Remaining ownership still include
these changes. The corresponding Core coverage rows for keyed instances,
schedule, text and tree remain untouched at this snapshot. Probes still
produce LSR1002, LSR1003 and LSR1001 respectively. Indexing the invalid
caller view also triggered LSR0107 on this compiler. Reading just the
parent id isolates the stored-view error. These are integration gaps
with direct-form reproducers. They do not show that another indexed
interface would require a language change.

### Fault injection

[observed] The [raw campaign](mutation-samples.tsv) ran kmutate with
seed 1 and the default 40 faults on every one of the 14 source files.
Each command joined the copy and included the committed Rust vectors.
The first six files (delivered, components, mounted, event, argument
and calls) used the full suite as it grew. The remaining eight used
the transitive test selection in oracle/join.py to limit shared-host
load. Each command passed an unchanged copy first. The campaign added
tests between samples. It records the tests in use at the time of each sample.

| Outcome on the first pass | Count |
|---|---:|
| Command returned failure, including invalid programs | 447 |
| Timed out after 60 seconds | 2 |
| Accepted by the command | 111 |

[observed] The two timeouts were components.lsrk line 68, which forced
the fixed point to continue, and mounted.lsrk line 20, which allowed
a binary search to repeat with equal bounds. Neither counts as a test
assertion. Of the 111 accepted faults, [15 are equivalent](mutation-survivors.tsv).
The other 96 now have dedicated private tests. The sampler gives no
column. For each changed survivor the replay tries every matching token
on that line and deduplicates identical edits. Each of the 13 new
file-specific tests passed before mutation. All 106 distinct edits
then failed their assigned test under laser test.

[observed] The first end-to-end run failed while checking the earlier
manual seeds. A newly vendored declaration contained the same assignment
as the matching cursor. Global text replacement changed the dependency
instead of the intended state transition.

    AssertionError: ('match_prefix\\tstate[2]=1\\tstate[2]=0', '{"ok":true,"passed":1,"failed":0,...}')

Each seed now identifies its implementation file. Exactly one location
must match there and the resulting source must differ in the transitive
closure of the assigned test. The full unmodified suite runs first.

### Address results on the new pin

[observed] The [paired samples](oracle/address-update2.csv) repeat the
100,000 round trips, two warmups and 15 measured rounds in alternating
order. Each checksum was 8,100,000. The repeat Rust control's median
ratio was 1.000 (IQR 0.999–1.047, range 0.501–4.041). These are sample
quartiles on a shared machine.

| Arm | Median ms per round | Median K time / arm time | Ratio IQR |
|---|---:|---:|---:|
| Shipping Rust | 2.609 | 11.832 | 10.300–15.545 |
| Rust with three UTF-8 checks | 4.008 | 7.266 | 6.081–9.256 |
| K via safe bindings | 30.771 | 1 | — |

[observed] K lost all 15 pairs against both arms. Each reserved 47 bytes
of output. K uses 20 decimal scratch bytes, zeroes its output and crosses
the checked ABI. The validating Rust path omits the last two costs.
Whole-render latency and peak memory are unresolved. Retain shipping Rust.
The lane excluded reviewers, so Astra 6.3, Fable and Neon remain open.

### Pinned verification

[observed] Lean approved 915 sites and retained 861 runtime checks.
Native O3, ASan/UBSan, Pilot and Wasm each passed 75 tests (35 generated,
40 private). The generated tests made 879 comparisons. All 66 manual
mutations failed as expected after correcting the source targeting.
The adapter passed 3 regions tests, 21 products tests and 195 plan
library tests and regenerated identical vectors with app-modules enabled.
The source and vector hashes matched the tested files. The native
archive occupied 72,416 bytes and the test Wasm module 200,170 bytes
on disk. Neither measures live process memory.

[observed] A separate, untouched Rust run with the pinned compiler
passed 195 library tests and failed the stock census again. The
reference and its ledger remain unchanged.

    app_and_declared_fixture_plans ... FAILED
    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`

## Standalone audit at ff3c572c6

### Work and limits

[observed] The untouched starting check passed with compiler 378c10b8
and rustc 1.100.1. The scan listed ten false alarms and zero confirmed
changes here. The implementation uses no f32 literals. The earlier
coverage inventory included a final empty field per file. Counting
newlines gives 3,758 lines across the six Rust sources. The 14 K
implementation files have 1,321 lines. The vendor and adapter stay
outside that count.

[observed] The landing bridge used to map a raw numeric run to u32
before checking the Rust usize additions. Positive infinity saturates
to the largest usize. Adding one then panics with overflow checks on.
A zero length skips both additions. A range outside the old list
prevents evaluation of the new end. Ten new Rust cases observe success,
fallback or precisely the addition panic. The single-threaded generator
restores its panic hook and checks the payload before it records a panic.
K decodes the 64-bit host cast and requests the debug panic separately
from fallback. The adapter assumes the standard debug overflow profile.
Release overflow wrapping for unrepresentable inputs remains outside
the supported projection. The Wasm tests use the same 64-bit oracle.

[observed] The first decoder build reported LSR0105, different operand
types u64 and u32. Keeping the shift count in u64 made both shifts
well typed. The key reply now prioritizes failed evaluation over the
debug ownership assertion. A checked extent validates the stride,
count and suffix before projecting tables. The adapter returns a trap
or fallback where the API allows one. Infallible interfaces reject an
oversized projection explicitly. Generated bindings also check every
slice length. Validated plan references remain an input assumption.

### Runtime evidence

[observed] The runner builds a second binding for the test adapter and
records a marker only after the checked ABI returns successfully. The
three unchanged suites reached 4, 48 and 62 distinct exports respectively.
Their union contains 63 of 71 exports. The app-modules stream reaches
47, including four more exports. The function inventory restricts rung
3 to the union of the unchanged suites. It caps private helpers at 2
even when their callers run in the integration. The record lookup
cr_member and the nested containment test cr_contains stay at 1.
Their private tests alone cannot show differential parity. A successful
return establishes that the call ran. It gives no branch coverage for
other inputs.

### Paired address cost

[observed] The [audit samples](oracle/address-audit.csv) repeat two
warmups and 15 alternating rounds of 100,000 operations per arm.
The shipping Rust control repeated at a median ratio of 0.992 with an
IQR of 0.933–1.003. All checksums were 8,100,000.

| Arm | Median ms | Median paired K ratio | Ratio IQR |
|---|---:|---:|---:|
| Shipping Rust | 2.585 | 10.557 | 9.844–11.071 |
| Rust with three UTF-8 checks | 3.994 | 6.829 | 6.454–7.130 |
| K via safe bindings | 27.160 | 1 | — |

[observed] K lost all pairs against both Rust arms. Each arm reserved
47 output bytes and K used a further 20 decimal scratch bytes. This
measures the address path through the generated bindings. It excludes
the adapter's count checks and does not establish integrated cost or peak
memory. Keep the shipping implementation.

### Mutation repeat and the archive check

[observed] A second [campaign](mutation-reaudit.tsv) sampled 40 faults
per implementation file. The command joined the copy from kmutate,
selected every test reaching the file and always replayed committed
Rust vectors. Of 560 faults, 538 failed, two timed out and 20 survived.
The same two nonterminating changes as before hit the 60-second limit.
The tests now refuse three survivors. An invalid UTF-8 key distinguishes
the validation disjunction from a conjunction. Empty suffixes exercise
the end index in kept-key numbering and fresh-key insertion. The other
17 have [equivalence arguments](mutation-survivors.tsv). The two
campaigns share some equivalent changes, so there are 18 distinct
entries across both. The sampler gives no column number.

[observed] The first clean archive before the refusal changes passed
with 17,246 source entries unchanged. A later archive stopped when the
new key-reply function repeated a guard used in the landing state machine.

    AssertionError: ('landing.lsrk', 'if not ok: return 0')

The seed now includes the immediately preceding phase check. Escaped
newlines and tabs allow this context without changing the TSV format.
Every seed still requires exactly one matching site. The new test
markers and vectors live under the build target. A developer can run
the driver without write access to the source tree.

### Verified archive

[observed] On macOS arm64 the archive of 56f040f4b passed the full
driver and the independent K build with RUST_TREE unset. All 17,250
archive entries matched after each run. Regular files matched in mode,
mtime and SHA-256. Symlinks matched by target. Linux x86-64 was not
tested in this lane.

[observed] Each of native O3, native ASan/UBSan, Pilot and Wasm passed
78 cases, including 36 generated cases with 889 comparisons. The adapter
regenerated the same stream. The three Rust suites passed 3, 21 and 195
tests. Lean approved 926 sites and retained 865 runtime checks. All 82
manual mutations failed their selected test. Across both campaigns the
99 nonequivalent survivors failed at all 109 distinct candidate token
positions. The native archive was 73,280 bytes and the Wasm test module
201,799 bytes on disk.

## Independent audit and compiler update 3

[observed] The independent Linux review of 57ddbe47cd refuted the
previous result. [The response](AUDIT-RESPONSE.md) maps F1–F9 to
regressions, checks and revised claims. This run uses integration base
aa1a78cb3, compiler 2f0700f0 and rustc 1.100.1. The old shared manifest
could identify a different executable. The new evidence takes the
caller's pin and hashes the actual executable at both ends. The 21
vendored sources match their upstream copies. All eight base files
match 006, including the JSON reader's ignore helper. A modified
text.lsrk in a disposable archive produced the expected error.

    ValueError: vendor/base/text.lsrk matches no published base snapshot

### Correctness and ownership

[observed] The first isolated K replays on the old implementation
reported zero passes and one failure apiece for the 11-arm branch,
the maximum node and kept ordinals at and above the u32 boundary.
The DFS budget now includes both transitions per arm. Site lookup
distinguishes absence from all u32 node IDs. The count table can
store and emit 64-bit ordinals. Checked overflow of the kept successor
or fresh successor raises the same debug panic as Rust. The prefix
parser accepts the Rust leading plus and rejects a decimal above
u64::MAX as an ordinal. Our tests cover 64-bit hosts and u32-indexed
buffers. Unchecked Rust overflow wrapping remains outside that claim.

[observed] A compressed trie replaces sorted insertion. With N positive
distinct sites the published table uses 6N minus 3 u64 words. Inserting
into a nonempty table requests six additional words before the search.
The caller retains any spare allocation. Lookup visits at most 64
distinguishing bits and one leaf. This avoids the old quadratic shifts
at the cost of almost 48 bytes per site before spare capacity. The
count table uses 16 bytes per bucket and two buckets per requested
entry, plus the contiguous key pool. K chooses all split points and
count updates. Rust owns the growable buffers.

[observed] Rust still checks plan shapes in the named event adapter.
An [isolated probe](repro/plan_shapes.rs) at the Rust pin constructed a
record with duplicate field names. Both survived. A missing name and
a cycle below an option each failed. The vendored js/value builder
takes typed arenas and its own name encoding. The slice-based event
decoder consumes flat rows instead. A compatible validator must check
all children, memoize height and validate field references before
decoding. The mounted row remains partial. Component fills and named
events only have differential evidence. The other three Rust ownership
boundaries above still apply. The three K probes again produced
LSR1001, LSR1002 and LSR1003.

### Misses and retests

[observed] The third mutation campaign rejected 533 of 560 changes
immediately. The change at components.lsrk line 68 that keeps setting
the fixed-point flag timed out. Of the 26 survivors, six site changes
and four count changes now fail. One equality change still passed the
first new test because a second kept input repaired the counter. The
test now reads the bucket immediately after the first update. Of the
three campaigns' survivors 15, 17 and 16 respectively are equivalent.
There are 19 distinct reasons in the combined ledger.

[observed] The first archive stopped at the Wasm proof of the new
descending site test after native verification and the generator.

    error: wasm32 Lean certify gate failed (2820/3810 sites Lean-certified)
    test.test_cr_descending (function 228), declared on K line 3987: Lean cutpoint check failed. Function not proved. See the loop on K line 3990.

A reduced case passed on all three test arms but failed Wasm Lean with
30 lookups after the edit loop. Moving the loop to a helper taking an
edit slice preserved all 64 production test lookups and let the checker
certify the test build. The desired source is a single loop followed by
the assertions. The reproducer is in the lane's BLOCKERS.md. A later
run was stopped to add the snapshot check and restarted from scratch.

### Release address comparison

[observed] [Raw samples](oracle/address-update3.csv) use the same
100,000 round trips per sample, two warmups and 15 alternating measured
rounds as above. Checksums were 8,100,000. The ratios use matched pairs.

| Arm | Median ms | Median K / arm | Middle half |
|---|---:|---:|---:|
| Shipping Rust | 2.552 | 11.378 | 9.937–14.770 |
| Rust with the three UTF-8 checks | 3.965 | 7.060 | 5.807–7.713 |
| K via the safe bindings | 28.281 | 1 | — |

[observed] The second shipping Rust run had a median paired ratio of
1.001 with a middle half of 0.996–1.086. K lost all 15 pairs against
each Rust arm. Every arm reserves 47 bytes for output. K also needs
20 bytes for decimal scratch. The experiment includes binding calls,
allocation and UTF-8 checks. It cannot isolate the cost of each, or
establish integrated latency or peak memory. Retain shipping Rust.

### Verification of the updated archive

[observed] In a fresh archive of 05331c361 on macOS arm64, both the
full check and the K-only build from outside the archive left 30,221
entries unchanged. This compares regular file mode, mtime and SHA-256
plus symlink targets. Linux remains for the independent rerun. The K-only
build used no Rust tree. A separate K build with only LASER_PIN and
empty caches reproduced the source hash and Lean counts.

[observed] Native O3, native ASan/UBSan, Pilot and Wasm each passed 90
tests. The 46 generated cases contain 966 conditional checks, including
the insertion helper check. The other 44 cases cover private state and
refusals. Lean approved 961 sites and retained 892 runtime checks.
The native archive occupied 75,720 bytes and the Wasm test module
219,382 bytes on disk. The largest local array in the joined test
source was 3,072 bytes. All 92 assigned mutants failed. The combined
replay rejected 109 nonequivalent survivor observations at 119 candidate
token positions across the three campaigns.

[observed] In two million seeded rounds the generator compared each
bytecode predicate, address, ordinal, named event and JSON preparation
path. Typed argument comparison ran 1,743,189 times. The unmodified
regions, products and plan library suites passed 3, 21 and 195 tests.
Their observed export counts were 4, 48 and 63 respectively, with 64
distinct exports in total. The separate app-modules harness reached
51 exports and regenerated byte-identical vectors. The caller failed
with status 101 for all 70 individually skipped exports. Each bypass
marker was present and the corresponding completion marker was absent.
See [evidence](evidence.json) and the [function inventory](functions.csv).

## Second audit and compiler update 4

[observed] The Linux audit at 3b547634 confirmed the earlier six
coverage rows on 2f0700f0. It reported VERIFIED WITH GAPS and closed
the nine first-round findings. [The response](AUDIT-RESPONSE.md)
records the new G1–G6 results. The first revision used integration base
74a884c05, compiler 9d7587d8 and the unchanged Exact3 fa6a2bcc pin.

### Correctness and residual checks

[observed] The original K failed the new release sequence and maximum
region case at 91322c7d1. Each isolated run reported one failure.
Counters now wrap under the release profile and the adapter preserves
both checked panic sites in debug. A zero count after wrapping can
still be found past colliding keys. The direct maximum region case
distinguishes u32::MAX from an absent frame. The new cursor test also
disproved the conjecture that M13 was equivalent. An invalid externally
resumed record with n equal to size plus one can reach this guard.
The unmodified routine rejected it and the changed one advanced.

[observed] Replacing the component fixed point with a worklist removed
the repeated whole-table scans. K uses head indices for active, waiting
and visited entries. A definition opens once. It releases just the
paths that waited for its own outlet. Hash chains distinguish paths
with different target definitions, including cycles. Work still depends
on the number of distinct reachable pairs and the fan-out at a fill.
The measurements below do not prove linear worst-case time on every
possible graph.

[observed] The update made local arenas available on both targets.
K now constructs type and field tables for the existing js/value
builder. This removed the Rust validation boundary of mounted.rs.
The first Wasm run with the depth case reported
`Error: laser_test_cr_shapes_depth`. A direct export call returned
status zero and byte one in the new memory buffer, while the old
JavaScript view had length zero. Reacquiring the result view after
the call fixed the runner. No assertion was dropped.

[observed] On the previous implementation Lean approved 961 sites
and retained 892 checks. The new unit has more operations, including
mutable arena accesses, hash buckets, graph edges, height memoization
and the new checked versus wrapping paths. Native and Wasm use the
same K program. The compiled ABI still converts slice lengths to u32
before entry. No result is claimed for an unrepresentable projection.
A separate absent value fixes the maximum region ambiguity in cr_cut.
The compiler still checks the slice length before entering K, even
when the return type is u64.

### Paired release measurements

[observed] [Raw component samples](oracle/chains-update4.csv) cover
eight synthetic graphs. Each measurement includes allocation. The
projected column starts from flat inputs. The K column also constructs
the six projections from the Plan and converts the result to Rust
ComponentScope values. Shipping Rust is the unmodified component_scopes.
The check compared every output row on every iteration. Closed cycles
were compared for correctness separately. All graph timings are in ms.

| Definitions | Depth | Rust | Projected K | K including projection | Median paired K / Rust | Middle half |
|---:|---:|---:|---:|---:|---:|---:|
| 250 | 250 | 0.0223 | 0.0044 | 0.0059 | 0.260 | 0.250–0.273 |
| 500 | 500 | 0.0502 | 0.0092 | 0.0118 | 0.236 | 0.231–0.249 |
| 1,000 | 1,000 | 0.1015 | 0.0189 | 0.0251 | 0.244 | 0.239–0.249 |
| 2,000 | 2,000 | 0.2168 | 0.0385 | 0.0486 | 0.221 | 0.217–0.230 |
| 64 | 16 | 0.0040 | 0.0011 | 0.0017 | 0.402 | 0.361–0.425 |
| 2,000 | 16 | 0.2234 | 0.0390 | 0.0480 | 0.215 | 0.208–0.225 |
| 8,000 | 16 | 1.0028 | 0.1498 | 0.1841 | 0.184 | 0.179–0.188 |
| 32,000 | 16 | 4.3440 | 0.6553 | 0.8146 | 0.186 | 0.182–0.225 |

[observed] Both K columns won all 15 measured pairs after two warmups
at each size. The order alternates. For each n the graph includes n
definitions, 2n arms, n callers, n use frames and n slots. Projection
requires 9n u32 words. The output takes n words, work 5n and caller
links n. Pending pairs occupy up to n three-word records on these
inputs. A deferred step adds one visited and one waiting record. These
are logical storage costs and exclude allocator slack and foreign plan
and result storage. Rust uses per-arm and per-definition lists and an
ordered set of visited pairs. Peak resident memory was not measured.

[observed] The [address samples](oracle/address-update4.csv) still
favor Rust. For 100,000 round trips the medians were 2.589 ms shipping,
3.983 ms UTF-8 checking Rust and 30.154 ms K. The median paired ratios
were 11.801 (middle half 11.634–15.172) and 7.559 (7.516–8.098).
The noise control ratio was 1.000 (0.998–1.005). The output reservation
is 47 bytes for every arm and K also uses 20 decimal scratch bytes.
All checksums matched. K lost all 15 address pairs. Keep shipping Rust.
Synthetic scope results cannot establish parity for full application
rendering or compensate for a different primary workload.

### Language and integration

[observed] A local arena let the worklist use one record per path and
one-based links. There is no fixed graph-size guess in the K source.
The tradeoff is that each insertion can fail. In the first replay,
forcing failure at the resumption push in components.lsrk line 54 made
the original and a mutant that always refused agree. The replay printed
`FAILED ('components.lsrk', 54, 7) ('deny', {'ok': True`. The successful
resume case distinguishes that mutant. The replay still injects failures
for mutations that discard the failure signal. This exercises the
control flow without a host allocation large enough to exhaust memory.

[observed] The spelling `as_u64(data.len)` compiles but cannot recover
a length already rejected by the native binding. This is the practical
case for [target-sized integers](../../../../llp/0041.004-target-sized-integers.rfc.md).
The change would need to include slice lengths, indexing and the ABI.
The existing [scoped calls proposal](scoped-calls.rfc.md) concerns a
different problem. Local arenas hold path records and value shapes.
They cannot currently keep the caller's live evaluator, instance writer
or compiled frame through a nested call. The three negative ownership
probes still diagnose LSR1002, LSR1003 and LSR1001 respectively.

## Compiler update 5

[observed] The archive at 29755b76a reached all three Rust suites,
the adapter comparison and the fault challenges. The shared compiler
changed while the suites ran. Before publishing, the driver stopped
with `AssertionError: Compiler changed during run`. The update 4
timings above were taken before the change. No end-to-end evidence
from the interrupted run is used here.

[observed] After merging 0b618a2e6 the standalone byte check reported
`AssertionError: ../core-eval/wire.lsrk`. Using that entire upstream
file restored byte identity. The newly changed helpers are outside
the selected declarations. The joined implementation hash stayed
the same. For the rerun I made private copies of compiler 91ed8193
and the rebuilt Lean checker and retained the shared lane cache.
The compiler and checker SHA-256 values at launch were
`1bff589d0720bbdf68855dd2b97c1c200fdb3faf87c6a57653c72b2fe196cb16`
and `adf4a3a2230b6f9de4113cf46a40d424abd995bad94350214793db3e6830fed2`.

[observed] All three ownership probes reproduced their earlier
diagnostics. An array in a private record can contain local state.
It cannot provide the shared live owner needed for the evaluator,
instance service or compiled callbacks. A new generated binding for
the length probe still narrows before entry. The compiler now rejects
a u64 slice index, so merely widening arithmetic in K also cannot
remove G5.

### New paired measurements

[observed] [Component samples](oracle/chains-91ed8193.csv) use the
same graph generators, projections and storage as the update 4 table.
The benchmark ran in its own target directory while the full check was
replaying mutations on this shared host. Values are median ms and the
middle half of paired ratios. No observations were discarded.

| Definitions | Depth | Rust | Projected K | K including projection | Median paired K / Rust | Middle half | K wins |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 250 | 250 | 0.0222 | 0.0043 | 0.0059 | 0.266 | 0.252–0.274 | 15/15 |
| 500 | 500 | 0.0514 | 0.0093 | 0.0126 | 0.239 | 0.231–0.251 | 15/15 |
| 1,000 | 1,000 | 0.1011 | 0.0186 | 0.0238 | 0.237 | 0.222–0.243 | 15/15 |
| 2,000 | 2,000 | 0.2624 | 0.0391 | 0.0511 | 0.190 | 0.075–0.230 | 15/15 |
| 64 | 16 | 0.0033 | 0.0010 | 0.0013 | 0.381 | 0.362–0.423 | 15/15 |
| 2,000 | 16 | 0.8150 | 0.0395 | 0.0580 | 0.088 | 0.057–0.213 | 14/15 |
| 8,000 | 16 | 1.0125 | 0.1534 | 0.1887 | 0.187 | 0.183–0.191 | 15/15 |
| 32,000 | 16 | 4.3450 | 0.6420 | 0.7753 | 0.179 | 0.172–0.249 | 15/15 |

[observed] At 2,000 definitions and depth 16, Rust ranged from 0.238
to 3.310 ms and K including projection from 0.046 to 0.782 ms. K lost
round 11. That median ratio is especially sensitive to machine load.
The preprojected call won all 120 pairs. All rows matched the reference.

[observed] [Address samples](oracle/address-91ed8193.csv) again gave
15 losses in 15 pairs. Median times were 2.641 ms for shipping Rust,
4.046 ms for validating Rust and 33.041 ms for K. Median paired ratios
were 12.119 (middle half 10.379–14.068) and 7.901 (6.515–9.353).
The noise ratio was 0.999 (0.958–1.000). All checksums were 8,100,000.
The per-call storage is unchanged. The graph improvement does not
justify adoption given the address regression, the unmeasured end-to-end
cost and the ownership and size limits.

### Verification on the new pin

[observed] From outside a new scoped archive of 0046aa61c on macOS
arm64, the full check and then the K-only check with RUST_TREE unset
left all 261 entries unchanged. The archive contains the crate, its
upstream sources and the published base snapshots. The comparison
covered file contents, modes, timestamps and symlink targets. The
executable hashes matched the shared tools again at completion.
The [evidence](evidence.json) records Rust 1.100.1 and fa6a2bcc.
This rerun did not include Linux.

[observed] All 104 tests passed on native O3, ASan/UBSan, Pilot and
Wasm. The 56 generated cases have 1,044 comparisons. Another 48 tests
inspect private state and failures. All 101 directed mutations failed.
The cumulative replay rejected 123 observations across 134 possible
token positions. The four sample files and survivor ledger matched
their recorded hashes. Lean approved 988 sites and kept 916 checks.
On this same joined source update 4 approved 987 and kept 917. The
additional proof leaves the total at 1,904 sites. The native archive
was 83,936 bytes and the Wasm test module 213,184 bytes. The largest
local array in the joined test source held 3,072 bytes.

[observed] Ten comparisons ran two million times each. The typed
argument comparison ran 1,743,189 times. The five release counting
sequences and 16 graph cases matched. The unchanged regions, products
and plan library suites passed 3, 21 and 195 cases and reached 4, 48
and 63 exports respectively, or 64 distinct exports. The app-modules
harness reached 55 exports and reproduced all 163,748 vector bytes.
Across all stages, each of 71 bypasses caused an exit of 101, with
no completion marker for that call. The three successful default
returns also caused assertion failures. After the five caps explained
in the [response](AUDIT-RESPONSE.md), [functions.csv](functions.csv)
records 59 functions at rung 3, 25 at rung 2 and one at rung 1.

## Compiler update 6

[observed] Before changing any implementation or test, I reran the
full check at 549c1a092f on compiler 335a4d45 and Rust 1.100.1. The
104 tests passed on native O3, ASan/UBSan, Pilot and Wasm. Rust and
the adapter agreed on 1,044 comparisons and the unchanged suites
passed 3, 21 and 195 tests. Lean approved 988 sites and retained 916
checks. All 101 directed mutations failed. The archived samples for
the original 14 implementation files are unchanged. Their latest
sweep ran on 9d7587d8. The check replayed the distinguished survivors
on 335a4d45. The eight base copies match snapshot 007 byte for byte.

### Changes in ownership

[observed] The changes follow descending source size. Each record is
declared in the one K module that names it. The generated binding
exposes that definition to Rust. No duplicate declaration or new
shared dependency was needed.

- **template.rs**. [cr_schedule](initializers.lsrk) reads CrArmedNode
  rows and owner IDs. It counts slots per arm, computes ends and
  scatters in reverse. It returns a separate lowering queue in
  declaration order so a failing foreign lowerer sees the same prefix.
  K decides whether an owned slot or an armed handler makes a forest
  stateful. The adapter lends arrays, calls the lowerer and retains
  opaque Step bodies for the evaluator. The Rust comparison harvests
  the original grouping and statefulness code with an ordinal lowerer.
- **lib.rs**. [CrProperty](memo.lsrk) holds the token and count of
  saved reads. K freezes the IDs before publishing the token. K writes
  and searches the ordered pending slot IDs during initialization.
  The adapter pairs those IDs with opaque Values for the BTreeMap
  required by Instances at handoff. K also prints branch IDs and edits
  CrExpression for both leaf and ordinary field caching. A failed
  expression or text binding cannot overwrite a successful identity.
- **gated.rs**. [CrGateWalk](gate_state.lsrk) records tracked reads,
  nesting and charged bytes. Each transition either restores the
  caller's depth, advances from the stack or requests more space.
  A failed budget check retains the saturated charge. Only an accepted
  outer debit can request a live hook call. Five words fail the entry
  contract before mutation. Six permit the walk to request growth.

[observed] The evaluator still borrows a live subscription set and
publishes into Turn. Windows retain compiled Core declarations and
enclosing contexts. Nested kept renders still borrow the caller's
Instances writer and hooks. Core's keyed instances, schedule and tree
have no shared K owner here. The three partial rows retain rung 3 for
their exercised portions. Native lengths still narrow to u32, even
for a u64 result. All claims assume representable flattened buffers.
See [coverage](coverage.csv) and [the audit limits](AUDIT-RESPONSE.md).

### Paired measurements on 335a4d45

[observed] The [release harness](oracle/bench.rs) alternated order
for 15 measured pairs after two warmups. Times are medians in ns per
workload. Ratios and middle halves come from individual K/Rust pairs.
Quartiles use Python statistics.quantiles with its exclusive method.
A win means a strictly lower time in the pair. Checksums matched.
See the [storage](oracle/storage-update6.csv),
[chain](oracle/chains-update6.csv) and [address](oracle/address-update6.csv)
samples.

| Workload and Rust comparison | Rust ns | K ns | Ratio | Middle half | K wins |
|---|---:|---:|---:|---:|---:|
| 4,096 slots grouped into 128 arms, harvested Rust | 19,179 | 12,658 | 0.650 | 0.633–0.732 | 15/15 |
| 256 ordered slot inserts and lookups with native map transfer | 4,970 | 2,954 | 0.605 | 0.594–0.632 | 15/15 |
| 64 properties, eight read IDs each, 256 cache hits | 3,671 | 5,132 | 1.417 | 1.387–1.548 | 1/15 |
| 1,024 charges with hook decisions, harvested Rust | 736 | 1,312 | 1.785 | 1.761–1.799 | 0/15 |
| 32,000 definitions, depth 16, shipping Rust vs K including projection | 4,394,791 | 822,167 | 0.183 | 0.180–0.199 | 15/15 |
| Same graph with inputs already projected | 4,394,791 | 656,375 | 0.148 | 0.144–0.157 | 15/15 |
| 100,000 address round trips vs shipping Rust | 2,577,958 | 30,295,250 | 11.753 | 11.128–13.272 | 0/15 |
| Same addresses vs Rust checking UTF-8 | 4,011,875 | 30,295,250 | 7.598 | 6.837–8.244 | 0/15 |

[observed] Across eight synthetic graphs the complete projection
won 120/120 pairs and the preprojected call won 119/120. Those runs
have separate timings, so the one loss says little about projection
cost. A second shipping address run gave 0.999× (0.885–1.060).
The persistent address loss exceeds the observed spread.

[observed] Logical storage on this 64-bit host excludes allocator
metadata, spare capacity, ABI temporaries and shared inputs.

- Scheduling projects three u32 arrays of length 4,096 and 128 u64
  spans, then retains 3,276 pairs of u32 slot and program IDs.
  This totals 76,384 bytes during construction. Rust needs 29,280
  bytes for the pairs and 128 Vec headers before capacity slack.
  The sample has no node rows. Each additional CrArmedNode costs
  eight bytes.
- The slot sample adds 3,072 bytes of ID and u64 value arrays before
  consuming them into the same required native map. Rust inserts
  directly into its map.
- Cached properties take 512 bytes of rows, 4,096 of saved IDs and
  2,048 of proxy payloads including Vec headers. Each miss also holds
  the current set and a 64-byte ID projection. Rust retains the 64
  sets directly. Their node allocation was not measured.
- CrGateWalk occupies 16 bytes with padding. The Rust spent counter
  uses eight bytes, with depth and tracking held separately. The
  address sample uses 47 bytes of output on both paths and 20 bytes
  of decimal scratch in K. Graph projections, output, work and links
  use 9, 1, 5 and 1 u32 words per definition, plus three words per
  pending, visited or waiting record.

[inferred] The schedule comparison substitutes ordinal programs for
actual lowering and consumes every group. The slot and cache comparisons
use scalar payloads and the native collection strategies. They omit
evaluation, full read replay and window lifetimes. The debit workload
selects hooks without calling them. Shipping render latency and peak RSS
remain open. Measure a full walk before adoption. Profile the ABI costs
of tiny calls, batch only across effects that cannot fail or observe
intermediate state, and test keeping one saved dependency buffer per
frame. Repeat the same comparisons after any such change. The schedule
time gain also carries a construction memory cost. Rust remains in use.

### Language feedback

[observed] The numeric record fields and explicit edit sites make
cache admission and failed charges visible together. Private named
predicates work for fixed choices. They cannot retain the caller's
live renderer. See the [scope proposal](scoped-calls.rfc.md). The
[mutable row proposal](borrowed-rows.rfc.md) addresses borrowing
local test storage. Neither experiment replaces a shared evaluator,
window owner or instance writer.

### Verification on 335a4d45

[observed] The three added modules received a new [mutation
sample](mutation-update6.tsv). The counts were 40/40 immediate
rejections in initializers, 39/40 in memo and 27/28 in gate_state.
The last module exhausted the sampler's eligible changes. No sample
timed out. The memo survivor replaces a strict comparison after the
equal case already returned. The [ledger](mutation-survivors.tsv)
records it. The gate survivor weakened the entry contract from six
to five words. With [five words](oracle/short-stack.lsrk) the correct
program traps and the mutant returns a growth request. The replay
now checks both outcomes. The [pins](mutation-pins.json) distinguish
this sample from the unchanged modules.

[observed] The generated key, place and run cases include both zero
signs, infinities of both signs, NaN and the least positive subnormal
in each numeric input position. These APIs consume raw bits and
return bytes or integer results. The JSON constructor comparison uses
the R4 rule for NaNs and exact bits for the other results. I also
reran the release generator in a separate disposable reference copy
with the body of `class(bits: u64)` replaced by `bits` on both sides.
This stricter comparison matched for seed 3800449883794012601 over
2,000,000 rounds and 1,743,189 typed arguments. It does not establish
a portable NaN payload for arbitrary arithmetic. The extra run used
the same native library and leaves the evidence counts unchanged.

[observed] The first archive at a831e7092a reached the inventory
guard and failed with `('missing call', 'app-modules', 'cr_walk')`.
The gated render now calls cr_gate_walk. I added an ordinary render
of the same tree to the Rust example and checked nested keys and
sibling order. This restored the direct call, added a visit witness
and left the generated K vectors unchanged. A silent default from
cr_walk must now fail the example's tree assertion.

[observed] I ran both modes from outside a fresh scoped archive of
46da102871 on macOS arm64. The full run and K-only run with RUST_TREE
unset left the 316 files and symlinks unchanged, including hashes,
modes and timestamps for files. The shared installation advanced
during the run. The private compiler and Lean checker matched both
their initial hashes and the preserved 335a4d45 installation. The
[evidence](evidence.json) is for update 6 only.

[observed] The 66 generated tests contain 1,204 comparisons. All
117 tests including 51 private cases passed on native O3, ASan/UBSan,
Pilot and Wasm. Lean approved 1,012 sites and retained 929 checks.
The native archive measured 86,760 bytes and the Wasm test module
229,604. The largest local array in the joined tests used 3,072 bytes.
All 110 directed mutations were rejected. Across five campaigns the
replay distinguished 124 observations at 135 candidate positions.
The ledger contains 23 distinct equivalences. Ten release comparisons
ran two million rounds each. The 1,743,189 argument comparisons, 16
graphs and five release counter sequences agreed.

[observed] The unchanged regions, products and plan library suites
passed 3, 21 and 195 cases respectively. They completed 4, 56 and
70 exports, 72 distinct in total. The app-modules run reached 65 and
matched all 203,496 vector bytes. Each of 79 early returns failed
with exit 101 and no completion marker. The 12 silent defaults each
failed an assertion with exit 101. All eight new exports reached
rung 3. With the five audit caps the [inventory](functions.csv)
records 67 functions at rung 3, 25 at rung 2 and one at rung 1.

## Compiler update 7

[observed] Compiler 3214567e, Exact3 fa6a2bcc and Rust 1.100.1. No
upstream commits were pending on `origin/port/exact3`. The session
began with the work in progress committed at ec1a4dc0c5. `./check.sh k`
passed on it. The first full run passed 121 tests on all three arms and
rejected 115 directed mutations. Then `oracle/recheck.py` stopped at
`assert old_files | new_files == set(Path("order").read_text().split())`.
`pages.lsrk` was in `order` but in no mutation campaign.

### Changes

[observed] `pages.lsrk` holds two exports.

- `cr_read_page` takes two strictly increasing pages of at most 65,536
  IDs each. It returns how many IDs of each page are at or below the
  smaller of the two last values. The adapter's `replay_reads` merges
  only that prefix with `cr_merge_reads` and continues. The union no
  longer needs a u32 sum of both full lengths. This removes one G5
  refusal for a caller with very large read sets.
- `cr_search` decides one step of arm containment from a `CrSearch`
  frame: pop, found, advance, descend or invalid range. The adapter no
  longer flattens every arm of the forest into u32-extent arrays. Rust
  holds the `Vec` of frames and reads each site. `cr_contains` remains
  for the contiguous representation. The vector harness now also
  checks it against Rust's `prepare_leaf_plan` on the nested leaf
  forests.

[observed] `oracle/verdict.py` applies the update 7 `laser test`
rules to every call in the check: report version 2, no entry errors,
one complete entry for the named path and a status for each `test_`
function in that file. The ledger and replay now include
[mutation-update7.tsv](mutation-update7.tsv).

### A miss in the check's own tracer

[observed] With the campaign added, the second full run failed in the
unchanged plan library suite, 194 of 195.

    ---- tabs::tests::a_region_makes_nothing_of_a_row_with_no_unit stdout ----
    assertion `left == right` failed:  content-visibility="auto": allocations of shape and lowering
      left: (29, 47)
     right: (65, 74)

The test counts allocations in a thread-local window. The unfinished
session had changed the test-only tracer from one `Once` per process
to a record of the first call on each thread. That record built a
`PathBuf`, a `format!` string and an open file on the calling thread.
The plan measured first absorbed those allocations. The K adapter was
not the cause. [inferred] The update 6 tracer allocated once per
process. It could perturb the same test whenever this test made the
first call to an export.

[observed] The tracer now makes no Rust allocation on the calling
thread. It reads its environment with libc `getenv`. It stores a
`Thread` handle in a fixed static table of 4,096 slots. It writes the
markers from an `atexit` handler. The skip check also uses `getenv`.
A standalone counting-allocator probe recorded 0 allocations on each
of eight threads, including the first call in the process. The third
full run passed all 195 plan tests.

### Stricter function rungs

[observed] The function inventory gives rung 3 only where a silent
default makes an unchanged regions, products or plan test fail. Up to
five tests per suite are tried, and one for each of the eight audit
caps. Under update 6 a completed call in an unchanged suite was enough.
The inventory moved from 67, 25 and 1 functions at rungs 3, 2 and 1
to 55, 39 and 1. The 95 functions include the two new exports:
`cr_read_page` at rung 3 and `cr_search` at rung 2. The file rows keep
rung 3 as PORTING.md defines it, because the unchanged crate, products
and plan suites pass through the adapter.

### Paired measurements on 3214567e

[observed] Same harness and rules as update 6: 15 measured pairs after
two warmups, alternating order, medians, ratio K/Rust per pair,
exclusive quartiles. Checksums matched. See the
[storage](oracle/storage-update7.csv), [chain](oracle/chains-update7.csv)
and [address](oracle/address-update7.csv) samples.

| Workload and Rust comparison | Rust ns | K ns | Ratio | Middle half | K wins |
|---|---:|---:|---:|---:|---:|
| 4,096 slots grouped into 128 arms, harvested Rust | 26,393 | 16,122 | 0.685 | 0.601–0.721 | 13/15 |
| 256 ordered slot inserts and lookups with native map transfer | 5,043 | 3,050 | 0.603 | 0.550–0.622 | 14/15 |
| 64 properties, eight read IDs each, 256 cache hits | 5,014 | 5,580 | 1.173 | 1.085–1.281 | 3/15 |
| 1,024 charges with hook decisions, harvested Rust | 781 | 1,486 | 1.904 | 1.899–1.918 | 0/15 |
| Child reads rejoin the caller, 64 and 32 IDs, shipping Rust | 721 | 1,482 | 2.063 | 2.044–2.067 | 0/15 |
| Same with 100,000 and 100,000 IDs across pages, shipping Rust | 6,111,167 | 10,909,937 | 1.978 | 1.465–2.290 | 0/15 |
| 32,000 definitions, depth 16, shipping Rust vs K including projection | 5,080,292 | 796,750 | 0.157 | 0.123–0.167 | 15/15 |
| 100,000 address round trips vs shipping Rust | 2,833,542 | 36,746,583 | 12.968 | 11.306–14.495 | 0/15 |
| Same addresses vs Rust checking UTF-8 | 4,360,583 | 36,746,583 | 8.284 | 7.016–9.623 | 0/15 |

[observed] The eight graph sizes won 120/120 pairs including
projection and 118/120 with inputs already projected. The repeated
shipping address arm gave 1.013 (0.939–1.223) against itself.

[observed] The read workloads are new. Shipping Rust swaps the sets and
extends the caller's `BTreeSet` in place. The adapter copies both sets
into `u64` vectors, pages and merges them in K, and builds a new set.
[inferred] From the code, the temporary logical storage is 1,536 bytes
for the small case: 512 for the prior IDs, 256 for the child IDs and
768 for the merge buffer. For the paged case it is 2,648,576 bytes:
800,000 and 800,000 for the two projections and 1,048,576 for a
131,072-word buffer. Rust allocates none of these. Most of the 2×
loss is projection and set rebuilding around a linear K merge. A K
owner for the subscription set would remove both projections. That
needs the shared frame table in BLOCKERS.md. The adapter stays slower
than shipping Rust on this path.

### Language feedback

[observed] Update 7 lends a local `FixedArray` of rows to a K helper
for editing ([row probe](repro/row-field-update.lsrk)). The update 6
LSR0107 request for local rows is resolved. `rows[i].depth=rows[i].depth+1`
is refused with `use a simple index and bind the new field value before
assignment`. Binding `let d=rows[i].depth+1` first passes. Stored
operations ([retained-gate](repro/retained-gate.lsrk)) and the u32
entry narrowing ([extent-width](repro/extent-width.lsrk)) are unchanged.
The three ownership probes return the same LSR1001, LSR1002 and
LSR1003 diagnostics. Core still marks `keyed/instances.rs` untouched,
so no shared instance writer exists to adopt.

### Verification on 3214567e

[observed] The full run on the committed tree passed. The 121 tests,
66 generated with 1,204 comparisons and 55 private, passed on native
O3, ASan/UBSan, Pilot and Wasm. Lean approved 1,020 sites and kept
935 checks, up from 1,012 and 929. All 115 directed mutations were
rejected. kmutate on pages, forest and mounted seeded 40 faults each.
It refused 40, 40 and 39. The mounted survivor at line 69 is the
existing ledger equivalence for `at==CR_NONE`. The replay distinguished
124 observations at 135 token positions, with 23 equivalences. Ten
release comparisons ran 2,000,000 rounds each. 1,743,189 typed
arguments, 16 graphs and five release counters agreed. The largest
local array used 3,096 bytes. The native archive measured 85,984
bytes and the Wasm test module 233,147.

[observed] The unchanged regions, products and plan library suites
passed 3, 21 and 195 tests. They completed 4, 57 and 71 exports, 73
distinct. The app-modules run completed 66 and matched all 203,496
vector bytes. All 81 exports were observed, and each of 81 early
returns failed. The 13 silent defaults each failed an assertion. Of the
73 exports reached by an unchanged suite, 55 have a failing witness.

[observed] `git archive` of 57aa85e416 was extracted to a fresh
directory and checked there alone, with a new `CARGO_TARGET_DIR`.
`./check.sh k` with RUST_TREE unset and the full `./check.sh` both
exited 0. Leaving out command paths and the host string, its
`evidence.json` equals the committed one, and its `functions.csv`
matches byte for byte.

[observed] A final fetch found 3,023 new commits on `origin/port/exact3`,
none in `crates/`, `lean/` or `std/`. The compiler pin stayed 3214567e.
Of the vendored files only `engine/core/types.lsrk` changed: its
`CoreDedupStamp` and `CoreTouchStamp` records moved to
`core/shared/journal.lsrk`. The regions join never reaches them. After
the merge and an unchanged copy of the file, the full check passed
again. The joined source hash, every count and the function inventory
were unchanged. Only that file's dependency hash differs in the
evidence.

