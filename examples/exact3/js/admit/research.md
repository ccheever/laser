# JS admission port

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-14

## Measurement plan

[observed] The coordinator's revised instructions limit the benchmark
to one workload run once. Use the matrix shorthand rewrite with fresh
input loans, scratch allocation, full Rust result materialization and
drop. Compare five alternating process pairs and report the raw times
and peak RSS. Keep Rust deployed. This is a smoke measurement, with no
adoption claim. Earlier predicate and lexer measurements below predate
that change. Their loops are preserved in commits bf3730a3 and 77b947c0
respectively and removed from the correctness gate.

No reviewers permitted by the lane brief. Astra 6.3, Fable and Neon seats
remain open. The coordinator later supplied an independent Fable audit.
The audit update at the end supersedes the initial measurements and limits.

## Predicates

[observed] oracle/thin.sh compared both predicates on four reports,
ran the unwrapped trap assertion on three native/Pilot arms and Wasm,
and rejected accepting one trap (0/1). Lean approved 3/3. No heap
allocation on either side of the predicate. Times in ns per 500,000
calls, Rust / K / Rust repeat, include K FFI and status handling.

```
177292 349875 190916
175125 348208 169375
160375 347166 177833
177167 344500 176416
177250 349417 177166
184042 356292 177166
```

[inferred] K took roughly twice as long. Inline Rust and the extra
foreign call make this weak evidence about the predicate itself. The
syntax needs no change. Keep counts with the full report in K.

[observed] Initial archive creation failed with "ar: illegal option -- D".
Compile emitted C directly. System rustc 1.97 gave "error[E0514]: found
crate exact_js_admit compiled by an incompatible version of rustc".
Resolve rustc from the reference directory (1.100.1).

## Lexing

[observed] The token oracle builds the unmodified private lex.rs as a
test module. 1,686 streams matched token kinds, order, cooked bytes,
lines and spans or refusal spans. The public oracle below checks complete
diagnostics. Two direct K tests passed on three arms. Lean approved
282/424 sites with the probe and retained 142. Initial checks rejected a
shared cursor field alongside an exclusive argument (LSR1003). Taking a
scalar record snapshot first worked. The arena runtime is gated out in
laser-emit-c/src/rt_h.rs under LASER_FREESTANDING. Indexed columns in a
borrowed region work on both targets. K owns the reservation and stack
cursors. The Unicode table is offline character property data from
the reference toolchain. K does the search and all decoding.

[observed] The early oracle/lexer.sh used a 43-byte template function. K reserves
3,283 bytes of scratch per call. Rust grows a Vec and individual Strings.
The timed Rust arm omits the boundary UTF-8 check and both include drop.
Raw ns per 10,000 calls in the order Rust, K, Rust repeat follow.

```
3784584 2806667 3577417
3291708 2741042 3422708
3352875 2640084 2554625
3452917 2649917 3440250
3416667 2663500 3464709
2924750 2431875 2992000
```

[inferred] K was faster in the first comparison across these six
pairs, with one reversal against the repeat. The allocation strategies
differ and this omits policy and output. No adoption conclusion.
Keep the existing syntax and check the full path before proposing changes.

## Expression helpers

[observed] A three-arm test checks optional access, nested template
concatenation, a nested destructuring target and the unsigned shift
grammar. A fixed 32-word stack covers the reference's 64 levels because
each nested expression charges an atom and expression. The cooked span
can be reused for a successful constant since only string tokens in
that grammar contribute bytes. No recursive calls or extra allocation.
Measure these private helpers in admission below. They do not provide
a separately usable admission result.

## Integrated correctness and ownership

[observed] K computes every token, stack transition, constant key,
capability decision, finding, label, count and replacement. The caller
provides three backing regions and controls their lifetime. The K entry
points certify no heap allocation inside the loan. Indices are bounded by
the reservation before lexing. Cooked data never outlives its source call.
The only published value is an owned prefix of the destination. K writes
its header last and returns a length. A refusal to publish may have
modified scratch and destination. Retry from zero. A syntactically invalid
module instead publishes a single lexical refusal and no rewritten text.

