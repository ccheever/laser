# Response to the independent Markdown audit

## December 16. Common dispatch and the 128-bank limit

This section supersedes the capacity finding in the December 15 review.
The old adapter returned an empty string on split case 15 of the
[staging comparison](oracle/staged.rs). The reference began with
repeated lines of text. The test uses 1,024 words per bank and 23
bytes per field window to reach the exact branch on this machine.

The adapter no longer produces an answer when a loan is full. K computes
the next loan, controls promotion, and continues a staged request through
[pg_step](paged/runtime.lsrk). K keeps the directory, instruction pointer,
call frames, operands, page number and output bounds. Rust provides
zeroed Vec storage through the native allocator, lends slices and
converts the published results to public Rust types. K also emits
decimal fields and the private configuration syntax. Provider::name
uses K on every call, with static Rust storage for the returned borrow.
The [native contract](README.md#continuing-beyond-128-banks) documents
the state layout and how to resume a miss.

The full pre-change run on 31a620780c and compiler 3214567e49 used a
fresh Cargo target. It passed in 30 minutes 50 seconds. The standalone
build passed with the Rust tree unset. See [the baseline](oracle/baseline-10.json).

### Differential evidence

* Native, forced checks with ASan/UBSan and Wasm matched 84,872 captured
  calls, 198,656 generated vectors from 65,536 documents and 1,107 extra
  Rust boundaries. All 203 tracked canonical entries ran. The capture
  audit matched 93 test names, 42 operations and 2,215 batches across
  32 shards. Pilot ran 81,276 original inputs and 3,596 smaller companions.
  All four reader tests, 81 boundary batches and 55 private checks passed.
* Each wide parser matched 72,586 committed cases. The continuation
  matched all 72,540 staged calls with 67,704 page changes. Video
  accounts for the difference. The promotion, resume and short-frame
  tests passed under native optimization, sanitizers, Pilot and Wasm32.
* Lean approved 1,972 of 4,580 sites in md, 3,042 of 4,458 in mw,
  3,142 of 5,251 in mx including mp, and 104 of 205 in pg. Residual
  counts were 2,608, 1,416, 2,109 and 101 respectively.
* The original gate refused all 52 named faults and 96 saved regressions
  on the current compiler. The new gate verified 65 input hashes and
  located all 52 failing records in fresh Rust outputs. Both new files
  received 40 faults with two jobs. Of the 80 edits, 74 failed the
  fast stage, one more failed the new short-frame test and the five
  remaining edits are [equivalent](mutation-survivors.tsv).

### Integration and coverage

The full run passed in 16 minutes 49 seconds. The Rust-free build
passed in 17 seconds with the same compiler and all four joined K
digests. [Evidence](evidence.json) contains the 33 gate commands and
the observed counts. Both integration probes recorded operation 5.

All 90 stock test names and three llp-terminal cases passed. Three
adapter boundary tests, eight large tests, 14 size tests, 27 staged
results and four overflow profiles passed. The Unicode comparison
checked 1,112,064 scalars. The generator checked one million inputs per
typed entry and raw UTF-8 pair, plus one million generated wire styles
forced through the continuation. The Piece comparisons use bit patterns
for both floats. The adapter controls rejected five skipped calls, all
30 stock substitutions after a completed K call, the direct JSON
writer and two input-dependent shortcuts.

All 12 source files are complete at rung 3 (5,202 lines) and all six
test files are replayed at rung 3 (3,396 lines). The change raises
lib.rs by 88 lines. Dense comparisons run to 256 MB and the field
tests use real 4 GiB inputs. The multi-terabyte transition is tested
with reduced bank widths. Host allocation and Wasm address space remain
resource constraints. No rung 4 claim is made.

## Earlier reviews

The entries below report the limits and results at their own revisions.

## Freeze review, December 15, compiler update 7

This is the later review labelled Round 4. The fourth-review section
below describes the earlier implementation and measurements.

### F1. Four GiB fields

Revision 4d779bb1ba introduced the stock comparisons before the fix.
All five new cases failed with the old adapter. In particular the
destination of json_string retained just its four-byte prefix where
Rust produced 4,294,967,302 bytes. The old slice_refusal assertion
had treated this difference as a success.

[fields.lsrk](fields.lsrk) now decodes the name separately and folds
the argument across calls. It preserves a leading plus, an arbitrary
number of zeroes, the digit check and the 1 through 6 heading range.
The adapter returns the original Link and Figure payloads. The JSON
writer escapes each UTF-8 chunk into a reusable buffer and places a
quote at each outer edge. The video predicate keeps its suffix across
pieces and freezes it at the first query or fragment delimiter.
[ceiling.rs](oracle/ceiling.rs) checks the complete JSON and Link
bytes, Bold, Heading, invalid names, wire edits, reply admission and
a split WebM path against the stock library.

The previous hand-coded reply size hint and the pre-call field refusal
are gone. A field that exceeds one slice reaches K through md_stage and
[mp_request](wide/mp.lsrk). The generator checks the staged and contiguous
versions against the same parser. A separate [test](oracle/staged.rs)
exercises the adapter at reduced slice and chunk widths. K also projects
u32 endpoints independently from the u64 byte addresses and detects
non-ASCII UTF-16 prefix overflow. The carry check exercises overflow
checking independently of debug assertions.

The [workspace limit](README.md#native-size-contract) remains on the
common dispatch row. At 128 full u64 banks a further capacity refusal
still becomes a host default. Resource exhaustion at this scale was
not tested. Real 4 GiB wire calls and a dense 4 GiB parse have different
memory requirements. The largest paired document comparison is 256 MB.

### G1. Vendor revision

The old build reported a manifest disagreement at snapshot 006. I
refreshed the manifest to 007. The text bytes already matched. Both
modes now compare the file to the latest published bytes and report
matching revisions. A later identical publication can pass without a
hard-coded label change.

### G2. Capture count

The slow autolink test can make two additional calls on a busy host.
The [driver](oracle/run.py) reads the fresh count. The [audit](oracle/audit.py)
matches the stream and the multiset of Pilot inputs, including duplicates,
against that run. The deterministic mutation corpus deduplicates those
retries. The evidence below reports what ran on this machine.

### G3. Heading threshold and other surviving mutations

The old fault runner accepted a heading limit of seven on 72,572
vectors. [boundaries.rs](oracle/boundaries.rs) now compares six and
seven hashes with and without text, a tab and a quote. The saved edit
at block.lsrk line 57 now fails case 362. Checking the two comparisons on line 221 exposed another gap. A normal line without a pipe followed by an alignment row
could become a table. Comparing reply_runs did not distinguish those
paragraphs. The styling comparison now rejects the edit at case 372.
The md_stage line-count test originally had equal numbers of newlines
and other bytes. Adding a three-byte case rejects the inverted test.
All three changes are in [the regression list](oracle/mutation-tests.tsv).
The seed at line 221 actually selects column 62. At end of input its
extra alignment check sees an empty line and returns false. This is
recorded separately in [the equivalence ledger](mutation-survivors.tsv).
The regression at column 52 guards the other comparison.

### G4. Partial and output-equivalent bypasses

The old probe passed with both reviewer shortcuts installed. The new
[probe](oracle/bypass.py) tests unmarked and marked text, Unicode,
empty text, and replies on each side of the cap. It builds the two
shortcuts separately and requires each one to fail its own trace.

For each public declaration, the driver measures a completed K call
and compares the result with Rust. It then changes the relevant input
or returned field at the generated binding and requires the public
result to change. Each negative control keeps the original body and
its K call, then returns a typed literal constructed from the stock
fixture's Debug output. Every control must first give the correct
ordinary answer, then fail its own changed-result check. The earlier
five binding skips and the full stock JSON body remain separate tests.
This measures dependence on the chosen input classes. It does not
prove the absence of arbitrary conditional bypasses.

### Mutation inputs

The [freeze sweep](oracle/mutation-counts-5.tsv) used seed 8 at
6bd4fc1c82. The command for block and fields was
`python3 oracle/fault.py` in each copied crate. The staged specialization
used `python3 oracle/wide_check.py mx`. All 40 field mutations and all
six staged mutations failed. Five of six block mutations failed. The
single survivor is the equivalent end-of-input check above. No mutation
timed out. The initial field sweep had accepted the inverted LF test
before the asymmetric case was added.

To reproduce the input digest, use the recorded revision. Start SHA-256
with the compiler pin and LF. Walk the crate's files in sorted relative
path order. Include every .lsrk file and every file under oracle and
vendor. For each, append its relative POSIX path, a tab, the lowercase
SHA-256 of its bytes and LF, encoded as UTF-8. The resulting digest
covers the K, tests, vectors, adapter and all vendored files. The
historical counts below remain attached to the earlier runs. No count
from another compiler is included in this sweep.

### Clean verification

The gate ran on a Git archive of
6bd4fc1c82f0fea7a2f33ea6e57435fdb8807a1e with fresh caches and a private
copy of compiler 3214567e49a7c269f30b969994aa3e2fde1541a2. It used
Rust 1.100.1 and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f on
macOS arm64. The full run passed in 72 minutes 47 seconds on December
15. The standalone build with RUST_TREE unset passed in 35 seconds.
The compiler and all three joined source digests agreed across the runs.
The archived files were unchanged. [evidence.json](evidence.json) holds
the successful commands, counts and hashes.

* Lean approved 1,972 of 4,580 sites for md, 3,042 of 4,458 for mw
  and 3,142 of 5,251 for mx including mp. Residual counts were 2,608,
  1,416 and 2,109. All 203 local function entries ran. The Wasm module
  measured 296,294 bytes on this host.
* Both native arms and Wasm matched 84,874 captured calls, 198,656
  generated calls and 1,107 Rust boundaries. The parity audit matched
  93 test names, 42 operations and 2,215 batches in 32 files. Pilot
  ran 81,276 original calls and 3,598 smaller companions. Four reader
  tests, 81 boundary batches and 55 private checks passed.
* Both bank counts matched 72,586 committed vectors. All 52 seeded
  changes and all 96 saved regression edits failed as expected.
* All 90 stock test names matched with the ignored timing case enabled.
  Three terminal tests passed. Both runtime probes observed operation 5.
  The adapter passed three refusal tests, eight large inputs, 14 size
  tests, 15 staged comparisons and four overflow profiles. The snapshot
  probe matched validation and both case mappings across 1,112,064
  scalars. The differential checked one million generated inputs per
  typed entry and raw UTF-8 pair.
* The gate rejected five binding skips, 30 of 30 substitutions after
  completed K calls, the direct stock writer and both partial shortcuts.

Eleven source rows are complete, six test rows replayed and the
88-line lib.rs row remains partial at rung 3 for the 128-bank limit.
The evidence establishes no rung 4 or cross-platform timing claim.

The repository check timed out during the integration run. Two attempts
reported `LLP references and metadata: spawnSync python3 ETIMEDOUT`
and one also timed out on caps tests and issues. The independent
`python3 ref-check` completed with zero errors. After the large tests,
`npm run check` passed within its unchanged 60-second budget in 30.51
seconds, with 337 LLP documents, 2,305 references and zero errors.

## Fourth review, December 15

The seven rows reopened for F1 have returned to complete at rung 3.
The current [coverage table](coverage.csv) and the
[native size contract](README.md#native-size-contract) supersede the
historical limits below.

### F1. A u32 word index limited several operations to about 80 MB

I committed the seven [Rust comparisons](oracle/ceiling.rs) in 3991121d1
before changing K. All seven failed with
`Markdown exhausted the addressable word region`. The first failing
allocation for a single 90 MB line required more than 4.59 billion
words. The same issue affected a multiline paragraph that could not
release its opening brackets and every request needing a full parse.

The native adapter can now lend disjoint slices of zeroed u64 words.
K addresses them with a bank number and a local offset. A single
absolute index includes both scratch and the published result, so a
block or a UTF-8 sequence can cross the boundary. K still computes
all widths, rows, offsets, parsing, output and capacity status. The
host chooses the loan size and retries. Both
[generated K](wide/mw.lsrk) [variants](wide/mx.lsrk) are committed.
The build derives them again from local K and checks byte equality.
The smaller implementation keeps its windowed plain path and allows
dirty scratch. See [research.md](research.md#fourth-review-and-compiler-update-6)
for the representation and memory measurements.

* The exact seven failures now agree with stock. They include plain on
  84.0, 84.3 and 90 MB lines, 81 MB of unmatched brackets, a 90 MB
  selection, and style, wire style, wire edit and pieces on 86 MB.
* The matrix compares all six operations on one paragraph with emphasis
  at both ends at 1, 16, 80 and 256 million bytes. All 24 pairs agree.
  This is separate from the four repeated-italic cases in round three.
* A real 4 GiB byte slice exercises the refusal values. A slice one
  byte shorter checks reply admission against Rust. An input field over
  u32::MAX is refused before conversion. Strings and lists are empty,
  optional results absent, Boolean results false and records default.
  JSON append leaves its destination unchanged. The host still needs
  memory for the live parse and result. I did not run all six operations
  on a full 4 GiB minus one byte document.
* [Wide replay](oracle/wide_check.py) checks the committed corpus on each
  native implementation. Small strides force cross-bank reads and writes.
  A long heading argument and JSON escaping reach the last bank even on
  the 128-bank implementation. The stock check verifies the heading and
  invalid configuration witnesses independently.

### F2. A stock body could bypass K in a single public function

[The probe](oracle/bypass.py) retains the five early-return faults and
checks every public entry separately. [One set of expressions](oracle/visits.rs)
runs first on stock and then on the adapter. It constructs arguments
outside the measured call, clears the trace, compares the full return
value or appended bytes and checks the matching operation tag. The
trace is written in a scratch copy of the generated binding after its
successful foreign call. Coverage must match the adapter inventory.

A second scratch build replaces only wire::json_string with the
unmodified Rust definition. It produces identical bytes. The trace
assertion rejects the substitution. This also catches the auditor's
seed when the whole check runs on a modified adapter.

### F3. Wasm sizes differed across hosts

The prior reviewer measured 321,701 bytes on Linux and the prior evidence
reported 294,325 on macOS. Both recorded the same Lean totals. The gate
now records the actual file length, SHA-256 and available clang and
wasm-ld versions alongside the host and compiler digest. It replays the
binary produced on that host. I did not independently reproduce the
Linux build or isolate the cause of the byte difference.

### Mutations on update 6

The seven rejected review edits remain covered by the original corpus
and private checks. For m3 the skipped final byte of the window must be
LF, which the loop ignores. The [ledger](mutation-survivors.tsv) includes
that argument and nine equivalences found in the new sweep.

The [new search](oracle/mutation-counts-4.tsv) covers the only two new
implementation files, including an additional sample on mx after
preserving Rust's conversion of post-edit endpoints. Of 86 seeded
faults, 72 failed immediately, one stalled and 13 initially passed.
Four of those 13 now fail on new checks. Reads from banks 68 and 110
must preserve the heading argument, a non-colon must invalidate an
atom key and an emphasis pop must clip the delimiter search bound.
I replayed each exact edit and observed the failure. Dropping LF
advancement in mx_after timed out in the initial search. A new
three-byte newline case with a per-call alarm now stops that mutant
even before the larger corpus. The protected replay passes unchanged.

The original [761](oracle/mutation-counts.tsv),
[233](oracle/mutation-counts-2.tsv) and [153](oracle/mutation-counts-3.tsv)
samples are retained. The first spanned the transition from 378c10b8
to 2f0700f0, the second ran under 9d7587d8 and the third spanned the
switch from 9d7587d8 to 91ed8193. The first and third logs lack a
per-mutant compiler digest, so individual results cannot be assigned to
one side of those transitions with certainty. The current gate repeats
the 93 saved regression edits on the current compiler.

### Clean verification on compiler update 6

On December 15 the unmodified check in an archive of
56b71b5dcc391cf56d9b7bbde84ea51447fdacd5 passed in 28 minutes
23 seconds on macOS arm64. It used new build and compiler caches,
compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039, Rust 1.100.1
and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
A second build with RUST_TREE unset passed with matching compiler
and source digests for all three units. The archived crate hashes
were unchanged. The [evidence](evidence.json) is the full run output.

| Native unit | Lean approvals | Residual checks |
|---|---:|---:|
| Reusable md | 1,924 of 4,523 | 2,599 |
| Eight-bank mw | 3,038 of 4,458 | 1,420 |
| 128-bank mx | 2,842 of 4,818 | 1,976 |

* The reusable native build reached 197 of 197 local functions.
  Both native arms and Wasm replayed 84,872 captured requests,
  198,656 generated requests and 1,093 boundary cases. Wasm occupied
  294,325 bytes with the recorded macOS tools.
* All 2,215 Pilot batches in 32 shards passed, with 81,276 original
  inputs and 3,596 smaller companions. The audit counted 93 test
  names and 42 operations. All four reader checks and 132 three-arm
  edge tests passed. Both wide variants matched 72,572 committed
  vectors. All 52 seeded and 93 saved regression mutations failed.
* The adapter suite matched all 90 stock names. The three dependent
  reader tests and three adapter refusal tests passed. Both runtime
  probes recorded operation 5. Eight earlier large-input tests and
  ten fourth-round cases passed. The adapter rejected five binding
  bypasses and the stock substitution, and traced 30 public calls.
* The vendor matched snapshot 006. Validation and both case mappings
  matched for 1,112,064 scalars. One million generated inputs per
  typed entry plus raw UTF-8 comparisons passed.

## Third review, December 15

Historical results follow. Round four resolved the size finding.

The third reviewer refuted the lib.rs row on an 80 MB paragraph. I
reopened the row in 0917df90f. It remains **partial** after the fixes
below. The other eleven source rows and six test rows are unchanged.

### F1. The plain request exhausted the addressable region

I committed the original input in [large.rs](oracle/large.rs) before
changing K and replayed it on the old adapter. For `"*a*\n"` repeated
20,000,000 times, Rust returned 40,000,000 bytes. K failed with
`Markdown exhausted the addressable word region`. Its initial estimate
was 4,400,004,096 words. This exceeds the u32 element count even on
native64. The document is a single paragraph, so breaking only on
blank lines would not help this example.

[stream.lsrk](stream.lsrk) now reuses the parser tables for unconfigured
plain text, including plain ranges. It reads complete lines, defers
unfinished blocks and retains open fences and tables. It can also
release a prefix of a multiline paragraph when the emphasis pairs have
resolved and neither inline lookahead nor block classification needs
the suffix. Otherwise it increases the window until it can decide.
It tracks consumed UTF-16 units, copies only selected output into the
far end of the loan and publishes it in document order. All boundary
decisions and text conversion stay in K. The Rust caller still lends
the buffer and handles retries.

* The original paragraph shape matched Rust byte for byte at 1, 16,
  80 and 256 million input bytes. The results contained 500,000,
  8,000,000, 40,000,000 and 128,000,000 bytes.
* A separate 8 MB regression supplies five million words for four
  million output bytes plus parser storage. A near-EOF range succeeds
  with one million words. The pre-fix request needed over 440 million.
* Tests place links, code, fences, quotes, Unicode, list markers, tables,
  figures and footnotes around the 16 KiB boundary. Private K tests
  also force small windows and retries. An exploratory native probe
  compared 400,000 generated documents and ranges using windows of
  one to 25 bytes. It matched stock Rust. That probe was separate
  from the committed gate.
* **Remaining size limit.** A window that cannot be released can grow
  as large as a block. Configured plain text and the other full-parse
  requests still allocate dense document-wide storage. The minimum
  is 4,096 + 51 times bytes + 16 times LF count + argument bytes in
  words, before configuration and result expansion. An unresolved
  80 MB block with 20 million LFs can still exceed the limit. See
  [README](README.md#native-size-contract) for bounds.

### F2. Audit host linker

The reviewer reported ld64.lld 21 rejecting the selected SDK stubs
and wasm-ld missing. This stopped that rerun before three-arm parity.
The lane host supplies ld64.lld and wasm-ld 22.1.8 on PATH. The README
lists these prerequisites. I left every arm enabled. I could not verify
the reviewer's machine or repair its toolchain from this lane.

### Third mutation sweep

The [third sweep](oracle/mutation-counts-3.tsv) used archive 9918cc38c,
seed 6, the joined K program and the committed Wasm corpus in each
copy. I ran kmutate on every implementation file, including the new
streaming module and shared text. Of 153 faults, 135 failed immediately.
There were no timeouts. Five equivalent edits have explanations in
[the ledger](mutation-survivors.tsv), including one repeat from round
one. The [regression list](oracle/mutation-tests.tsv) includes the
other 13. The new checks cover the following cases.

* Headings, rules and blank lines terminate ordinary text. A possible
  figure at the start of a continuation needs the surrounding block.
* The last temporary result must fit below all accumulated bytes.
  One word short fails and the exact fit preserves every byte.
* Bold and italic pairs create delimiter events before the style pass.
  The updated test refuses a change back to repainting interiors.
* A high surrogate requires a backslash and u before its low surrogate.
  A prefix ending at the last case-ignorable character has no following
  cased character. A cached URL candidate needs room for a host.
* A blank line or a less indented item stops ordered renumbering.
  A plain range beginning after a replaced marker omits that marker.

### Clean verification after the third review

On December 15 the full check passed in 53 min 44 s on a fresh macOS
arm64 archive of 34fed00f862e122dd5b053a7c85543526188f7d7. Update 5
became the active compiler during the sweep. The archive used an
unchanging copy of 91ed8193, the corresponding rebuilt checker and
Rust 1.100.1. I merged the integration branch containing that compiler
and verified that its crates matched the pin. The Markdown files,
base refresh script and snapshots were unchanged by that merge.
[The evidence](evidence.json) is the full run record. The standalone
build with RUST_TREE unset passed on identical source and compiler
hashes. All archived crate files were unchanged after both builds.

* Lean approved 1,924 of 4,523 sites with 2,599 residual checks.
  The native replay reached 197 of 197 local implementation functions.
* Both native builds and Wasm matched 84,872 original, 1,093 boundary
  and 198,656 generated requests. The 2,215 Pilot batches included
  81,276 original inputs and 3,596 smaller companions. All 80 boundary
  batches, 52 private checks and four reader tests passed.
* Rust regenerated all 72,572 committed vectors. The 52 hand-seeded
  mutations, 93 regression mutations and five adapter bypasses were
  rejected. All 1,112,064 Unicode scalars matched snapshot 006.
* The 90 stock test names matched the adapter suite. Three additional
  adapter tests, three terminal tests and eight size and range tests
  passed. Both runtime probes saw operation 5. A million generated
  inputs per typed entry plus the raw UTF-8 comparisons matched.
* Coverage remains at rung 3 with eleven complete sources (5,114
  lines), one partial source (88) and six replayed tests (3,396).

## Second review, December 15

The second reviewer confirmed ten implementation rows and found no
difference on 1.96 million generated documents. I reopened lib.rs and
segment.rs for the remaining L, N and O findings. The large probes and
Unicode regression were committed first in 116aae996. All three large
tests failed on the old implementation. The scalar comparison counted
41 differences. The detailed checks below run under `./check.sh`.

### L and R2-1. Workspace and segment limits

* Calling either segmentation function on "x" with limit 2^32 used
  to panic during narrowing. Accepted distances cannot exceed the byte
  length of a K input. The adapter now saturates the limit at u32::MAX.
  [large.rs](oracle/large.rs) compares both APIs with stock at u32::MAX,
  one more and usize::MAX on "x" and the reviewer's multiblock fixture.
* The old fixed byte estimate overflowed at 11,184,768 source bytes.
  The adapter now lends u32 elements and K sizes the operation in u64.
  Regenerate ABI bindings and pass a **word count** for scratch. The
  caller starts with at most 12,288 words, then retries on status 1
  using the larger of the K minimum and a saturated doubling. On native64
  the byte size of the loan can exceed 4 GiB.
* The check compares plain output at the former boundary and one byte
  on either side, JSON append with 12 million NULs and a nonempty prefix,
  and plain and wire style on a 12 MB structured Unicode document.
  [refusals.rs](oracle/refusals.rs) no longer expects the former panics.
  [guards.lsrk](oracle/guards.lsrk) checks exact and short loans and
  dirty reuse. The original m16 estimate was removed. Its replacement
  reduces the full parse bound by one word per source byte.
* Storage remains finite. A K input slice has a u32 byte count and
  a workspace has at most u32::MAX words including output. A host
  allocation failure, an unrepresentable slice or exhaustion of that
  final loan can still prevent a result. Structured parsing is the
  expensive case. Its minimum is 4,096 + 51 times source bytes + 16
  times LF count + argument bytes, before configuration and expansion.
  The comparisons cover specific requests within these resource limits.

### R2-2. Vendored text

I refreshed vendor/base/text.lsrk from snapshot 006 with the shared
refresh script. Both gate modes check the manifest and published bytes.
[snapshot.rs](oracle/snapshot.rs) compares validation and uppercase and
lowercase output on every Unicode scalar with Rust 1.100.1. On 002
it failed at U+0277 and 40 other mappings. On 006 all 1,112,064
scalars match. Markdown itself calls base_validate.

### N and R2-3. Newly accepted mutations

[second_audit](oracle/audit_cases.rs) varies line endings in quoted
prefix atoms and trailing s characters in YouTube times. Dropping the
carriage return guard in atoms.lsrk fails case 144. Trimming only one
trailing s in segment.lsrk fails case 157 for a time of 42ss. Both
faults run as part of [recheck.py](oracle/recheck.py).

### O. Large single lines and nested emphasis

[entry.lsrk](entry.lsrk) checks for single ASCII text blocks before
allocating general parser state. Segments reject controls, high bytes
and possible special block starts from this path. Style and plain take
a smaller alphabet without Markdown delimiters. A short loan test
requires seven operations on a 9 MB line with only 64 dirty words,
including a bounded plain range. General segments skip the UTF-16 pass
and inline columns. [inline.lsrk](inline.lsrk) records paired delimiter
events in the style column. One pass folds the bold, italic and strike
depths instead of repainting overlapping ranges for each match.

[stress.rs](oracle/stress.rs) checks equality and times optimized
calls in the same process. These are individual microsecond samples
on the same machine and compiler before and after the changes. The
clock excludes Debug formatting and equality checks.

| Operation and bytes | Rust before | K before | Rust after | K after |
|---|---:|---:|---:|---:|
| Style, 8,506,923 | 49,431 | 473,015 | 45,131 | 5,032 |
| Segments, 9,000,000 | 890 | 302,053 | 604 | 511 |
| Prose segments, 99,995 | 14 | 1,614 | 9 | 7 |
| Pipe segments, 100,000 | 7 | 3,359 | 4 | 7 |
| Nested emphasis style, 996 | 106 | 294 | 85 | 135 |
| Nested emphasis style, 9,996 | 2,754 | 16,253 | 2,115 | 1,219 |
| Nested emphasis style, 99,996 | 270,043 | 1,729,361 | 197,392 | 14,519 |

These timings vary with load. Some cases still cost more in K. For
example, 100,000 backticks in style took 1,877 µs against Rust's 38 µs.
The gate now exercises the full size series every time and requires
equal results. It imposes no wall-clock threshold.

## First review and retained checks

The first review refuted the earlier parity claim. The original 84,872
requests missed interactions among syntax rules. I added the review
examples to [audit_cases.rs](oracle/audit_cases.rs) before changing the
parser (commit c306ab899). The native comparison reported 47 differences
in the then 785 additional requests, including a trap. After the K changes
the same 785 matched. These cases remain in the ongoing check.

## Public results

Unless specified, each document in the first loop of audit_cases.rs checks
style, plain text, both segmentation functions, pieces and selection.
The expected values come from the pinned Rust library.

| Finding | K change | Regression input or check |
|---|---|---|
| A | The span reader checks the logical start of a continuation before stripping paired spaces. | Double ticks enclosing spaces around LF, plus a closing tick after a quote prefix |
| B | A bare video URL can include parentheses. Only a bracketed link requires the destination terminator. | YouTube URLs ending in either parenthesis, including the full href |
| B2 | The bare figure path retains reference positions while suppressing inline replacements in the displayed URL. | Both supplied URLs ending in a bracketed reference, including the shorts link |
| C | Plain text hides a fence's following LF or CRLF. A final CR remains visible. Block iteration still advances over it. | Backtick and tilde openers followed by a lone CR |
| D | Compare the original heading level for toggling. Clamp only when writing hashes. | Direct edit at levels 0, 1, 6, 7 and 255 |
| E | Wire editing uses selection availability, including an empty set of sampled content. | Bold on range 2..3 of the three backticks |
| F, I | Destination whitespace crosses a logical line using the content index, skipping quote prefixes and Unicode indentation. Source positions stay in the original string. | Valid and invalid continuations with a quote, title, list indent or nonbreaking space |
| G | The destination index skips an escaped parenthesis even with an open code span. | Empty label followed by an open parenthesis, tick, escaped close and tick |
| J | Compute the right trim inside the remaining info range after consuming mixed markers. | Open and closed mixed fences, including a trailing space and no language |
| K | The JSON reader accepts a leading plus in the four hex positions, as Rust's unsigned radix conversion does. | Signed escapes in face labels, kind names and prefixes |

[generated.rs](oracle/generated.rs) composes prefixes, delimiters, URLs,
fences, joins, titles, Unicode, selections and commands using seed 20261215.
It also varies JSON escapes. The gate compares 198,656 calls from 65,536
generated documents on optimized native, forced-check ASan/UBSan and
Wasm32. A 48-document sample goes through Pilot too. Repetitions count.
This is an independent sample, smaller than the reviewer's search.

## M. Reproducibility and ownership

The old evidence used an earlier compiler and omitted the Rust version.
The gate records both pins, the executable and joined source hashes, host,
rustc version, commands, exits and counts in its output directory. The
build-only command writes a separate build.json. Both Cargo artifacts
are selected from Cargo's JSON output. All Unicode transitions are checked
against the pinned Rust toolchain. The K table ships in the checkout.

The adapter transports absent ranges explicitly, checks the order and
uniqueness of K's face rows before materializing the Rust map and retains
K's runtime provider strings for the required static lifetime. The test
overlay keeps public type declarations and test bodies. Both the crate
and dependent have to dispatch a real request. Rust retains allocation
of the caller buffer, ABI conversion and the Rust-facing result types.

## N. Accepted mutations

The 12 non-equivalent edits accepted in the review now run in
[recheck.py](oracle/recheck.py) against the stored vectors and private
tests. The original 52 hand-seeded checks remain separate. A successful
mutant build followed by a failed case, guard or runtime trap demonstrates
a rejection. A build failure alone does not count.

| Review edits | Checks |
|---|---|
| m04, m05, m06 | 254 to 256 quote markers, nine and ten digits, 508 to 512 spaces in two-space steps |
| m07, m18, m22 | Single and nested parenthesized titles, three and four leading spaces, task marker followed by space, end or a letter |
| m14, m20 | Maximum u64 label and adjacent values including overflow, plus 31 to 33 reply runs |
| m01, m02, m11 | Private strict mail and scheme parsing at each length and a trailing hyphen |
| m16 | Exact and one-word-short work regions for a single source byte |
| m08 | Equivalent under both flanking conditions. See [the proof](mutation-survivors.tsv). |

The audit inputs and [additional boundaries](oracle/boundaries.rs) use
the stock Rust crate. [Private tests](oracle/guards.lsrk) also isolate
conditions such as dirty storage past field ends, reference hash wrap,
marker length, piece merging and URL parsing where a public result might
mask an internal difference.

## Scope of the mutation search

I ran kmutate on a frozen pre-fix copy from 8dbc68deb, with the joined
Wasm build, committed corpus and private guards in each disposable copy.
The [per-file counts](oracle/mutation-counts.tsv) cover all 20 local
implementation files plus vendor/base/text.lsrk. The default sample was
40 per file where available. Offsets supplied one candidate and the
Unicode data supplied none. Of 761 seeded faults, 688 failed immediately
and 73 passed. There were no timeouts. I mapped each accepted location
to the corrected source. The [replay list](oracle/mutation-tests.tsv)
includes 54 of these faults and 12 from the first reviewer. The equivalence ledger
accounts for the other 19 and m08. Sampling leaves untested fault sites.

The [second sweep](oracle/mutation-counts-2.tsv) used a frozen archive of
bd00545a4, seed 5, a 160-second timeout and four jobs. Each of the same
21 files was tested with up to ten faults, increased to 24 for entry,
base and inline. Of 233 seeded changes, 213 failed immediately. None
timed out. Eight results were equivalent, including one already in the
ledger. The remaining twelve edits are in the replay list. They cover

* different workspace classes, the atom replacement code and raw
  selection versus configured wire selection
* prefix, whitespace and reference bounds
* malformed figure destinations and escaped final table pipes
* level-four heading scales, with and without code.

The full regression list now contains 80 edits. The ledger gives 27
distinct equivalence arguments across both sweeps and the reviews.

## Additional checks from the updated Rust guidance

The full check also runs [a million-input comparison](oracle/million.rs)
against optimized stock Rust and the adapter over native K. Each iteration
exercises the typed operations, including edit application, atom fields,
provider names and wire projections, plus raw video and request handling.
It compares raw bytes with Rust UTF-8 admission, tests unsupported tags
and prints the failing input, range, argument seed and configuration on
a difference. Four deterministic streams share the grammar with the
smaller cross-target run. A million calls per entry includes repetitions,
particularly on small argument domains. It does not reproduce the
independent reviewer's exact sample.

[The bypass check](oracle/bypass.py) runs five comparisons against stock,
then repeats with each adapter binding returning zero before calling K.
Every comparison must fail in the second run. The integrated test list
is compared with the stock list on the host including the ignored case.
The overlay uses no serde decoder or encoder.

## Historical clean rerun on update 4

I extracted `git archive 950e3f22ec471c7250af74070d0c7bb623c8abd9`
on macOS arm64 with new build and compiler cache directories and a
private copy of compiler 9d7587d8. The full check passed in 20 min
34 s on December 15. The standalone build passed with RUST_TREE unset.
The source and compiler digests agreed between both runs. The archived
crate had identical file hashes before and after. That run record has since been superseded by the update 5 evidence.

* Lean approved 1,893 of 4,426 sites with 2,533 residual checks.
  The instrumented native run reached 195 of 195 local function entries.
* Both native arms and Wasm matched 84,872 original, 1,074 additional
  and 198,656 generated requests. All 2,215 original-stream Pilot
  batches passed, including 3,596 smaller companions. All 78 boundary
  batches and the 45 private and four reader checks passed.
* The gate rejected all 52 hand-seeded and 80 regression mutations.
  The committed 72,553 vectors matched the regenerated Rust corpus.
* All 90 stock names matched the adapter suite, including the normally
  ignored test. Three additional adapter tests, five size and limit
  tests and three llp-terminal tests passed. Both runtime probes saw
  operation 5. All five bypasses failed as required.
* One million generated inputs per typed entry and the raw probes
  matched stock. In this run K took 455 µs for the large segment case,
  3,329 µs for large style and 13,722 µs for nested emphasis at
  99,996 bytes. Rust took 836, 42,559 and 192,933 µs respectively.

At the end of round two the two reopened rows returned to complete at rung 3. All source items
have K implementations. The host supplies the region and converts
values, with no Rust fallback. The slice, host memory and Pilot limits
above still apply. The third review above supersedes that lib.rs result.
