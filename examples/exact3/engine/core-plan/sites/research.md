# Static sites port study

## Scope and dependencies

The four files have no session writer. Site discovery reads a decoded
plan before or during a turn. An ancestor walk has two visited sets and
a pending stack. Encountering a component definition expands its uses.
A slot fill expands the matching slots and its use site. Order matters.
K implements a LIFO stack over a disjoint scratch slice. A short stack
yields status 2. A retry starts from clean marks. A disconnected graph
and shared component roots cannot reuse the last query's marks.

The other intermediate stores are the binding and promotion bitmaps,
per-port height limits, ordered style operands, timed property reports,
and the eight fields of CpSite. K materializes all of these. Every
borrow ends before the next Rust call. Site installation, glyph
candidates, expression evaluation, theme lookup, support tables, style
links and turn publication have separate writers. The adapter supplies
those completions and transfers the resulting typed rows. It retains
the original provider ID set for an inspection's promotion cache. Rust still owns
the Plan, provider implementations and physical backing for ABI loans.

The standalone build selects base_scalar and base_validate from the
unaltered base/006 text file, CE_WIDTH from the core-eval wire table
and sc_node and sc_computed with their prerequisites from kernel/schema.
The lead join supplies its UTF-8 functions and wire table. Sites now
supplies the shared schema helpers. Both use a single frozen CpSite. The native import works
with the unchanged types file beside the consumer. Both replay suites import the shared record by name on native and
wasm32. The mutation copies join its declarations once. No build reads a Rust table to
generate K. No libm function is needed. Frame heights carry raw IEEE
bits and use exact casts and multiplication by 64.

## What the tests measure

The observation build adds a recorder at validated plan admission in a
scratch copy. It appends wrappers for private functions without changing
their bodies or the original tests. PlanBuilder cases add navigation,
timing, overflow, visibility, dynamic tags and paragraph combinations. The recorder writes the ordered answers of the
original bodies. It stores the fixed-width inputs, requests, replies and
bytecode in a little-endian stream per distinct encoded plan. The
committed digest sorts hashes of the streams. Schedule and directory
order cannot affect the comparison. A second corpus of mixed clock
strings includes 96 pseudorandom inputs. The clock driver compiles the
function text from sites.rs verbatim.

The quick K suite includes 21 complete streams, 3,650 ordered replies
and 113 clocks. The full check picks 80 additional streams with 14,051
replies. For each eligible plan it considers the operation, selected
arguments and answer shape. The greedy selection chooses the plan
covering the most remaining features. A plan must have at most nine
nodes, 480 words of projection and a 14,000 byte stream to bound each
Pilot run. The quick suite has 11 private tests plus the
streams and one clock test. The sample includes visibility, overflow and description
fixtures as well as generated plans. Membership in the full Rust corpus
is checked by content. Private tests exercise evidence unavailable from
accepted plans, including invalid ids and spans, short output, duplicate
declarations, callback requests, truncated instructions and absent declarations.
The full native comparison is larger than the three-build sample.
The observer cannot see a test which never crosses admission. Rust
integration also runs these tests, including refusals before admission.
The sample does not exhaust graph combinations or host configurations.
The same Rust marshalling code is used for some of the input fields in
both builds. A shared error there could escape the isolated replay.
The adapter run retains the original Rust assertions as another check.

An independent audit found 10 accepted edits of 24 and 25 more in
a wider sample of sites, tags and overflow. A wasm32 sweep across the
eight files exposed 15 more in facts, visibility, panels and query.
See AUDIT-RESPONSE.md for the cases added. The full gate now samples
24 edits per file. A kmutate refusal can include a compiler rejection
such as an invalid loop range. The 24 named edits in the separate
audit stage must yield a test result. The combined library must
compile and fail with the four expected differing operations. Sampling
does not establish that every possible edit is detected.

The first expanded run still let two changes through in the
foreground_text allowlist. Testing style 5 and 6 alone only covered
the first interval. The test now compares the foreground decision on
all 256 style bits against the 30 allowed IDs obtained from the Rust
match and schema. An exact-size Site::default reply also distinguishes
a new query mutation. The three older query edits remain explicit
because changing the diagnostic source changed the sampler.

## Adapter and generated comparisons

The entry audit compared all 40 replies byte for byte with their Rust
reference, including the ordered callbacks, implied styles and the
InvalidPlan mount failure. Each entry had to make its own successful
call through the generated K bindings. The observer and adapter
receive the same PlanBuilder inputs. The observer never loads K.
Forcing early returns in the instrumented adapter produced a failed
entry test with all 40 expected names. The collector confirmed the
entire set. It rejects missing and extra names and requires a failing
exit status.

Both a standalone optimized preflight and the adapter unit test used
the same generated input sequence. The adapter run completed 9,188,608
comparisons. The results below distinguish negative outcomes from
mismatches. All eight rows had zero mismatches.

| Entry | Inputs | Negative result | Count |
|---|---:|---|---:|
| cp_clock_minutes | 1,148,576 | No canonical minute | 1,143,569 |
| cp_sites_word | 1,148,576 | Invalid UTF-8 | 324,343 |
| cp_visibility_selected | 1,148,576 | False | 863,227 |
| cp_sites_diagnostic | 1,148,576 | No publication | 752,182 |
| cp_sites_may_emit_none | 1,148,576 | Possible None | 654,477 |
| cp_sites_query, progress | 1,148,576 | No fixed kind | 654,477 |
| table_part | 1,148,576 | No table kind | 1,144,441 |
| form_control | 1,148,576 | No control kind | 1,011 |

