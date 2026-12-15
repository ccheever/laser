# Contract lowering study

The module admission workload tests each UTF-8 tag in the Rust corpus
10,000 times per arm. Nine pairs alternate order, with a second Rust pass
as a noise control. Inputs and expected booleans are shared. Both arms
check every answer inside the timed interval. Times include the K ABI.
Peak process RSS includes the harness. Neither predicate needs heap
storage. Compare raw elapsed nanoseconds on this host only. Shipping
Rust stays in place regardless of timing.

The ASCII grammar excludes invalid UTF-8. Two hyphenated built-in
surface names reproduce the relevant part of tags::tag until the tags
group is joined. The remaining exclusions are the eight native.rs names.
Directory and layout_graph informed the use of indexed storage. Neither
example had a module admission routine to copy.

Nine 1,110,000-call admission samples in oracle/bench.txt gave median
100,197,695 ns for Rust and 47,485,312 ns for K. Combined peak RSS
was 1,536 KiB. Substantial control variation and the isolated scope
preclude a shipping conclusion. The earlier join supplied tags and base 005. The schema walk uses base_quote and fixed 17-entry stacks.
An initial 128-word replay buffer failed with slice.set(128) on the
built-in shape directory. The 1,024-word fixture preserves all 962 words
of the largest case. The production API takes the actual slice length.
Both variance directions, Unicode trimming, unknown types, records,
lists, recursive shapes and the depth cutoff were replayed on three
builds. This early slice used declaration and shape projections.

The earlier schema, declaration and event probes covered 199 vectors. A first
integration with typed bindings and module admission passed 205 default
lowering cases and skipped the three ignored by Cargo. The new native
adapter also projects maps and code builder operations. The checker
recreates a private reference tree each time. Updating an existing copy
with copytree failed on existing symlinks.

The shared CsNode projection uses preorder ordinals and a synthetic
list frame. This preserves arm order and empty branches without K
recursion. K allocates expression steps and edits, then the adapter
materializes the syntax objects for Rust callers. Its calls to the
external syntax producer resolve derives and substitute bindings.
The first chrome pass read Overflow and routes projections from Rust.
The later pass computes both in K.
K generates the names and display text. Rust constructs syntax objects
from those bytes and the template recipe. The standalone joined build verified the two
tree walkers with 1,663 approvals and 1,333 retained checks before the
final message writer. Baselines still cover only tag admission.

## Expanded checks

The reference collector runs the original methods in a scratch copy,
with a test module added to reach crate-private items. The three
native.rs tests supply tag and attribute literals. The three typed
tests supply the declaration, literal and Ty combinations. Additional
fixtures use the same Lowerer constructor as the compiler's assert
path. An empty declaration, duplicate key, explicit default, invalid
default, missing prop and undeclared prop exercise builder ordering.
The harness checks candidate key and value ordinals against actual
interned Plan code before recording them. Native command cases include
invalid suffixes, duplicate keys, escaped names, repeated placements and
missing or ambiguous targets.

The tree harness compares Rust-produced edit counts, message bytes,
attribute order and grouped row decisions. The integrated comparison
also diffs the full Debug forms of syntax results, including the spans
visible to Debug. This does not observe Span's private expression ID.
The most sensitive cases include nested merges, dynamic versus literal
joins, conditional labels, hidden and interactive leaves, horizontal
scrollers, reused IDs, root tablists, conflicting display values, a
swipe in both branches of a condition and repeated or padded content.
A fixed 128-word replay limit in the old schema fixture was insufficient.
Buffers in production are supplied by the calling generation.

The generated comparison runs after the stock suites. It calls both
the original predicates and generated K ABI. One million iterations
vary module bytes, nested option and list types, enum case sets,
Unicode whitespace, malformed syntax, repeated keys and nested JSON
payloads. For invalid UTF-8 module names the expected denial follows
the Rust str boundary. Only valid UTF-8 reaches Rust's predicate.
This sample does not explore every Unicode scalar, pathological nesting,
plan limit or expression variant. The K JSON pull reader and writer
come from the base snapshot. The runner and account vocabulary is a checked
subset of exact-plan. Builtin surfaces use the shared tag table. The snapshot uses lead-provided dependencies once.
Record imports let the declaration consumer name ClDeclaredView without
copying a layout. We retained the lead's aggregate join on compiler
2f0700f0 for the shared records and test suite.

