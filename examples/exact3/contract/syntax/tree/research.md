# Contract syntax tree study

## State and part attributes

Captured the state and part inputs from a scratch copy of the Rust tests,
deduplicated them, then linked the untouched reference for answers. K
validates UTF-8 before construction. A short buffer leaves all bytes
unchanged. The state separator is a byte offset into the input. The first
slice passed 77 vectors, one private refusal test, two mutations and four
Wasm calls. Results in the first baseline below include call overhead.
No per-call heap storage in either splitter. Both borrow the same literals.
Rust accepts str, K also pays for validation. No integrated speed claim.

~~~csv
state_of 200000 calls per sample, borrowed UTF-8, no heap allocations in either body
round,rust_ns,k_ns,checksum
0,8327272,42446447,429496730380000
1,13186172,48856217,429496730380000
2,8348323,50740788,429496730380000
3,8242214,48237458,429496730380000
4,2074006,52258510,429496730380000
5,7969063,37605082,429496730380000
6,2148639,47676485,429496730380000
7,5001715,47669264,429496730380000
8,8090316,56959282,429496730380000
9,11062852,40876148,429496730380000
~~~

## Spelling and integration

This checkout lacked the unrelated offline JS Git source. The initial
Cargo build reported “can't checkout from 'https://github.com/expo/ibex3':
you are in the offline mode (--offline)”. The harness selects syntax and
its downstream tests in a temporary workspace, preserves fixture directories and checks
the reduced lock against the original. Direct macOS linking reported
“Not an int attribute (Producer: 'LLVM23.1.5-rust-1.100.1-stable' Reader:
'LLVM APPLE_1_2100.4.1.1_0')”. Enabling Rust thin LTO on the harness
matches the release workspace and lets rustc consume its own bitcode.

K skips exact spellings, gives ASCII case priority and returns the last
matching index for repeated equal candidates. The audit caught an eager
iterator conversion. The adapter now feeds one candidate at a time to
cs_suggestion_step. The packed selector uses the same K state transitions.
Probes verify the number of items consumed in both passes and the pointer
identity of the final duplicate. The primary generated oracle links stock
Rust without any adapter.

## Document and controls

The fixed join is still necessary for CsRow and CsTree with nested fields.
The shared declarations supply IDs and field order. A frozen compact field
table gives the builder a check for each child type, optional, list, enum
ordinal, bool and nonzero integer. Document allocation uses disjoint loans
and a cursor snapshot. The builder writes no suffix on ordinary refusal.
Unlike directory and layout_graph the portable store cannot use Arena.
One range costs two words and one kind byte. A row uses four words plus
eight bytes per field. K owns the logical allocation, the harness lends
the capacity. There is no external motion call in these ten paths.

The control query computes one result per preceding expression, using four
bytes per row instead of recursion. This scans unrelated rows in a large
document. The Rust boundary projects only the relevant subtree and retains
borrowed strings. Its packing cost is outside the splitter baseline. After
the control slice there were 424 vectors and 21 parity tests. Eight faults
were refused. The original suites passed again. The type-only files have
no handwritten Rust methods. The final transfer fixtures below supply their runtime evidence.

## Collection and vNext metadata

K traverses the declaration-order form table, formats target diagnostics,
selects optional metadata and plans list and map materialization. The adapter
packs already ordered BTreeMap keys and moves values in the returned order.
Equal keys keep the later value. A left app wins. Rust materializes the
public BTreeMap and Vec results. The vectors exercise all 16 collection
form combinations and all seven refinement targets. We use the linked
Rust route-page, hole and app results as exemplars of the three policies.
The other fields have structural policy tests. At this checkpoint 580
vectors, 30 parity tests, 18 seeded faults and both Rust suites passed.

One Rust const caller required the K ROM entry at compile time. The
adapter cannot retain Rust const evaluation for dynamic ABI calls.
The runtime queries use K, including static spelling selection. App
and collection key copies are temporary harness allocations.

## AST, row transfer and final integration

K returns the field index for each span and preserves the distinction
between token positions and occurrences. It projects authored attributes
in walk order, computes ranges and diagnostics, and uses a work stack to
visit action bodies and keep the outer call site. The caller supplies
three words per stack entry and per output effect. Type and control
queries use a postorder table. The schema audit reconstructs 151 row
types, 345 variants and 885 fields from the lead's K declarations. There
is no Rust input to either production build.

NameSpans checks all right-hand source IDs before allowing an edit.
Rebase helpers use the destination row and range lengths independently.
The map selector compares packed keys with base_compare. This and the
list concatenation and bounded extent lookup replace the relevant
standard collection operations. The shared lex helpers supply UTF-8
checking and copying. The local spelling code folds only ASCII.
No motion implementation or external math operation is needed here.

The adapter reconstructs Rust references from K-selected slots. It
invokes the existing walk and span visitor in the other groups, calls
the supplied resource rename closure for K-selected cases, and lends
packed fields for each query. The original Rust parser continues to
construct caller-side values. At publication, record-only route, colour
and module fields cross the K builder and return from its allocated
rows. Additional constructed Rust inputs check these records
and their variants. The codec used by both sides knows the same field
order. Agreement cannot rule out a shared mistake in that order.
The typed store also gets direct tests of capacity, malformed tags,
wrong references, exact allocation, rollback, publication and retry.

The audit run captured 2,505 selected calls from 167 syntax tests and
deduplicated them to 1,250 argument records. The extent query records
source, length, occurrence and answer presence. Other queries use the
linked reference. The 727 fixed checks include 38 packed batches for
1,191 extents, giving 1,880 cases in 31 replay functions. The 39 private
tests include guards, rollback and differential regressions. Native
optimized, forced-check ASan/UBSan, Pilot and Wasm passed all 70 tests.
There were four more direct Wasm queries. The production join on
compiler 2f0700f0 had 1,025 approved sites of 1,748. The 723 residual
checks remain active.

