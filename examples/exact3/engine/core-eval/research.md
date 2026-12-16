# Core evaluator study

Strings started with UTF-16 ordering. Valid UTF-8 orders supplementary
scalars together. Moving lead bytes EE and EF after those scalars handles
the BMP exception. Validation precedes comparison, an extra scan over
Rust str. No allocation. The six original comparisons and invalid UTF-8
ran on three arms. A seed of 41 gave 4096 matching Rust comparisons.
Lean approved 20 of 27 sites in this slice. This proves no sort order.
The initial test missed ld.lld and the Wasm build missed wasm-ld-21.
oracle/env.sh uses the existing Rust toolchain linkers.

The full workspace build failed with "can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
The isolated manifest initially missed exact_stdlib (E0433), then all
13 unchanged integration tests passed with the dependency declared.
Benchmark rule fixed before measurement. Alternate optimized Rust and K
on identical UTF-8 pairs, check result sums and retain raw elapsed times,
a Rust repeat and memory costs. No shipping or integrated parity inference.

The UTF-16 cursor carries the low surrogate when a substitution splits
a pair. Clamping uses saturating conversion for truncation including NaN.
Five three-arm and Wasm tests cover the small vectors. The 10,000 byte
quadratic case runs in the native oracle with a full MiB destination.
2,048 seeded tuples matched including split endpoints and replacement
failures. All five edits in oracle/mutate.py failed. The portable writer
uses no heap and returns a separate space refusal. Matching rescans each
candidate and templates are read at each occurrence. No speed claim.

The exact-num substitute in numbers.lsrk scales a binary significand
with powers of five and two. It checks both adjacent decimal candidates
using a prefixed local copy of examples/decimal, retaining more exponent
range for long input. The three rounding rules differ at ties.
4,105 inputs times four modes matched Rust including subnormals.
This spends stack and repeated conversions to avoid a host float printer.

After merging the revised parallel rules the Rust harness collects test
inputs by inserting observation calls in scratch copies of the test
callers. Assertions stay active. Public results come from the unmodified
path dependency. HTML is private so a scratch include compiles the same
pinned helper. The original remainder test uses Rust % as its oracle.
The deliberately unchecked string test catches three expected panics.
Rows carry operand bits, length-delimited bytes and exact output or error.
The first observer compile lacked Ordering (E0433), fixed by re-exporting it.

The first quadratic replay spent over a minute under Pilot, stopped by
PID. A lower bound for $ prefix or suffix copies now refuses before
materializing a known oversize substitution. Every retained UTF-16 unit
contributes at least one output byte. The same Rust 1 MiB rejection runs
under all three arms. The larger native differential still uses 1 MiB.
Remainder uses scaled binary subtraction, including signed zero.
The first report covers 1,138 vectors, seven rejected edits and 400 of
570 sites approved. This is section evidence only.

The local exact-plan value codec uses counts on aggregates, a tag on
options and little-endian numeric bits. Depth-limited positional output
and typed records walk a K stack. Schema parsing validates first, then
rescans requested keys, respecting last-key wins. All 9,226 original
record calls and 12 extra calls matched in a 239-test replay. Stable
merge keeps two runs of pairs in caller workspace. Join publishes the
separator even on type rejection. The list-only replay passed nine
three-arm tests including six extra sets and 32 seeded sorts.

[observed] Locale inputs come from Plan format records, with an English
constant from contract/lower/cldr/formats.json for empty locale. Local K
ports cover exact-num civil dates and exact-stdlib wall clipping. Lean
rejected 13 cutpoint checks until ranges over record fields used local
bounds. The first native formatter comparison found 2,956 differences.
The nested floor conversion silently produced day zero. A minimized case
is in lane BLOCKERS.md. Truncating then adjusting negatives left 64
mismatches, all percent zeros or negative zeros shifted to three digits.
Skipping that shift for zero yielded 14,252 matching native answers.
The formatter-only replay passed 134 tests including the 13,376 fixture
rows and original day-key cases. Compiler table-generation assertions
remain Rust dependency tests. K consumes the records as data.

