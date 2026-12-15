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
a projected buffer for an inspection's promotion set. Rust still owns
the Plan, provider implementations and physical backing for ABI loans.

The standalone build selects base_scalar and base_validate from the
unaltered base/004 text file, CE_WIDTH from the core-eval wire table
and sc_node and sc_computed with their prerequisites from kernel/schema.
The lead join supplies its UTF-8 functions and wire table. Sites now
supplies the shared schema helpers. Both use a single frozen CpSite. The native import works
with the unchanged types file beside the consumer. Both replay suites import the shared record by name on native and
wasm32. The mutation copies join its declarations once. No build reads a Rust table to
generate K. No libm function is needed. Frame heights carry raw IEEE
bits and use exact casts and multiplication by 64.

## What the tests measure

The observation build adds a recorder at validated plan admission in a
scratch copy. It leaves all four Rust modules and existing tests intact.
A seeded PlanBuilder case adds navigation, timing, overflow, visibility
and tag combinations. The recorder writes the ordered answers of the
original bodies. It stores the fixed-width inputs, requests, replies and
bytecode in a little-endian stream per distinct encoded plan. The
committed digest sorts hashes of the streams. Schedule and directory
order cannot affect the comparison. A second corpus of mixed clock
strings includes 96 pseudorandom inputs. The clock driver compiles the
function text from sites.rs verbatim.

The quick K suite includes 16 complete streams, 2,346 ordered replies
and 113 clocks. The full check picks 49 additional streams with 6,500
replies. For each eligible plan it considers the operation, selected
arguments and answer shape. The greedy selection chooses the plan
covering the most remaining features. A plan must have at most nine
nodes, 480 words of projection and a 14,000 byte stream to bound each
Pilot run. All 70 tests passed on native, ASan/UBSan, Pilot and wasm32. The sample includes visibility, overflow and description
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

The first sample missed two visibility mutations, the short-stack
guard, an unknown style in a horizontal port, a truncated operand and
a component frame with no use. Adding the corresponding negative
cases killed those faults. The two visibility faults also run explicitly
because changing the key representation moved the sampler. A rejected
mutation may include a compiler refusal. For example changing the
exclusive range in the message copy loop produced invalid syntax.
Sampling does not establish that every possible edit is detected.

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
the same generated input sequence. The adapter run completed 6,891,456
comparisons. The results below distinguish negative outcomes from
mismatches. All six rows had zero mismatches.

| Entry | Inputs | Negative result | Count |
|---|---:|---|---:|
| cp_clock_minutes | 1,148,576 | No canonical minute | 1,143,569 |
| cp_sites_word | 1,148,576 | Invalid UTF-8 | 324,343 |
| cp_visibility_selected | 1,148,576 | False | 863,227 |
| cp_sites_diagnostic | 1,148,576 | No publication | 752,182 |
| cp_sites_may_emit_none | 1,148,576 | Possible None | 654,477 |
| cp_sites_query, progress | 1,148,576 | No fixed kind | 654,477 |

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
2,037,470 ns for Rust, 7,288,176 ns for K including the generated ABI,
and 3,331,122 ns for the repeated Rust control. Each arm ran 452,000
calls per round. All 27 checksums agree. The joint process peak was
2,268 KiB. See baseline.tsv. Even the two identical Rust paths differ
substantially in these samples. This run cannot establish a speed ratio.

The full corpus includes an 8,194-node plan. Projecting the whole plan
for each independent node predicate would copy unrelated bindings
thousands of times. The integration adapter uses local views for those
predicates. The local declaration id maps back to the requested global
id. Neighbour records preserve parent and arm presence. A K tag iterator
requests the full view when inherited styles may be needed. Global
queries still rebuild the projection and validate every row on every
call. This is a material integration cost. A persistent plan owner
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

## Verification

The standalone library has 446 Lean-approved sites and 497 residuals.
The quick replay has 830 approved and 534 residuals. The extended replay
has 500 approved and 518 residuals. Residuals retain runtime checks.
The complete cold run visited 2,585 plans and returned 1,452,997 replies.
The three plans seen solely at compile time account for 547 replies.
All 2,582 shared traces were identical between cold and warm runs.
The test-only digest covers 1,452,450 replies. The observer adds two
tests for boundary plans and the reference entry calls. The adapter
adds entry and reader tests. The original-suite counts exclude both
pairs. The raw Cargo counts in evidence.json include them.

The original observer and the adapter shared the projection. During
the warm run I factored the serializer for isolated row views and moved
the domain fold to a K call in the adapter. The observer keeps the
corresponding reference fold. Both updated modules type-checked. The final observer reproduced the original 2,582-plan digest
after the separate compilation step. All statuses, including the
boundary test and the failing census, agreed with the earlier observer.

## Integration result

The stock, observer and adapter candidates have SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The original corpus assertion fails at line 1 in every build.
The stock and adapter passed the same 482 tests, failed the same
one and ignored the same six. The failing census took 4.49 seconds
in stock Rust and 156.02 seconds with the adapter. Both were debug
Cargo runs on a shared machine. Repeated graph projection and eager
provider calls are likely contributors. I did not isolate their costs.