## Mutations and misses

The bounded kmutate sample took two faults per implementation file.
The raw samples in oracle/faults record the corpus at sampling time.
A missing duplicate-prop check first survived in native.lsrk. The
binding vectors now check the resulting bytecode and both native faults
were refused on rerun. The other surviving edits exposed these gaps.

| Edit | Added comparison |
|---|---|
| Accept a torn tree or always stop on the first attribute | test_cl_transforms_projection checks malformed widths and both duplicate indices. |
| Treat any display row as hidden | A visible flex row and an invisible none row now have separate Rust answers. |
| Accept a route condition ending at its own start | test_cl_transforms_condition_0 checks a valid guarded route and a malformed end. |
| Skip the non-element path or retain a non-enum ascription | test_cl_transforms_context_0 checks repeated context, use boundaries and both erasure outcomes. |

Each edit above runs as an independent cloned call chain in the regular
check, including the exact predicates that survived. A fault that fails
to compile would invalidate the batch. The failed intermediate Wasm
gate named cl_tx_replay_edits and cl_tx_replay_bindings. Moving the
count loop to a shared helper let both builds certify. The first
attempt to run kmutate against that failing gate seeded nothing and
was rerun after fixing the helper. The bounded sample and seeded suite
give no assurance about unsampled faults.

## Integration limits

The five assigned modules now use K decision procedures over a borrowed
syntax generation. Their linked Rust test adapter has substantial
allocation, clone and publication costs absent from the admission
benchmark. The syntax producer supplies resolved derives and substituted
expressions. Grouped styling, class expansion and cell admission are
operations of sibling groups. Type inference, expression compilation
and the Plan builder belong to the surrounding job. These calls remain
visible in oracle/adapter. The standalone library can consume caller
projections. Running full lowering without Rust still requires producer
and consumer integration by their owners.

The optional exact-explore-engine run failed six census checks while
reading its mapping inventory. The errors include unexpected content
and missing step mappings for Engine::reload_preserving_durable_work
and EnvViewport::resize_with_sample. The full failing test output
is in [explore.txt](oracle/failures/explore.txt). That crate is
unchanged. The default dependent for this check is exact-engine-origin.
The trace includes only functions actually called by each suite.

I isolated the inventory failure by compiling the original
explore-engine/tests/census.rs directly with Rust 2024, the original
CARGO_MANIFEST_DIR and only Cargo's syn and toml libraries. It produced
the same six failures with no lowering library linked. All 17 lines
identifying failed cases, missing mappings or the parse failure matched
the adapter run.

## Substituted accessibility labels

Review of the template path found that an expression resolved by
substitution could turn into a static or empty string. The first
version treated every substituted label as dynamic. That could
preserve an empty label or emit an unnecessary conditional expression.
The syntax producer now resolves each template argument in its own
generation and projects the optional literal pool ID. K checks its
length, drops empty static operands and chooses the join form.
Nine additional cases cover empty, literal and dynamic arguments
with no children, literal children and dynamic children. An additional
fault removes static recognition at exactly that boundary.

The scratch name new-build.lsrk caused clang to reject a generated
symbol. Naming the file newbuild.lsrk fixed the probe. Production
uses transforms.lsrk. The compiler supplied no other unresolved
capability limit.

## Reproduction notes

Two overlapping scratch runs used separate trees but shared Cargo's
artifact directory. The earlier 484-vector run passed 176 executable
dependent cases before rustdoc failed at engine/origin/src/lib.rs:25
with `error[E0463]: can't find crate for exact_core_engine`. The
other run was rebuilding the lowering crate at that point. The
dependent's full test command includes the documentation test. Keep
one Cargo target directory per concurrent run.

I checked the stock tests before installing the supplementary probes.
The two inline test sections with three tests each match the source
suffixes byte for byte. The 20 files under contract/lower/tests and
the 62 files under engine/origin also match the reference.

## Second mutation sample