The 27-entry seeded differential runs before harvest. Its generator
forms full typed operands and uses nested Let, Match, EnumMatch and
Ternary trees. It includes empty words, control characters, embedded
newlines, 63/64/65-byte spellings, multibyte text, invalid UTF-8 and
all byte values. Comparison includes diagnostic bytes, absence, chosen
indices and ordered merge results. Each run processes one million
cases per entry. Counts include repeats at the boundaries. The linked
oracle shares the adapter's projection
format for controls, which can hide a correlated encoding error.

## Mutation sampling and misses

All 59 retained seeds must produce an actual test failure. Separately,
[the sampled sweeps](oracle/sweep.tsv) used kmutate with 40 faults on
each executable file. The schema ROM supplied no eligible faults. Earlier sweeps exposed missed
refusals for bad field lengths, one-past-end action lists, trailing
transfer words, stale metadata and insufficient output. Additional
private tests reject these faults. The last samples rejected 354 of 360.
The six [survivors](mutation-survivors.tsv) are equivalent under the
input contract. This is a sample, and the targeted runs retain only the
relevant vector groups and private tests. The default replay is unfiltered.
For each sampled fault, trial.py locates the changed declaration in the
copy and retains the transitive callers and their dependencies. It runs
the whole suite on the unmodified copy and on unexpected slicing errors.

The first pass accepted three changes in vNext, three in merge,
eight in control expressions, seven in storage and nine in the AST.
The additions cover empty keys, out-of-bounds spans, short map and
attribute buffers, stale and out-of-order row references, empty arms,
guard precedence and both sides of each scalar width. During this audit
an invalid control loan could select the ordinary input fallback. K now
reserves that fallback for valid data. An oversized cell read also needed
an explicit check before conversion. Boundary tests exercise both cases.
The independent audit added a source-ID comparison fault, a full
usize boundary and a sweep with fresh line numbers. The repeat samples
exercise unpublished rows, list bounds, nested action capacity, right
halves of sorted maps, unequal span columns, empty map keys and scalar
rebasing. The missed early-return and comparison branches and their
equivalence arguments are in mutation-survivors.tsv.

The transfer fixtures first produced LSR0105 (take returned an immutable
slice) and LSR0108 (a positional call needed argument labels). The tests
now use take_mut on an editable view and name the columns explicitly.

## Authoring friction

The full Wasm replay first reported `error: wasm32 Lean certify gate
failed (1902/2848 sites Lean-certified)`. Factoring out fixture unpacking
and effect comparisons cleared the rejected cutpoints. The merge refusal
test initially reported “[LSR0002] expected binding name; found `out`”
and then “[LSR1003] aliasing conflict on `payload`”. The unchanged-copy
mutation run stopped without seeding in both cases. A different local
name and a separate short input fixed them. The first evidence writer
also raised `AssertionError` at `assert all(x>0 and x%16==0 for x in
batches)`. Some fixture bytes are printable. It now decodes the literal
before counting words. The final runs use the same tests and checks.

## Clean checkout and integration audit

The harness resolves the stock library and its dependencies from Cargo
compiler-artifact messages. Previously it also looked under release/deps,
which is absent on the pinned toolchain. Each run has a fresh workspace.
The build records the environment pins, compiler digest, rustc output,
source hashes and actual line counts. The group check leaves the tracked
snapshot alone. I compared the bytes of every group file before and after
running a git archive with fresh caches on macOS arm64. Linux x86-64 was
unavailable here. The launcher uses the same code on both.

Every Rust ABI wrapper marks its first successful return in the test
process. The check separates original-suite calls, stock versus adapter
driver comparisons and supplemental probes. A deliberate early return
at each of the 68 exports must trigger either a test failure or a missing
marker. The supplemental probes alone must reach all 68. They do not
raise a coverage rung. The driver path uses the original test modules
without the engine runner. The contextual vocabulary test is copied
verbatim because adjacent tests launch a TypeScript-enabled CLI.
See AUDIT-RESPONSE.md for details of the stock driver comparisons.

## Source index and lookup cost

The Rust map loan can arrive unordered. K uses four stable byte passes
to index left source IDs in ascending order. Extra space is four bytes
per ID plus 256 counters. The right side stays in iteration order. On a
decrease K switches to lower bounds for all subsequent queries. Time
is O(L + R) on sorted runs and O(L + R log(L+1)) for unordered IDs.
The caller supplies two u32 buffers for the left side, including input.
The disjoint growth check times ordered calls separately from the cost
of indexing reversed left IDs and testing shuffled right IDs. Rust map
construction is outside the sample. Span and pair lookups use binary
search. Strings take work proportional to the prefixes compared.
Packing whole maps for the Rust ABI still costs O(N) per lookup, and
recovering a Rust reference by ordinal can require walking the values.
K can reuse an existing projection for repeated queries.

## Timing and storage

[The paired baseline](oracle/baseline.csv) used 200,000 state_of calls
per sample, alternating order for ten pairs. Median Rust elapsed time
was 1.433 ms per batch and K took 11.504 ms. K was slower in every
pair. Every batch produced checksum 429496730380000. This workload
includes the ABI and K's explicit UTF-8 validation. Both routines use
borrowed bytes with zero heap allocation by inspection. This says
nothing about peak process memory or the cost of packing whole trees.
The storage budget beyond caller-owned headers is 16 bytes per row,
8 per cell, 9 per range, 4 per edge and one per text byte. A retry
can reuse the backing storage after resetting the unpublished cursor.