The first English compact mutation changed the condition from shown
less than m+1 to shown less than m. All 13 tests passed because the
English table never moves exactly one digit. Retained a fault moving
every scaled magnitude one extra place. The initial joined Lean failure
reported “function 88 failed Lean cutpoint check” and the range
reproducer is in BLOCKERS.md. Compiler update 1 permits integer record
declarations in sibling modules. This crate passes records across
helper calls and still needs the fixed join.

The wire replay passed twelve tests with 201 executions, 199 linked
sources or link failures and 66 expanded size boundaries. The program
uses the plan format's opcodes with packed u64 operands. A K frame
partitions stack, local and callback words and yields scope requests.
Predicate calls are observed across two runs. A rejected attempt loses
unpublished storage. The frame needs more memory than Rust for large
temporary values because the backing buffer keeps all intermediates.

## Initial differential and integration before independent review

The two modules contain 5,013 local K lines including tests. The
base Unicode table and case mapper come from snapshot 002. The shared
route value, codec and URL files came from c26088e8. The local codec
restores the JSON depth invariant as described below. The core-route
declarations and location sources came from f751932a. The build
joins the latter in their published order, removing the individual
import and export directives as the upstream harness does. Local additions cover Exact3's plan type and opcode
projections, core value budgets and NaN policy, core-route positional
records, route matching and transitions, stdlib text, number and calendar
helpers, exact-num decimal conversion and motion's pinned libm sine and
cosine. trig.lsrk uses the fdlibm kernels with a local large argument
reduction over the 1,584-bit 2/pi table. The 214 trig traces are a sample.
Bit equality on every large input remains unproved.

The reference produces 26,824 rows across 46 files, 7,749,884 bytes
excluding the locale data files. Of these, 615 exercise calls, mapping
and arithmetic, 82 exercise routes and 160 exercise error messages.
The 896 link comparisons include 880 successful Rust literals, each
also type-checked against the adapter. All 436 tests in the full replay
passed on the three arms. The evaluator exports 35 embedded
tests and the redirect module has three. Their Wasm builds occupied
357,555 and 158,023 bytes. All 38 passed on native, ASan/UBSan, Pilot
and Wasm. Lean approved 2,630 of 4,058 evaluator sites and 2,220 of
2,561 redirect sites. The 1,769 residual checks stay in the generated
code. Verification covers the declared portable claims. Functional equivalence requires separate
evidence.

The depth fault on the inner walk survived (11/11 passed) because the
outer container rejected that same depth. The replacement at parent
aggregation failed at row 64. All 39 retained mutations were rejected.
The list and results are in oracle/mutate.py and evidence.json. The focused compiler input
removes unreachable helper functions
and unrelated cases of the test interpreter. The unmodified run always
executes the complete interpreter. Earlier strings tests predate the
change in replay policy. Later K tests target private bookkeeping.

The isolated workspace uses the original integration tests by path and
the inline test modules verbatim. The reference's host trait declarations
and enum layouts come from the pinned file. The first adapter build
failed with E0425 for escape_html. Adding its K forwarding function
restored all six assertions. The adapter passed 12 inline and
13 integration cases plus ten core-data cases. Eleven additional ABI
tests passed in both the reference and adapter. Actual scope implementations
and host effects remain external. The Rust side contains the signatures
and symbol table for generated code. Every selected opcode runs in K.

The shared workaround catalogue clarified the f64_floor failure.
An unresolved call can return zero even in a successful build. A scan
of the joined unit found only declared functions, constructors and
the expected primitive conversions, bit, array and slice operations.
No dynamic eq_at calls or duplicate top-level names appeared. The
route copy uses the same explicit scratch discipline. Scoping a view
inside an if true block ends its read loan before buffer reuse.

## Completing calls and evaluation

