# Response to the independent Markdown audit

## Third review, December 15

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
  [README](README.md#size-limits-and-partial-coverage) for bounds.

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