[observed] [The oracle](oracle/check.rs) checked 1,942 sources, two
origins, eight grant masks and both functions on native64. Wasm32
matched the resulting 62,144 calls including exact-fit outputs. The
private lexer matched all 1,942 token streams or error locations. The
native check also made 212 one-byte-short calls and verified successful
retry on the same storage. K tests checked invalid origins, invalid
UTF-8, short storage, predicate behavior and private helper results.
The 20,000-level case remains intact. The initial three-arm run was
stopped after Pilot spent about a minute cloning large slices. Moving
the unbounded punctuation stores and matching reads into their loops
let the case finish. See the lane BLOCKERS.md for authoring friction.

[observed] The pre-audit library had 545 Lean approvals and 282 residual
checks out of 827 on each target. Retained checks include nonlinear
indexing and cursor arithmetic. These counts cover portable claims,
not equality to the reference, resource availability or host ABI safety.
The reference is unchanged. The Rust adapter converts a returned tag to
one of four lists and interns exact reason bytes against compiled literals.
The K report determines both admission and rewrite success.

[observed] Local helpers include UTF-8 validation, scalar decoding and
encoding, Unicode alphabetic and numeric classification, escape hex
decoding, byte appends, packed token storage and fixed-capacity parse stacks.
The case tables in the merged base tree do not provide the identifier
properties. No numbered base snapshot was present at merge ede7efbc.
The property data is regenerated with rustc 1.100.1 and compared on
every run. No dependency on another Exact3 implementation was needed.

## Misses and disposition

[observed] The first mutation pass ended with
`AssertionError: ['escape']`. One vector containing a quote and
backslash was app-authored, so no trap string was emitted. The added
dependency-origin vector uses the same source and requires the exact
rewrite. The K code was unchanged. The new vectors also include all
191 original calls, 336 other boundary calls and 64 random calls.
A first direct integration link failed with
`error[E0463]: can't find crate for exact_js_api`. Including the
Cargo-built dynamic macro dependency directories resolved the link.
I stopped an initial evidence run to count the terminal empty line
as the brief does. Earlier compiler diagnostics included LSR1003 for
cursor aliasing and `error: 'short bool' is invalid` for a C keyword
field. Renaming the field worked on both targets.

[inferred] Keep fixed-width storage and existing K syntax in this
experiment. The large scratch reservation, Pilot's argument copies and
the C keyword collision warrant implementation work before changing
the language. No language change is proposed. A borrowed token-row view
would reduce manual offsets if the existing form could cross both ABIs.
Keep the integrated memory and throughput comparison open. The caller's
worst-case scratch reservation is 73n + 144 bytes, excluding output and
the adapter's Rust lists. Oversize sources are outside the portable
domain. A full bundler, allocation failure under OS pressure and actual
execution of the rewritten JS are outside this comparison.

[observed] The pre-audit evidence recorded 592 exact vectors in
37 three-arm groups, plus 18 direct tests and a separate one-test
predicate build. All 55 independently compiled Wasm mutations were
refused. The escaping mutation now fails on vector zero with an
equal-length byte mismatch. The thin predicate build separately rejects
accepting one trap. Four unchanged matrix tests and two unchanged
exact-js-prelude tests passed with the adapter. All four inventory
files reach rung 3. No independent review was run.

## Initial shorthand rewrite baseline

[observed] One invocation of `./check.sh bench` on the host in
evidence.json used the matrix dependency function returning a shorthand
window property. The two optimized binaries used the same public API,
checked one complete rewrite before timing, and consumed each result
with black_box. Both include allocation and release. Rust used opt-level
3 with thin LTO. The adapter linked the generated native C compiled
with Clang -O3 and floating contraction off. Each row contains a pair
of independent process runs, alternating first arm. Peak RSS from
macOS time includes process overhead. Columns are Rust then K.

| Rust ns per 20,000 | K ns per 20,000 | Rust peak bytes | K peak bytes |
|---:|---:|---:|---:|
| 15290916 | 17085583 | 2965504 | 2801664 |
| 15129000 | 14712958 | 2867200 | 2801664 |
| 17205958 | 13914708 | 2932736 | 2785280 |
| 16455000 | 14671500 | 2949120 | 2801664 |
| 18082125 | 16867250 | 2965504 | 2768896 |