The initial E0616 result reflected private data in exact-core-route.
The test workspace now builds a separate copy of that dependency with
visibility widened on the stored route data. This keeps the original
oracle intact. The projection uses the actual scope even for a frame
running a different plan. The optional fifth field selects K request
167. K performs typed canonicalization before the verb, falls back to
the raw URL on refusal and consumes the reply once. The first Wasm
fixture lacked the id=id parameter mapping. It failed with
“Error: laser_test_ce_redirect 0”. Adding the mapping from the compiled
route declaration exercises both the successful and rejected path.

Generic callable parameters still fail with LSR0005. The closed
handler table and events 161 and 168 let a host-defined handler
delegate one instruction at a time to its live frame. A regression
loads a slot, invokes length, pushes a number, adds and finishes
through this path. The exception representation now stores one row
per nested context. The K formatter walks these rows iteratively,
including question placement and the debug cause in request failures.

The host lends variable-capacity buffers. K owns offsets, growth
requests and relocation. Only the live word ranges need saving before
a pure interval. The byte cursor rolls back over unpublished writes.
A regression forces both kinds of growth after a marked read and
checks that the effect count stays one. This avoids portable Arena
support. Storage still scales with expanded occurrences and the sum
of intermediate values. The u32 ABI requires addressable buffers.

K records the source and destination interval of a clone. ce_origin
follows the ordered intervals backwards. The adapter uses these
offsets to recover Rust allocations, including equal but distinct
children in a stable sort. A check already underway when the adapter
changed failed with E0425 for ce_origin and ce_list_handles against
the previous generated bindings. A fresh build regenerated both.
A release build that selected only the oracle crate exposed E0463
for exact_core_eval and exact_plan. Cargo placed dependencies in
separate build directories. The harness now passes rustc all output
directories from Cargo's JSON records. The native comparison then
matched all formatter, number, string and order samples. A standalone
archive of this crate passed check.sh build from a different directory
with RUST_TREE and all lane variables unset. It produced both Wasm
modules and ran the 14 exported tests.
The two vendored location files codec.lsrk and model.lsrk have a
trailing blank line in their published versions. They remain byte
identical to their sources.

oracle/audit.py checks both joined programs for unresolved calls,
duplicate declarations, eq_at, Slice[i64], suffixed float literals
and fixed arrays. The f32 round trip uses two typed conversion
operations. The Wasm linker reserves one MiB for the stack.
Tests cover boundaries in the pinned programs and selected extra
inputs. Unseen URL grammars, Unicode diagnostic escaping and extreme
floating point inputs still merit independent differential testing.

## Pre-audit checks on compiler 378c10b8

The old `while h[5]==0` in the vendored route writer lost its invariant
during lowering. A plain loop now checks the depth invariant before an
explicit break. The test constructs 128 nested lists and checks the
256-byte result, then adds one more list and expects refusal. Decimal
arithmetic already uses local f32 conversions. There are no f32 literals.

A git archive at 6d846d952 passed both the build without the Rust
source tree and the full check on Linux x86-64. Hashes and membership
of all 93 archived crate files were unchanged afterward. macOS arm64
remains untested here. The linked K adapter reproduced all 26,824
reference rows at runtime.

The toolchain is Rust 1.100.1. The adapter re-executes the harvested
workload with freshly linked K functions. Table lookup and dynamic
handler selection cross the ABI at runtime. The Rust symbol table still
supplies addresses for generated literals. A first link in a reused
Cargo target failed with an undefined reference to laser_ce_handler.
The build script now tracks the output directory and both generated
libraries and bindings. The adapter workspace uses an explicit build
script path to avoid Cargo reusing one from an earlier scratch package.

K checks the full host index before conversion. The adapter translates
a bad table access into the panic expected by the reference. The
counter tests also observe failed additions. The parent retains updated
counts when its depth and size both overflow, with depth taking priority.
A failed child measurement returns before touching the parent. Tests
cover exact capacity, malformed inputs at exhausted capacity, invalid
field ranges, callback stack discipline and missing output storage.