I ran kmutate again on tree, chrome, accessibility and swipe after
the template fix. The samples in oracle/faults/resample show six
refusals out of eight, including both earlier swipe survivors and
the malformed route bound. Sampling need not choose the same edits.
Two edits got through this run. Removing the head token slipped past
a replay which counted insertion instructions without checking that
token. The second allowed an arbitrary root element to be wired as a
tablist. An earlier sample listed that edit as refused. I counted
the repeat as a miss and added a direct test of the private cursor
after trying to wire a plain element. The render test now checks the
four head bytes as well as their length. Both exact edits are in
oracle/faults.py so a run requires a failed comparison on all arms
for each one.

## Earlier integration

Before revisiting the four partial files the test runner compared 493
vectors, 87 syntax results and one million iterations over five entries.
Those tests and the two stock suites together called all 47 then-existing
exports. That was weak evidence for exports used only indirectly. A call
can be recorded even if the answer never affects the result. The revised
check below fails on an unobservable bypass.

## Compiler audit on 2f0700f0

The six unchecked invariants in the shared scan of contract/lower
are under vendored route files outside the transforms prefix. The
group has no f32, signed wide slice or exported arena. The stack
arrays in the production schema walk are three 17-word frames.
The joined name scan found no duplicate definitions. The compiler
now rejects undeclared functions. Counted strings and word tables
compare explicit ranges with cl_same. Equal-length unequal values
and a truncated entry exercise the previous silent comparison defect.
The standalone check imports the three live lower records from the
lead's types.lsrk. The parent still consumes the body manifest.

## Changes to the four partial implementations

* Accessibility uses a sorted ordinal table for derive and argument
  keys. On a duplicate, the most recent binding replaces the earlier
  ordinal. The template index selects a syntax expression for the
  producer. A literal projection of the substituted result is needed
  before choosing the static or dynamic join.
* Chrome traverses prefix expression triples. It keeps four possible
  pairs of scroll states so a choice cannot combine unrelated X and Y
  branches. The text scanner tracks balanced parentheses and CSS
  whitespace. The emitted postfix route expression carries the first
  hiding span. No Overflow or routes call is needed in the adapter.
* Native bindings use a request cursor for module metadata, handlers,
  typed defaults, schema keys and ordered writes. A callback failure
  terminates the current operation with its original error. The cursor
  keeps an earlier event prefix observable even on a later refusal.
* Swipe expansion lends mutable syntax slots to a K stack. K selects
  the post-edit list context, first matching style and first warning
  span. Its expression comparison skips type wrappers and spans. Node
  tags, arity, payload bytes and child order remain significant. Numeric
  equality preserves the Rust treatment of signed zeros and NaNs.
  The harness tests these cases by comparison result.

## Mutation follow-up

The new sample in oracle/faults/steer has four edits per source file
and four more each on native_typed and swipe_rows. Each run first
built an unchanged copy and replayed the committed Rust vectors under
Wasm. The 32 edits yielded 15 initial refusals and 17 survivors, with
no timeout. Three preserve the program at this pin. The argument for
each is in mutation-survivors.tsv. The other fourteen prompted the
following checks.

| Source | Boundaries added to the replay |
|---|---|
| a11y_merge | Exact frame and one word short on an error path, plus short output. |
| chrome | Unmatched right parenthesis before a second overflow token and a route whose name differs from the declared one. |
| native | Each JSON work slice independently short. |
| native_typed | Invalid text, a torn item with another key at its wrapped offset and equal-length local versus remote prefixes. |
| tree | Unaligned and out-of-range attribute offsets. |
| swipe_rows | Context propagation, destructive advice, exact output space, ordinary versus grouped rows, malformed stray attributes and a truncated or inconsistent expression directory. |

The fixed regression suite copies a single changed call chain for each
fault. The replay checks all three arms. Two specific mutations expose
a checked arithmetic overflow. The others must return a different answer.
The first runner treated the two overflows as surviving mutations.
The updated checker requires the exact overflowing value on Pilot and
the corresponding trap code on both compiled arms for those two edits.
It rejects missing results and unexpected traps. The unchanged programs
must always pass. The first attempt to generate
these checks failed with `AssertionError: cl_swipe_rows_stray` because
a new test name shared an unrelated fixture prefix. A separate prefix
keeps the checks independent. The sample is bounded and cannot establish
that all possible edits or all branches are covered.

## Reference and replay discipline

