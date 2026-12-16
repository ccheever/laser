# Web derives

This [web group](../PLAN.md) has three partial sources. The
[ledger](coverage.csv) credits rung 2 only to the behaviors backed by
the 107 stock-crate answers below. All six test rows stay at rung 1.
The code has no public API outside the crate. The tables cover every
crate-visible Rust item, including the items still waiting for an owner.

## Derives

| Rust in derive.rs | K entry or data | Responsibility |
|---|---|---|
| equality | Pending | Expressions provides the Equal helper source |
| RUNTIME, runtime | WEB_DERIVES_RUNTIME, web_derive_emit | K holds the JS and applies scope and journal edits |
| page_view, scalar_page_item, length_input | web_derives_view, web_derives_length | K checks the length suffix and prints the view. Rust resolves types, lexical frames and scalar items |
| resource_input | web_derives_resource | K prints selected resource and mutation fields. Rust supplies pagination |
| inputs | web_derives_pending, web_derives_input, web_derives_parameter, web_derives_project, web_derives_inputs | K schedules unseen bodies, chooses parameter, nested body or call, prints projections and deduplicates by byte order. Rust lends storage and resolves lexical values |
| dependencies | web_active_walk | K expands the shared code rows with web_derives_resources and collects transitive reads. Rust materializes the set |
| BodyChecks, read_may_refuse | web_derives_checks | K decides read risk. Rust retains the read and candidate cells for each body |
| call | web_derives_call, web_derives_definition | K prints calls and definitions. Rust resolves owner, capture and lowering, and retains definitions |
| validation | web_derives_validation | K writes the validation map, ranks and edit lists. Rust selects rows and requests helpers |
| needs_transaction | web_derives_standalone, web_derives_transaction | Rust enumerates bodies and caches the K decision |
| validator_disjoint_on_route, route_validators, validates | web_derives_checks, web_derives_writes, web_derives_disjoint, web_derives_validates | K follows mutation continuations and tests reads against writes. Rust enumerates roots and caches each route's facts |
| string_checks, validation_candidate, scalar_may_refuse | web_derives_checks, web_derives_range, web_derives_bounded | K checks bytecode and action ranges. Rust supplies walks, guards, lowering and call classes |

## Leaf updates

| Rust in leaf_updates.rs | K entry | Responsibility |
|---|---|---|
| flat_controls, slots, enabled | web_derives_flat, web_derives_shape_code, web_derives_leaves, web_derives_enabled | K walks arm ancestry and filters slots. K builds the active input ranges, walks writable inputs, and filters children and regions from the shared plan view. Rust supplies control projections and caches the result |
| indices | web_derives_leaf_reads, web_derives_indices | K unions unordered active reads, intersects with selected slots and translates to resource order. Active walks the code in K. Rust marshals access rows |
| turn, wire, runtime | web_leaf_updates_emit, web_derives_hook_error | K emits the template and applies exact hook counts, instrumentation and journal edits. Rust supplies selections |

## Visit writes

| Rust in visit_writes.rs | K entry | Responsibility |
|---|---|---|
| Excluded, indices | web_derives_seeds, web_derives_excluded_indices | Rust caches exclusions including failure. K seeds the graph from handler parameters and writes and selects reached positions |
| first_sensitive_field | web_derives_field, web_derives_field_part, web_derives_first_sensitive | K classifies input tokens. The linked adapter feeds K a typed row for each alternative during Rust's finite walk. K resolves property rows through the shared view. Rust supplies the site and stops on the first match |
| addresses | web_visit_writes, web_derives_sinks | K owns the operand stack, callback and branch joins, value edges, graph closure and per-site sink ordering and deduplication. K selects address seeds and emits attachment requests. K assigns action frames. Rust retains capture identities, resolves requests and supplies ordered sites |

All calls are synchronous. K borrows immutable facts and exclusive output
buffers. Private arenas end with the call. Only a nonnegative writer
length publishes bytes. Discard scratch on refusal, retry capacity with a
larger buffer, and discard the attempt on a trap. The adapter assumes an
admitted plan. Its assertions and unwraps do not provide a general host
error boundary. [NOTES.md](NOTES.md) gives the slice contracts and the
remaining cross-group requests. [Minimal probes](repro/README.md) show
the missing owner tables and affected portions of each file.

The [linked sources](order) use shared/plan_view.lsrk, the lead's
host converter and the active walk. The group join imports the actual
modules. The guard checks in [linked.mjs](oracle/linked.mjs) skip and
replace each of the six new answers in turn. [Shared trials](oracle/shared.rs)
compare five table operations against independent Rust expectations,
one million trials per entry. The [new mutation records](oracle/sweeps/shared.json)
list the hashes and counts for the three unchanged linked sources.

## Mutation receipts