For fault isolation, the native runner in `oracle/km.py` builds the
actual copied K sources. The harness can run without Rust inputs.
`oracle/corpus.py` compares the committed corpus with fresh reference
output during the full check. At that checkpoint only NaN remainder results were normalized. The route projection uses a separate module,
so its tests contain their own tables and expected URLs.

Comparing marker dispatch against the unmodified reference exposed two
assumptions. A 15-bit packed index had limited the size of the marker
list and the scan had assumed increasing PCs. The pinned toolchain uses
the last equal index in a sorted slice. K now searches per step and
reserves the final index code for a full lookup by PC. The additional
shared test covers a 32,769-element table, duplicate entries and
out-of-order steps. Repeating kmutate after this edit rejected all eight
wire faults. The results table counts that file once.

The first seed sample left 68 surviving changes. The expanded tests
cover private counters, status precedence, UTF-8, copy origins, typed
JSON, locale selection, route transitions, numeric cutoffs and malformed
wire inputs. Separating the initial collection count into a helper
moved one fault in the deterministic sample. Reapplying the original
`if t==5` to `if true` change manually failed `test_ce_empty_size`.
The reserved u32 length is also tested in a helper, so checking it
needs no four GiB allocation. Sampling eight faults per file kept the
work bounded on the shared machine. This samples conditions first and
leaves many arithmetic and literal faults outside the campaign.

The second run covered the same 22 files and rejected 165 of 168
faults without timeouts. The declaration file has no mutation sites.
The remaining three changes affect an unused legacy flag, an invalid
UTF-8 lead byte and a zero assignment. The new campaign below supersedes the old aggregate report. Unchanged upstream snapshots are separate
crates and are excluded from the sample.

## One baseline run

UTF-16 order over 1,024 fixed pairs, repeated 64 times per sample.
The alternating order and repeat control are in oracle/main.rs. The
optimized binaries used the same seed and all checksums agreed. This
run was at the evaluator checkpoint before route and call expansion.
The comparator did not change afterward. Times are nanoseconds.

| Rust | K | Rust repeat |
|---:|---:|---:|
| 2085480 | 4645903 | 2100168 |
| 4342813 | 6756700 | 4386445 |
| 4354715 | 6502643 | 2171181 |
| 2181971 | 4610757 | 2326994 |
| 2128781 | 4514295 | 2136807 |

K was slower on every pair of samples. It checks UTF-8 on both inputs
and crosses the generated ABI for each comparison. Both comparison
bodies use scalar or iterator state and allocate zero heap bytes per
operation. Input strings total 44,012 payload bytes before capacity
slack, with 49,152 bytes of String headers on this host. This is a
storage accounting baseline, without allocator overhead or process
RSS. Timing noise is visible in the repeat control.

The brief counted the empty field after the last newline in each file.
The audited inventory uses `wc -l` throughout, totaling 5,185 Rust lines.
The Rust tree is a source snapshot without .git. Its revision in the
evidence comes from the lane manifest. The compiler revision and rustc
version come from Git and rustc during execution.

## Independent review on compiler 2f0700f0

The earlier integration run missed real discrepancies. The two reports
are reconciled in AUDIT-RESPONSE.md. Eight shared regressions passed in
Rust and failed through the old facade. Replacing the private trig code
with base 006 and using the same version of libm on the reference side
closed the one-bit differences. Unicode case now uses the same snapshot.
Debug escaping needs a separate generated table. The full check rebuilds
it with rustc 1.100.1. No generation runs in the K-only build.

Removing fixed traversal arrays from untyped serialization and type
validation separates scratch exhaustion from semantic rejection. For
measurement, rejected child values stop before the parent changes. A
parent which overflows while adding a valid leaf keeps its new counters.
The public Rust remaining operation panics on underflow in debug and
wraps with ordinary release arithmetic. K computes both the overflow
indicator and the wrapped counters. The Reader test checks position even
on malformed input. Atomic consumption of the earlier operands matters
when the last operand is incomplete.