The Cargo commands run offline and locked. Normal integration asks Cargo
for its test executable through JSON artifact messages. The benchmark
reads dependency paths from Cargo artifact messages. The test scripts
derive pins, hashes, host, toolchain, test results and traces at run
time. Each run recreates both reference and linked trees. The reference
and extra checks delete prior outputs before running. A dash in a command
vector represents success with no diagnostic text.

K handles substitute JSON and schema encoding with the shared base.
No adapter serde derive, platform math call or generated Unicode table
implements this work. The Rust reference uses serde_json::Value. One
test puts a nested array at the last accepted depth, another one level
deeper. The command corpus also checks 1e308, 1e309 and a lone surrogate.
The production adapter sizes JSON scratch to the supplied bytes. The
fixed replay storage is sized for the recorded cases.

The generated comparison covers module admission, both type directions,
case names, commands, stack loops, route arms and vertical overflow.
It also records the first differing input on an assertion failure.
The extra test-only namespace contains original Rust entry points.
The stock suites run before these probes are installed. Bypass tests
replace a single generated binding with an early default return in a
fresh process, confirm the early branch ran, then require a failing
fixture or a changed vector or syntax result. An initial trial detected
only a missing trace for cl_native_prop_step. A direct property admission
comparison now exercises both a refusal and a matching declaration.

## Results before the independent audit

The library on 2f0700f0 had 2,021 of 3,517 sites approved with 1,496
checks retained. A separate `laser verify transforms.lsrk --lean` run
reported no loop cutpoint failure. Sharing one guarded schema stack
push between the two descents resolved the message reported by the
lead. Runtime checks remain, including frame index bounds where the
verifier could not establish the scaled offset.

All 601 Rust vectors and private checks passed in 77 groups on native
-O3, ASan/UBSan, Pilot and Wasm. The generated Wasm suite had 2,984
approvals and 1,591 residual checks. The regression run detected
59 independent faults, 57 by wrong answers and two by the exact
overflows above. These results include tests of private K contracts
with no corresponding Rust slice API.

The linked stock suites passed 205 contract-lower tests with three
ignored and 177 exact-engine-origin tests with two ignored. The latter
count includes a documentation test. They reached 25 and 11 exports
respectively. The four supplementary tests reached all 54 exports.
The 601 vector lines and 88 syntax snapshots matched byte for byte.
One million generated iterations compared eight entries per iteration.
The 54 early returns caused 25 fixture failures, 27 vector mismatches
and two syntax mismatches. Function reach and these particular faults
do not establish exhaustive input coverage. The per-export outcomes
and observed counts are in [evidence.json](evidence.json).

The second admission run in [bench-steer.txt](oracle/bench-steer.txt)
had nine paired measurements on the same 1,110,000-call workload.
Median Rust time was 29,556,157 ns, K time was 14,442,013 ns and the
Rust control was 30,630,278 ns. Peak RSS for the combined process was
2,304 KiB. Both arms changed substantially from the earlier baseline
on this shared host. There is no per-arm memory measurement or timing
claim for the entire lowering pipeline.

## Independent audit preparation

### Standalone inputs

I merged origin/port/exact3 and checked the pin supplied by the
environment. The original full check passed before the base update.
The parent vendor directory at aa1a78cb3 still supplies older copies
of radix, number, pull and json. The standalone join now uses eight
files copied verbatim from base snapshot 006, in the same order as
the parent. The group body remains free of duplicate shared names.
The check reports the newest published match of every base file.
Appending a comment to text.lsrk in a scratch copy correctly failed
with `ValueError: Unpublished base file: text.lsrk`.

Run `git archive HEAD | tar -x -C "$scratch"` with an empty scratch
directory. From the extracted group run `./check.sh`. Record outputs
under CARGO_TARGET_DIR/transforms/final. I also ran `./check.sh k`
with RUST_TREE, EXACT3_BASE, K_PIN and EXACT3_PIN unset. That path
reads the committed K and vectors, builds the native library and
Wasm suite and tests both. The check never copies generated files
back into the checkout. The full command and the separate K command
each passed 80 groups with 626 Rust vectors. Counts use wc -l for
the five source files, which gives 2,774 lines. PLAN.md's older
newline split included one extra empty entry per source.

