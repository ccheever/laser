# Web mutation port research

## Scope and result

The experiment covers parts of three implementations and observes the
Rust inputs of the publication tests. Shipping Rust remains the owner.
Rung 2 applies to the measured subset of each partial implementation and
to the collection test. The four other test rows are partial at rung 0.
A Rust test can pass without any mutation call. In particular, compiling a
history with the engine alone says nothing about the K web writer.

The development host constructs its JavaScript from fixed K bytes. It
chooses retained and window variants and checks hook multiplicity. A
substring replacement may introduce its own anchor, so subsequent
searches must start past the replacement. A growing suffix moves backwards.
The writer leaves the first failure in the signed cursor. The caller
abandons the whole draft before retrying. Activation offsets become valid
only after the last append succeeds. A byte index between UTF-8 continuation
bytes cannot be used as an edit endpoint.

The action decoder finishes an action before classifying its sends and
stores. This preserves malformed instruction precedence. The private
worklist marks rows at enqueue time to bound stack space even on cycles.
It scans the descriptor table for matching derive and resource owners
on a reference. The cost can be quadratic. Separate indexes into the
selected plan could replace these scans when that owner is available.
The K slot writer preserves the first matching mutation in declaration
order, including duplicate slot IDs.

## Dependencies and ownership

The order file joins untouched base snapshot 006 declarations for text,
JSON and dependencies, and the unchanged Exact3 plan types, reader,
instruction layout and decoder. No generated source from Rust is needed
to build K. The two inline script escape helpers come from sanitize.
The private hook matcher and conditional template selector implement the
required parts of events and routes. Decimal and JavaScript field
formatting, action selection, the reachability stack, gate logic and
slot mapping are local to this group.

The Rust bridge still selects upstream rows and lends module source IDs,
region and handler code ranges, resource inputs and page facts. Rust
maintains the whole-plan guard cache, allocates the caller's buffers and
coordinates controls, drawing, transport, source carriers, authorization,
edits, projection and census. The adapter is too broad for a complete
ownership claim. See NOTES.md for handoffs and the resolved module error.

## Evidence

The isolated observer preserves Rust bodies and records names, inputs
and exact success or refusal bytes in a scratch workspace. It captured
730 calls in 26 cases and retained 157 distinct vectors. Twelve closure
cases come from the original private Rust gate functions. The additional
94 cases use the original private emitters with frozen sibling facts.
The frame harness uses verbatim statements from mutation.rs and simple
carrier types for 76 slot, declaration and activation cases. Three more
checks use the constant runtime with captured Rust expectations. Sixteen
private tests cover refusal, capacity, failure order, graph closure and
other states that a valid Rust caller cannot express. The resulting
358 cases run under native optimization, forced checks with ASan and
UBSan, and Pilot. The wasm runner checks the 157 captured and 94 matrix
rows. Both release builds report 927 of 1,543 checks approved by Lean.
The residual 616 stay dynamic.

The optimized native comparison enumerates 4,096 host selections and
uses seed 5eed147a for one million inputs each to gates, inspector,
reply, request templates, checkpoint, guard patches and routed turns.
It also checks 910,917 malformed UTF-8 sequences. These private function
comparisons use synthetic upstream facts. They do not establish the
same sample size for full plans, slot graphs, or stateful publications.

Each public return is changed independently in a cloned K entry and
one test is redirected to that copy. The unchanged tests remain controls.
The separate kmutate audit samples five changes per executable source.
The first audit exposed missing refusals and a local-turn branch. Later
rounds tested decreasing action offsets, short scratch, independent
retained and style selections and the fresh initializer path. The final
sample refused 46 of 50 faults. mutation-survivors.tsv explains the four
observationally equivalent changes, including redundant early exits whose
removal can cost additional work. The samples are not exhaustive.

The final focused bridge recorded 1,671 completed K calls from 26 of 31
enabled test threads. It passed 15 mutation tests, one collection test and
15 enabled saves tests. The mount-only template case and the private host
member-anchor case call sibling helpers. Three saves cases exercise pure
reference histories. The ignored engine product runs separately and the
ignored distinct-history census only calls the reference engine.
The full Cargo comparison uses the offline sandbox. It counts the last
libtest summary in each target, since nested commands emit three extra
summaries. The first dependent run failed two cases due to a missing
target directory. Both passed on retry. The current harness creates it.