[inferred] The median paired elapsed change was −6.72%, with observed
changes from −19.13% to +11.74%. The median process peaks were
2,949,120 and 2,801,664 bytes. One short workload, five pairs and a
shared machine leave parity unresolved. This comparison includes
the Rust adapter and different storage strategies. No tuning pass
or downstream timing was attempted. Retain shipping Rust.

## First audit update, 2026-12-15

[observed] The independent audit of 471fed02 found one capacity
mismatch, ten accepted changes to observable behavior and gaps in
the harness and coverage. [The response](AUDIT-RESPONSE.md) records
the reproducer, individual counterexamples and rerun. The amended
[coverage](coverage.csv) counts 2,442 source lines as complete and
508 test lines as replayed. The first repair used compiler dc92ac9b. The current [evidence](evidence.json)
records the second round and supersedes that run.

[observed] An input with 238,609,293 spaces returned 1 where the
reference published a 28-byte empty report. The old token buffer would
require 4,294,967,310 words. The new initial loan needs 73,764 words
for that source. The caller also lends one cooked byte per input byte.
The minimum scratch on a large sparse input is now n + 295,056 bytes.
For small inputs the minimum is still 73n + 144. Each token needs nine
words, and the lexer checks space for each new row, for both rows of a
template chunk and for the four EOF rows. A retry reuses dirty storage
and starts with an empty cursor. The adapter doubles backing on demand.
Lengths of source and destination reserve 0xffffffff. Token count is
bounded by the word loan. See [the ABI](README.md#calling-the-library).

[inferred] The smaller initial buffer helps sparse inputs. Dense inputs
can now pay for repeated UTF-8 validation, lexing and allocation. Output
growth still repeats the analysis. Neither the smoke sample nor the
large regression isolates that cost. A later integrated profile should
measure token density, retries and retained capacity before choosing
a sizing policy. The portable ABI cannot represent all 64-bit Rust
allocation sizes. It would take a different interface to support larger
reports. No language change is proposed here.

[observed] Vendored base snapshot 002 supplies validation and scalar
decoding. It is unchanged on disk. The join normalizes indentation
before appending this crate. The separate identifier property table
remains necessary. JavaScript escapes take odd as well as even counts
of digits and permit a leading plus, unlike the base byte-pair decoder.
No Exact3 dependency was ported locally. The new record imports help
with shared integer fields, but JaSite and JaContext include booleans
and helpers pass records. Both explicit targets still report
`--target requires a standalone K or Beam source file` on a minimal
integer record import. The fixed join retains a single declaration of
each record. A duplicate-name scan of the joined library was empty.

[observed] The first isolated native run mixed a 1.97 rustc with a
1.100.1 rlib and returned E0514. The driver selects the toolchain
from RUST_TREE before invoking rustc. Limiting dynamic dependencies
to debug/deps also produced E0463 for exact_js_api. Cargo's artifact
messages locate the actual macro and dependency paths while excluding
the stock admission crate. The clean archive passed with empty output
and compiler cache directories and with all workspace-specific
environment variables removed. The K-only run also omitted RUST_TREE.

### Shorthand rewrite after the first audit

[observed] One new invocation on the revised compiler and implementation
used the same five alternating process pairs, inputs and timing rule as
the initial smoke test. The correctness run shared the machine.

| Rust ns per 20,000 | K ns per 20,000 | Rust peak bytes | K peak bytes |
|---:|---:|---:|---:|
| 15752500 | 18606208 | 2965504 | 2768896 |
| 17030209 | 19638250 | 2949120 | 2801664 |
| 17318417 | 17698292 | 2981888 | 2768896 |
| 16643833 | 20748625 | 2932736 | 2768896 |
| 17252791 | 20263333 | 3063808 | 2801664 |

[observed] The median paired time increase was 17.45%, ranging from
2.19% to 24.66%. Median process peaks were 2,965,504 bytes for Rust and
2,768,896 for K. All five pairs favored Rust on elapsed time.

[inferred] The reversal from the earlier smoke test remains unexplained.
Both the compiler and the code changed. Process peaks include runtime
overhead and the adapter. These short runs have no independent noise
control or downstream timings. They cannot establish parity or isolate
the source of the slowdown. Retain shipping Rust.

### Additional byte coverage

[observed] In a separate scratch directory I wrote every one-byte
and two-byte ASCII string in lexicographic order by length, separated
by 0xff, to `cases`. I set `fixture-count` to 16512 and ran the clean
build's `check`, then `node oracle/wasm.js` with the absolute path to
that build's admit.wasm. Native and Wasm each matched 528,384 calls
and native passed 33,024 short-buffer retries. This spot check is
separate from the counts in evidence.json.

[observed] The relocated `check.sh` finished with 69 seeded changes
refused on Wasm, 65 of them also refused on the native differential,
and one additional predicate mutation refused on three arms. The four
Wasm-only refusals needed raw ABI arguments. The run left the exported
tree byte-for-byte unchanged. See [the audit response](AUDIT-RESPONSE.md#f7-mutation-coverage).

## Round 2 measurements

[observed] The second audit reported 38.6 seconds through the adapter
against 0.8 seconds in Rust on a large blank rewrite. The first repair
reran validation and analysis on every doubling. The full report was
correct. Its cost was hidden by the small benchmark.

[observed] The new [continuation](lib.lsrk) uses 96 bytes of fixed
width state. The caller still allocates all backing memory. The single
K implementation serves both the one-shot API and the adapter. A token
retry preserves the input position, cooked offset, line, count, template
mode and stack depths. A report retry resumes at the unfinished finding
after the context step. A rewrite retry preserves the completed prefix
and resumes at the current trap or tail. The caller must preserve all
loan prefixes and the source. A trap invalidates the state. The separate
word offsets are less convenient than a record but transfer intact through
the current slice ABI. No syntax change is proposed. See [the contract
tests](guards_test.lsrk) and [the audit response](AUDIT-RESPONSE.md#round-2).

[observed] I retained the shorthand control and added a module of
4,194,304 bytes and the reported blank input. The module repeats a
function using Math.floor, window shorthand, Date.now and a guarded
document probe, padding the last few bytes with spaces. Unlike the
auditor's mixed module, it passes rewrite and exercises many traps.
The two optimized binaries use identical sources and arguments.
The driver compares digests of complete text and debug-formatted
reports from an untimed call. The loop times fresh calls including
allocation, materialization, black_box and drop. Peak RSS includes
source creation, the comparison and process overhead. The output
below comes from the final run of [the driver](oracle/bench.py) on
macOS arm64. Each line is a process pair in the named order. The last
pair is a single large regression check. Timing has no adoption gate
in this experiment.

```csv
workload,first,source_bytes,calls,rust_ns,k_ns,rust_peak_rss_bytes,k_peak_rss_bytes
shorthand,stock,52,20000,21569250,21908208,3014656,2834432
shorthand,port,52,20000,17931792,22056417,2998272,2801664
shorthand,stock,52,20000,19624959,17231666,3014656,2834432
shorthand,port,52,20000,18205875,21974625,3031040,2834432
shorthand,stock,52,20000,23347834,18067625,3031040,2834432
module,stock,4194304,1,6349441250,74083917,240533504,277544960
module,port,4194304,1,6341058375,122038084,242155520,277528576
module,stock,4194304,1,6084933500,70305375,242122752,276316160
module,port,4194304,1,6714205167,74766375,240123904,277528576
module,stock,4194304,1,7337850000,85102792,242106368,277544960
spaces,stock,238609293,1,268244583,1200517708,479870976,957235200
```

[observed] On the module, median elapsed times were 6.349 seconds
for Rust and 74.77 milliseconds for K. The median paired change was
−98.84%, ranging from −98.89% to −98.08%. Median process peaks were
242,106,368 and 277,528,576 bytes respectively. The median shorthand
change was +1.57%, ranging from −22.62% to +23.00%, with median peaks
of 3,014,656 and 2,834,432 bytes. The large blank rewrite took 268 ms
in Rust and 1,201 ms through K. K's peak in that pair was nearly twice
Rust's. The host and load differ from the audit. These timings do not
establish a speedup relative to the auditor's host.

[inferred] The module strongly favors a single forward rewrite. The
reference clones and sorts traps and calls replace_range in reverse
order, repeatedly moving the growing suffix. This is workload specific.
On blank input the adapter holds source, cooked buffer, output and
the reconstructed Rust string, while Rust copies the source directly.
Growing token loans can still copy existing rows. No independent noise
control or downstream timing was run. Keep shipping Rust. The remaining
costs and the 32-bit domain are open limitations.