The native build approved 2,030 of 3,537 sites. The Wasm replay
approved 3,030 of 4,633. The unchanged programs had no trap or
cutpoint failure. Retained checks include the index calculations
on work frames. The 66 deliberate faults comprise 64 incorrect
answers and two specifically checked overflows.

### Limits and refusal order

A checked conversion already protected each generated ABI slice
length. A new check validates the combined byte pool offset, four
length bytes and payload before appending. The Rust probe evaluates
the sum in u128 on both sides of u32::MAX. Ordinal, position and
length conversions in the adapter and fixtures use checked conversions.
The remaining low-word reads decode explicitly packed K results.
The nonnegative result of base_unquote is a widened u32 cursor.

The new Rust cases preserve all 601 earlier answers. They add a text
style at the upper end of a dispatch range, action arity before type
mismatch, unknown action precedence, undeclared props before required
props and required props before defaults. Supplying a prop with an
invalid default still refuses. JSON checks cover a plus in a Unicode
escape, a legitimate zero escape and missing target fields before a
missing literal or a missing node. Ten additional property cases
compare real native binding results, both public error messages, one
byte short and exact output space, enum admission, optional scalars
and lists with or without a schema.

The sole chrome expectation for a nonempty route list is dominated by
the nonempty check before wiring. Swipe's unreachable branches require
a caller to violate the element contract. The original numeric default
unwrap receives a serde_json number in the pinned configuration. I
found no reachable public panic among these cases. No failing K call
was counted as a successful answer to an ordinary Rust input.

### Runtime reach and mutation checks

As a separate reach probe I emitted the replay ABI as C in scratch,
inserted one first-entry counter in each of the 96 generated group
functions and ran all exported replay groups. An initial run reached
41 of the 42 private helpers. The linked adapter exercised cl_tx_scalar
but the standalone replay needed the extra property cases above.
The final probe reached all 42 private helpers and 47 of 54 public
exports. The linked supplementary tests check all 54 exports and
require a distinct observable failure for every bypass. The probe
measures entry, with no claim of exhaustive branch coverage.

The first new kmutate pass in oracle/faults/audit tested four edits
per implementation file. It refused 20 of 24. Three equivalent edits
are documented in mutation-survivors.tsv. The other survivor flipped
one of several disjunctions on the same command validation line.
The earlier check had isolated each scratch buffer. I added separate
tests for torn field, node and attribute rows, and exact independent
faults for each remaining disjunction. The native retest refused this
edit. The style test distinguishes ID 218 from the unreachable 202
on the same line.

### Portable benchmark

The benchmark uses Cargo's JSON artifact paths instead of assuming
a dependency directory. The first attempt selected only rlibs and
failed with `error[E0463]: can't find crate for serde_derive`.
Keeping the parent directories of the reported proc macros fixed it.
The nine paired measurements in oracle/bench-audit.txt give medians
of 18,543,840 ns for Rust, 9,535,175 ns for K and 18,273,724 ns for
the Rust control over 1,110,000 calls. The new portable resource
measurement returned 17,664 KiB. It includes child launch overhead
from the Python driver. It cannot be compared directly with the
earlier external time utility measurements or assigned to one arm.

### Clean checkout results

The final full check ran from a whole-repository Git export of
db587d27f with RUST_TREE pointing at the pinned checkout and
CARGO_PROFILE_TEST_DEBUG=0 on Linux x86-64. The SHA-256 manifests
of all 30,225 regular files matched before and after the check.
The K-only build and the full run used byte-identical production,
type, suite, fault and Wasm sources. macOS arm64 remains untested.

The linked stock suites passed 205 lowering cases with three ignored
and 177 origin cases with two ignored. The two inline test sections,
20 lowering test files and 62 origin files matched the Rust pin.
The four supplemental cases compared the 626 vector lines and 88
syntax snapshots byte for byte, and exercised eight entries one
million times each. The 54 early returns produced 27 vector mismatches,
25 fixture failures and two syntax mismatches. The runner wrote
[evidence.json](evidence.json) in scratch, and I copied the verified
result here after the check.

Repeating kmutate on the final 626-vector corpus, four faults in
each of six files, refused 21 of 24. Three survivors give the
expected nonzero kmutate exit. They match the three documented
equivalences in mutation-survivors.tsv. The raw output is in
oracle/faults/audit/final. No timeout occurred. This is a bounded
sample of the possible faults.