`./check.sh mutate` needs K and the committed fixtures. It verifies
the [receipts](oracle/receipts.py) used in the full check and runs a
small [loop progress test](oracle/progress.py). It never starts a sweep.
Each changed file has its own result, pin, command and hashes of the
inputs to both commands. These include all shared and vendored K read
by the commands, the wasm driver, vectors, private tests and refusal
instrumentation. A stale hash fails the check. The seed driver hash is
recorded separately from the two commands run in the mutation copy.
The [previous full enumeration](mutation-sweep.json) belongs to
63eab31dde. It is historical evidence for the original program. The
[archive](oracle/sweeps/archive.json) pins that ledger separately.

For this revision only inputs and visit changed. To refresh one after
an edit, set TMPDIR to a writable scratch directory, then run e.g.
`python3 -B oracle/mutate.py inputs`. The driver calls kmutate with
seed 11, at most 40 edits, two jobs and a 90-second limit per stage.
The fast stage builds a small development wasm module and runs the
affected committed vectors and boundary cases. Survivors face the full
standalone wasm replay and the failure image. Review [surviving
edits](mutation-survivors.tsv) before accepting new receipts. See the
[audit response](AUDIT-RESPONSE.md) for the observed timeout.

## Reproduction

Set the environment in [PORTING.md](../../PORTING.md), including RUST_TREE,
the compiler and Rust pins, and the cache and Cargo directories. Run from
this directory. The script uses disposable copies under CARGO_TARGET_DIR.

* `./check.sh` builds, harvests and compares, checks mutation receipts, joins
  expressions, active and facts and runs Cargo. It writes [evidence](evidence.json) before
  exiting nonzero for unmatched failure sets or incomplete runs. See
  `oracle/*-failure.txt` and the per-test call traces.
* `./check.sh k` needs no Rust checkout. It uses committed vectors and
  records [the isolated replay](oracle/k-replay.json).
  `./check.sh replay` also rebuilds the extracted Rust oracles and runs
  the receipt check and the expression join. This rewrites evidence for these stages
  only. The full check adds the crate and publisher results.
* `./check.sh bench` writes baseline.csv and baseline.json.
  `./check.sh publication` builds both publishers and runs the paired
  publication benchmark.

The stock oracle appends test-only accessors and a test to scratch
copies. Original production and test bodies remain intact. It gets four
runtime, 59 turn, wire and instrumentation, and 44 autofill answers from
the real crate without reading expected answers. The other 580 vectors
use extracted private Rust bodies or related fixtures. The linked
publisher comparison uses a separate stock tree with no additions.
[Generated writer comparisons](oracle/writers.json) cover calls, definitions
and boot validation. [Data structure trials](oracle/structures.json)
compare decoded facts against independent Rust collections. Both run
during harvest. The generated cases test private operations in isolation.
[Required calls](oracle/required-calls.tsv) pin specific edges from the
original tests and probes. A skipped invocation must break the test or
the check for its call. [Bypass exits](oracle/bypass-cases.json)
record what happened for each observed test and function pair. The adapter still contains Rust orchestration. None of the rows has
passed the integrated gate.

The implementation includes nine core K sources and three linked files. Test generators, adapter code, vendored helpers,
the test-only refusal image and linked peers are excluded.

## Boundary behavior

The input table uses insertion for at most 32 entries and a stable merge
above that. Both retain the earliest index on duplicates. The leaf host
retries short output, including hook diagnostics, and caps growth at
the largest u32 length. The field host lends pieces no larger than one
MiB at UTF-8 boundaries. The K token state stores 21 bytes and a count,
enough to distinguish the longest exact spelling from longer tokens
while retaining the cc- prefix. The standalone ABI still uses u32
lengths for single slices. Arbitrary multi-gigabyte plan tables and
publication output are outside the demonstrated scope. Floating
classification compares NaNs by class and preserves signed zero bits.

## Measurement protocol

Run `./check.sh bench` for four matched workloads. Each of nine rounds
alternates first position and adds a second Rust measurement as a noise
control. The primary statistic is the median paired K/Rust elapsed-time
ratio. Report the whole observed range. Check results before sampling.
Include output allocation, ABI crossings and result conversion. Exclude
input generation and compilation. The workloads are 10,000 runtime
emissions across the four configurations, 256 leaf helper emissions
across 64 flag settings, 10,000 closures of a two-store slot chain
and one descending table of 40,000 distinct five-byte names. The
descending comparison starts with borrowed names in Rust and packed
byte spans in K. Both return the ordered distinct borrowed names.
Keep both implementations experimental pending integrated publication
timings and memory evidence. An interval crossing one is inconclusive.

For publication, optimize exact-static-web at level 3 in the test profile
and leave other dependencies at their test settings. Run each original
test binary in a fresh process, verify each page against the unmodified
stock export and include startup, temporary files and output copying.
Warm runs trace entry to K. Measured runs leave tracing off. Each pair
includes a second stock run and reports per-process peak resident bytes.