## Performance and memory

The paired gate workload constructs 100,000 owned mounted and unmounted
resource and family closures with optimized Rust and native K, including
the generated K boundary. It checks every distinct output before timing,
alternates order and times a repeat of Rust. The function bodies are
verbatim from the pin. The workload omits full plan admission and
publication. The shipping implementation remains in place.

The first seven pairs on the shared machine had medians of 361 ms Rust
and 533 ms K. Subsequent runs were much faster. The final baseline has
medians of 3.21 ms Rust and 3.87 ms K. Median paired K/Rust is 1.172,
with observed range 0.463–1.217. K was slower on four of seven pairs.
The Rust control spans 3.17–5.88 ms. This sample cannot establish parity.
The Rust strings requested a cumulative 5,066,512 bytes of capacity and
the K caller 13,466,660 bytes. Separate processes running the same
executable reported peak RSS of 2,670,592 and 2,539,520 bytes on macOS.
RSS includes the executable and allocator. It cannot isolate the cost of
a writer. baseline.json retains the raw nanoseconds and capacities.
A follow-up should compare a K size calculation with reusing a bounded
draft and separately measure application-level allocation and latency.

## Authoring notes

The reader lost its no_alloc proof across a module import. Joining the
unaltered base declarations with the plan reader restored the proof.
Imports must precede private declarations. An editable grouped parameter
did not make the second slice writable. Repeating edit fixed the call.
The first constant-runtime check provisioned only the compacted result
plus slack. It failed all three runtime cases because selection begins
with the full template. The replay now provisions the input length too.
The original status parser expected a multi-module Lean summary and was
updated for both formats. These were harness or authoring issues. The
compiler was left unchanged.

## Hourly saves comparison

Both versions ran the ignored engine product from the pinned tests.
Of 30,130 schedules, 20,431 reached the hostless executor in 320 batches.
The product skips schedules for programs with declared refusals. The
executor checked 400,077 checkpoints and reported 2,916 failed schedules
across 74 failing batches. Both runs failed at web/tests/saves.rs line
209. Their ordered reports have the same SHA-256 after removing elapsed
time and canonicalizing JSON object keys. No failure names or details
differed. The first mismatch is a local assignment at frame 4. A GET
remains pending while the engine expects no release. A separate stock
rerun of this single schedule produced the same frame. Agreement on a
failed product leaves the integration gate open.

## Combined unit

The first combined check failed twice with LSR0105 on a u64 shift by
a u32 in modules/preview.lsrk. The next integration merge supplied
the fix. On b293dd7b5 the five-group and six-group assemblies both
check. The six-group release builds for native64 and wasm32 each have
4,117 approved sites and 4,251 residual. The two joined tests pass
all three arms. One checks that the source owner's reordering preserves
the guard already inserted by mutation, including a short-buffer refusal.
The other uses active reader storage, shapes registration and the modules
loader to check activation length, view offsets and suffix placement.
The full Cargo adapter uses the standalone K library. It has not replaced
Rust orchestration with the entire six-group graph.

The mutation sample used the replay available at each step. The final
76 frame vectors and request and local-row boundary additions ran in
the independent altered-result controls. The complete checks rerun the
sample against the expanded suite.

## Broad trials

The final scratch adapter passed 1,038 web tests, failed 46 and ignored
250. Its 455 enabled library tests all passed. Running all 24 affected
targets in an untouched Rust copy passed 209, failed 46 and ignored
58. The sets of failing names match. The dependent exact-web-routes-check
passed 85, failed six and ignored 21 in both runs with the workspace
target directory present. Matching names do not prove that every failure
has the same cause. The diagnostic extracts include the offline server
refusals, record and size mismatches and missing hooks. The first adapter
trial and directory retry are recorded separately. The final evidence
combines the split Cargo runs and audited mutation logs with fresh direct
comparisons. Full integration is red and no adoption is proposed.