The first direct numeric sweep exhausted the harness byte loan on a
70,000-digit input. The frame needs room for input and temporary copies.
Increasing that loan to 160,000 bytes let the comparison finish without
changing K or discarding the input. The final native sweeps found no
differences on one million inputs each for sine, cosine, instruction
decoding, lowering, linked bodies, UTF-8, parseNumber and native property
serialization. The wire generator includes all opcodes, truncated fields
and packed operand boundaries. It encountered 404,422 link refusals.
The decimal and property sweeps encountered 626,633 and 645,315 refusals
respectively. Both case maps and diagnostic quoting matched Rust on
1,112,064 individual scalars. These sweeps sample combined inputs.

The new 5,215 local K lines include tests and generated diagnostic
ranges. The unchanged upstream snapshot files are separate. Lean
approved 3,077 of 4,634 sites in the evaluator and 2,227 of 2,568
in redirect. The modules retain 1,557 and 341 residual checks. Their
Wasm files occupied 491,697 and 158,755 bytes on this run. The 58 core
and three redirect tests passed on all three arms and in Wasm. The
full replay passed 461 three-arm tests on 26,944 rows. The 46 binary
groups total 7,779,520 bytes before locale data and compression.

The fresh seed campaign used the same seed with a larger sample of
twelve edits per eligible file. A first retest of the minimum operation
still accepted an edit because the changed conjunction was inside
the signed-zero test. Two unequal negative operands distinguish it.
A separate exact edit list makes similarly ambiguous same-line changes
repeatable. Of 240 sampled edits, 203 were initially refused. All 37
initial survivors were rebuilt against the expanded suite, giving 33
new refusals and four equivalent changes. None timed out. This leaves
unexamined mutation sites. The missing first-review table also precludes
claiming its exact nine edits were retested.

In scratch, an edited vendor file, a verifier status of UNPROVED, a
lower approval count, a lower emitted count and mismatched Wasm counts
each failed the new guards. The verifier establishes its stated portable
claims. Behavioral evidence comes from the differential and integration.
The host here is Linux x86-64. No macOS arm64 run was available.

I also ran the ten audit cases in both scratch workspaces with overflow
checks and debug assertions disabled on the evaluator. Both passed all
ten. The oversized leaf leaves 16,777,214 nodes and usize::MAX remaining
bytes in that configuration. The regular test profile catches the panic
on the same query. A separate full release build of all test dependencies
was stopped because it held the build lock. The focused configuration
below exercises the two relevant package settings without rebuilding
the full dependency tree in release mode. The native K library was
built in release mode in both cases.

```bash
cargo test --offline --locked \
  --config 'profile.test.package.exact-core-eval.debug-assertions=false' \
  --config 'profile.test.package.exact-core-eval.overflow-checks=false' \
  --config 'profile.test.package.ce-oracle.debug-assertions=false' \
  --test zz_abi audit_ -- --test-threads=1
```

The source-only archive of c17e6686b passed `./check.sh build` with no
RUST_TREE. A fresh crate archive of ee9ee2564 passed `./check.sh`.
All 117 archived files were unchanged by the full check. The reference
passed 34 tests. The check rejected 39 focused changes, all 12 independent
edits and a facade with 209 default-return bindings. Real integration
passed 12 inline, 13 original integration, 21 ABI and 10 dependent
core-data tests. It linked 940 literals and reproduced 26,944 vectors
at runtime. The post-run updates are documentation, the mutation ledger,
coverage and the evidence from that check.

## Round 2 closure on compilers 91ed8193 and 335a4d45

The second review found one wrong-result class, W1. K-backed code
panicked where Rust answered whenever a public position or index field
held 2^32 or more. The repair carries every `usize` field of `Step`,
`Trap`, `QuestionSite` and `ReadSite` through K as full u64 words. The
check compares a 180-row public-field trace of the reference with the
linked facade byte for byte. AUDIT-RESPONSE.md maps each finding to its
check.