## Independent review follow-up on 9d7587d8

The review confirmed the five implementation files at rung 3. Its
M11 substitution turned a legal hit-slop attribute into a text-row
error and let font feature settings through. The two new inputs and
the incomplete handle prefix all failed on the corresponding edits
before changing the implementation.

    FAIL test_red_0: pilot=Ok(0) arm1=`test_red_0 0 0` arm2=`test_red_0 0 0`
    FAIL test_red_1: pilot=Ok(0) arm1=`test_red_1 0 0` arm2=`test_red_1 0 0`
    FAIL test_red_2: pilot=Ok(0) arm1=`test_red_2 0 0` arm2=`test_red_2 0 0`
    3-arm parity test red.lsrk: 0/3 passed

The current classifier factors out a single StyleId decision. Replay
checks the entire dense bit space. The Rust vector classifies bit 87
as text and bit 88 as ordinary. The tests now catch M5 as well as the
previous change to the upper bound at 202. Builtins use the shared
tag lookup. No new layout or base workaround was needed.

The first revised mutation driver attempted to parse the schema
capacity test suffix as an integer.

    ValueError: invalid literal for int() with base 10: 'capacity'

Batch selection now compares function names and locates the two M11
witnesses by their inputs. A short JSON decode into a two-byte loan
before a duplicate key, every syntax token at exact and short lengths
and route conditions outside a stack loop cover the four additional
survivors from seed 19. The regular fault suite changes one expression
per clone and checks all three arms. It rejects 72 changed results
and two precise arithmetic traps. The independent Wasm sample moved
from 20 to 24 refusals for the same 24 changes, with no timeouts.
The files under oracle/faults/seed19 record the original run and
its final subdirectory records the repeat.

The first local clone could not hard-link across the checkout and
build volumes (`Invalid cross-device link`). A local clone with
`--no-hardlinks` worked. This clone uses the same Rust and compiler
environment as the lane and has its own cached Cargo target. Its
full driver runs the repository gate. Only the group source files,
the shared prefixes and published snapshots are required for the
standalone K command.

The K-only build had no Rust tree or pin variables. A separate trace
inserted counters at function entry in the emitted C in scratch. The
141 tests reached all 43 private functions and 49 of 54 ABI entries.
The linked comparison covers the remaining entries. The standalone
verifier proved its portable claims without a cutpoint failure.
Native Lean approved 2,034 of 3,537 sites. The previous native build
approved 2,030, so the number of retained checks fell by four.
The expanded Wasm suite approved 3,787 of 5,390 with 1,603 checks
retained, the same residual count as before the review.

The separate verifier's per-function residual counts did not rise
for any of the 308 common functions. The new cl_tx_style had zero
residuals. The shared lookup still checks slice bounds at runtime.
The compiler retained the guards on the nine- and sixteen-byte
reserved names and on the attribute descriptor walk.

The updated module admission benchmark is in
[bench-update4.txt](oracle/bench-update4.txt). Across nine rounds
of 1,110,000 calls the medians were 36,074,257 ns for Rust,
27,168,767 ns for K and 35,103,610 ns for the Rust control. The
combined child peak was 17,664 KiB. This run used the shared tag
lookup, the update 4 compiler and a busy host. It cannot isolate
the cost of the new lookup from the compiler and scheduling changes.

### Final clean clone

The full command on a1bb9bd73 took about nine minutes with cached
Cargo dependencies. The 45,398 regular file hashes outside .git
matched before and after the check. The two inline test sections,
20 lowering test files and 62 origin files matched the Rust pin.
The K-only and full runs had byte-identical type declarations,
joined program, replay suite, fault suite and Wasm input. The
committed report reproduces the actual hashes and counts.

All 1,304 vectors and 90 syntax snapshots matched. The stock suites
passed 205 lower tests and 177 origin tests, including the doctest.
They ignored three and two respectively. All five supplemental tests
passed. One million iterations compared the nine named entries.
The separate tree generator compared 24,576 additional inputs. The
54 bypasses caused 25 fixture failures, 27 vector mismatches and two
syntax mismatches. Independent additions of an invalid key in each
of the three word lists failed the drift check. The repository gate
passed 22 checks and validated 1,978 references in 299 LLP documents.
