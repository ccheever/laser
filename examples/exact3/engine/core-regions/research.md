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
current result see [the second pass](#second-pass-after-steer) and the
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
| lib.rs | 30–38, 45–359, 813–928. At most 440/990 (44.4%) | A live evaluator scope owner for isolating, merging and returning active subscriptions and publishing through Turn. [read_set](repro/reads.lsrk) fails LSR1002 when the returned view may come from either root. |
| gated.rs | 62–160, 224–239, 251–286, 348–388, 397–524. At most 320/525 (61.0%) | A single writer for Instances and suspended hook state across a child call. [invoke](repro/gate.lsrk) fails LSR1003 for two edit loans into one owner despite different indices. |
| template.rs | 20–48, 111–401, 449–518, 568–679, 760–872, 1024–1043, 1098–1160, 1241–1269, 1290–1351. At most 789/1,429 (55.2%) | A retained frame owner spanning the compiled Core tree, window replay and evaluator. [Frame](repro/enclosing.lsrk) fails LSR1001 if a foreign caller view is retained with the program and parent offsets. |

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
