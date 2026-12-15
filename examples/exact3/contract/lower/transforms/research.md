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
preclude a shipping conclusion. The current join now supplies tags and
base 005. The schema walk uses base_quote and fixed 17-entry stacks.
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
Chrome reads Overflow and routes projections supplied by those modules.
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
come from base 005. The runner and account source vocabulary and
the two reserved host surfaces are local subsets of exact-plan and
contract-lower. The snapshot uses lead-provided dependencies once.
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

The adapter deliberately projects the current syntax generation.
Its allocation and clone cost is absent from the admission benchmark.
The expression and Plan builders publish through the surrounding Rust
crate. The syntax producer supplies resolved derives, substitutions and
span-free expression equality. Grouped styling, class expansion, cell
admission, overflow and route classification are borrowed from their
respective producers. These calls remain visible in oracle/adapter.
There is no standalone whole-crate K implementation in this group.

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

## Integrated results

The final library had 1,857 of 3,294 sites approved, with 1,437 checks
retained. The updated Wasm suite had 2,575 approvals and 1,530 residual
checks. All 493 Rust vectors and private checks passed in 52 groups on
optimized native, ASan/UBSan, Pilot and Wasm. All 38 independent edits
failed comparisons on the three arms. See [evidence.json](evidence.json)
for both pins, commands, category counts and actual ABI calls.

The linked contract-lower suite passed 205 tests with 3 ignored.
The exact-engine-origin suite passed 177 with 2 ignored, including
a successful documentation test in the pass count. Each suite used
the default Cargo filters. Their traces reached 21 and 11 exports
respectively. The supplementary Rust checks exercise paths absent
from those callers. I reran the K checks after adding two regressions
and reran the linked probes after adding direct entry comparisons.
The production source, static library and generated Rust bindings
were byte-identical across those runs.

The direct probe compares tag descriptors, declaration exclusions,
merged-view edits and type erasure against the original Rust functions.
The three extra tests reached 43 exports. Together with the two stock
suites they called all 47 exports. This measures function reach only.
The linked output matched all 493 vectors and 87 syntax snapshots.
Five entries also matched one million generated inputs each.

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