The word row compares two representations of the projection's
vocabulary. No function in core-plan returns this ordinal. The last
two rows compare layout decisions with the pinned Rust
implementations on the same strings. Rust receives actual pool entries.
K computes the corresponding ordinals from bytes. For a malformed input
the raw test checks invalid UTF-8 before the two layout tests use the
same lossy Unicode conversion on both sides. The diagnostic row checks
an observer formatter against K. Callback parity is checked separately.

Clock generation starts with 00:00 through 99:99. The remaining
cases mix substitutions, insertions, deletions and a product of 16
symbols at each of five byte positions. Long-input cases reach 65,536
bytes. The bytecode generator takes operand widths from the pinned
Opcode definitions. It covers every tag byte and puts generated bodies
in both value and start bindings of a progress control. A malformed
body can enter the reader directly even if a full plan would fail
validation earlier. The reference runs the original progress function
on the modified expression span. The K side receives the corresponding
projection and bytes. A failing assertion prints the case and bytes.

## UTF-8 key boundaries

Two keys with bytes C3 and A9 are both invalid. Their concatenation
encodes é. The first implementation validated the concatenation and
accepted a visibility key in the same list. A three-key regression
returned 17 on all three engines. Validating each slice after checking
its size fixes the refusal. A paired test leaves the same bytes in
a single key and adds a trailing empty key. The quick check seeds a
missing validation fault. The generated differential also varies key
boundaries independently of content.

## Cost

The rotating clock-mixed run on the shared machine has median times of
1,938,049 ns for Rust, 3,666,314 ns for K including the generated ABI,
and 1,977,028 ns for the repeated Rust control. Each arm ran 452,000
calls per round. All 27 checksums agree. The joint process peak was
2,268 KiB. See baseline.tsv. Even the two identical Rust paths differ
substantially in these samples. This run cannot establish a speed ratio.

The full corpus includes an 8,194-node plan. Projecting the whole plan
for each independent node predicate would copy unrelated bindings
thousands of times. The integration adapter uses local views for those
predicates. The local declaration id maps back to the requested global
id. Neighbour records preserve parent and arm presence. For ordinary trees the adapter supplies only
the parent chain to predicates requiring inherited facts. A K tag
iterator selects when an inherited view is needed. A promotion on a
different branch is represented by an unreachable marked node. This
preserves the empty-set distinction for nonliteral wrapping styles.
Queries across arms and global scans still rebuild the full projection
and validate every row. This is a material integration cost. A persistent plan owner
could share the checked immutable view for its lifetime.

## Earlier check failures

The first clock comparison ran before the initial vector file was
written and stopped with `FileNotFoundError: [Errno 2] No such file or
directory: 'oracle/clock.tsv'`. The reference run supplied that file.
The early Lean failures, duplicate dependency and the core-link
example build errors are in BLOCKERS.md. The first cold Cargo pass
also observed plans in build scripts. The warm pass isolates the
test inputs. A filename guard missed a build script called build_script_build.
A cold recheck returned 2,585 plans and 1,452,997 replies and failed
`assert d==expected`. The current harness builds test binaries with
`cargo test --no-run` and CP_HARVEST unset, then enables harvesting
only for the test execution.

The first expanded run completed all three Cargo modes and caught all
40 seeded early returns. Its collector loaded the parent group's module
of the same name and stopped with
`ImportError: cannot import name 'collect' from 'integrate'`.
Resolving the local integration module first removed the collision.
A fresh check starts both the Cargo comparisons and the independent
mutation worker from their inputs.

A subsequent full run rejected all sampled edits but exhausted shared
disk space during adapter linking. Rust reported
`rustc-LLVM ERROR: IO failure on output stream: No space left on device`
for nan_bits and a linker bus error for traps. The collector could
not find adapter.entries because the tests had not run. The retry
sets CARGO_PROFILE_TEST_DEBUG=0 uniformly to omit debug symbols while
retaining test assertions. It records that setting in evidence.json.

## Verification

The standalone library has 448 Lean-approved sites and 497 residuals.
The quick replay has 1,183 approved and 543 residuals. Residuals
retain runtime checks. The test-only digest covers 2,014,449 replies
from 2,587 plans. All 36 operation IDs occur in the full harvest and
the committed sample. The observer adds two tests for boundary plans
and the reference entry calls. The adapter adds three tests for the
entry calls, generated readers and committed traces. The original-suite
counts exclude those additions. The raw Cargo counts include them.

The observer and adapter share part of the projection. The adapter uses
K for the domain fold while the observer keeps the reference fold.
The direct comparison of foreground, paragraph, height, layout,
direction, tag and placeholder answers supplements indirect assertions
through the public entry points. The contracts and limitations of each
projection are described in the audit response.

## Integration result

The stock, observer and adapter candidates have SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The original corpus assertion fails at line 1 in every build.
The stock and adapter passed the same 482 tests, failed the same
one and ignored the same six. The census took 4.29 seconds in
stock Rust and 146.55 seconds with the adapter. Both used the
unoptimized Cargo test profile on a shared machine.
Repeated graph projection and eager provider calls still have costs
that are not isolated by those tests.