What the mutation samples showed [observed]: a sample of 12 edits per
file is not enough on the host-protocol and diagnostic files. The seed 1
sample left 18 survivors. A second sample (seed 2) on the five files
that had survivors found 13 more, 7 of 12 in `traps.lsrk` alone. The
cause was structural. `oracle/km.py`, the kmutate command, runs the
embedded K tests and replays the committed vectors. It does not run the
linked adapter tests, which are where trap formatting, scope replies,
rebase and Value::same were compared with Rust. Two remedies were used:

- More Rust-generated vectors where the replay format already reached
  the code. The trap group now covers every leaf (codes 21 to 25
  included) under every reader site and question, as message and
  request, at pc values on both sides of 2^32. Text operands now reach
  every binary opcode. The corpus grew from 26,944 to 33,688 rows.
- K tests for guards only a host can reach: malformed values, finished
  jobs, short writers, exact-fit loans, out-of-range sites. Expected
  texts and tables in these tests were printed by the pinned Rust
  crate, not derived from the K.

Of 300 sampled edits, 269 were refused at first, 27 survivors are now
refused, and 4 are argued equivalent. This remains a sample. Files whose
seed 1 sample had no survivor were not sampled a second time [observed].

The new R11 sweep sends a million generated date strings through
`calendarDiff` and `formatDate`, with 0 differences. Its generator
composes boundary fields, wrong separators, non-ASCII digits,
truncations and suffixes. 34% of inputs reach an answer and the rest a
refusal, so both paths are exercised [observed].

A latent defect in the check was found by running it from a clean clone
[observed]. The skip-K control named the package `exact-core-eval`. The
adapter workspace holds the facade (0.1.1) and the reference crate
(0.1.0), so Cargo refused the name as ambiguous. The control had been
changed after the last full run and never run since. It now names the
facade version.

Authoring friction [observed]: a function must declare a return type,
so a helper that only fills a buffer returns `bool`. `out` is a
reserved word. Neither blocked a row.

Compiler updates 5 and 6 arrived mid-round. Neither required a source
change. Update 5 raised the evaluator's Lean approvals from 3,186 to
3,250 on the same sources. With this round's added tests the totals are
3,393 of 4,964 for the evaluator and 2,230 of 2,568 for redirect, under
both 91ed8193 and 335a4d45 [observed].

Baseline on compiler 335a4d45 [observed]: `./check.sh bench` in the clean
clone, Linux x86-64, load average about 79 on 24 cores. UTF-16 order over
1,024 fixed pairs repeated 64 times per sample (65,536 comparisons),
alternating order, with a Rust repeat control. Times are nanoseconds.

| Rust | K | Rust repeat |
|---:|---:|---:|
| 6178483 | 7356790 | 3204428 |
| 3107155 | 7194524 | 3150957 |
| 3256005 | 6774063 | 3136600 |
| 3290400 | 6679806 | 3162990 |
| 3230177 | 6696858 | 3184821 |

The first Rust sample is a cold outlier, against its own repeat of 3.20
ms. K is about 2.1 times slower on every other pair. The explanation
from the earlier baseline still applies [inferred]: K validates UTF-8
on both inputs and crosses the generated ABI per comparison. Neither
side allocates per comparison. This workload covers one comparator,
not the evaluator. The full clean check used 2,071,380 KiB peak RSS
and 32:18 wall time, mostly Rust and K builds under shared load.


## Publishing Step and Trap for contract/cli

contract/cli asked for the evaluator in K: lower code, run it against
borrowed scope operations, and return the trap, its location and its
display detail. The evaluator already did this through `ce_drive`'s
23-word state protocol. Publishing it added two fixed records and six
wrapper operations. The rest was packaging. Compiler update 6's
cross-file `pub record` and `pub fn` imports were enough to make the
evaluator importable as a module. Each module is generated from the
crate sources and committed, and the check refuses any copy that
differs from the sources [observed].

Two consumer tests import only the vendored files. They pass on all
three arms. Each was shown able to fail [observed]:

- Changing one expected trap pc in the test failed it.
- Swapping the pc and op words in the published `ce_eval_resume` failed it.
- Changing one expected redirect URL failed it.

The two modules load into one import graph. A crate that also vendors
base text or core-route will hit duplicate exported names (`base_*`,
`loc_policy`), because K requires exported names to be unique across a
graph [observed].

`shared_api.lsrk` was sampled like the other files: seed 1, 12 edits,
with the new `shared` suite in `oracle/km.py`. That suite regenerates
the module and runs the consumer test. 8 edits were refused. The 4
survivors were real gaps: short job and state buffers, and a request
outcome that must report no result range. A fifth consumer test now
refuses all 4. The rows are appended to `mutation-results.tsv`, which
now holds 312 rows [observed].


## Round 4 audit on compiler 3214567e

The round 4 audit judged the rows as holding and listed evidence gaps:
round 3's R1 to R6, and five mutations of the published shared API that
the check accepted (R7 to R10). Closing them changed more than tests
[observed]:

- Recording Rust's answers for generated programs (group `shared`)
  showed that the published `CeTrapInfo` exposed raw state words where
  Rust's variant has no field. `ce_eval_trap` now writes 0 there.
- Replaying the same programs through the facade showed that it called
  `Scope::routes()` at the start of every run and every derive body.
  Rust calls it only inside a routing call. A host request (169) now
  carries the table to K at each routing call. That was a K change in
  `lib.lsrk`, `calls.lsrk`, `routes.lsrk` and `types.lsrk`. The first
  version looped forever on a redirect verb, because the resolved flag
  of request 167 did not survive the new round trip. The facade's own
  test `scope_calls_and_redirects` hung, and state word 12 now carries
  the flag.
- The facade emulated Rust's overflow panics with
  `cfg(debug_assertions)`. Rust follows `overflow-checks`, and the
  default profiles hide the difference. The facade now measures the
  setting at run time (a caught `u8::MAX + 1` on a black-boxed value).
  `cfg(overflow_checks)` is still unstable on rustc 1.100.1 [observed].

Costs this adds, not yet measured (the optimization pass):

- Each routing call now asks the scope and re-encodes the route table
  (`table_bytes`), where the facade used to encode it once per run.
  Rust reads a pointer. The encoding could be cached by the address of
  the scope's `Routes` without changing when `routes()` is called.
- K copies the reply table into the `text` loan for the call and reuses
  its heap bytes.

Authoring friction [observed]:

- `out` is a keyword.
- An untyped parameter needs a following typed one in its group.
- A `Slice.take` past the end traps, which made one mutation observable
  only as a trap.
- The Lean cutpoint check failed on `ce_row` once it grew; moving each
  new operation into its own function fixed it.

Mutation sweep: 84 edits on six edited files. Of 14 first-run
survivors, 10 were refused by new K tests or the shared replay's op
comparison. The other 4 were equivalent (a `return false` after a failed
write, where the writer's error is sticky). The `lib.lsrk` and
`calls.lsrk` rerun after the request-169 fix left 6 more survivors; 4
are refused by new tests and 2 are the same sticky-writer equivalent.

Per-entry skips (R9 per adapter entry) found code no check reached
[observed]: skipping K inside `calls::supports`, `calls::handler` or
`bridge::supported_opcode`, or skipping the bindings for nested derive
frames (`ce_enter`, `ce_leave`, `ce_scope_cut`) or the overflow
predictions (`ce_marker_overflow`, `ce_argument_overflow`), changed no
vector and failed no test. No test evaluated a derive at read time to
completion through the facade. Three facade audit tests now refuse all
of them but `bridge::supported_opcode`, which is equal to its skip on
its whole domain (every opcode has a handler in the reference).
